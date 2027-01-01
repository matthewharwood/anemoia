//! Reusable four-way crossroads, streamed by address. Incoming and outgoing
//! clearings share an edge. Each is wide enough for six active party slots.
use super::*;

pub fn junction(at: IVec2, seed: u32) -> Model {
    let mut m = Model::default();
    let mut r = Dice(
        seed ^ (at.x as u32).wrapping_mul(0xe4b7_138d) ^ (at.y as u32).wrapping_mul(0x35cb_1037),
    );
    let (dark, tip) = match (at.x + 2 * at.y).rem_euclid(3) {
        0 => ([28, 93, 85], [164, 213, 103]),
        1 => ([56, 63, 105], [170, 140, 194]),
        _ => ([100, 72, 95], [240, 152, 80]),
    };
    let grass = mix([82, 138, 83], tip, 0.26);
    m.solid
        .block(-Y * 0.54, Vec3::new(LENGTH, 1., LENGTH), grass);
    let soil = [192, 154, 108];
    let width = |d: f32| 1.83 + 3.5 * smooth((d - 6.9) / 4.9);
    m.solid.block(-Y * 0.05, Vec3::new(3.66, 0.1, 3.66), soil);
    m.solid
        .cone(Y * 0.005, 1.35, 1.35, 0.02, 12, [155, 128, 100]);
    m.solid.ring(Y * 0.035, 1.12, 0.03, GOLD, false);
    for direction in 0..4 {
        let turn = Quat::from_rotation_y(direction as f32 * QUARTER);
        let v = |x, y, z| turn * Vec3::new(x, y, z);
        for j in 0..18 {
            let d = |k: f32| 1.83 + (j as f32 + k) * ((12. - 1.83) / 18.);
            let tint = mix(soil, [213, 177, 116], 0.37 + 0.25 * (d(0.) * 1.32).cos());
            for side in [-1., 1.] {
                let a = v(0., 0., d(0.));
                let b = v(side * width(d(0.)), 0., d(0.));
                let c = v(side * width(d(1.)), 0., d(1.));
                let e = v(0., 0., d(1.));
                m.solid.gradient(a, b, c, [tint, grass, grass]);
                m.solid.gradient(a, c, e, [tint, grass, tint]);
            }
            if j % 3 == 0 && j < 13 {
                let p = v(r.between(-0.2, 0.2), 0.004, d(0.));
                m.solid
                    .oval(p, Vec3::new(0.38, 0.04, 0.32), 7, 3, [149, 138, 122]);
                m.glow.rotated(
                    p + Y * 0.045,
                    Vec3::new(0.12, 0.019, 0.12),
                    Quat::from_rotation_y(0.78),
                    LIGHT,
                );
            }
        }
        // The high surround camera looks through this gateway. Keep its
        // lower lantern lip above the top of the largest gameplay frustum.
        let span = 7.65;
        let lintel = 7.62;
        for side in [-1., 1.] {
            let base = v(side * 4.35, 0., span);
            m.solid.cone(base, 0.25, 0.14, lintel + 0.02, 7, WOOD);
            m.solid.cone(base + Y * 3.1, 0.23, 0.23, 0.12, 8, GOLD);
            lamp(&mut m, base + Y * 1.52, 0.94);
            // The turn camera swings through here at shoulder height.
            m.glow.rotated(
                v(side * 2.06, 0.09, 3.15),
                Vec3::new(0.13, 0.16, 0.13),
                turn,
                LIGHT,
            );
        }
        let arch = v(0., lintel, span);
        m.solid
            .rotated(arch, Vec3::new(9.9, 0.28, 0.43), turn, WOOD);
        m.solid
            .rotated(arch + Y * 0.18, Vec3::new(9.4, 0.11, 0.56), turn, INK);
        m.solid.along(arch, arch - Y * 0.68, 0.05, GOLD);
        m.solid.cone(arch - Y * 0.63, 0.52, 0.18, 0.18, 8, INK);
        m.glow.cone(
            arch - Y * 1.19,
            0.42,
            0.36,
            0.59,
            8,
            if direction % 2 == 0 { MINT } else { LIGHT },
        );
        m.solid.cone(arch - Y * 1.31, 0.45, 0.48, 0.13, 8, INK);
        for (u, w) in [
            (6.8, 6.9),
            (6.4, 9.7),
            (9.4, 6.6),
            (7.8, 8.5),
            (10.6, 7.7),
            (10.7, 10.2),
            (7.4, 10.8),
        ] {
            let p = v(u, 0., w) + r.at(0.64);
            // The broadest limb plus leaf cluster extends 0.485 h. Both
            // roads need a clear corridor, from all four compass headings.
            let radius = p.x.abs().min(p.z.abs()) - 2.71;
            let h = r.between(6.7, 10.4).min(radius / 0.485);
            if r.f() < 0.42 {
                fir(&mut m.solid, p, h, dark);
            } else {
                canopy(&mut m, p, h, dark, tip, &mut r, 2.73);
            }
        }
        for _ in 0..285 {
            let x = r.between(1.8, 12.);
            let z = r.between(1.8, 12.);
            if x < width(z) * 0.9 || z < width(x) * 0.9 {
                continue;
            }
            let p = v(x, 0., z);
            let apex = p + v(0.08, r.between(0.16, 0.56), 0.11);
            let w = v(0.09, 0., 0.05);
            m.solid.gradient(p - w, p + w, apex, [dark, dark, tip]);
            if r.f() < 0.085 {
                m.glow.oval(apex, Vec3::splat(0.046), 5, 2, LIGHT);
            }
        }
    }
    m
}

