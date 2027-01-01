#![no_std]
#[path = "../../../src/expedition.rs"]
mod expedition;
use expedition::Trip;

#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    core::arch::wasm32::unreachable()
}

// The single-threaded instance never imports a host callback. The host can transfer only
// u32 words. Revalidate the persisted snapshot before allowing it to drive the simulation.
static mut GAME: core::mem::MaybeUninit<Trip> = core::mem::MaybeUninit::uninit();
#[unsafe(no_mangle)]
pub extern "C" fn init() -> *mut Trip {
    let data = (&raw mut GAME).cast::<Trip>();
    unsafe {
        data.write(Trip::default());
    }
    data
}
#[unsafe(no_mangle)]
pub extern "C" fn size() -> usize {
    size_of::<Trip>() / 4
}
#[unsafe(no_mangle)]
pub extern "C" fn advance(action: u32, ticks: u32) -> u32 {
    // init is the first call by each adapter. Static WASM storage starts zeroed.
    let t = unsafe { &mut *(&raw mut GAME).cast::<Trip>() };
    if !t.valid() {
        init();
        return 0;
    }
    t.act(action);
    for _ in 0..ticks.min(600) {
        t.tick();
    }
    // A nonzero result allows the browser to persist this exact snapshot.
    // Recheck the output too, including after a batched wave transition.
    if t.valid() { t.max_foe() } else { 0 }
}
