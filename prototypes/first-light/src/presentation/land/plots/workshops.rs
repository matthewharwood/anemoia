//! Draw inside the same footprint the walker tests. The crew changes the
//! silhouette on commissioning and completion, never as each second ticks.
use super::*;
const X: Vec3 = Vec3::X;
const Z: Vec3 = Vec3::Z;

pub(super) fn frame(m: &mut Model, o: Vec3, cloth: Tint) {
    let b = &mut m.solid;
    let at = |x, y, z| o + Vec3::new(x, y, z);
    let oak = [167, 103, 60];
    for side in [-1., 1.] {
        for z in [-1.42, 1.38] {
            let post = at(side * 1.86, 0., z);
            b.block(post + Y * 1.4, Vec3::new(0.15, 2.8, 0.18), WOOD);
            b.along(post + Y * 2.57, at(0., 3.95, z), 0.16, oak);
            b.along(
                post + Y * 1.67,
                post + Y * 2.54 - X * side * 0.83,
                0.095,
                WOOD,
            );
            b.block(post + Y * 2.28, Vec3::new(0.18, 0.16, 0.21), GOLD);
        }
        b.block(at(side * 1.86, 2.58, 0.), Vec3::new(0.22, 0.17, 3.19), oak);
        b.along(
            at(side * 1.87, 0.39, -1.39),
            at(side * 1.87, 2.45, 1.37),
            0.13,
            WOOD,
        );
    }
    for z in [-1.42, 1.38] {
        b.block(at(0., 2.56, z), Vec3::new(4.2, 0.18, 0.17), WOOD);
        b.block(at(0., 0.33, z), Vec3::new(3.92, 0.14, 0.17), oak);
    }
    b.block(at(0., 3.92, 0.), Vec3::new(0.17, 0.17, 3.26), WOOD);
    for i in 0..6 {
        let glow = if i % 2 == 0 { cloth } else { PALE };
        let x = 0.48 * i as f32 - 1.2;
        b.tri(
            at(x - 0.205, 2.51, 1.5),
            at(x, 2.09, 1.5),
            at(x + 0.205, 2.51, 1.5),
            glow,
        );
    }
    // A half-built roof and loose planks make the timer visible on site.
    for i in 0..4 {
        let z = -1.27 + i as f32 * 0.36;
        b.along(
            at(0., 3.95, z),
            at(-1.89, 2.61, z),
            0.33,
            mix(oak, WOOD, i as f32 * 0.17),
        );
    }
    for i in 0..5 {
        b.block(
            at(-0.81, 0.12 + 0.18 * i as f32, 0.86),
            Vec3::new(1.73 + i as f32 * 0.076, 0.16, 0.75),
            if i % 2 == 0 { oak } else { WOOD },
        );
    }
    let rung = |i: f32| at(1.08, i * 0.33, 1.68 - i * 0.09);
    for s in [-0.33, 0.33] {
        b.along(rung(0.) + X * s, rung(10.) + X * s, 0.095, oak);
    }
    for i in 1..10 {
        let p = rung(i as f32);
        b.along(p - X * 0.33, p + X * 0.33, 0.066, PALE);
    }
    lamp(m, at(-1.88, 0., 1.45), 0.76);
}

/// A distinct silhouette at the lit window marks an occupied workshop.
/// Keep the figure just behind the timber mullion and in front of the glass.
pub(super) fn at_window(m: &mut Model, o: Vec3, shop: Project, colour: Tint) {
    let b = &mut m.solid;
    let p = o + Vec3::new(1.52, 1.67, 1.603);
    let shadow = mix(INK, WOOD, 0.43);
    let oval = |b: &mut Batch, at, w, h| b.oval(at, Vec3::new(w, h, 0.009), 9, 4, shadow);
    oval(b, p, 0.16, 0.175);
    oval(b, p - Y * 0.281, 0.245, 0.146);
    b.block(p - Y * 0.461, Vec3::new(0.405, 0.304, 0.012), shadow);
    b.block(p - Y * 0.158, Vec3::new(0.142, 0.126, 0.01), shadow);
    let ear = |b: &mut Batch, at: Vec3| {
        b.tri(
            at - X * 0.09,
            at + X * 0.085,
            at - X * 0.09 + Y * 0.142,
            shadow,
        )
    };
    match shop {
        Project::Apiary => {
            oval(b, p + Y * 0.109, 0.276, 0.034);
            oval(b, p + Y * 0.146, 0.152, 0.069);
        }
        Project::Weavery => {
            oval(b, p + X * 0.117 + Y * 0.124, 0.089, 0.081);
            for i in 0..4 {
                oval(
                    b,
                    p + X * 0.159 - Y * (i as f32 * 0.065 + 0.018),
                    0.053,
                    0.053,
                );
            }
        }
        Project::Orchard => {
            ear(b, p - X * 0.047 + Y * 0.092);
            ear(b, p + X * 0.106 + Y * 0.092);
        }
        Project::Stable => {
            oval(b, p - Y * 0.078, 0.167, 0.113);
            b.along(
                p + Y * 0.12 - X * 0.096,
                p + Y * 0.234 - X * 0.175,
                0.045,
                shadow,
            );
            b.along(
                p + Y * 0.12 + X * 0.096,
                p + Y * 0.234 + X * 0.175,
                0.045,
                shadow,
            );
        }
        Project::Herbary => {
            oval(b, p + Y * 0.079, 0.27, 0.038);
            b.tri(
                p - X * 0.174 + Y * 0.074,
                p + X * 0.179 + Y * 0.074,
                p + Y * 0.264 + X * 0.052,
                shadow,
            );
        }
        Project::Keeper => {
            oval(b, p - X * 0.117 + Y * 0.115, 0.068, 0.064);
            oval(b, p + X * 0.117 + Y * 0.115, 0.068, 0.064);
        }
        _ => return,
    }
    m.glow.oval(
        p - Y * 0.195 + Z * 0.013,
        Vec3::new(0.17, 0.04, 0.011),
        8,
        3,
        colour,
    );
}
