//! Windows presentation path for desktops that stall on swapchain
//! acquisition. The camera and UI still render once on the GPU. Only the final
//! copy to this application's own client area goes through the window DC.
use super::presentation::output::Offscreen;
use bevy::{
    ecs::system::NonSendMarker,
    prelude::*,
    render::gpu_readback::{Readback, ReadbackComplete},
    window::RawHandleWrapper,
};
use raw_window_handle::RawWindowHandle;
use windows_sys::Win32::Graphics::Gdi::*;
mod preview;

#[derive(Component)]
struct Client(RawHandleWrapper);

// A texture can outlive more than one client size. Each subscription
// belongs to just one uninterrupted run of an exact physical size.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Default)]
struct Surface {
    size: UVec2,
    generation: u64,
}

impl Surface {
    fn stride(self) -> Option<usize> {
        let side = self.size;
        (side.min_element() > 0 && side.max_element() <= 32768)
            .then(|| (side.x as usize * 4).next_multiple_of(256))
    }

    fn accepts(self, count: usize) -> bool {
        self.stride()
            .and_then(|pitch| pitch.checked_mul(self.size.y as usize))
            == Some(count)
    }
}

#[derive(Default, Resource)]
pub struct Frame {
    surface: Surface,
    listener: Option<Entity>,
    drawn: Option<UVec2>,
    ready: Option<(Surface, Vec<u8>)>,
    visible: Option<Surface>,
    wait_for_up: bool,
    pub sent: u64,
}

impl Frame {
    pub fn targets(&self, size: UVec2) -> bool {
        self.surface.size == size && self.surface.stride().is_some()
    }

    fn resize(&mut self, size: UVec2) -> Option<Entity> {
        self.drawn = None;
        if self.surface.size == size {
            return None;
        }
        self.surface = Surface {
            size,
            generation: self.surface.generation.wrapping_add(1),
        };
        self.ready = None;
        self.visible = None;
        self.listener.take()
    }

    // Called only once the game's fonts and the actual UI pass are ready.
    // A release belonging to an unseen layout cannot activate a control
    // under a new coordinate. A held pointer needs its own release even
    // after the new image is visible.
    pub fn painted(&mut self, size: UVec2, mouse_down: bool) -> bool {
        self.drawn = Some(size);
        let block = self.waiting() || self.wait_for_up;
        self.wait_for_up = block && mouse_down;
        block
    }

    pub fn waiting(&self) -> bool {
        self.visible != Some(self.surface) || self.drawn != Some(self.surface.size)
    }

    fn receive(&mut self, source: Entity, stamp: Surface, bytes: Vec<u8>) {
        if self.listener == Some(source) && stamp == self.surface && stamp.accepts(bytes.len()) {
            self.ready = Some((stamp, bytes));
        }
    }

    fn take(&mut self, size: UVec2) -> Option<(usize, Vec<u8>)> {
        let (from, bytes) = self.ready.take()?;
        if from != self.surface
            || from.size != size
            || self.listener.is_none()
            || self.drawn != Some(size)
            || !from.accepts(bytes.len())
        {
            return None;
        }
        Some((from.stride()?, bytes))
    }
}

fn track_size(mut cmd: Commands, window: Single<&Window>, mut frame: ResMut<Frame>) {
    if let Some(id) = frame.resize(window.physical_size()) {
        cmd.entity(id).despawn();
    }
}

fn subscribe(
    mut cmd: Commands,
    mut frame: ResMut<Frame>,
    window: Single<&Window>,
    texture: Res<Offscreen>,
    images: Res<Assets<Image>>,
) {
    let stamp = frame.surface;
    if stamp.stride().is_none()
        || stamp.size != window.physical_size()
        || frame.drawn != Some(stamp.size)
        || images
            .get(&texture.0)
            .is_none_or(|image| image.size() != stamp.size)
    {
        frame.ready = None;
        if let Some(id) = frame.listener.take() {
            cmd.entity(id).despawn();
        }
        return;
    }
    if frame.listener.is_none() {
        let id = cmd
            .spawn(Readback::texture(texture.0.clone()))
            .observe(
                move |mut done: On<ReadbackComplete>, mut frame: ResMut<Frame>| {
                    let source = done.entity;
                    frame.receive(source, stamp, std::mem::take(&mut done.event_mut().data));
                },
            )
            .id();
        frame.listener = Some(id);
    }
}

pub fn plugin(app: &mut App) {
    use bevy::winit::{UpdateMode, WinitSettings};
    use std::time::Duration;
    app.insert_resource(WinitSettings {
        focused_mode: UpdateMode::reactive_low_power(Duration::from_secs_f64(1. / 60.)),
        unfocused_mode: UpdateMode::reactive_low_power(Duration::from_millis(120)),
    })
    .init_resource::<Frame>()
    .add_systems(PreStartup, take_client)
    .add_systems(
        PreUpdate,
        track_size.before(bevy_egui::EguiPreUpdateSet::ProcessInput),
    )
    .add_systems(Last, (subscribe, display).chain());
    super::presentation::output::bind_input(app);
}

