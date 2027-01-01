//! Things made, carried and worn along the old trade road.
use super::*;

pub(super) fn laundry(m: &mut Model, step: f32) {
    let b = &mut m.solid;
    for s in [-1., 1.] {
        let p = v(1.37 * s, 0., -0.2);
        b.cone(p, 0.11, 0.079, 2.86, 7, WOOD);
        b.cone(p + Y * 2.79, 0.15, 0.04, 0.19, 7, GOLD);
        b.along(p + Y * 2.63, v(0., 2.34, -0.2), 0.045, WOOD);
        let tub = v(0.77 * s, 0.13, 0.26);
        b.cone(tub, 0.32, 0.46, 0.48, 8, OAK);
        b.cone(tub + Y * 0.4, 0.46, 0.49, 0.1, 8, TILE);
        b.cone(tub + Y * 0.5, 0.423, 0.423, 0.035, 8, GLASS);
    }
    for i in -1..=1 {
        let k = i as f32;
        let x = k * 0.84;
        let hem = 0.23 + (step * 0.83 + 1.9 * k).sin() * 0.25;
        let fabric = if i == 0 { TILE } else { CREAM };
        let at = |u: f32| v(x + u, 2.34 + (x + u).abs() * 0.21, -0.2);
        let low = |u: f32| at(u) + v(0.06, -1.2 + k * 0.13, hem + 0.16 * (u * 5.2).cos());
        for s in [-1., 1.] {
            let d = 0.38 * s;
            b.quad(at(0.), low(0.), low(d), at(d), fabric);
            b.block(at(0.31 * s), v(0.065, 0.17, 0.086), GOLD);
        }
    }
    let thread = |x, t| {
        v(
            x + 0.06 * t,
            2.34 - 1.2 * t,
            -0.145 + t * (0.39 + (step * 0.83).sin() * 0.25),
        )
    };
    let w = [
        thread(-0.29, 0.2),
        thread(-0.16, 0.74),
        thread(0., 0.44),
        thread(0.16, 0.74),
        thread(0.29, 0.2),
    ];
    for [a, d] in w.array_windows() {
        m.glow
            .along(*a, *d, 0.058, if step < 6. { GLASS } else { LIGHT });
    }
}

pub(super) fn kiln(m: &mut Model, step: f32) {
    let b = &mut m.solid;
    b.cone(Y * 0.12, 0.95, 0.91, 1.12, 10, [156, 70, 61]);
    b.cone(Y * 1.24, 0.92, 0.4, 0.8, 10, COPPER);
    b.cone(Y * 2.02, 0.4, 0.29, 0.82, 10, RED);
    b.cone(Y * 2.77, 0.42, 0.45, 0.18, 10, TILE);
    for (y, r) in [(0.28, 0.96), (1.21, 0.94), (2.02, 0.42)] {
        b.cone(Y * y, r, r, 0.078, 10, INK);
    }
    let mouth = v(0., 0.71, 0.89);
    b.block(mouth - Y * 0.18, v(1., 0.57, 0.11), INK);
    disc(b, mouth, 0.47, 0.11, INK);
    arc(b, mouth + Z * 0.036, 0.51, 0.126, PI, OAK);
    let heat = if step < 4. { [255, 103, 43] } else { MINT };
    for i in -2..=2 {
        let k = i as f32;
        let h = 0.55 - k.abs() * 0.13 + 0.14 * (step + k * 3.).cos();
        m.glow
            .cone(v(k * 0.152, 0.32, 0.953), 0.092, 0., h, 6, heat);
    }
    for i in 0..3 {
        let t = (0.23 * step + i as f32 / 3.).fract();
        m.glow.oval(
            v(0.23 * (8. * t).cos(), 2.98 + 0.49 * t, 0.),
            Vec3::splat(0.083),
            5,
            2,
            heat,
        );
    }
    for s in [-1., 1.] {
        let p = v(1.13 * s, 0.79, 0.12);
        b.rotated(p, v(0.51, 1.19, 0.15), Quat::from_rotation_z(s * 0.16), OAK);
        b.oval(p + Z * 0.11, Vec3::splat(0.086), 6, 3, GOLD);
    }
}

pub(super) fn train(m: &mut Model, step: f32) {
    m.solid.block(v(-0.72, 1.67, 0.), v(1.04, 1.39, 0.98), RED);
    m.solid.block(v(-0.72, 2.36, 0.), v(1.37, 0.16, 1.33), TILE);
    pane(m, v(-0.72, 1.88, 0.51), 0.65, 0.62, LIGHT);
    let b = &mut m.solid;
    b.block(Y * 0.21, v(3.03, 0.14, 1.49), WOOD);
    b.block(Y * 1.01, v(2.88, 0.19, 1.22), INK);
    b.oval(v(0.49, 1.42, 0.), v(0.97, 0.47, 0.55), 12, 5, TILE);
    b.cone(v(0.87, 1.65, 0.), 0.16, 0.23, 0.66, 8, INK);
    b.cone(v(0.87, 2.23, 0.), 0.24, 0.34, 0.2, 8, COPPER);
    m.glow
        .oval(v(1.32, 1.44, 0.12), Vec3::splat(0.19), 7, 4, LIGHT);
    let crank = radial(step * 1.27) * 0.19;
    for x in [-0.86, 0., 0.86] {
        let p = v(x, 0.66, 0.46);
        disc(b, p, 0.415, 0.37, INK);
        disc(b, p + Z * 0.21, 0.33, 0.065, RED);
        disc(b, p + crank + Z * 0.28, 0.1, 0.1, GOLD);
    }
    b.block(v(0., 0.66, 0.83) + crank, v(1.77, 0.088, 0.08), CREAM);
    for i in 0..3 {
        let t = (i as f32 + (step * 0.39).fract()) / 3.;
        b.oval(
            v(0.87 - t * t * 1.8, 2.54 + t * 0.63, 0.),
            Vec3::splat(0.17 + t * 0.18),
            7,
            4,
            CREAM,
        );
    }
}

