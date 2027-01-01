//! A bell rope leads to the echo market and its shadow play.
use super::*;

pub(super) fn tower(m: &mut Model, step: f32) {
    let b = &mut m.solid;
    for s in [-1., 1.] {
        let foot = X * 0.79 * s;
        for z in [-0.45, 0.45] {
            let p = foot + Z * z;
            b.along(p, v(0.53 * s, 2.87, z), 0.16, WOOD);
            b.along(p, v(-0.62 * s, 1.77, z), 0.1, OAK);
        }
    }
    b.block(Y * 1.84, v(1.86, 0.16, 1.42), OAK);
    b.cone(Y * 2.73, 1.02, 0.094, 0.71, 8, TILE);
    b.cone(Y * 2.69, 1.03, 1.02, 0.08, 8, GOLD);
    // The keeper answers by puffing up his throat.
    b.oval(v(0., 2.22, 0.23), v(0.51, 0.33, 0.37), 8, 4, LEAF);
    for s in [-1., 1.] {
        let eye = v(s * 0.28, 2.46, 0.43);
        b.oval(eye, Vec3::splat(0.16), 6, 3, [152, 190, 86]);
        b.oval(eye + Z * 0.13, Vec3::splat(0.081), 5, 3, INK);
    }
    let r = 0.24 + 0.09 * (step * 1.7).sin();
    m.glow
        .oval(v(0., 2.07, 0.5), v(r, r * 0.71, r * 0.8), 8, 4, MINT);
    let end = v(0.32 * step.sin(), 0.55, 0.69);
    b.along(v(0., 1.9, 0.68), end, 0.057, GOLD);
    b.cone(end - Y * 0.2, 0.13, 0.068, 0.23, 7, RED);
}

pub(super) fn chime(m: &mut Model, step: f32) {
    let b = &mut m.solid;
    for s in [-1., 1.] {
        let p = v(1.38 * s, 0., 0.);
        b.cone(p, 0.17, 0.092, 2.26, 7, TILE);
        b.along(p + Y * 2.24, Y * 2.96, 0.18, TILE);
        b.along(p + Y * 1.62, v(0.78 * s, 2.54, 0.), 0.108, COPPER);
    }
    b.oval(Y * 2.98, Vec3::splat(0.17), 7, 4, GOLD);
    for i in -1..=1 {
        let k = i as f32;
        let r = 0.53 - k.abs() * 0.22;
        let pivot = v(k * 0.87, 2.94 - k.abs() * 0.46, 0.);
        let p = v(
            k * 0.87 + 0.094 * (step + k).sin(),
            1.66 - k.abs() * 0.54,
            0.,
        );
        b.along(pivot, p + Y * 1.52 * r, 0.064, WOOD);
        bell(b, p, r, if i == 0 { GOLD } else { COPPER });
        m.glow
            .oval(p - Y * 0.53 * r, Vec3::splat(0.17 * r), 6, 3, LIGHT);
    }
    if step >= 6. {
        for i in 0..4 {
            let t = (i as f32 / 4. + step * 0.17).fract();
            m.glow
                .oval(v(0., 1.26 - t, 0.), v(0.063, 0.12, 0.063), 6, 3, GLASS);
        }
    }
}

pub(super) fn canal(m: &mut Model, step: f32) {
    let b = &mut m.solid;
    let cup = v(-0.19, 0.27, 0.);
    b.oval(cup, v(1.32, 0.14, 0.98), 12, 4, CREAM);
    b.cone(cup, 0.48, 0.92, 1.04, 14, CREAM);
    b.cone(cup + Y * 0.92, 0.894, 0.94, 0.12, 14, TILE);
    b.cone(cup + Y * 1.04, 0.94, 0.93, 0.074, 14, GOLD);
    b.cone(cup + Y * 1.11, 0.87, 0.86, 0.023, 14, GLASS);
    arc(b, v(1., 0.88, 0.), 0.47, 0.145, TAU, CREAM);
    for i in -2..=2 {
        let a = i as f32 * 0.53;
        let p = cup + v(a.sin() * 0.72, 0.55, a.cos() * 0.72);
        b.rotated(
            p,
            Vec3::splat(0.174),
            Quat::from_rotation_y(a) * Quat::from_rotation_z(PI * 0.25),
            TILE,
        );
    }
    let spoon = v(-0.91, 2.68, -0.18);
    b.along(cup + Y * 0.91, spoon, 0.13, STONE);
    b.oval(spoon, v(0.33, 0.52, 0.15), 9, 5, GLASS);
    b.oval(spoon + Z * 0.051, v(0.21, 0.39, 0.107), 8, 4, TILE);
    let fleet = v(-0.21 + step * 0.05, 1.51, 0.12);
    b.oval(fleet, v(0.43, 0.14, 0.22), 8, 4, WOOD);
    b.along(fleet, fleet + Y * 0.98, 0.043, GOLD);
    b.tri(
        fleet + Y * 0.91,
        fleet + Y * 0.21,
        fleet + v(0.47, 0.24, 0.),
        RED,
    );
    m.glow.tri(
        fleet + Y * 0.73,
        fleet + v(-0.35, 0.24, 0.),
        fleet + Y * 0.23,
        LIGHT,
    );
}