fn iron(m: &mut Model, base: Vec3, rot: Quat) {
    for (i, (x, z, h)) in [
        (-0.43, 0.04, 0.65),
        (0.1, 0.35, 0.4),
        (0.04, -0.13, 0.88),
        (0.55, 0., 0.55),
    ]
    .into_iter()
    .enumerate()
    {
        let p = base + rot * Vec3::new(x, 0., z);
        m.solid.oval(
            p + Y * h * 0.21,
            Vec3::new(0.52, h * 0.58, 0.44),
            6,
            3,
            if i % 2 == 0 {
                [57, 77, 111]
            } else {
                [82, 98, 121]
            },
        );
        let tilt = rot * Quat::from_rotation_z(-x * 1.12);
        let gem = p + Y * h * 0.78;
        m.solid
            .rotated(gem, Vec3::new(0.32, h * 1.04, 0.3), tilt, [170, 203, 237]);
        m.solid.rotated(
            gem + tilt * Y * h * 0.51,
            Vec3::splat(0.23),
            tilt * Quat::from_rotation_z(0.78),
            [224, 239, 252],
        );
        m.glow.rotated(
            gem + tilt * Vec3::new(0., 0., 0.16),
            Vec3::new(0.065, h * 0.87, 0.03),
            tilt,
            [119, 189, 255],
        );
    }
}
fn mint(m: &mut Model, base: Vec3, rot: Quat) {
    for i in -2..=2 {
        let f = i as f32;
        let p = base + rot * Vec3::new(f * 0.32, 0., f.cos() * 0.24);
        let apex = p + Y * (1.15 - 0.12 * f.abs());
        m.solid.along(p, apex, 0.042, [30, 108, 84]);
        for j in 0..5 {
            let ray = rot * Quat::from_rotation_y(f + j as f32 * 2.4);
            let d = ray * Vec3::new(0.39, 0.39, 0.);
            let b = p + Y * j as f32 * 0.13;
            let edge = ray * Vec3::Z * 0.19;
            let c = b + d * 0.48;
            let a = b + d;
            for w in [edge, -edge] {
                m.solid.gradient(
                    b,
                    c + w,
                    a,
                    [[26, 114, 84], [59, 180, 110], [161, 251, 156]],
                );
            }
        }
        m.glow.oval(apex, Vec3::new(0.12, 0.21, 0.12), 6, 3, MINT);
        m.glow.orb(apex + Y * 0.22, Vec3::splat(0.057), LIGHT);
    }
}
pub fn outcrop(ore: bool) -> Model {
    let mut m = Model::default();
    if ore {
        iron(&mut m, Vec3::ZERO, Quat::IDENTITY)
    } else {
        mint(&mut m, Vec3::ZERO, Quat::IDENTITY)
    }
    m
}
