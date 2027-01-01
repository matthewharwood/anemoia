//! The crane yard, the lost minutes and the two sisters' window.
use super::*;

pub(super) fn crane(m: &mut Model, step: f32) {
    let b = &mut m.solid;
    b.block(v(-0.62, 0.24, 0.), v(1.35, 0.35, 1.3), TILE);
    for x in [-0.89, -0.36] {
        b.block(v(x, 1.42, 0.), v(0.12, 2.17, 0.34), GOLD);
    }
    for i in 0..5 {
        let x = if i % 2 == 0 { -0.89 } else { -0.36 };
        let p = v(x, 0.38 + i as f32 * 0.415, 0.);
        b.along(p, v(-1.25 - x, p.y + 0.415, 0.), 0.091, COPPER);
    }
    b.block(Y * 2.49, v(3.17, 0.18, 0.4), GOLD);
    b.block(v(-1.18, 2.19, 0.), v(0.51, 0.55, 0.53), TILE);
    for x in [-1.49, -0.6, 1.54] {
        b.along(v(-0.64, 3.33, 0.), v(x, 2.49, 0.), 0.075, GOLD);
    }
    let cable = v(0.76 + step * 0.034, 2.44, 0.);
    let hook = cable.with_y(1.01 + step * 0.084);
    b.along(cable, hook, 0.056, INK);
    disc(b, cable, 0.17, 0.48, TILE);
    disc(&mut m.glow, cable + Z * 0.25, 0.079, 0.038, LIGHT);
    for s in [-1., 1.] {
        b.along(hook, hook + v(0.39 * s, -0.35, 0.), 0.043, WOOD);
    }
    b.block(hook - Y * 0.48, v(0.94, 0.3, 0.73), STONE);
    b.block(hook - Y * 0.65, v(0.96, 0.061, 0.74), INK);
    pane(m, v(-0.48, 1.94, 0.18), 0.52, 0.53, LIGHT);
}

pub(super) fn quarry(m: &mut Model, step: f32) {
    let b = &mut m.solid;
    for (x, h, tint) in [
        (-1.09, 1.56, STONE),
        (-0.42, 2.83, [226, 157, 157]),
        (0.45, 1.87, [179, 154, 175]),
        (1.13, 1.28, STONE),
    ] {
        let p = v(x, 0., -0.32);
        b.cone(p, 0.53, 0.37, h, 6, tint);
        b.cone(p + Y * h, 0.37, 0., 0.51, 6, CREAM);
        for j in 1..=3 {
            let a = p + Y * (h * j as f32 / 4.);
            let r = 0.54 - j as f32 * 0.04;
            b.cone(a, r, r, 0.068, 6, mix(tint, CREAM, 0.57));
        }
    }
    // A lit fault line runs up the block of rose salt.
    let seam = [
        v(-0.52, 1.18, 0.11),
        v(-0.24, 1.85, 0.11),
        v(-0.51, 2.13, 0.1),
        v(-0.36, 2.81, 0.081),
    ];
    for [a, d] in seam.array_windows() {
        m.glow
            .along(*a, *d, 0.072, if step < 9. { LIGHT } else { GLASS });
    }
    let cart = v(-0.69 + step * 0.131, 0.75, 0.47);
    b.block(v(0., 0.23, 0.48), v(3.05, 0.11, 0.58), WOOD);
    b.block(cart, v(1.33, 0.47, 0.63), TILE);
    b.block(cart + Y * 0.23, v(1.48, 0.11, 0.69), OAK);
    for i in -1..=1 {
        let p = cart + X * i as f32 * 0.37;
        b.cone(
            p + Y * 0.27,
            0.31,
            0.073,
            if i == 0 { 0.45 } else { 0.27 },
            6,
            CREAM,
        );
        if i != 0 {
            disc(b, p + v(0., -0.26, 0.36), 0.219, 0.13, INK);
            disc(b, p + v(0., -0.26, 0.435), 0.087, 0.04, GOLD);
        }
    }
}

pub(super) fn clock(m: &mut Model, step: f32) {
    let b = &mut m.solid;
    b.block(Y * 0.24, v(1.45, 0.31, 1.02), STONE);
    b.block(Y * 1.1, v(1.04, 1.63, 0.71), PLUM);
    let center = Y * 2.18;
    disc(b, center, 1.17, 0.72, TILE);
    disc(b, center + Z * 0.38, 1.048, 0.09, CREAM);
    let face = center + Z * 0.46;
    arc(b, face, 1.07, 0.093, TAU, GOLD);
    for i in 0..12 {
        let a = i as f32 * TAU / 12.;
        b.rotated(
            face + radial(a) * 0.89,
            v(0.173, 0.072, 0.064),
            Quat::from_rotation_z(a),
            INK,
        );
    }
    let minute = radial(PI * 0.5 - step * 0.43);
    let hour = radial(2.58 - step * 0.036);
    b.along(face - hour * 0.14, face + hour * 0.56, 0.128, INK);
    b.along(
        face + Z * 0.13 - minute * 0.16,
        face + Z * 0.13 + minute * 0.78,
        0.071,
        RED,
    );
    disc(&mut m.glow, face + Z * 0.22, 0.128, 0.071, GOLD);
    let bob = v(0.24 * (step * 2.5).sin(), 0.65, 0.38);
    b.along(center, bob, 0.065, GOLD);
    disc(b, bob, 0.208, 0.164, GOLD);
}