pub(super) fn stage(m: &mut Model, step: f32) {
    let b = &mut m.solid;
    b.block(Y * 0.45, v(2.86, 0.69, 1.19), PLUM);
    b.block(Y * 0.81, v(3.04, 0.12, 1.33), GOLD);
    m.glow
        .block(v(0., 1.74, -0.3), v(2.46, 1.87, 0.08), [220, 157, 107]);
    b.block(v(0., 2.67, -0.18), v(2.91, 0.24, 0.5), RED);
    disc(
        &mut m.glow,
        v(0.24, 2.21 + 0.063 * step, -0.24),
        0.34,
        0.05,
        PALE,
    );
    for s in [-1., 1.] {
        for j in 0..3 {
            let p = v(s * (1.03 + j as f32 * 0.15), 1.76, -0.08 * j as f32);
            b.oval(
                p,
                v(0.17, 0.998, 0.22),
                6,
                4,
                if j == 1 { PLUM } else { RED },
            );
        }
        // Two jointed silhouettes, one in a tall doctor's hat.
        let toe = v(s * 0.49, 0.88, 0.14);
        let hip = toe + Y * (0.37 + 0.106 * (step + s).sin());
        let head = hip + v(s * 0.15 * step.sin(), if s < 0. { 0.64 } else { 0.44 }, 0.);
        b.along(hip, head, 0.19, INK);
        b.oval(head, Vec3::splat(0.193), 7, 4, INK);
        if s < 0. {
            b.block(head + Y * 0.17, v(0.54, 0.075, 0.32), INK);
            b.block(head + Y * 0.27, v(0.32, 0.2, 0.29), INK);
        }
        for d in [-1., 1.] {
            let hand = hip + v(d * 0.32, 0.31 + 0.19 * (step * d + s).cos(), 0.);
            b.along(hip, toe + X * 0.18 * d, 0.074, INK);
            b.along(hip + Y * 0.24, hand, 0.072, INK);
            b.along(hand, hand.with_y(2.61), 0.019, WOOD);
        }
    }
}

pub(super) fn archive(m: &mut Model, step: f32) {
    let b = &mut m.solid;
    let books = [PLUM, TILE, RED, LEAF, INK];
    // The top folio steps sideways as the crab descends the spines.
    for i in 0..8 {
        let p = v(
            if i == 7 {
                0.38 * (step * 0.67).sin()
            } else {
                0.117 * (i as f32 * 2.2).sin()
            },
            0.34 + i as f32 * 0.329,
            -0.14,
        );
        let w = 2.29 - 0.085 * i as f32;
        let c = books[i % books.len()];
        let angle = Quat::from_rotation_y(0.18 * (i as f32 * 4.6).cos());
        b.rotated(p, v(w, 0.26, 0.97), angle, CREAM);
        for s in [-1., 1.] {
            b.rotated(p + Y * s * 0.141, v(w + 0.072, 0.044, 1.05), angle, c);
        }
        b.rotated(p + angle * Z * 0.47, v(w, 0.31, 0.17), angle, c);
        for x in [-0.39, 0.39] {
            b.rotated(
                p + angle * v(w * x, 0., 0.56),
                v(0.069, 0.3, 0.034),
                angle,
                GOLD,
            );
        }
    }
    let p = v(0.68 * (0.78 * step).sin(), 2.97 - step * 0.213, 0.75);
    b.oval(p, v(0.37, 0.23, 0.19), 8, 4, RED);
    for s in [-1., 1.] {
        let eye = p + v(0.13 * s, 0.22, 0.02);
        b.oval(eye, Vec3::splat(0.088), 6, 3, INK);
        m.glow
            .oval(eye + Z * 0.072, Vec3::splat(0.035), 5, 2, LIGHT);
        b.along(p, p + X * s * 0.51, 0.083, RED);
        b.oval(p + v(s * 0.5, 0.13, 0.), v(0.14, 0.177, 0.12), 6, 3, RED);
        for d in [0.21, 0.41] {
            b.along(p + X * s * 0.15, p + v(s * d, -0.31, 0.), 0.068, RED);
        }
    }
}

pub(super) fn hothouse(m: &mut Model, step: f32) {
    let b = &mut m.solid;
    b.block(Y * 0.29, v(2.87, 0.31, 1.38), TILE);
    for z in [-0.61, 0.61] {
        arc(b, v(0., 1.52, z), 1.31, 0.093, PI, LEAF);
        for s in [-1., 1.] {
            b.block(v(1.31 * s, 0.94, z), v(0.12, 1.38, 0.12), LEAF);
        }
    }
    for i in 0..=8 {
        let roof = |j| Y * 1.52 + radial(j as f32 * PI / 8.) * 1.31;
        let p = roof(i);
        b.block(p, v(0.059, 0.075, 1.4), GOLD);
        if i % 3 != 0 && i < 8 {
            let q = roof(i + 1);
            b.quad(
                p - Z * 0.6,
                p + Z * 0.6,
                q + Z * 0.6,
                q - Z * 0.6,
                [106, 188, 164],
            );
        }
    }
    for i in -1..=1 {
        let k = i as f32;
        let p = X * k * 0.79;
        b.cone(p + Y * 0.4, 0.21, 0.31, 0.43, 8, COPPER);
        let fruit = p + Y * (1.32 + (0.078 - k.abs() * 0.029) * step);
        b.along(p + Y * 0.8, fruit, 0.071, LEAF);
        for s in [-1., 1.] {
            let root = fruit - Y * 0.38;
            b.tri(
                root - Y * 0.2,
                root + v(s * 0.39, 0.15, 0.19),
                root + Y * 0.06,
                [115, 179, 84],
            );
        }
        let light = if i == 0 { LIGHT } else { MINT };
        b.block(fruit, v(0.52, 0.54, 0.13), LEAF);
        for s in [-1., 1.] {
            m.glow
                .block(fruit + v(0.11 * s, 0., 0.079), v(0.18, 0.39, 0.046), light);
        }
    }
}