// Reserve this application's window for presentation. Leaving the raw handle
// in Bevy's extraction query would let an empty swapchain cover the client.
fn take_client(mut cmd: Commands, windows: Query<(Entity, &RawHandleWrapper), With<Window>>) {
    for (id, handle) in &windows {
        cmd.entity(id)
            .insert(Client(handle.clone()))
            .remove::<RawHandleWrapper>();
    }
}
fn bitmap(stride: usize, height: u32) -> BITMAPINFO {
    BITMAPINFO {
        bmiHeader: BITMAPINFOHEADER {
            biSize: size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: (stride / 4) as i32,
            biHeight: -(height as i32),
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB,
            ..Default::default()
        },
        ..Default::default()
    }
}

fn display(
    _: NonSendMarker,
    window: Single<(&Window, &Client)>,
    mut frame: ResMut<Frame>,
    mut preview: Local<preview::Preview>,
) {
    let (w, handle) = *window;
    let RawWindowHandle::Win32(win) = handle.0.get_window_handle() else {
        return;
    };
    let hwnd = win.hwnd.get() as *mut _;
    let (width, height) = (w.physical_width(), w.physical_height());
    let Some((stride, bytes)) = frame.take(w.physical_size()) else {
        preview.show(hwnd, &frame, w.physical_size());
        return;
    };
    let header = bitmap(stride, height);
    let (x, y) = (width as i32, height as i32);
    // SAFETY: the raw wrapper keeps our single game window alive. This system
    // runs on its owner thread, and the non-null client DC is released before
    // returning. The bounds above guarantee a full top-down BGRA image including
    // wgpu's row padding. GDI copies synchronously and retains no references.
    unsafe {
        let dc = GetDC(hwnd);
        if !dc.is_null() {
            let rows = StretchDIBits(
                dc,
                0,
                0,
                x,
                y,
                0,
                0,
                x,
                y,
                bytes.as_ptr().cast(),
                &header,
                DIB_RGB_COLORS,
                SRCCOPY,
            );
            ReleaseDC(hwnd, dc);
            if rows != 0 && rows != -1 {
                frame.visible = Some(frame.surface);
                frame.sent += 1;
                preview.remember(frame.surface, rows, bytes);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn equal_byte_counts_are_not_equal_client_frames() {
        let mut f = Frame::default();
        let mut world = World::new();
        let a = UVec2::new(1440, 900);
        f.resize(a);
        let bytes = 5_299_200;
        assert_eq!(f.surface.stride(), Some(5888));
        for size in [
            UVec2::new(1472, 900),
            UVec2::new(1600, 828),
            UVec2::new(1473, 900),
            UVec2::new(1440, 901),
        ] {
            let old = f.surface;
            let old_source = world.spawn_empty().id();
            f.listener = Some(old_source);
            f.painted(a, false);
            f.receive(old_source, old, vec![0; bytes]);
            assert!(f.take(size).is_none());
            assert_eq!(f.resize(size), Some(old_source));
            let next = world.spawn_empty().id();
            f.listener = Some(next);
            let same_bytes = matches!(size.x, 1472 | 1600);
            assert_eq!(f.surface.accepts(bytes), same_bytes);
            f.painted(size, false);
            f.receive(old_source, old, vec![1; bytes]);
            assert!(f.take(size).is_none());
            f.receive(next, old, vec![1; bytes]);
            assert!(f.take(size).is_none());
            let stride = f.surface.stride().unwrap();
            f.receive(next, f.surface, vec![2; stride * size.y as usize]);
            assert_eq!(f.take(size).unwrap().0, stride);
            assert_eq!(f.resize(a), Some(next));
            // A delayed sample has both the right dimensions and length
            // after A → B → A. Only the generation can distinguish it.
            f.listener = Some(old_source);
            f.painted(a, false);
            f.receive(old_source, old, vec![0; bytes]);
            assert!(f.take(a).is_none());
            f.receive(old_source, f.surface, vec![2; bytes - 1]);
            assert!(f.take(a).is_none());
            f.receive(old_source, f.surface, vec![2; bytes]);
            assert!(f.take(a).is_some());
            assert!(f.take(a).is_none());
        }
    }

    #[test]
    fn a_new_surface_needs_a_matching_paint_and_fresh_press() {
        let mut f = Frame::default();
        let a = UVec2::new(1440, 900);
        f.resize(a);
        assert!(f.painted(a, true));
        assert!(f.waiting());
        f.visible = Some(f.surface);
        assert!(f.painted(a, true));
        assert!(!f.waiting());
        assert!(f.painted(a, false));
        assert!(!f.waiting());
        assert!(!f.painted(a, true));
        assert!(!f.painted(a, false));
        let before = f.surface;
        for _ in 0..1024 {
            assert_eq!(f.resize(a), None);
            assert_eq!(f.surface, before);
            assert!(!f.painted(a, false));
        }
        for w in (1400..1500).chain((1400..1500).rev()) {
            let next = UVec2::new(w, 900);
            f.resize(next);
            assert!(f.painted(a, true));
            assert!(f.painted(next, false));
        }
        f.resize(UVec2::ZERO);
        assert!(f.surface.stride().is_none());
        f.resize(a);
        assert!(f.painted(a, false));
        assert!(f.waiting());
        assert!(f.surface.generation > before.generation);
        f.visible = Some(f.surface);
        assert!(!f.painted(a, false));
    }
}
