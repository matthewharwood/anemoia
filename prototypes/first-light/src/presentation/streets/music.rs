//! Harbour lights return as stars, wind, molten keys and footlights.
use super::*;
use bevy::prelude::Transform;

pub(super) fn observatory(m: &mut Model, step: f32) {
    let b = &mut m.solid;
    let center = Y * 1.88;
    for foot in [
        v(-1.03, 0.17, 0.56),
        v(0.91, 0.17, 0.56),
        v(-0.11, 0.17, -0.81),
    ] {
        b.along(foot, center, 0.147, OAK);
        b.cone(foot - Y * 0.09, 0.16, 0.12, 0.18, 7, TILE);
    }
    disc(b, center, 0.33, 0.72, GOLD);
    disc(b, center + Z * 0.36, 0.17, 0.15, TILE);
    let angle = 0.32 + 0.051 * step;
    let axis = (radial(angle) + Z * 0.35).normalize();
    let pose = Transform::from_translation(center).with_rotation(Quat::from_rotation_arc(Y, axis));
    let mut tube = Batch::default();
    for (start, end, r, c) in [
        (-1.25, -1.1, 0.19, GOLD),
        (-1.1, -0.56, 0.14, TILE),
        (-0.56, -0.42, 0.29, GOLD),
        (-0.42, 0.51, 0.246, INK),
        (0.51, 1.19, 0.33, TILE),
        (1.19, 1.39, 0.43, GOLD),
    ] {
        tube.cone(Y * start, r, r, end - start, 12, c);
    }
    b.append(tube.posed(pose));
    let mut lens = Batch::default();
    lens.cone(Y * 1.38, 0.33, 0.32, 0.056, 12, MINT);
    m.glow.append(lens.posed(pose));
    // The harbour lights are still on their fishing line.
    let tip = center + axis * 1.21;
    b.along(tip, tip - Y * 1.42, 0.031, WOOD);
    for i in 0..3 {
        let star = tip - Y * (0.67 + i as f32 * 0.37);
        m.glow.rotated(
            star,
            Vec3::splat(0.155),
            Quat::from_rotation_z(PI * 0.25),
            LIGHT,
        );
    }
}

pub(super) fn harp(m: &mut Model, step: f32) {
    let b = &mut m.solid;
    let heel = v(-1.12, 0.32, 0.);
    b.block(heel, v(0.96, 0.24, 0.86), WOOD);
    b.along(heel, v(-1.12, 3.04, 0.), 0.236, OAK);
    b.along(heel, v(1.24, 2.22, 0.), 0.276, WOOD);
    b.oval(v(-1.12, 3.06, 0.), Vec3::splat(0.23), 8, 4, GOLD);
    let neck = |t: f32| {
        v(
            -1.12 + 2.36 * t,
            2.91 - 0.68 * t + 0.24 * (TAU * t).sin(),
            0.,
        )
    };
    let foot = |t: f32| heel + v(2.36, 1.9, 0.) * t;
    for i in 0..12 {
        let t = i as f32 / 12.;
        b.along(neck(t), neck(t + 1. / 12.), 0.16, GOLD);
        if i > 0 {
            b.along(foot(t), neck(t), 0.036, PALE);
        }
    }
    // Silver fish climb the strings from bass to treble.
    for i in 0..3 {
        let t = 0.13 + 0.58 * (step * 0.067 + i as f32 / 3.).fract();
        let p = neck(t).lerp(foot(t), 0.29 + 0.18 * i as f32) + Z * 0.17;
        let c = if i == 0 { MINT } else { GLASS };
        m.glow.oval(p, v(0.17, 0.09, 0.054), 6, 3, c);
        m.glow.tri(
            p - X * 0.094,
            p + v(-0.27, 0.117, 0.),
            p + v(-0.27, -0.117, 0.),
            c,
        );
    }
}

pub(super) fn lock(m: &mut Model, step: f32) {
    let b = &mut m.solid;
    let lift = 0.21 + step * 0.071;
    b.block(
        v(0., 0.44 + lift * 0.5, -0.13),
        v(2.14, lift + 0.52, 0.47),
        [56, 150, 177],
    );
    for s in [-1., 1.] {
        let p = X * 1.24 * s;
        b.block(p + Y * 1.12, v(0.54, 2.05, 1.12), STONE);
        b.block(p + Y * 2.16, v(0.64, 0.2, 1.23), TILE);
        b.cone(p + Y * 2.26, 0.34, 0.034, 0.45, 6, COPPER);
        b.along(p + Y * 2.4, v(0., 2.64, 0.), 0.12, INK);
        b.along(v(0., 2.64, 0.), v(0.8 * s, lift + 1.27, 0.22), 0.059, GOLD);
        for i in 0..6 {
            let tick = p + v(0., 0.48 + i as f32 * 0.25, 0.57);
            b.block(
                tick,
                v(if i % 2 == 0 { 0.34 } else { 0.18 }, 0.06, 0.056),
                CREAM,
            );
        }
    }
    for i in -4..=4 {
        b.block(
            v(i as f32 * 0.21, lift + 0.65, 0.21),
            v(0.202, 1.29, 0.16),
            TILE,
        );
    }
    for y in [0.12, 1.2] {
        b.block(v(0., lift + y, 0.29), v(2.02, 0.15, 0.12), INK);
    }
    let key = v(0., lift + 0.72, 0.36);
    disc(&mut m.glow, key, 0.198, 0.069, LIGHT);
    m.glow.tri(
        key,
        key - v(0.135, 0.43, 0.),
        key + v(0.135, -0.43, 0.),
        LIGHT,
    );
    let wheel = Y * 2.69;
    arc(b, wheel, 0.461, 0.087, TAU, GOLD);
    for i in 0..6 {
        b.along(
            wheel,
            wheel + radial(i as f32 * TAU / 6. + step * 0.16) * 0.46,
            0.069,
            COPPER,
        );
    }
}

