//! Under the second river, back to the house in the water.
use super::*;

pub(super) fn aqueduct(m: &mut Model, step: f32) {
    let b = &mut m.solid;
    for x in [-1.35, 0., 1.35] {
        let foot = X * x;
        b.block(foot + Y * 0.76, v(0.4, 1.41, 0.75), STONE);
        for y in [0.31, 1.37] {
            b.block(foot + Y * y, v(0.54, 0.19, 0.97), TILE);
        }
    }
    for s in [-1., 1.] {
        let p = v(0.675 * s, 1.38, 0.);
        for i in 0..8 {
            let a = (i as f32 + 0.5) * PI / 8.;
            b.rotated(
                p + radial(a) * 0.66,
                v(0.34, 0.27, 0.77),
                Quat::from_rotation_z(a),
                if i % 2 == 0 { STONE } else { [188, 173, 159] },
            );
        }
    }
    b.block(Y * 2.19, v(3.15, 0.46, 0.86), STONE);
    b.block(Y * 2.42, v(3.2, 0.17, 0.94), TILE);
    b.block(Y * 2.54, v(3.08, 0.085, 0.83), GLASS);
    let width = 0.19 + 0.072 * (11. - step);
    let drop = v(-0.53, 2.56, 0.45);
    let pool = v(-0.53, 0.26, 0.54);
    for s in [-1., 1.] {
        let top = drop + X * width * s * 0.37;
        let base = pool + X * width * s * 0.49;
        b.quad(
            drop,
            pool,
            base,
            top,
            if s < 0. { [67, 162, 188] } else { GLASS },
        );
        m.glow.along(top, base, 0.037, MINT);
    }
    for i in -2..=2 {
        let p = pool + v(i as f32 * 0.23, 0.05, 0.12);
        b.oval(p, v(0.21, 0.12, 0.19), 7, 3, CREAM);
    }
}

pub(super) fn carousel(m: &mut Model, step: f32) {
    let b = &mut m.solid;
    b.oval(Y * 0.32, v(1.46, 0.23, 0.97), 16, 4, RED);
    b.cone(Y * 0.44, 0.17, 0.12, 2.54, 8, GOLD);
    let top = Y * 3.17;
    let rim = |a: f32| v(1.48 * a.cos(), 2.33, 0.94 * a.sin());
    for i in 0..16 {
        let a = i as f32 * TAU / 16. + step * 0.13;
        let p = rim(a);
        let q = rim(a + TAU / 16.);
        b.tri(top, q, p, if i % 2 == 0 { RED } else { CREAM });
        b.along(p, q, 0.1, COPPER);
        m.glow.oval(p - Y * 0.11, Vec3::splat(0.074), 6, 3, GOLD);
    }
    b.oval(top, Vec3::splat(0.131), 7, 4, GOLD);
    // Carved horses on brass poles. Alternate riders lift on the same turn.
    for (i, c) in [CREAM, TILE, GLASS, COPPER].into_iter().enumerate() {
        let a = i as f32 * PI * 0.5 + step * 0.33;
        let s = if a.sin() > 0. { -1. } else { 1. };
        let pole = v(0.88 * a.cos(), 0., 0.61 * a.sin());
        b.along(pole + Y * 0.38, pole + Y * 2.65, 0.065, GOLD);
        let p = pole + Y * (1.23 + 0.19 * (a * 2.).cos());
        b.oval(p, v(0.39, 0.196, 0.19), 7, 4, c);
        let head = p + v(s * 0.35, 0.36, 0.);
        b.along(p + X * s * 0.16, head, 0.184, c);
        b.oval(head, v(0.208, 0.13, 0.125), 6, 3, c);
        b.cone(head, 0.086, 0., 0.24, 5, c);
        b.along(p - X * s * 0.28, p - v(s * 0.51, 0.27, 0.), 0.109, WOOD);
        for d in [-1., 1.] {
            b.along(p + X * d * 0.2, p + v(d * 0.33, -0.33, 0.), 0.087, c);
        }
        b.oval(p + Y * 0.13, v(0.19, 0.103, 0.208), 6, 3, RED);
    }
}

pub(super) fn mirror(m: &mut Model, step: f32) {
    let b = &mut m.solid;
    let center = Y * 1.84;
    disc(b, center, 1.25, 0.23, GLASS);
    arc(b, center + Z * 0.11, 1.24, 0.16, TAU, GOLD);
    for s in [-1., 1.] {
        b.block(v(1.4 * s, 0.99, 0.), v(0.16, 1.84, 0.26), WOOD);
        b.block(v(1.4 * s, 0.21, 0.), v(0.48, 0.18, 0.97), OAK);
        disc(b, v(1.35 * s, 1.84, 0.), 0.18, 0.24, COPPER);
        let keeper = center + v((0.53 - 0.016 * step) * s, -0.48, 0.147);
        let c = if s < 0. { TILE } else { INK };
        b.cone(keeper - Y * 0.24, 0.36, 0.21, 0.76, 7, c);
        b.oval(keeper + Y * 0.63, Vec3::splat(0.26), 7, 4, c);
        b.cone(keeper + Y * 0.79, 0.35, 0., 0.34, 7, c);
        b.along(
            keeper + v(0., 0.33, 0.12),
            center + v(0.06 * s, -0.26, 0.32),
            0.097,
            c,
        );
    }
    m.glow.block(center + Z * 0.14, v(0.049, 2.33, 0.039), PALE);
    let lamp = center + v(0., -0.29, 0.39);
    b.cone(lamp, 0.192, 0.19, 0.077, 7, COPPER);
    m.glow
        .oval(lamp + Y * 0.24, v(0.118, 0.21, 0.104), 7, 4, GOLD);
}

