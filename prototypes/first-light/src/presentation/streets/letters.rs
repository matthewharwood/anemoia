//! From the oak's first letter to the impossible guest room.
use super::*;

pub(super) fn envelope(m: &mut Model, p: Vec3, scale: f32) {
    m.solid
        .block(p, v(0.84, 0.49, 0.06) * scale, [70, 138, 204]);
    let flap = p + v(0., 0.25, 0.038) * scale;
    m.solid.tri(
        flap - X * 0.42 * scale,
        flap - Y * 0.33 * scale,
        flap + X * 0.42 * scale,
        GLASS,
    );
    m.glow.oval(
        p + v(0., -0.04, 0.06) * scale,
        Vec3::splat(0.076 * scale),
        6,
        2,
        LIGHT,
    );
}

pub(super) fn post(m: &mut Model, step: f32) {
    let b = &mut m.solid;
    b.cone(Vec3::ZERO, 0.64, 0.34, 2.53, 8, WOOD);
    for s in [-1., 1.] {
        b.along(v(0., 0.71, 0.), v(1.14 * s, 0.12, 0.27), 0.36, WOOD);
        b.along(Y * 1.54, v(1.08 * s, 2.46 + 0.23 * s, 0.), 0.33, WOOD);
        b.oval(
            v(0.8 * s, 2.52 + s * 0.23, -0.06),
            v(0.78, 0.5, 0.69),
            7,
            4,
            LEAF,
        );
    }
    b.oval(
        v(-0.12, 2.96, -0.17),
        v(0.87, 0.55, 0.7),
        8,
        4,
        [142, 180, 84],
    );
    // A postal slot in the bark. Blue correspondence sprouts like leaves.
    b.block(v(0., 1.18, 0.44), v(1.19, 0.47, 0.26), RED);
    b.block(v(0., 1.22, 0.58), v(0.94, 0.15, 0.06), INK);
    b.block(v(0., 1.42, 0.48), v(1.35, 0.1, 0.44), GOLD);
    let perch = v(-0.34 + step * 0.057, 1.64, 0.52);
    bird(b, perch, 0.24, if step < 6. { 1. } else { -1. }, TILE);
    for (i, p) in [
        v(0., 0.98, 0.65),
        v(0.8, 2.14, 0.33),
        v(-0.97, 2.31, 0.59),
        v(-0.28, 2.85, 0.54),
        v(0.95, 2.84, 0.63),
    ]
    .into_iter()
    .enumerate()
    {
        if i as f32 * 2.5 > step {
            break;
        }
        envelope(m, p, if i == 0 { 1. } else { 0.64 });
    }
}

pub(super) fn mill(m: &mut Model, step: f32) {
    m.solid
        .block(v(0.45, 1.19, -0.37), v(1.78, 2.22, 0.93), CREAM);
    gable(&mut m.solid, v(0.45, 2.3, -0.37), 1.04, 0.73, 1.12, TILE);
    pane(m, v(0.98, 1.81, 0.12), 0.42, 0.56, LIGHT);
    let b = &mut m.solid;
    b.block(v(0.92, 0.72, 0.1), v(0.68, 1.3, 0.13), WOOD);
    let hub = v(-0.46, 1.22, 0.48);
    for z in [-0.19, 0.19] {
        arc(b, hub + Z * z, 0.91, 0.13, TAU, WOOD);
    }
    for i in 0..12 {
        let a = i as f32 * TAU / 12. + step * 0.19;
        let bucket = hub + radial(a);
        b.rotated(bucket, v(0.28, 0.11, 0.52), Quat::from_rotation_z(a), OAK);
        if i % 2 == 0 {
            b.along(hub, hub + radial(a) * 0.94, 0.12, COPPER);
        }
        if i % 7 == 0 {
            b.oval(bucket - radial(a) * 0.14, Vec3::splat(0.14), 6, 3, STONE);
            m.glow
                .oval(bucket + Z * 0.27, Vec3::splat(0.066), 5, 2, MINT);
        }
    }
    disc(b, hub, 0.24, 0.66, GOLD);
    disc(b, hub + Z * 0.35, 0.12, 0.08, TILE);
}

