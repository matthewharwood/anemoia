use super::mesh::*;
pub mod orrery;
pub mod plots;
pub mod wood;
use bevy::prelude::*;
use first_light::{Game, Person, Project, Route};
use std::f32::consts::{PI, TAU};
const Y: Vec3 = Vec3::Y;

pub fn house(m: &mut Model, o: Vec3, s: f32, roof: Tint, bedroom: bool) {
    let b = &mut m.solid;
    let at = |x, y, z| o + Vec3::new(x, y, z) * s;
    let wall = [241, 192, 134];
    let home = o == HOUSE;
    if home {
        // Slatted floor, pier walls and an actual through-door. Coordinates
        // match the authored collision box pieces used by both walkers.
        for i in -6..=6 {
            b.block(
                at(i as f32 * 0.32, 0.015, 0.),
                Vec3::new(0.315, 0.055, 3.10) * s,
                if i % 2 == 0 {
                    [143, 81, 59]
                } else {
                    [165, 97, 72]
                },
            );
        }
        for side in [-1., 1.] {
            b.block(at(side * 2., 1.25, 0.), Vec3::new(0.15, 2.5, 3.0) * s, wall);
            b.block(
                at(side * 1.465, 1.25, 1.426),
                Vec3::new(1.18, 2.5, 0.15) * s,
                wall,
            );
            for z in [-1.23, -0.3, 1.03] {
                b.block(
                    at(side * 1.88, 1.18, z),
                    Vec3::new(0.09, 2.42, 0.11) * s,
                    WOOD,
                );
            }
        }
        b.block(at(0., 1.25, -1.42), Vec3::new(4.12, 2.5, 0.14) * s, wall);
        b.block(at(0., 2.25, 1.42), Vec3::new(1.83, 0.34, 0.18) * s, WOOD);
        b.block(
            at(0., 0.056, 0.19),
            Vec3::new(1.56, 0.015, 2.61) * s,
            [134, 58, 55],
        );
        b.block(
            at(0., 0.066, 0.19),
            Vec3::new(1.39, 0.012, 2.43) * s,
            [227, 167, 92],
        );
        b.block(
            at(0., 0.073, 0.19),
            Vec3::new(1.33, 0.012, 2.34) * s,
            [91, 48, 65],
        );
        for i in -2..=2 {
            b.rotated(
                at(0., 0.086, i as f32 * 0.43 + 0.2),
                Vec3::new(0.23, 0.012, 0.23) * s,
                Quat::from_rotation_y(PI / 4.),
                GOLD,
            );
        }
        // Fireplace, brass mantel and the bird Nella speaks about.
        b.block(
            at(1.09, 0.64, -1.17),
            Vec3::new(1.42, 1.27, 0.39) * s,
            [112, 71, 74],
        );
        b.block(at(1.09, 0.53, -0.945), Vec3::new(0.90, 0.84, 0.08) * s, INK);
        for i in -2..=2 {
            let h = if i == 0 { 0.65 } else { 0.34 };
            m.glow.cone(
                at(1.09 + i as f32 * 0.12, 0.2, -0.84),
                0.14 * s,
                0.,
                h * s,
                5,
                if i == 0 { LIGHT } else { [245, 102, 31] },
            );
        }
        b.block(at(1.09, 1.19, -1.11), Vec3::new(1.58, 0.12, 0.69) * s, WOOD);
        b.orb(
            at(1.17, 1.41, -0.95),
            Vec3::new(0.22, 0.113, 0.092) * s,
            MINT,
        );
        b.orb(at(1.03, 1.54, -0.95), Vec3::splat(0.105 * s), MINT);
        b.along(at(0.83, 1.54, -0.95), at(1., 1.54, -0.95), 0.053, GOLD);
        for y in [0.52, 1.07, 1.62] {
            b.block(at(-1.16, y, -1.17), Vec3::new(1.32, 0.11, 0.35) * s, WOOD);
            for k in -3..4 {
                let c = [TILE, GOLD, [153, 65, 64], INK][(k + 3) as usize % 4];
                b.block(
                    at(-1.16 + k as f32 * 0.148, y + 0.22, -1.17),
                    Vec3::new(0.134, 0.34 + (k % 2) as f32 * 0.08, 0.29) * s,
                    c,
                );
            }
        }
        for i in [-1., 0., 1.] {
            let p = at(i * 0.42, 1.96 + i * 0.12, -1.18);
            m.glow.cone(p, 0.098 * s, 0.1 * s, 0.22 * s, 6, LIGHT);
            b.along(p + Y * 0.25, p + Y * 0.62, 0.022, WOOD);
        }
        b.block(at(-0.88, 1.04, 2.24), Vec3::new(0.12, 2.02, 1.48) * s, TILE);
        b.orb(at(-0.79, 0.99, 2.82), Vec3::splat(0.07 * s), GOLD);
    } else {
        b.block(
            at(0., 0.12, 0.),
            Vec3::new(4.75, 0.24, 3.4) * s,
            [129, 99, 97],
        );
        b.block(at(0., 1.36, 0.), Vec3::new(4.15, 2.5, 2.84) * s, wall);
    }
    for x in [-2., -0.88, 0.88, 2.] {
        b.block(at(x, 1.37, 1.44), Vec3::new(0.14, 2.55, 0.21) * s, WOOD);
    }
    for sign in [-1., 1.] {
        let x = sign * 1.43;
        b.block(at(x, 1.50, 1.46), Vec3::new(0.97, 1.3, 0.16) * s, WOOD);
        m.glow
            .block(at(x, 1.5, 1.57), Vec3::new(0.79, 1.05, 0.04) * s, LIGHT);
        b.block(at(x, 1.5, 1.62), Vec3::new(0.055, 1.1, 0.05) * s, WOOD);
        b.block(at(x, 1.5, 1.62), Vec3::new(0.85, 0.06, 0.05) * s, WOOD);
        b.block(at(x, 0.92, 1.62), Vec3::new(1.08, 0.18, 0.35) * s, WOOD);
        for i in -3..=3 {
            b.oval(
                at(x + (i as f32) * 0.115, 1.07, 1.7),
                Vec3::splat(0.115 * s),
                6,
                3,
                if i % 2 == 0 {
                    [221, 82, 106]
                } else {
                    [83, 152, 86]
                },
            );
        }
    }
    let y = if bedroom { 1.12 } else { 0. };
    if bedroom {
        b.block(at(0., 3., 0.), Vec3::new(4., 1.14, 2.8) * s, wall);
        for x in [-1.65, -0.72, 0.72, 1.65] {
            b.block(at(x, 3.1, 1.42), Vec3::new(0.12, 1.2, 0.16) * s, WOOD);
        }
        m.glow
            .block(at(0., 3.08, 1.44), Vec3::new(1.2, 0.72, 0.04) * s, PALE);
    }
    if !home {
        b.block(at(0., 1.1, 1.55), Vec3::new(1.27, 2.1, 0.17) * s, INK);
        b.block(at(0., 1.06, 1.65), Vec3::new(1.05, 1.84, 0.12) * s, TILE);
        b.orb(at(0.36, 0.96, 1.77), Vec3::splat(0.072 * s), GOLD);
    }
    b.block(at(0., 2.42, 0.), Vec3::new(4.58, 0.18, 3.18) * s, WOOD);
    for side in [-1., 1.] {
        b.tri(
            at(0., 4.2 + y, side * 1.41),
            at(-2.15, 2.45 + y, side * 1.41),
            at(2.15, 2.45 + y, side * 1.41),
            wall,
        );
        for i in 0..7 {
            let f = i as f32 / 7.;
            b.rotated(
                at(side * (0.05 + 2.39 * f), 4.32 + y - 1.98 * f, 0.),
                Vec3::new(0.66, 0.18, 3.62) * s,
                Quat::from_rotation_z(-side * 0.69),
                mix(roof, INK, f * 0.46),
            );
        }
        b.along(
            at(0., 4.44 + y, 1.84),
            at(side * 2.44, 2.4 + y, 1.84),
            0.19 * s,
            WOOD,
        );
    }
    b.block(at(0., 4.4 + y, 0.), Vec3::new(0.32, 0.22, 3.90) * s, GOLD);
    b.block(
        at(1.28, 3.87 + y, -0.46),
        Vec3::new(0.51, 1.83, 0.52) * s,
        WOOD,
    );
    b.block(
        at(1.28, 4.83 + y, -0.46),
        Vec3::new(0.65, 0.17, 0.66) * s,
        INK,
    );
    let win = at(0., 3.22 + y, 1.55);
    m.glow.orb(win, Vec3::new(0.47, 0.47, 0.05) * s, LIGHT);
    b.ring(win + Vec3::Z * 0.06 * s, 0.5 * s, 0.1 * s, GOLD, true);
    for dir in [Vec3::X, Y] {
        b.along(
            win - dir * 0.46 * s + Vec3::Z * 0.1 * s,
            win + dir * 0.46 * s + Vec3::Z * 0.1 * s,
            0.06 * s,
            WOOD,
        );
    }
}
fn lamp(m: &mut Model, at: Vec3, s: f32) {
    m.solid.cone(at, 0.17 * s, 0.1 * s, 0.42 * s, 6, INK);
    m.solid.cone(at, 0.062 * s, 0.045 * s, 1.74 * s, 7, TILE);
    m.solid
        .cone(at + Y * 1.62 * s, 0.12 * s, 0.24 * s, 0.11 * s, 6, GOLD);
    m.glow
        .cone(at + Y * 1.73 * s, 0.17 * s, 0.23 * s, 0.42 * s, 6, LIGHT);
    m.solid
        .cone(at + Y * 2.15 * s, 0.32 * s, 0.036 * s, 0.25 * s, 6, INK);
    m.solid.orb(at + Y * 2.42 * s, Vec3::splat(0.07 * s), GOLD);
}
fn fir(b: &mut Batch, p: Vec3, h: f32, c: Tint) {
    b.cone(p, 0.045 * h, 0.015 * h, 0.55 * h, 6, WOOD);
    for j in 0..4 {
        let i = j as f32 * 0.16;
        b.cone(
            p + Y * h * (0.17 + i),
            h * (0.24 - i * 0.24),
            0.,
            0.39 * h,
            7,
            mix(c, [154, 202, 104], 0.42 * i),
        );
    }
}
fn tree(m: &mut Model, p: Vec3, h: f32, shade: Tint, lit: Tint, rng: &mut Dice) {
    canopy(m, p, h, shade, lit, rng, 0.);
}
fn canopy(m: &mut Model, p: Vec3, h: f32, shade: Tint, lit: Tint, rng: &mut Dice, clearance: f32) {
    let b = &mut m.solid;
    b.cone(p, 0.065 * h, 0.027 * h, 0.65 * h, 8, [88, 64, 72]);
    for i in 0..7 {
        let ang = i as f32 * 2.4;
        let branch = p + h * Vec3::new(ang.cos() * 0.23, 0.54 + i as f32 * 0.043, ang.sin() * 0.25);
        b.along(
            p + Y * (0.28 + i as f32 * 0.022) * h,
            branch,
            h * 0.041,
            WOOD,
        );
        b.oval(
            branch,
            Vec3::new(0.255, 0.2, 0.23) * h,
            8,
            4,
            mix(shade, lit, i as f32 / 7.),
        );
        if i % 2 == 0 {
            for _ in 0..8 {
                let start = branch + rng.at(h * 0.173);
                let mut end = start - Y * rng.between(0.15, 0.36) * h;
                let tint = mix(shade, lit, rng.f());
                if clearance > 0. {
                    if start.y <= clearance + 0.1 {
                        continue;
                    }
                    end.y = end.y.max(clearance);
                }
                let d = Vec3::X * (h * 0.021);
                b.tri(start - d, end, start + d, tint);
            }
        }
    }
}
fn horizon(m: &mut Model, rng: &mut Dice) {
    horizon_around(m, rng, false, false)
}
fn horizon_around(m: &mut Model, rng: &mut Dice, district: bool, approach: bool) {
    let distant = |p: Vec3| {
        if approach && p.z > 0. && p.x.abs() < 29. {
            // The first camera starts 57 m behind the dial, inside the
            // normal mountain ring. Keep every sightline down the pass open.
            Vec3::new(p.x, p.y, p.z + 54.)
        } else if district {
            let radius = (48.5 + 0.5 * (p.xz().length() - 20.)) / p.x.abs().max(p.z.abs());
            Vec3::new(p.x * radius, p.y, 30. + p.z * radius)
        } else {
            p
        }
    };
    for i in 0..60 {
        let a = i as f32 * TAU / 60.;
        let far = rng.between(49., 69.);
        let p = if district {
            Vec3::new(a.cos() * (far + 28.), -8., 30. + a.sin() * (far + 28.))
        } else {
            distant(Vec3::new(a.cos() * far, -8., a.sin() * far))
        };
        let h = rng.between(13., 28.) + 6. * (a * 7.).sin();
        m.solid.cone(
            p,
            rng.between(9., 20.),
            rng.between(0.3, 3.),
            h,
            7,
            mix([89, 92, 140], [147, 129, 178], rng.f()),
        );
    }
    for i in 0..110 {
        let a = i as f32 * 2.39996;
        let f = rng.between(20., 40.);
        let p = distant(Vec3::new(a.cos() * f, -0.3, a.sin() * f));
        let h = rng.between(3., 11.);
        if p.x.abs() > 4.0 || p.z > 0. {
            fir(
                &mut m.solid,
                p,
                h,
                mix([36, 80, 103], [95, 122, 127], rng.f()),
            );
        }
    }
    for _ in 0..26 {
        let p = rng.at(86.) + Y * rng.between(14., 22.);
        if p.length() < 45. {
            continue;
        }
        for _ in 0..7 {
            let cloud = p + rng.at(5.6) + Y * rng.between(-0.6, 1.2);
            m.sky.oval(
                cloud,
                Vec3::new(rng.between(3., 9.), rng.between(0.5, 1.75), 4.),
                9,
                5,
                mix([255, 226, 209], [255, 248, 227], rng.f()),
            );
        }
    }
}
fn gateway(m: &mut Model, p: Vec3, s: f32) {
    for x in [-1., 1.] {
        let base = p + Vec3::X * x * s;
        m.solid.cone(base, 0.24 * s, 0.17 * s, 2.25 * s, 8, TILE);
        for y in [0., 0.34, 1.8, 2.15] {
            m.solid
                .cone(base + Y * y * s, 0.26 * s, 0.255 * s, 0.13 * s, 8, GOLD);
        }
        m.glow.oval(
            base + Y * 2.6 * s,
            Vec3::new(0.11, 0.51, 0.11) * s,
            6,
            3,
            LIGHT,
        );
    }
    m.solid
        .ring(p + Y * 1.58 * s, 1.48 * s, 0.13 * s, GOLD, true);
    m.glow
        .ring(p + Y * 1.58 * s, 1.35 * s, 0.05 * s, LIGHT, true);
}
/// A wayboard lives in the town batch, with a fixed face and a physical
/// post. The silhouette, lettering and arrow all foreshorten together.
pub const SIGN: Vec3 = Vec3::new(3.12, 0., -9.4);
fn sign(m: &mut Model) {
    let local = |x: f32, y: f32, z: f32| SIGN + Vec3::new(x, y, z);
    let grain = [101, 53, 40];
    let dark = [32, 44, 53];
    let cream = [255, 234, 158];
    for side in [-1., 1.] {
        m.solid.block(
            local(side * 0.97, 1.14, 0.),
            Vec3::new(0.155, 2.28, 0.135),
            grain,
        );
        m.solid
            .cone(local(side * 0.97, 2.26, 0.), 0.131, 0.035, 0.22, 5, GOLD);
        m.solid
            .cone(local(side * 0.97, 0., 0.), 0.152, 0.124, 0.31, 6, GOLD);
    }
    m.solid
        .block(local(0., 1.63, 0.115), Vec3::new(2.76, 1.20, 0.14), grain);
    m.solid
        .block(local(0., 1.63, 0.195), Vec3::new(2.65, 1.09, 0.05), GOLD);
    m.solid
        .block(local(0., 1.63, 0.235), Vec3::new(2.56, 0.998, 0.04), dark);
    m.solid
        .block(local(0., 2.27, 0.092), Vec3::new(2.96, 0.115, 0.44), TILE);
    for x in [-1.20, 1.20] {
        for y in [1.23, 2.035] {
            m.solid.orb(local(x, y, 0.269), Vec3::splat(0.035), GOLD);
        }
    }
    // Normalized centre lines keep the brass letters legible through the
    // low-resolution pass, with no runtime fonts or sprite billboards.
    for (line, y, start) in [("LANTERN", 1.86, -1.02), ("STAIR", 1.41, -0.725)] {
        for (index, ch) in line.chars().enumerate() {
            let paths: &[&[u8]] = match ch {
                'A' => &[&[6, 0, 2, 8], &[3, 5]],
                'E' => &[&[2, 0, 6, 8], &[3, 5]],
                'I' => &[&[0, 2], &[1, 7], &[6, 8]],
                'L' => &[&[0, 6, 8]],
                'N' => &[&[6, 0, 8, 2]],
                'R' => &[&[6, 0, 2, 5, 3, 8]],
                'S' => &[&[2, 0, 3, 5, 8, 6]],
                'T' => &[&[0, 2], &[1, 7]],
                _ => &[],
            };
            let at = |node: u8| {
                local(
                    start + index as f32 * 0.306 + (node % 3) as f32 * 0.099,
                    y + (1. - (node / 3) as f32) * 0.147,
                    0.28,
                )
            };
            for path in paths {
                for pair in path.windows(2) {
                    let a = at(pair[0]);
                    let b = at(pair[1]);
                    let out = (b - a).normalize() * 0.019;
                    m.solid.along(a - out, b + out, 0.047, cream);
                }
            }
        }
    }
    m.glow.along(
        local(-0.86, 1.41, 0.28),
        local(-1.17, 1.41, 0.28),
        0.045,
        LIGHT,
    );
    for y in [1.31, 1.51] {
        m.glow.along(
            local(-1.17, 1.41, 0.28),
            local(-1.042, y, 0.28),
            0.045,
            LIGHT,
        );
    }
    m.solid.along(
        local(-0.86, 1.63, 0.28),
        local(0.86, 1.63, 0.28),
        0.012,
        GOLD,
    );
}
pub const NELLA: Vec3 = Vec3::new(-3.65, 0., -6.66);
// Keep the lantern walk along the right bank clear of the guard.
pub const VENN: Vec3 = Vec3::new(6.36, 0., -0.98);
pub const KIVA: Vec3 = Vec3::new(8.9, 0., -0.98);