pub(super) fn weaver(m: &mut Model, step: f32) {
    let b = &mut m.solid;
    for s in [-1., 1.] {
        let foot = X * s * 1.09;
        b.block(foot + Y * 0.22, v(0.34, 0.24, 1.38), WOOD);
        b.along(foot, foot + Y * 2.98, 0.18, OAK);
        b.along(foot + Z * 0.6, foot + Y * 1.28, 0.12, WOOD);
        b.cone(foot + Y * 2.89, 0.16, 0., 0.29, 6, GOLD);
    }
    for y in [0.54, 2.67] {
        b.block(Y * y, v(2.72, 0.18, 0.25), WOOD);
    }
    for i in -5..=5 {
        b.block(v(i as f32 * 0.17, 1.6, 0.), v(0.029, 2.16, 0.04), CREAM);
    }
    for i in 0..=step as usize + 2 {
        let y = 0.67 + i as f32 * 0.124;
        let x = (i as f32 * 0.57).cos() * 0.51;
        b.block(
            v(0., y, 0.066),
            v(1.78, 0.121, 0.076),
            [TILE, LEAF, GLASS, TILE][i % 4],
        );
        m.glow.rotated(
            v(x, y, 0.126),
            v(0.16, 0.16, 0.035),
            Quat::from_rotation_z(PI * 0.25),
            GOLD,
        );
    }
    let shuttle = v((step * PI).cos() * 0.48, 1.09 + step * 0.124, 0.15);
    b.oval(shuttle, v(0.49, 0.092, 0.13), 8, 4, RED);
}

pub(super) fn bridge(m: &mut Model, step: f32) {
    let b = &mut m.solid;
    for s in [-1., 1.] {
        let p = v(1.21 * s, 0., -0.28);
        b.cone(p, 0.23, 0.12, 2.75, 7, WOOD);
        pennant(b, p + Y * 2.7, -0.63 * s, if s < 0. { RED } else { MINT });
    }
    let deck = |x: f32| v(x, 0.68 + 0.24 * x * x, 0.);
    let rope = |x: f32| v(x, 1.53 + 0.47 * x * x, -0.28);
    for i in -5..=5 {
        let x = i as f32 * 0.24;
        b.rotated(
            deck(x),
            v(0.253, 0.14, 0.92),
            Quat::from_rotation_z((x * 0.48).atan()),
            OAK,
        );
        b.along(deck(x) - Z * 0.28, rope(x), 0.045, PALE);
        if i < 5 {
            b.along(rope(x), rope(x + 0.24), 0.087, WOOD);
        }
    }
    let pot = deck(step * 0.16 - 0.88) + v(0., 0.31, 0.24);
    b.oval(pot, v(0.29, 0.26, 0.24), 8, 4, COPPER);
    b.along(pot + X * 0.18, pot + v(0.43, 0.28, 0.), 0.105, GOLD);
    arc(b, pot + Y * 0.13, 0.231, 0.05, PI, INK);
    m.glow
        .oval(pot + Y * 0.26, v(0.18, 0.066, 0.17), 6, 3, GOLD);
}

pub(super) fn bakery(m: &mut Model, step: f32) {
    let b = &mut m.solid;
    b.block(Y * 0.59, v(2.34, 0.96, 1.15), WOOD);
    b.block(Y * 1.08, v(2.64, 0.16, 1.38), OAK);
    for s in [-1., 1.] {
        b.block(v(1.12 * s, 1.75, -0.37), v(0.15, 1.67, 0.17), WOOD);
    }
    for i in -4..=4 {
        let x = i as f32 * 0.31;
        let stripe = if i % 2 == 0 { RED } else { CREAM };
        b.rotated(
            v(x, 2.67, 0.),
            v(0.31, 0.13, 1.79),
            Quat::from_rotation_x(0.33),
            stripe,
        );
        b.oval(v(x, 2.35, 0.82), v(0.161, 0.19, 0.08), 7, 4, stripe);
    }
    // The bread rises into a whole warm street under the awning.
    let h = 0.33 + step * 0.029;
    b.oval(v(0., 1.17, 0.), v(1.15, h, 0.54), 12, 5, GOLD);
    for i in -1..=1 {
        let p = v(i as f32 * 0.59, 1.23 + h - 0.088 * (i as f32).abs(), 0.13);
        b.block(p, v(0.45, 0.37, 0.47), COPPER);
        gable(b, p + Y * 0.18, 0.25, 0.2, 0.51, OAK);
        m.glow.block(p + Z * 0.25, v(0.17, 0.19, 0.06), LIGHT);
    }
}