pub(super) fn lighthouse(m: &mut Model, step: f32) {
    let b = &mut m.solid;
    for i in 0..5 {
        let h = i as f32;
        b.cone(
            Y * (0.16 + 0.41 * h),
            0.74 - 0.071 * h,
            0.74 - 0.071 * (h + 1.),
            0.41,
            12,
            if i % 2 == 0 { CREAM } else { RED },
        );
    }
    b.cone(Y * 2.18, 0.48, 0.76, 0.17, 12, TILE);
    b.cone(Y * 2.34, 0.76, 0.77, 0.1, 12, WOOD);
    b.cone(Y * 2.97, 0.61, 0.081, 0.44, 10, TILE);
    for i in 0..6 {
        let a = i as f32 * TAU / 6.;
        b.block(
            v(0.42 * a.cos(), 2.7, 0.42 * a.sin()),
            v(0.066, 0.65, 0.066),
            INK,
        );
    }
    b.block(v(0., 0.6, 0.66), v(0.43, 0.67, 0.13), TILE);
    let lamp = Y * 2.69;
    m.glow.cone(Y * 2.43, 0.36, 0.36, 0.54, 10, LIGHT);
    let a = 0.41 + step * 0.21;
    let far = lamp + v(1.62 * a.cos(), 0., 0.91 * a.sin());
    m.glow
        .gradient(lamp, far - Y * 0.37, far + Y * 0.37, [LIGHT, COPPER, PALE]);
    for i in 0..3 {
        let p = v(-0.91 + i as f32 * 0.97, 0.28, 0.52);
        b.oval(p, v(0.48, 0.27, 0.39), 6, 3, TILE);
    }
}

pub(super) fn school(m: &mut Model, step: f32) {
    let b = &mut m.solid;
    let board = v(0., 1.92, -0.48);
    b.block(board, v(2.88, 1.7, 0.23), OAK);
    b.block(board + Z * 0.132, v(2.64, 1.49, 0.087), [37, 89, 84]);
    for s in [-1., 1.] {
        b.block(v(1.13 * s, 0.63, -0.48), v(0.14, 1.21, 0.14), WOOD);
        b.block(v(0.84 * s, 0.61, 0.31), v(0.16, 0.99, 0.46), OAK);
    }
    b.block(v(0., 1.05, 0.35), v(2.31, 0.146, 0.91), OAK);
    let chalk = |x, y| board + v(x, y, 0.18);
    let roof = [chalk(-0.83, 0.03), chalk(0., 0.59), chalk(0.83, 0.03)];
    for [a, d] in roof.array_windows() {
        b.along(*a, *d, 0.062, CREAM);
    }
    for s in [-1., 1.] {
        b.block(v(-0.33 + s * 0.36, 0.67, 0.87), v(0.091, 1.12, 0.12), WOOD);
        b.block(v(-0.33, 1.03 + 0.16 * s, 0.87), v(0.78, 0.1, 0.1), WOOD);
    }
    b.block(v(-0.33, 0.53, 0.65), v(0.79, 0.13, 0.62), WOOD);
    let lantern = v(0.67, 1.13, 0.32);
    b.cone(lantern, 0.19, 0.17, 0.081, 7, TILE);
    m.glow.cone(lantern + Y * 0.081, 0.13, 0.13, 0.29, 8, GOLD);
    b.cone(lantern + Y * 0.37, 0.2, 0.066, 0.11, 7, TILE);
    for i in 0..=step as usize {
        let x = (i % 6) as f32 * 0.35 - 0.87;
        let y = if i < 6 { -0.39 } else { -0.14 };
        m.glow.rotated(
            chalk(x, y),
            Vec3::splat(0.118),
            Quat::from_rotation_z(PI * 0.25),
            PALE,
        );
    }
}

pub(super) fn window(m: &mut Model, step: f32) {
    // Fold the town around a single bright waterline. The submerged house
    // starts with a lamp, then its light passes to the windows on this side.
    let waterline = 1.84;
    for reflected in [false, true] {
        let mut house = Model::default();
        let p = Y * (waterline + 0.46);
        let (wall, roof) = if reflected {
            (TILE, PLUM)
        } else {
            (CREAM, RED)
        };
        house.solid.block(p, v(2.34, 0.91, 1.05), wall);
        gable(&mut house.solid, p + Y * 0.46, 1.31, 0.63, 1.34, roof);
        house.solid.block(p + Z * 0.55, v(0.44, 0.82, 0.09), WOOD);
        house
            .solid
            .oval(p + v(0.11, 0., 0.62), Vec3::splat(0.055), 6, 3, GOLD);
        for s in [-1., 1.] {
            let light = match (reflected, s < 0.) {
                (true, true) => true,
                (true, false) => step >= 3.,
                (false, true) => step >= 6.,
                (false, false) => step >= 8.,
            };
            let window = p + v(0.72 * s, 0., 0.54);
            if light {
                pane(
                    &mut house,
                    window,
                    0.49,
                    0.48,
                    if reflected { MINT } else { LIGHT },
                );
            } else {
                house.solid.block(window, v(0.57, 0.58, 0.13), INK);
            }
        }
        if reflected {
            house.solid.mirror_below(waterline);
            house.glow.mirror_below(waterline);
        }
        m.solid.append(house.solid);
        m.glow.append(house.glow);
    }
    m.solid
        .oval(Y * waterline, v(1.61, 0.091, 0.98), 14, 4, GLASS);
    m.glow
        .oval(Y * waterline + Z * 0.88, v(1.1, 0.036, 0.13), 10, 3, PALE);
    // The same blue envelope from Dead Letter Oak drifts back to shore.
    let letter = v(-1.01 + step * 0.186, 0.45 + 0.078 * step.sin(), 0.78);
    letters::envelope(m, letter, 0.69);
}