pub const SELA: Vec3 = Vec3::new(0.1, 0., 1.7);
pub const GATE: Vec3 = Vec3::new(0., 0., -11.);
pub const HOUSE_SCALE: f32 = 1.22;
pub const SITE: Vec3 = Vec3::new(-1.68, 0., 3.96);
pub const WELL_RADIUS: f32 = 0.79;
pub fn entered(place: Vec3, a: [f32; 2], b: [f32; 2]) -> bool {
    let within = |p| place.xz().distance(Vec2::from_array(p)) <= WELL_RADIUS;
    !within(a) && within(b)
}
pub const SHORE: Vec3 = Vec3::new(0., 0., 4.);
pub const HOUSE: Vec3 = Vec3::new(-3.4, 0., -5.9);
pub const TREES: [(f32, f32, f32); 8] = [
    (-8.2, 4.6, 8.2),
    (9.7, 3.6, 7.8),
    (-10., -7., 9.),
    (12., -7., 10.),
    (-9., 12.5, 9.),
    (8.2, 12.4, 8.4),
    (-14., 10., 10.),
    (16., 0., 11.),
];
fn in_pool(x: f32, z: f32) -> bool {
    (x / 3.65).powi(2) + ((z - 0.6) / 2.57).powi(2) < 1.
}
fn path(z: f32) -> f32 {
    4.95 * ((z + 10.7) * PI / 16.65).clamp(0., PI).sin().powf(0.76)
}
// A visit is a close shot within the current story. It never moves the
// character through the world graph or records a new visit to a locked street.
pub fn conversation(p: Person, date: bool) -> Model {
    let mut m = Model::default();
    let mut dice = Dice(271);
    let tint = if date { [37, 45, 98] } else { [99, 163, 207] };
    m.sky(
        tint,
        if date {
            [143, 123, 172]
        } else {
            [234, 169, 129]
        },
        [249, 191, 147],
    );
    horizon(&mut m, &mut dice);
    if p == Person::Venn {
        // A line of lamps bends away from the street marked on the map.
        m.solid.block(
            Vec3::new(0., -0.13, -8.),
            Vec3::new(66., 0.2, 56.),
            [52, 69, 82],
        );
        for j in -4..21 {
            let z = -(j as f32);
            let x = 1.9 + 2.6 * (z * 0.34).sin();
            for i in -3..=3 {
                let p = Vec3::new(x + i as f32 * 0.74, -0.045, z);
                m.solid.block(
                    p,
                    Vec3::new(0.73, 0.088, 0.975),
                    mix([74, 77, 116], [149, 119, 127], dice.f()),
                );
            }
            if j % 2 == 0 && j >= 0 {
                for side in [-1., 1.] {
                    let p = Vec3::new(x + 2.65 * side, 0., z);
                    if p.x.abs() < 0.95 && z.abs() < 0.5 {
                        continue;
                    }
                    lamp(&mut m, p, if date { 1.17 } else { 1.0 });
                    m.glow.oval(
                        p - Vec3::X * side * 0.43,
                        Vec3::new(0.064, 0.052, 0.30),
                        6,
                        3,
                        PALE,
                    );
                }
            }
        }
        if date {
            m.glow.orb(Vec3::new(6., 4., -11.), Vec3::splat(0.78), PALE);
            gateway(&mut m, Vec3::new(3.8, 0., -6.8), 0.87);
        }
    } else {
        // Close enough to see the saucers, with the rain and roofs beyond.
        for i in -11..=11 {
            m.solid.block(
                Vec3::new(i as f32 * 0.45, -0.05, 0.),
                Vec3::new(0.444, 0.098, 6.1),
                [142, 91, 85],
            );
            m.solid.along(
                Vec3::new(i as f32 * 0.45, 0., -1.52),
                Vec3::new(i as f32 * 0.45, 0.86, -1.52),
                0.031,
                TILE,
            );
        }
        for i in -4..=4 {
            let z = -10. - dice.f() * 4.;
            house(
                &mut m,
                Vec3::new(4.8 * i as f32, -2.5 + dice.f() * 1.9, z),
                1.,
                if i % 2 == 0 { TILE } else { WOOD },
                false,
            );
        }
        for h in [0.24, 0.74, 0.86] {
            m.solid.block(
                Vec3::new(0., h, -1.52),
                Vec3::new(12., 0.065, 0.11),
                if h < 0.8 { TILE } else { GOLD },
            );
        }
        for n in -1..=1 {
            let base = Vec3::new(n as f32 * 1.88 + 0.73, 0., -1.56);
            m.solid.cone(base, 0.049, 0.037, 3.8, 8, TILE);
            m.solid.cone(base + Y * 0.91, 0.089, 0.089, 0.19, 8, GOLD);
        }
        let table = Vec3::new(1.04, 0., 0.17);
        m.solid.cone(table, 0.10, 0.06, 0.78, 8, WOOD);
        m.solid
            .cone(table + Y * 0.78, 0.68, 0.70, 0.075, 18, [221, 153, 106]);
        m.solid.ring(table + Y * 0.84, 0.689, 0.015, GOLD, false);
        for n in [-1., 1.] {
            let col = if n > 0. { MINT } else { PALE };
            let cup = table + Vec3::new(n * 0.305, 0.857, 0.03 + n * 0.18);
            m.solid.cone(cup, 0.167, 0.19, 0.024, 12, col);
            m.solid.cone(cup + Y * 0.024, 0.092, 0.125, 0.131, 12, col);
            m.solid.cone(cup + Y * 0.155, 0.108, 0.108, 0.003, 12, WOOD);
            m.solid.ring(
                cup + Vec3::new(n * 0.125, 0.099, 0.),
                0.044,
                0.012,
                col,
                true,
            );
        }
        if p == Person::Nella {
            m.water.block(
                Vec3::new(1.61, 1.97, -1.5),
                Vec3::new(1.84, 2.13, 0.018),
                [117, 192, 202],
            );
            // Nella's sketch differs with the memory chosen.
            for n in 0..if date { 2 } else { 1 } {
                let bird = Vec3::new(1.23 + n as f32 * 0.59, 1.81 + n as f32 * 0.24, -1.43);
                let dir = if n == 0 { 1. } else { -1. };
                m.glow.oval(bird, Vec3::new(0.16, 0.094, 0.022), 8, 4, PALE);
                m.glow.orb(
                    bird + Vec3::new(0.101 * dir, 0.093, 0.),
                    Vec3::splat(0.089),
                    PALE,
                );
                m.glow.tri(
                    bird + Vec3::new(0.16 * dir, 0.12, 0.01),
                    bird + Vec3::new(0.26 * dir, 0.085, 0.01),
                    bird + Vec3::new(0.16 * dir, 0.058, 0.01),
                    GOLD,
                );
                m.solid.tri(
                    bird + Vec3::Z * 0.035,
                    bird + Vec3::new(-0.23 * dir, 0.16, 0.035),
                    bird + Vec3::new(-0.085 * dir, -0.065, 0.035),
                    [79, 144, 144],
                );
                m.solid.orb(
                    bird + Vec3::new(0.131 * dir, 0.11, 0.084),
                    Vec3::splat(0.016),
                    INK,
                );
                if !date {
                    let cap = bird + Vec3::new(0.11, 0.172, 0.);
                    m.solid.cone(cap, 0.214, 0.214, 0.037, 9, WOOD);
                    m.solid.cone(cap, 0.16, 0., 0.35, 9, [160, 44, 72]);
                }
            }
        } else {
            for i in 0..6 {
                let p = Vec3::new(0.94 + i as f32 * 0.255, 2.33, -1.48);
                let length = 0.22 + i as f32 * 0.106;
                m.solid.along(p, p - Y * length, 0.008, GOLD);
                m.solid.cone(
                    p - Y * (length + 0.22),
                    0.113,
                    0.059,
                    0.22,
                    7,
                    if i % 2 == 0 { MINT } else { GOLD },
                );
                m.glow
                    .orb(p - Y * (length + 0.25), Vec3::splat(0.037), LIGHT);
            }
            m.solid.block(
                Vec3::new(1.64, 2.33, -1.48),
                Vec3::new(1.86, 0.079, 0.11),
                WOOD,
            );
        }
    }
    m
}
pub fn town(g: &Game, d: &first_light::Data) -> Model {
    let mut m = Model::default();
    let mut rng = Dice(172);
    let ward = g.here() == d.home();
    m.sky([85, 163, 211], [254, 208, 197], [255, 209, 140]);
    let district = ward && g.built(Project::Home);
    horizon_around(&mut m, &mut rng, district, false);
    let card = d.world.get(g.here()).unwrap();
    let ground = |x: f32, z: f32| {
        let n = (x * 0.39 + z * 0.27).sin() * 0.21 + (z * 0.92 - x * 0.25).sin() * 0.17 + 0.5;
        let c = mix([46, 128, 94], [168, 197, 91], n);
        let c = if district { plots::soil(x, z, c) } else { c };
        if ward && z < 6.5 && (x - path(z)).abs() < 1.04 {
            mix(c, [213, 176, 121], 0.58)
        } else {
            c
        }
    };
    let (width, back) = if district { (55, 86) } else { (29, 29) };
    for iz in -29..back {
        for ix in -width..width {
            let z = iz as f32;
            let x = ix as f32;
            if ward && (-4..4).contains(&ix) && (-2..4).contains(&iz) {
                continue;
            }
            let p = Vec3::new(x, 0., z);
            m.solid.gradient(
                p,
                p + Vec3::Z,
                p + Vec3::X + Vec3::Z,
                [ground(x, z), ground(x, z + 1.), ground(x + 1., z + 1.)],
            );
            m.solid.gradient(
                p,
                p + Vec3::X + Vec3::Z,
                p + Vec3::X,
                [ground(x, z), ground(x + 1., z + 1.), ground(x + 1., z)],
            );
        }
    }
    if ward {
        // The meadow has a real opening in its ground. A mirrored house under
        // translucent water occupies it even on the first, empty visit.
        let shore = Vec3::new(0., 0., 0.6);
        // Trace the *outside* rectangle, including its exact corners. Uniform
        // angles at the waterline left tiny holes at the four bank corners
        // and flat colours made a rectangular seam under the opening camera.
        let bank = |j: i32| {
            let j = j.rem_euclid(84);
            let t = j as f32 / 3.;
            match j {
                0..18 => Vec3::new(4., 0., t - 2.),
                18..42 => Vec3::new(4. - (t - 6.), 0., 4.),
                42..60 => Vec3::new(-4., 0., 4. - (t - 14.)),
                _ => Vec3::new(t - 24., 0., -2.),
            }
        };
        let v = |j: i32, r: f32| {
            let d = bank(j) - shore;
            let len = Vec2::new(d.x / 3.67, d.z / 2.58).length();
            shore + d * (r / len)
        };
        let tone = |point: Vec3| ground(point.x, point.z);
        let edge = |i: i32| {
            mix(
                tone(bank(i / 3 * 3)),
                tone(bank(i / 3 * 3 + 3)),
                (i % 3) as f32 / 3.,
            )
        };
        for i in 0..84 {
            let (a, b) = (v(i, 1.), v(i + 1, 1.));
            m.solid.gradient(b, a, bank(i), [tone(b), tone(a), edge(i)]);
            m.solid
                .gradient(b, bank(i), bank(i + 1), [tone(b), edge(i), edge(i + 1)]);
            m.water.tri(
                shore - Y * 0.046,
                b - Y * 0.046,
                a - Y * 0.046,
                [67, 163, 179],
            );
            m.glow.quad(
                a + Y * 0.016,
                b + Y * 0.016,
                v(i + 1, 1.009) + Y * 0.016,
                v(i, 1.009) + Y * 0.016,
                MINT,
            );
            if i % 4 == 0 || i == 82 {
                let h = rng.between(0.08, 0.3);
                m.solid
                    .oval(a, Vec3::new(0.32, h, 0.26), 7, 3, [126, 133, 133]);
            }
        }
        m.sky.block(
            Vec3::new(0., -9., -8.),
            Vec3::new(64., 0.1, 68.),
            [66, 116, 167],
        );
        m.sky.block(
            Vec3::new(0., -5.15, -18.),
            Vec3::new(64., 10., 0.1),
            [116, 167, 191],
        );
        let mut reflection = Model::default();
        house(
            &mut reflection,
            HOUSE,
            HOUSE_SCALE,
            [178, 66, 64],
            g.built(Project::Bedroom),
        );
        reflection.solid.mirror_below(-0.045);
        reflection.glow.mirror_below(-0.045);
        m.sky.append(reflection.solid);
        m.glow.append(reflection.glow);
        for i in 0..54 {
            let p = Vec3::new(rng.between(-3.2, 3.2), -0.034, rng.between(-1.7, 2.9));
            if in_pool(p.x, p.z) {
                m.glow.block(
                    p,
                    Vec3::new(rng.between(0.04, 0.34), 0.006, 0.019),
                    if i % 5 == 0 { LIGHT } else { [121, 204, 207] },
                );
            }
        }
        // A path of amber fragments threads from the pond to the ascent.
        for i in 0..34 {
            let z = 6.45 - i as f32 * 0.52;
            let x = path(z);
            let wet = i % 3 == 0;
            m.solid.oval(
                Vec3::new(x + rng.between(-0.2, 0.2), 0.016, z),
                Vec3::new(0.71, 0.057, 0.34),
                7,
                3,
                if wet {
                    [207, 182, 146]
                } else {
                    [183, 157, 125]
                },
            );
            let p = Vec3::new(x, 0.13, z);
            m.glow.rotated(
                p,
                Vec3::new(0.126, 0.03, 0.126),
                Quat::from_rotation_y(0.78),
                LIGHT,
            );
        }
        // Raised steps and a high, hollow tower align with the glint on approach.
        for i in 0..40 {
            let u = i as f32;
            let p = GATE + Vec3::new(0., u * 0.215, -u * 0.54);
            m.solid
                .block(p, Vec3::new(3.4, 0.29, 0.58), [199, 171, 135]);
            if i % 2 == 0 {
                m.glow.block(
                    p + Vec3::new(0., 0.145, 0.),
                    Vec3::new(2.95, 0.018, 0.052),
                    LIGHT,
                );
            }
            if i % 4 == 0 {
                for s in [-1., 1.] {
                    m.solid
                        .cone(p + Vec3::X * s * 1.68, 0.11, 0.14, 0.64, 6, TILE);
                    m.glow
                        .orb(p + Vec3::new(1.68 * s, 0.7, 0.), Vec3::splat(0.13), LIGHT);
                }
            }
        }
        gateway(&mut m, GATE, 1.35);
        sign(&mut m);
        // The Lantern Stair climbs into the haze, beyond the visible sky.
        // Generate only the lower storeys. No cap or spire in the frustum.
        let tower = Vec3::new(0., 0., -34.);
        for n in 0..22 {
            let p = tower + Y * n as f32 * 4.18;
            let radius = 8.36 - (n / 4) as f32 * 0.86;
            m.solid
                .cone(p, radius * 0.89, radius * 0.82, 4.2, 16, [75, 78, 113]);
            m.solid
                .cone(p, radius, radius * 0.95, 0.69, 16, [107, 101, 137]);
            m.solid
                .cone(p + Y * 0.69, radius * 1.02, radius * 1.02, 0.12, 16, GOLD);
            m.solid.cone(
                p + Y * 3.95,
                radius * 0.9,
                radius,
                0.29,
                16,
                [106, 100, 143],
            );
            for k in 0..16 {
                let a = TAU * k as f32 / 16.;
                let face = Vec3::new(a.cos(), 0., a.sin());
                let post = Vec3::new((a + TAU / 32.).cos(), 0., (a + TAU / 32.).sin());
                m.solid
                    .cone(p + post * radius * 0.89, 0.26, 0.21, 4.2, 7, TILE);
                let r = Quat::from_rotation_y(-a);
                let sill = p + face * (radius * 0.89) + Y * 2.24;
                m.solid.rotated(sill, Vec3::new(0.29, 2.74, 1.31), r, INK);
                if (k * 3 + n) % 5 != 1 {
                    m.glow.rotated(
                        sill + face * 0.15,
                        Vec3::new(0.09, 2.24, 0.94),
                        r,
                        if (n + k) % 3 == 0 {
                            PALE
                        } else {
                            [237, 145, 93]
                        },
                    );
                    m.solid
                        .rotated(sill + face * 0.25, Vec3::new(0.09, 0.09, 1.14), r, TILE);
                }
            }
        }
        if g.foundation_ready(d) {
            // Three cut timbers and two foundation stones at the water's edge.
            // They disappear into construction when the house flag changes.
            let stack = Vec3::new(-2.3, 0.19, 3.18);
            for (x, y) in [(-0.2, 0.), (0.2, 0.), (0., 0.34)] {
                let p = stack + Vec3::new(x, y, 0.);
                let d = Vec3::new(0.18, 0., 0.49);
                m.solid.along(p - d, p + d, 0.17, WOOD);
                m.solid.along(p + d, p + d * 1.035, 0.152, [230, 177, 117]);
                m.solid
                    .along(p + d * 1.035, p + d * 1.052, 0.083, [179, 119, 85]);
            }
            for i in 0..2 {
                let p = stack + Vec3::new(-0.85, i as f32 * 0.255, 0.24);
                m.solid
                    .oval(p, Vec3::new(0.43, 0.18, 0.30), 7, 3, [153, 159, 178]);
            }
            for x in [-0.3, 0., 0.3] {
                m.glow.oval(
                    stack + Vec3::new(x, 0.70 - x.abs() * 0.44, 0.),
                    Vec3::new(0.039, 0.085, 0.039),
                    5,
                    2,
                    LIGHT,
                );
            }
        }
        if g.built(Project::Home) {
            house(
                &mut m,
                HOUSE,
                HOUSE_SCALE,
                [178, 66, 64],
                g.built(Project::Bedroom),
            );
            lamp(&mut m, HOUSE + Vec3::new(2.23, 0., 2.2), 1.15);
            plots::landscape(&mut m, g);
            for s in [-1., 1.] {
                for z in [1., 3.] {
                    lamp(&mut m, Vec3::new(s * 12., 0., z), 1.35);
                }
            }
            if g.people[&Person::Venn].ending.is_some() {
                for i in 0..2 {
                    m.solid.cone(
                        HOUSE + Vec3::new(2.45 + 0.42 * i as f32, 0.35, 1.5),
                        0.27,
                        0.13,
                        1.05,
                        7,
                        if i == 0 { TILE } else { [142, 71, 74] },
                    );
                }
            }
        }
    } else {
        if card.address.x() == 128 && card.address.z() == 127 {
            house(&mut m, Vec3::new(0., 0., -2.3), 1.6, [67, 128, 126], false);
            m.solid
                .block(Vec3::new(-1., 0.54, 0.), Vec3::new(6., 1., 1.2), WOOD);
            for x in -3..=1 {
                m.solid
                    .cone(Vec3::new(x as f32, 1.08, 0.), 0.18, 0.28, 0.4, 9, GOLD);
            }
        } else if card.address.x() == 128 {
            for x in [-2., 1., 4.] {
                let p = Vec3::new(x, 0., -2.);
                m.solid.cone(p, 0.1, 0.1, 0.95, 8, WOOD);
                m.solid
                    .cone(p + Y * 0.92, 1., 1., 0.13, 12, [230, 178, 126]);
                for s in [-1., 1.] {
                    m.solid
                        .cone(p + Y * 1.05 + Vec3::X * s * 0.5, 0.09, 0.13, 0.17, 12, PALE);
                }
            }
        } else {
            for i in -5..=5 {
                for x in [-2.8, 2.8] {
                    lamp(&mut m, Vec3::new(x, 0., i as f32 * 2.4), 1.2);
                }
            }
        }
        for e in &card.exits {
            if g.progress.allows(g.here(), &e.when) {
                gateway(&mut m, Vec3::new(e.at[0], 0., e.at[2]), 0.85);
            }
        }
    }
    for (x, z, h) in TREES {
        let rose = x < 0.;
        tree(
            &mut m,
            Vec3::new(x, 0., z),
            h,
            if rose { [132, 82, 129] } else { [42, 110, 101] },
            if rose {
                [255, 179, 171]
            } else {
                [186, 214, 91]
            },
            &mut rng,
        );
    }
    for _ in 0..15000 {
        let p = rng.at(18.);
        let x = p.x;
        let z = p.z;
        if ward
            && ((g.built(Project::Home) && (x - HOUSE.x).abs() < 2.8 && (z - HOUSE.z).abs() < 2.03)
                || in_pool(x, z)
                || (x - path(z)).abs() < 1.02
                || district && plots::trail(x, z) < 1.1
                || z < -10. && x.abs() < 2.)
        {
            continue;
        }
        let h = rng.between(0.055, 0.24);
        let tip = Vec3::new(0.057, h, 0.015);
        let c = mix([83, 150, 70], [210, 219, 85], rng.f());
        m.solid.gradient(
            p - Vec3::X * 0.029,
            p + Vec3::X * 0.03,
            p + tip,
            [ground(x, z), c, c],
        );
        if rng.f() < 0.056 {
            let head = p + tip * 1.5;
            let hue = if x.sin() + (z * 0.4).cos() > 0. {
                [254, 238, 190]
            } else {
                [226, 140, 203]
            };
            m.solid.along(p, head, 0.015, [75, 142, 94]);
            m.solid
                .oval(head, Vec3::new(0.085, 0.056, 0.085), 5, 3, hue);
            m.glow.tri(
                head + Y * 0.067,
                head + Y * 0.043 - Vec3::X * 0.033,
                head + Y * 0.043 + Vec3::X * 0.033,
                GOLD,
            );
        }
    }
    m
}
// Keep place identity on the horizon. The floor between the teams is clear
// so that the arc of a snare and the reach of an attack are easy to see.
fn arcade_market(m: &mut Model) {
    for side in [-1., 1.] {
        let stall = Vec3::new(4.12 * side, 0., -5.08);
        for dx in [-1.76, 1.76] {
            m.solid
                .cone(stall + Vec3::X * dx, 0.062, 0.052, 2.48, 7, WOOD);
            m.solid
                .cone(stall + Vec3::X * dx + Y * 2.44, 0.122, 0., 0.23, 7, GOLD);
        }
        m.solid
            .block(stall + Y * 0.52, Vec3::new(3.48, 0.99, 1.), [103, 61, 65]);
        m.solid
            .block(stall + Y * 1.05, Vec3::new(3.76, 0.10, 1.10), GOLD);
        for i in -4..=4 {
            let top = stall + Vec3::new(i as f32 * 0.402, 2.73, -0.52);
            let col = if i % 2 == 0 {
                [161, 60, 65]
            } else {
                [238, 183, 113]
            };
            m.solid.rotated(
                top,
                Vec3::new(0.404, 0.055, 1.94),
                Quat::from_rotation_x(0.43),
                col,
            );
            let fringe = top + Vec3::new(0., -0.47, 0.87);
            m.solid.block(fringe, Vec3::new(0.4, 0.21, 0.074), col);
            m.solid.tri(
                fringe - Vec3::X * 0.2,
                fringe - Y * 0.31,
                fringe + Vec3::X * 0.2,
                col,
            );
            m.solid.oval(
                stall + Vec3::new(i as f32 * 0.35, 1.16, 0.15),
                Vec3::splat(0.18),
                7,
                4,
                if i < 1 { MINT } else { GOLD },
            );
        }
        let end = stall + Vec3::new(-side * 1.74, 2.36, 0.);
        let center = Vec3::new(0., 1.92, -5.12);
        m.solid.along(end, center, 0.015, WOOD);
        for i in 0..4 {
            let p = center.lerp(end, (i as f32 + 0.5) / 4.);
            m.solid.along(p, p - Y * 0.13, 0.015, GOLD);
            m.glow.orb(p - Y * 0.17, Vec3::splat(0.06), PALE);
        }
    }
}
fn sluice(m: &mut Model) {
    let center = Vec3::new(0., 2.14, -5.18);
    for r in [0.36, 1.83, 2.01] {
        m.solid.ring(center, r, 0.096, GOLD, true);
    }
    for i in 0..12 {
        let a = i as f32 * TAU / 12.;
        let v = Vec3::new(a.cos(), a.sin(), 0.);
        m.solid.along(center, center + v * 1.88, 0.063, WOOD);
        m.solid.rotated(
            center + v * 2.03,
            Vec3::new(0.28, 0.14, 0.61),
            Quat::from_rotation_z(a),
            [46, 90, 93],
        );
        m.glow.orb(
            center + v * 1.93 + Vec3::Z * 0.19,
            Vec3::splat(0.053),
            LIGHT,
        );
    }

    m.solid.orb(center, Vec3::splat(0.33), TILE);
    m.glow.orb(center + Vec3::Z * 0.26, Vec3::splat(0.14), MINT);
    for side in [-1., 1.] {
        let p = Vec3::new(side * 3.37, 0., -5.95);
        m.solid
            .block(p + Y * 3.75, Vec3::new(2.48, 0.36, 1.28), TILE);
        for n in -4..=4 {
            let x = n as f32 * 0.21;
            m.water.block(
                p + Vec3::new(x, 1.81, 0.26),
                Vec3::new(0.201, 3.58, 0.22),
                mix([60, 132, 169], MINT, (x * 11.).cos().abs()),
            );
            m.solid.oval(
                p + Vec3::new(x, 0.13, 0.32),
                Vec3::new(0.24, 0.23, 0.32),
                6,
                3,
                [172, 220, 210],
            );
        }
    }
    m.water.block(
        Vec3::new(0., 0.055, -1.),
        Vec3::new(26., 0.018, 24.),
        [47, 159, 161],
    );
}
fn ladder(m: &mut Model) {
    for side in [-1., 1.] {
        let foot = Vec3::new(-0.8 + side * 0.59, 0., -4.38);
        m.solid
            .along(foot, foot + Vec3::new(1.42, 6.66, -0.22), 0.096, WOOD);
        for n in 0..6 {
            let anchor = Vec3::new(side * (3. + n as f32), 0., -5.2);
            m.solid.rotated(
                anchor,
                Vec3::new(1.66, 0.11, 2.76),
                Quat::from_rotation_x(-0.54),
                [94, 144, 130],
            );
            m.solid.along(
                anchor + Vec3::Z * 1.22 + Y * 0.74,
                anchor - Vec3::Z * 1.2 - Y * 0.7,
                0.041,
                GOLD,
            );
        }
    }
    for i in 0..13 {
        let p =
            Vec3::new(-0.8, 0., -4.38) + Vec3::new(1.42, 6.66, -0.22) * ((i as f32 + 0.5) / 13.);
        m.solid
            .along(p - Vec3::X * 0.65, p + Vec3::X * 0.65, 0.047, GOLD);
    }
}
fn school_bell(m: &mut Model) {
    let center = Vec3::new(0., 1.94, -4.96);
    m.solid.cone(center, 0.92, 0.76, 0.21, 16, GOLD);
    m.solid
        .cone(center + Y * 0.21, 0.76, 0.54, 0.87, 16, [142, 103, 50]);
    m.solid
        .orb(center + Y * 1.04, Vec3::new(0.54, 0.34, 0.54), GOLD);
    m.solid.cone(center + Y * 1.29, 0.054, 0.063, 3., 7, WOOD);
    m.solid.cone(center - Y * 0.33, 0.038, 0.04, 0.34, 7, WOOD);
    m.glow.orb(center - Y * 0.3, Vec3::splat(0.142), LIGHT);
    for h in [0.28, 0.36] {
        m.solid
            .ring(center + Y * h, 0.75 - h * 0.07, 0.026, PALE, false);
    }
    for side in [-1., 1.] {
        let board = Vec3::new(side * 3.83, 2.05, -5.95);
        m.solid.block(board, Vec3::new(4.16, 2.18, 0.18), WOOD);
        m.solid.block(
            board + Vec3::Z * 0.066,
            Vec3::new(3.94, 1.96, 0.12),
            [35, 77, 78],
        );
        for (i, n) in [5, 3, 6, 2].iter().enumerate() {
            for j in 0..*n {
                let p = board + Vec3::new(-1.46 + j as f32 * 0.18, 0.64 - i as f32 * 0.42, 0.14);
                m.solid
                    .along(p, p + Vec3::new(0.05, -0.24, 0.), 0.012, [163, 196, 177]);
            }
        }
    }
}
pub fn arena(place: i16, east: bool, solar: bool, practice: bool, cistern: bool) -> Model {
    let mut m = Model::default();
    let mut rng = Dice(411);
    let grove = place == 1 && !practice;
    let moon = place == 2 && !solar;
    let school = place == 13;
    let rain = place == 3 && !east;
    let high = if moon {
        [53, 57, 123]
    } else if school || rain {
        [32, 101, 147]
    } else {
        [116, 154, 198]
    };
    let mist = if moon {
        [185, 156, 182]
    } else if school || cistern {
        [122, 201, 193]
    } else {
        [247, 193, 164]
    };
    m.sky(high, mist, if school { MINT } else { PALE });
    horizon_around(&mut m, &mut rng, false, place == 2);
    let floor = if grove {
        [139, 174, 95]
    } else if school || cistern {
        [68, 130, 137]
    } else {
        [139, 122, 135]
    };
    m.solid
        .block(Vec3::new(0., -0.6, -4.), Vec3::new(36., 1., 28.), floor);
    for i in -6..=6 {
        for j in -5..=4 {
            let p = Vec3::new(i as f32 * 2. + (j % 2) as f32, -0.03, j as f32 * 1.45);
            m.solid.block(
                p,
                Vec3::new(1.98, 0.1, 1.42),
                mix(floor, PALE, rng.f() * 0.24),
            );
        }
    }
    for s in [-1., 1.] {
        for z in [-7., -3., 1., 5.] {
            lamp(&mut m, Vec3::new(s * 6.1, 0., z), 1.42);
            if grove || east {
                tree(
                    &mut m,
                    Vec3::new(s * 7.4, 0., z),
                    rng.between(5., 9.),
                    [66, 105, 86],
                    [207, 222, 124],
                    &mut rng,
                );
            }
        }
        m.solid.along(
            Vec3::new(s * 5.9, 0.1, 6.),
            Vec3::new(s * 5.9, 0.1, -9.),
            0.09,
            GOLD,
        );
    }
    if grove {
        for i in -3..=3 {
            tree(
                &mut m,
                Vec3::new(i as f32 * 3., 0., -10.),
                rng.between(7., 13.),
                [41, 107, 100],
                [142, 201, 130],
                &mut rng,
            );
        }
        for _ in 0..1350 {
            let p = rng.at(8.);
            if p.x.abs() < 4. && p.z > -2.4 && p.z < 3.5 {
                continue;
            }
            let h = rng.between(0.11, 0.54);
            let a = p + Vec3::new(0.1, h, 0.);
            m.solid
                .tri(p - Vec3::X * 0.08, p + Vec3::X * 0.07, a, [104, 166, 75]);
            if rng.f() < 0.19 {
                m.solid.oval(a, Vec3::splat(0.072), 5, 3, [254, 199, 210]);
            }
        }
        gateway(&mut m, Vec3::new(0., 0., -7.), 1.4);
    } else {
        for i in -3..=3 {
            let p = Vec3::new(i as f32 * 4.2 - 2.1, 0., -6.8);
            m.solid.cone(p, 0.34, 0.22, 6.4, 9, TILE);
            for y in [0., 0.38, 4., 4.24, 6.] {
                m.solid.cone(p + Y * y, 0.38, 0.38, 0.12, 8, GOLD);
            }
            for j in 0..16 {
                let at = |k: usize| {
                    let a = PI * k as f32 / 16.;
                    p + Vec3::new(2.1 + 2.1 * a.cos(), 4.12 + 2.2 * a.sin(), 0.)
                };
                m.solid.along(at(j), at(j + 1), 0.22, TILE);
                m.glow
                    .along(at(j) - Y * 0.20, at(j + 1) - Y * 0.2, 0.045, GOLD);
            }
            if !east {
                for _ in 0..12 {
                    let vine = p + Vec3::new(rng.between(-1.3, 1.3), 6.16, 0.06);
                    m.solid.cone(
                        vine,
                        0.18,
                        0.,
                        -rng.between(0.5, 2.6),
                        6,
                        mix([117, 86, 146], [228, 159, 206], rng.f()),
                    );
                }
            }
            m.solid.block(
                p + Vec3::new(2.1, 0.73, 0.),
                Vec3::new(4.22, 0.17, 0.22),
                WOOD,
            );
            for n in 1..=8 {
                m.solid
                    .cone(p + Vec3::X * n as f32 * 0.5, 0.048, 0.04, 0.76, 6, TILE);
            }
        }
        let altar = Vec3::new(0., 1.94, -7.79);
        if place == 2 || practice {
            for i in [1.94, 1.74, 1.47] {
                m.solid.ring(altar, i, 0.09, GOLD, true);
            }
            m.glow.orb(
                altar,
                Vec3::splat(1.12),
                if moon { [188, 222, 245] } else { LIGHT },
            );
            if moon {
                m.solid
                    .orb(altar + Vec3::new(0.48, 0.32, 0.38), Vec3::splat(1.01), TILE);
            }
        }
        if cistern {
            sluice(&mut m);
        } else if east {
            ladder(&mut m);
        } else if rain {
            arcade_market(&mut m);
        }
        if school {
            school_bell(&mut m);
            for i in -3..=3 {
                let p = Vec3::new(i as f32 * 2., 0., -4.6);
                m.solid
                    .block(p + Y * 0.77, Vec3::new(1.49, 0.15, 0.8), WOOD);
                for s in [-1., 1.] {
                    m.solid.block(
                        p + Vec3::new(0.58 * s, 0.36, 0.),
                        Vec3::new(0.08, 0.8, 0.6),
                        TILE,
                    );
                }
                m.solid
                    .block(p + Y * 0.9, Vec3::new(0.52, 0.08, 0.38), PALE);
            }
            m.water.block(
                Vec3::new(0., 0.12, 0.),
                Vec3::new(28., 0.015, 26.),
                [65, 204, 209],
            );
        }
    }
    m
}
pub fn place(g: &Game, c: &first_light::Data) -> i16 {
    if g.practice.is_some() {
        return 2;
    }
    c.world.get(g.here()).unwrap().address.y()
}
pub fn roof(g: &Game) -> bool {
    g.expedition
        .as_ref()
        .is_some_and(|t| t.route == Route::Gutter && t.step == 3)
}
