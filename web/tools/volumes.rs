//! Stateless ABI. The browser owns one integer of state per actor/volume pair.
#[path = "../../src/volumes.rs"]
mod volumes;
use volumes::*;

#[unsafe(no_mangle)]
pub extern "C" fn sweep(
    shape: u32,
    x: f32,
    y: f32,
    z: f32,
    w: f32,
    h: f32,
    d: f32,
    yaw: f32,
    margin: f32,
    ax: f32,
    ay: f32,
    az: f32,
    bx: f32,
    by: f32,
    bz: f32,
    flags: u32,
) -> u32 {
    let volume = Volume {
        center: [x, y, z],
        margin,
        shape: match shape {
            0 => Shape::Sphere(w),
            1 => Shape::Cylinder {
                radius: w,
                half_height: h,
            },
            2 => Shape::Box {
                half: [w, h, d],
                yaw,
            },
            _ => return 0,
        },
    };
    let mut gate = Gate {
        inside: flags & 1 != 0,
        fired: flags & 2 != 0,
    };
    let events = gate.advance(
        &volume,
        [ax, ay, az],
        [bx, by, bz],
        flags & 4 != 0,
        flags & 8 != 0,
    );
    (gate.inside as u32)
        | ((gate.fired as u32) << 1)
        | ((events.entered as u32) << 2)
        | ((events.exited as u32) << 3)
        | ((events.triggered as u32) << 4)
}

#[path = "../../src/collection.rs"]
mod collection;

#[unsafe(no_mangle)]
pub extern "C" fn collect(phase: u32, input: u32) -> u32 {
    collection::query(phase, input)
}
