//! A fallen trunk on a straight forest path. Its split, mossy upper face
//! is both the mesh and the support used by the runner. Auto follows the
//! sloping root to the ground. An active vault takes off from the shelf.
use super::*;

pub const RISE: f32 = 0.48;
const HALF: f32 = 1.88;
const BARK: Tint = [106, 59, 43];
const RING: Tint = [235, 159, 71];

pub fn present(t: &Expedition) -> bool {
    t.depth() < first_light::Floor::TOWER_ENTRANCE
        && t.forest.get(t.step).is_some_and(|leg| {
            leg.turn == Some(first_light::Turn::Straight) && leg.ticks >= 5 * first_light::HZ
        })
        && t.trail
            .last()
            .is_some_and(|s| s.committed && s.log.is_some())
}

fn bed(z: f32) -> f32 {
    RISE * smooth((z + 1.64) / 2.10) * smooth((6.40 - z) / 2.85)
}

/// Height and pitch in the local trail frame, independent of the walker's yaw.
pub fn support(z: f32) -> (f32, Vec3) {
    let slope = (bed(z + 0.12) - bed(z - 0.12)) / 0.24;
    (bed(z), Vec3::new(0., 1., -slope).normalize())
}

pub fn tree() -> Model {
    let mut m = Model::default();
    // Local origin is the existing obstacle axis, 19 cm over the trail.
    let p = |x, z| Vec3::new(x, bed(z) - 0.19, z);
    // Bark grain, moss strips and pale split wood follow the taper.
    let edge = |i: i32, j: i32| {
        let z = -1.64 + i as f32 * (8.04 / 48.);
        let x = (j as f32 - 4.) * (HALF / 4.);
        let ring = j as f32 * 0.93;
        let ripple = (2. * z + ring).sin() + 0.54 * (z * 5. + ring).cos();
        p(x + 0.071 * ripple, z)
    };
    for i in 0..48 {
        for j in 0..8 {
            let tint = match (j, (i / 4 + j * 5) % 9) {
                (0 | 7, 0..=5) => [112, 147, 67],
                (0 | 7, _) => [87, 121, 67],
                (1 | 6, _) => BARK,
                (_, 0..=1) => [207, 129, 72],
                (_, 2..=5) => [164, 91, 51],
                _ => [184, 112, 62],
            };
            m.solid.quad(
                edge(i, j),
                edge(i + 1, j),
                edge(i + 1, j + 1),
                edge(i, j + 1),
                tint,
            );
        }
        for j in [0, 8] {
            let (a, b) = (edge(i, j), edge(i + 1, j));
            if j == 0 {
                m.solid.quad(a, a.with_y(-0.24), b.with_y(-0.24), b, BARK);
            } else {
                m.solid.quad(b, b.with_y(-0.24), a.with_y(-0.24), a, BARK);
            }
        }
    }
    // Rings around old knots and tapered splits interrupt the grain.
    for (x, z, r) in [(-0.59, 1.41, 0.30), (0.88, 3.16, 0.21), (0.18, 0.70, 0.115)] {
        for (i, shade) in [BARK, RING, [151, 81, 49], [85, 43, 30]]
            .into_iter()
            .enumerate()
        {
            let size = r * (1. - i as f32 * 0.24);
            let knot = |k: f32| {
                let a = k * TAU / 11.;
                p(x + size * a.cos() * 0.76, z + size * a.sin() * 1.27)
                    + Y * (0.005 + 0.004 * i as f32)
            };
            for j in 0..11 {
                m.solid.tri(
                    p(x, z) + Y * (0.005 + 0.004 * i as f32),
                    knot((j + 1) as f32),
                    knot(j as f32),
                    shade,
                );
            }
        }
        let a = p(x, z + r * 0.84) + Y * 0.009;
        m.solid
            .tri(a, a + Vec3::new(0.09, 0., 0.65), a + Vec3::X * 0.05, BARK);
    }
    // The broken limbs, their cut rings and shoots sit outside all six lanes.
    for s in [-1., 1.] {
        let start = p(s * 1.56, 0.51) - Y * 0.14;
        let fork = p(s * 2.07, 0.38) + Y * 0.08;
        let end = p(s * 2.39, 0.82) + Y * (0.39 + 0.17 * s);
        let axis = Quat::from_rotation_arc(Y, (end - fork).normalize());
        let mut limb = Batch::default();
        limb.cone(Vec3::ZERO, 0.22, 0.17, end.distance(fork), 9, BARK);
        for (i, r) in [0.157, 0.116, 0.096, 0.048].into_iter().enumerate() {
            limb.cone(
                Y * (end.distance(fork) + i as f32 * 0.008),
                r,
                r,
                0.009,
                9,
                if i % 2 == 0 { RING } else { [163, 92, 56] },
            );
        }
        m.solid
            .append(limb.posed(Transform::from_translation(fork).with_rotation(axis)));
        m.solid.along(start, fork, 0.37, BARK);
        m.solid.orb(fork, Vec3::splat(0.205), BARK);
        for j in 0..3 {
            let tip = fork
                + Vec3::new(
                    s * (0.11 * j as f32),
                    0.36 + 0.15 * j as f32,
                    -0.13 * j as f32,
                );
            m.solid.along(fork, tip, 0.068, BARK);
            m.solid
                .orb(tip, Vec3::new(0.21, 0.08, 0.16), [131, 167, 74]);
        }
        for j in 0..15 {
            let z = 0.15 + j as f32 * 0.39;
            let wave = (6. * z + s).sin();
            let clump = p(s * (1.77 + 0.073 * wave), z);
            m.solid.orb(
                clump,
                Vec3::new(0.21, 0.09 + wave * 0.043, 0.31),
                if wave < 0. {
                    [100, 135, 64]
                } else {
                    [136, 159, 76]
                },
            );
            if j % 3 == 0 {
                let stem = clump + Y * (0.21 + 0.05 * wave);
                m.solid.along(clump, stem, 0.04, [218, 183, 117]);
                m.solid.cone(stem, 0.115, 0.038, 0.079, 7, [216, 87, 39]);
                m.glow
                    .orb(stem + Y * 0.08, Vec3::splat(0.03), [255, 204, 90]);
            }
        }
    }
    m
}