pub(super) fn windmill(m: &mut Model, step: f32) {
    let b = &mut m.solid;
    b.cone(Y * 0.094, 0.79, 0.46, 2.31, 10, CREAM);
    b.cone(Y * 2.38, 0.73, 0.054, 0.83, 10, RED);
    b.cone(Y * 2.34, 0.74, 0.74, 0.12, 10, WOOD);
    b.block(v(0., 0.58, 0.71), v(0.59, 0.82, 0.11), TILE);
    let p = v(0., 1.89, 0.81);
    for i in 0..4 {
        let a = PI * 0.19 + i as f32 * PI * 0.5 + step * 0.29;
        let out = radial(a);
        let edge = radial(a + PI * 0.5);
        let root = p + out * 0.54;
        let tip = p + out * 1.44;
        b.along(p, tip, 0.093, WOOD);
        b.quad(root, tip, tip + edge * 0.44, root + edge * 0.215, PALE);
        b.along(tip + edge * 0.43, root + edge * 0.21, 0.049, OAK);
        b.along(tip, tip + edge * 0.45, 0.092, RED);
    }
    disc(b, p - Z * 0.19, 0.22, 0.58, GOLD);
    disc(&mut m.glow, p + Z * 0.14, 0.113, 0.075, LIGHT);
}

pub(super) fn foundry(m: &mut Model, step: f32) {
    let b = &mut m.solid;
    b.block(Y * 0.29, v(2.72, 0.31, 1.43), INK);
    for s in [-1., 1.] {
        let p = X * 1.12 * s;
        b.block(p + Y * 1.64, v(0.3, 2.55, 0.67), TILE);
        for y in [0.61, 2.6] {
            b.block(p + Y * y, v(0.39, 0.16, 0.72), COPPER);
        }
        b.along(p + Y * 2.86, v(0.54 * s, 2.24, 0.), 0.069, GOLD);
    }
    b.block(Y * 2.92, v(2.94, 0.18, 0.44), INK);
    let molten = [255, 124, 41];
    b.cone(Y * 1.59, 0.4, 0.72, 0.82, 10, TILE);
    b.cone(Y * 2.32, 0.73, 0.77, 0.13, 10, COPPER);
    m.glow.cone(Y * 2.44, 0.65, 0.65, 0.049, 10, molten);
    for s in [-1., 1.] {
        let p = v(s * 0.55, 0.56, 0.26);
        b.block(p, v(0.9, 0.22, 0.98), OAK);
        b.block(p + Y * 0.11, v(0.77, 0.041, 0.89), INK);
        let fill = p + v(0., 0.14, -0.13);
        let spout = v(0.155 * s, 1.69, 0.26);
        m.glow.along(spout, fill, 0.087, molten);
        m.glow
            .block(fill + Z * 0.15, v(0.12 + 0.035 * step, 0.064, 0.55), GOLD);
    }
    for i in 0..7 {
        let t = (i as f32 / 7. + step * 0.11).fract();
        let at = v(0.42 * (i as f32 * 2.42).sin(), 2.52 + t * 0.91, 0.35);
        m.glow
            .oval(at, v(0.057, 0.11, 0.055) * (1. - t * 0.75), 5, 2, LIGHT);
    }
}

pub(super) fn theatre(m: &mut Model, step: f32) {
    let b = &mut m.solid;
    for i in 0..3 {
        let t = i as f32;
        b.block(
            v(0., 0.18 + t * 0.15, -t * 0.12),
            v(3.06 - t * 0.22, 0.17, 1.69 - t * 0.24),
            STONE,
        );
    }
    b.block(v(0., 1.64, -0.39), v(2.45, 2.27, 0.62), PLUM);
    b.block(v(0., 1.21, -0.04), v(1.55, 1.36, 0.21), RED);
    for s in [-1., 1.] {
        let p = v(1.13 * s, 0.53, 0.018);
        b.cone(p, 0.19, 0.15, 2.1, 8, CREAM);
        b.cone(p + Y * 1.83, 0.17, 0.26, 0.21, 8, GOLD);
        let mask = v(0.47 * s, 2.15 + 0.13 * s, 0.3);
        b.oval(
            mask,
            v(0.45, 0.58, 0.19),
            9,
            5,
            if s < 0. { PALE } else { GLASS },
        );
        for d in [-1., 1.] {
            b.oval(
                mask + v(0.162 * d, 0.095, 0.171),
                v(0.089, 0.052, 0.045),
                6,
                3,
                INK,
            );
            b.along(
                mask + v(0., -0.19 + s * 0.062, 0.19),
                mask + v(d * 0.21, -0.19 - s * 0.062, 0.16),
                0.064,
                INK,
            );
        }
    }
    b.block(v(0., 1.47, 0.16), v(2.42, 0.24, 0.61), GOLD);
    for i in 0..12 {
        let p = v(i as f32 * 0.19 - 1.045, 1.47, 0.49);
        m.glow.oval(
            p,
            Vec3::splat(0.07),
            6,
            3,
            if i as f32 <= step { LIGHT } else { RED },
        );
    }
    // A playbill's paired masks look down on the doors opening below.
    let gap = 0.24 + 0.033 * step;
    m.glow.block(v(0., 0.97, 0.083), v(gap, 0.84, 0.046), LIGHT);
    gable(b, v(0., 2.65, -0.16), 1.42, 0.63, 1.03, RED);
}