pub(super) fn apiary(m: &mut Model, step: f32) {
    let b = &mut m.solid;
    b.along(v(-1.18, 0., -0.17), v(-0.89, 2.6, -0.17), 0.35, WOOD);
    b.along(v(-0.93, 2.46, -0.17), v(1.34, 3.05, -0.17), 0.25, WOOD);
    for (x, y) in [(-0.91, 2.8), (0.85, 3.08)] {
        b.oval(v(x, y, -0.22), v(0.71, 0.37, 0.52), 7, 4, LEAF);
    }
    b.along(v(0.17, 2.74, -0.16), v(0.17, 2.34, 0.), 0.12, COPPER);
    // Seven cells share their walls. One by one they fill with honey.
    let center = v(0.17, 1.65, 0.01);
    for i in 0..7 {
        let p = if i == 0 {
            center
        } else {
            center + radial((i as f32 - 0.5) * TAU / 6.) * 0.71
        };
        let filled = i as f32 * 1.8 <= step;
        for j in 0..6 {
            let a = radial(j as f32 * TAU / 6.);
            let d = radial((j + 1) as f32 * TAU / 6.);
            if filled {
                m.glow.tri(p, p + a * 0.36, p + d * 0.36, GOLD);
            } else {
                b.tri(p, p + a * 0.36, p + d * 0.36, WOOD);
            }
            let lip_a = p + a * 0.403 + Z * 0.21;
            let lip_d = p + d * 0.403 + Z * 0.21;
            b.quad(p + a * 0.35, lip_a, lip_d, p + d * 0.35, GOLD);
            b.quad(lip_a, lip_a - Z * 0.41, lip_d - Z * 0.41, lip_d, COPPER);
        }
    }
    let bee = v(-0.84 + step * 0.14, 0.73 + 0.19 * step.sin(), 0.56);
    b.oval(bee, v(0.28, 0.17, 0.16), 7, 4, GOLD);
    b.oval(bee, v(0.074, 0.18, 0.17), 6, 4, INK);
    for s in [-1., 1.] {
        b.oval(
            bee + v(0.08 * s, 0.2, 0.1 * s),
            v(0.09, 0.15, 0.08),
            6,
            3,
            CREAM,
        );
    }
}

pub(super) fn ferry(m: &mut Model, step: f32) {
    let b = &mut m.solid;
    b.cone(v(-1.19, 0., -0.25), 0.14, 0.11, 2.94, 8, OAK);
    b.along(v(-1.39, 2.69, -0.26), v(-0.28, 2.69, -0.26), 0.14, WOOD);
    b.along(v(-0.59, 2.72, -0.26), v(-0.59, 2.32, -0.26), 0.05, INK);
    bell(b, v(-0.59, 1.92, -0.26), 0.31, GOLD);
    for y in [0.77, 0.92, 2.67] {
        b.cone(v(-1.19, y, -0.25), 0.155, 0.155, 0.075, 8, CREAM);
    }
    let boat = v(-0.18 + step * 0.054, 0.63, 0.29);
    b.oval(boat - Y * 0.09, v(1.02, 0.35, 0.47), 10, 4, COPPER);
    b.block(boat, v(1.96, 0.1, 0.76), GOLD);
    for s in [-1., 1.] {
        b.along(
            boat + X * 0.85 * s,
            boat + v(1.15 * s, 0.29, 0.),
            0.18,
            GOLD,
        );
    }
    let mast = boat + X * 0.21;
    b.along(mast, mast + Y * 1.97, 0.079, WOOD);
    pennant(b, mast + Y * 1.96, 0.66, RED);
    let clew = mast - X * 0.96 + Y * 0.43;
    let fold = mast + v(-0.32, 0.78, 0.31);
    let top = mast + Y * 1.78;
    let foot = mast + Y * 0.29;
    b.tri(clew, fold, top, PALE);
    b.tri(top, fold, foot, CREAM);
    b.tri(foot, fold, clew, GOLD);
    for x in [-0.52, 0., 0.52] {
        m.glow
            .oval(boat + v(x, -0.14, 0.42), Vec3::splat(0.086), 6, 3, LIGHT);
    }
}