pub(super) fn rookery(m: &mut Model, step: f32) {
    let b = &mut m.solid;
    b.cone(Vec3::ZERO, 0.28, 0.079, 3.06, 7, WOOD);
    for i in 0..4 {
        let s = if i % 2 == 0 { 1. } else { -1. };
        let perch = v((1.12 - 0.13 * i as f32) * s, 0.82 + 0.57 * i as f32, 0.);
        b.along(Y * (perch.y - 0.52), perch, 0.15, WOOD);
        b.along(perch - X * 0.35 * s, perch + X * 0.32 * s, 0.12, OAK);
        b.cone(perch, 0.24, 0.44, 0.17, 8, OAK);
        let p = perch + Y * 0.3;
        if i as f32 * 3. <= step {
            let p = p + X * (step + i as f32).sin() * 0.09;
            bird(b, p, 0.205, -s, INK);
            let hat = p + v(-0.1 * s, 0.277, 0.);
            b.cone(hat, 0.197, 0.197, 0.049, 8, GOLD);
            b.cone(hat + Y * 0.039, 0.119, 0.149, 0.11, 8, RED);
        } else {
            b.oval(p, v(0.131, 0.19, 0.131), 7, 4, CREAM);
        }
        let fob = perch + v(-0.24 * s, -0.47, 0.12);
        b.along(perch - X * 0.24 * s, fob, 0.035, WOOD);
        m.glow.rotated(
            fob,
            v(0.19, 0.24, 0.047),
            Quat::from_rotation_z(0.2 * s),
            GOLD,
        );
    }
}

pub(super) fn clinic(m: &mut Model, step: f32) {
    let b = &mut m.solid;
    b.block(v(0., 1.33, -0.27), v(2.61, 2.43, 0.69), CREAM);
    b.block(v(0., 2.54, -0.17), v(2.95, 0.2, 1.07), LEAF);
    let badge = v(0., 2.64, 0.21);
    disc(b, badge, 0.51, 0.22, CREAM);
    for size in [v(0.21, 0.71, 0.06), v(0.71, 0.21, 0.06)] {
        b.block(badge + Z * 0.14, size, LEAF);
    }
    b.block(v(0., 1.59, 0.091), v(1.93, 1.35, 0.135), TILE);
    m.glow.block(v(0., 1.59, 0.18), v(1.77, 1.22, 0.071), LIGHT);
    b.block(v(0., 0.91, 0.4), v(2.27, 0.18, 0.88), OAK);
    for s in [-1., 1.] {
        let hinge = v(s * 0.9, 1.59, 0.21);
        let swing = Quat::from_rotation_y(s * 0.094 * step);
        let shutter = hinge + swing * X * -s * 0.41;
        b.rotated(shutter, v(0.82, 1.11, 0.071), swing, LEAF);
        for y in [-0.31, 0., 0.31] {
            b.rotated(
                shutter + swing * v(0., y, 0.048),
                v(0.78, 0.069, 0.034),
                swing,
                MINT,
            );
        }
        let bowl = v(0.42 * s, 1.0, 0.55);
        b.cone(bowl, 0.116, 0.246, 0.206, 9, CREAM);
        b.cone(bowl + Y * 0.19, 0.245, 0.25, 0.055, 9, RED);
        if s < 0. || step >= 8. {
            for i in 0..3 {
                b.oval(
                    bowl + v(0.067 * (step + i as f32).sin(), 0.32 + i as f32 * 0.13, 0.),
                    Vec3::splat(0.052 + i as f32 * 0.014),
                    6,
                    3,
                    CREAM,
                );
            }
        }
    }
}

pub(super) fn harbor(m: &mut Model, step: f32) {
    let b = &mut m.solid;
    let spread = 0.71 + step * 0.07;
    let keel = Y * 0.21;
    let ridge = Y * 1.63;
    for s in [-1., 1.] {
        let prow = v(spread * s, 1.17, 0.);
        for z in [-0.51, 0.51] {
            let side = v(0.71 * spread * s, 0.36, z);
            let mid = v(0., 0.78, z);
            b.tri(prow, mid, side, CREAM);
            b.tri(side, mid, keel, PALE);
            b.tri(prow, mid, ridge, if s < 0. { TILE } else { GLASS });
            b.tri(side, keel, prow, OAK);
        }
    }
    // A line of red kites tugs at the mast.
    let at = |t: f32| v(-1.24 + t * 2.61, 1.94 + t * 1.16, 0.11);
    b.along(Y * 0.84, Y * 2.52, 0.056, WOOD);
    b.along(at(0.), at(1.), 0.035, GOLD);
    for (i, t) in [0.09, 0.46, 0.89].into_iter().enumerate() {
        let p = at(t);
        let tail = p + v(0.12 * (step + i as f32).cos(), -0.37, 0.12);
        for s in [-1., 1.] {
            b.tri(
                p + Y * 0.24,
                p + v(s * 0.24, 0., -0.094),
                tail,
                if s < 0. { RED } else { COPPER },
            );
        }
        b.along(tail, tail - v(0.16, 0.24, 0.), 0.027, PALE);
        m.glow.oval(p + Z * 0.04, Vec3::splat(0.061), 6, 2, LIGHT);
    }
}