pub(super) fn orchard(m: &mut Model, step: f32) {
    let b = &mut m.solid;
    b.cone(v(-0.29, 0., 0.), 0.35, 0.17, 2.72, 7, WOOD);
    for (x, y, c) in [
        (-0.82, 2.13, LEAF),
        (0.48, 2.43, [98, 161, 77]),
        (-0.29, 2.86, [158, 189, 88]),
    ] {
        b.along(v(-0.29, 1.19, 0.), v(x, y, -0.1), 0.21, WOOD);
        b.oval(v(x, y, -0.13), v(0.84, 0.62, 0.82), 8, 4, c);
    }
    for (x, y) in [
        (-1.16, 2.08),
        (-0.68, 1.82),
        (-0.28, 2.29),
        (-0.49, 2.9),
        (0.15, 2.72),
        (0.8, 2.25),
    ] {
        let p = v(x, y, 0.55);
        b.oval(p, v(0.17, 0.19, 0.16), 7, 4, RED);
        b.along(p + Y * 0.12, p + v(0.07, 0.27, 0.), 0.046, WOOD);
    }
    let rung = |t: f32| v(1.05 - 0.74 * t, 0.16 + 2.24 * t, 0.85 - 0.26 * t);
    for x in [-0.27, 0.27] {
        b.along(rung(0.) + X * x, rung(1.) + X * x, 0.087, OAK);
    }
    for i in 1..8 {
        b.block(rung(i as f32 / 8.), v(0.57, 0.064, 0.07), PALE);
    }
    let pip = rung(0.94 - 0.069 * step);
    m.glow.oval(pip + Z * 0.077, Vec3::splat(0.15), 8, 4, GLASS);
}

pub(super) fn inn(m: &mut Model, step: f32) {
    let house = v(-0.32, 1.16, -0.12);
    m.solid.block(house, v(1.82, 2.19, 1.1), CREAM);
    gable(&mut m.solid, v(-0.32, 2.26, -0.12), 1.13, 0.97, 1.46, RED);
    for x in [-1.13, 0.49] {
        m.solid.block(v(x, 1.17, 0.46), v(0.13, 2.22, 0.14), WOOD);
    }
    for (i, x) in [-0.69, 0.05].into_iter().enumerate() {
        pane(
            m,
            v(x, 1.82, 0.46),
            0.43,
            0.55,
            if i == 0 || step > 5. { LIGHT } else { TILE },
        );
    }
    let b = &mut m.solid;
    b.block(v(-0.32, 1.36, 0.45), v(1.98, 0.11, 0.21), WOOD);
    b.block(v(-0.32, 0.76, 0.47), v(0.86, 1.1, 0.12), TILE);
    b.block(v(-0.32, 0.19, 0.59), v(1.25, 0.19, 0.62), STONE);
    b.oval(v(-0.02, 0.72, 0.56), Vec3::splat(0.06), 6, 3, GOLD);
    // Room fourteen has a key, but no door.
    b.block(v(0.92, 2.02, 0.), v(1.22, 0.12, 0.16), WOOD);
    let pivot = v(1.07, 1.73, 0.);
    let down = -radial(PI * 0.5 + 0.22 * (step * 0.9).sin());
    arc(b, pivot, 0.26, 0.1, TAU, GOLD);
    b.along(pivot + down * 0.22, pivot + down * 1.17, 0.118, GOLD);
    for d in [0.85, 1.1] {
        let p = pivot + down * d;
        b.along(p, p + X * 0.27, 0.11, GOLD);
    }
}
