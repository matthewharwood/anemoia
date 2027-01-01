//! The Hoursmith is an empty suit wound by its shield. The helmet and
//! pauldrons stay open at the joints. The same pieces form the bestiary
//! plate, the fitted creature and the moving opponent on the Orrery.
use super::{Current, Painter, Play, frozen, mesh::*};
use bevy::prelude::*;
use first_light::{Data, Expedition, HZ, Phase, content::Form};
use std::f32::consts::TAU;

const Y: Vec3 = Vec3::Y;
const Z: Vec3 = Vec3::Z;
const SHADE: Tint = [22, 32, 60];
const HOLLOW: Tint = [10, 16, 34];
const BRONZE: Tint = [160, 82, 38];
const PLUME: Tint = [195, 49, 69];
const SOUL: Tint = [95, 244, 231];

fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

#[derive(Clone, Copy)]
enum Part {
    Base,
    Cuirass,
    Helm,
    Crest,
    Upper(bool),
    Lower(bool),
    Grip(bool),
    Minute,
}
use Part::*;

const PARTS: [Part; 11] = [
    Base,
    Cuirass,
    Helm,
    Crest,
    Upper(false),
    Lower(false),
    Grip(false),
    Upper(true),
    Lower(true),
    Grip(true),
    Minute,
];

#[derive(Component)]
pub(super) struct Joint {
    part: Part,
    rank: u8,
}

#[derive(Clone, Copy, Default)]
struct Swing {
    time: f32,
    wind: f32,
    hit: f32,
    sweep: bool,
    follow: f32,
}

fn ease(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}

impl Swing {
    fn battle(e: &Expedition, c: &Data, rank: u8) -> Self {
        let mut swing = Self {
            time: e.tick as f32 / HZ as f32,
            ..default()
        };
        if e.phase != Phase::Fight || !e.enemy_alive(rank) {
            return swing;
        }
        // The root motion is applied by arena::blow. Keep the hand on
        // the same impact tick, including the instant the turn changes.
        if let Some((_, at, heavy, _)) = e
            .enemy_blow
            .filter(|&(r, at, _, _)| r == rank && e.tick.saturating_sub(at) < 18)
        {
            let age = e.tick.saturating_sub(at) as f32;
            swing.hit = 1. - ease(age / 18.);
            swing.sweep = heavy;
            if heavy {
                // The root is already turning across the party at contact.
                // Let the sword pass the target only after the impact frame.
                swing.follow = ease(age / 6.) * swing.hit;
            }
        } else if rank == e.next_attacker() && e.attack_in <= 26 {
            let phase = 1. - e.attack_in as f32 / 26.;
            swing.hit = ease((phase - 0.59) / 0.41);
            swing.wind = ease(phase / 0.59) * (1. - swing.hit);
            swing.sweep = e.enemy_move(c).1;
        }
        swing
    }

    fn chest(self) -> Transform {
        let breath = (self.time * 2.55).sin();
        let yaw = 0.33
            + (if self.sweep { -0.62 } else { -0.21 }) * self.wind
            + (if self.sweep { -0.3 } else { 0.11 }) * self.hit
            + 0.47 * self.follow;
        Transform::from_xyz(0., 0.84 + 0.017 * breath, 0.015 * self.hit)
            .with_rotation(Quat::from_rotation_y(yaw) * Quat::from_rotation_x(0.08 * self.hit))
    }

    fn head(self) -> Transform {
        let sway = (self.time * 2.55 + 0.45).sin();
        let center = self
            .chest()
            .transform_point(v(0., 0.77 + 0.022 * sway, 0.046));
        Transform::from_translation(center).with_rotation(
            Quat::from_rotation_y(0.22 + sway * 0.054 - 0.16 * self.wind)
                * Quat::from_rotation_x(0.03 + self.hit * 0.11 - self.wind * 0.055),
        )
    }

    fn arm(self, shield: bool) -> (Vec3, Vec3, Transform) {
        let chest = self.chest();
        let side = if shield { 1. } else { -1. };
        let shoulder = chest.transform_point(v(0.43 * side, 0.59, 0.));
        let sway = (self.time * 2.55 + side).sin();
        let (hold, angle) =
            if shield {
                (
                    v(
                        0.72 - self.wind * 0.13,
                        0.27 + 0.14 * self.wind + 0.02 * sway,
                        0.37 - self.hit * 0.22,
                    ),
                    Quat::from_rotation_y(0.64 - 0.18 * self.wind) * Quat::from_rotation_x(-0.13),
                )
            } else {
                let heavy = if self.sweep { 1. } else { 0. };
                let coil = self.wind * heavy;
                let wrist = v(
                    -0.62 - self.wind * 0.10 + self.hit * 0.08 + self.follow * 0.18,
                    0.25 + 0.46 * self.wind + 0.095 * self.hit + 0.023 * sway + 0.10 * coil,
                    0.38 - self.wind * 0.24 + self.hit * 0.27 - 0.47 * coil,
                );
                let angle = Quat::from_rotation_y(
                    -0.92 * heavy * self.hit - 0.46 * coil + 1.69 * self.follow,
                ) * Quat::from_rotation_x(
                    0.48 - self.wind * 0.79 + self.hit * 0.77 - 0.33 * coil + 0.72 * self.follow,
                ) * Quat::from_rotation_z(0.105 + 0.43 * coil);
                (wrist, angle)
            };
        let hand = chest.mul_transform(Transform::from_translation(hold).with_rotation(angle));
        let span = hand.translation - shoulder;
        let pole = chest.rotation * v(0.52 * side, -0.70, -1.);
        let out = pole
            .reject_from_normalized(span.normalize())
            .normalize_or_zero();
        let elbow = shoulder
            + span * 0.5
            + out
                * (0.38_f32.powi(2) - 0.25 * span.length_squared())
                    .max(0.)
                    .sqrt();
        (shoulder, elbow, hand)
    }

    fn transform(self, part: Part) -> Transform {
        let limb = |a: Vec3, b: Vec3| Transform {
            translation: a,
            rotation: Quat::from_rotation_arc(Y, (b - a).normalize()),
            scale: v(1., a.distance(b), 1.),
        };
        match part {
            Base => Transform::IDENTITY,
            Cuirass => self.chest(),
            Helm => self.head(),
            Crest => {
                self.head()
                    .mul_transform(Transform::from_xyz(0., 0.535, -0.02).with_rotation(
                        Quat::from_rotation_x(0.09 * (self.time * 3.).sin() - 0.19 * self.hit),
                    ))
            }
            Upper(s) | Lower(s) | Grip(s) => {
                let (a, b, hand) = self.arm(s);
                match part {
                    Upper(_) => limb(a, b),
                    Lower(_) => limb(b, hand.translation),
                    _ => hand,
                }
            }
            Minute => {
                let fraction = self.time.fract();
                let dial = (self.time.floor() + ease(fraction * 7.)) * TAU / 12.;
                self.arm(true).2.mul_transform(
                    Transform::from_xyz(0., 0., 0.309)
                        .with_rotation(Quat::from_rotation_z(0.64 - dial - self.hit * TAU)),
                )
            }
        }
    }
}

/// Faceted elliptical sections preserve a narrow waist and broad shoulders.
/// Each change of metal, slope or trim has its own edge in the mesh.
fn plate(b: &mut Batch, p: Vec3, rows: &[(f32, f32, f32, Tint)]) {
    for pair in rows.windows(2) {
        let at = |row: usize, i: usize| {
            let (y, w, d, _) = pair[row];
            let (s, c) = (i as f32 * TAU / 10.).sin_cos();
            p + v(w * s, y, d * c)
        };
        for i in 0..10 {
            b.quad(at(0, i), at(0, i + 1), at(1, i + 1), at(1, i), pair[0].3);
        }
    }
}

fn base(b: &mut Batch, f: &Form) {
    for s in [-1., 1.] {
        let foot = v(s * 0.245, 0., -s * 0.116);
        plate(
            b,
            foot + Z * 0.063,
            &[
                (0., 0.15, 0.225, HOLLOW),
                (0.05, 0.16, 0.225, BRONZE),
                (0.077, 0.16, 0.226, f.tint),
                (0.17, 0.135, 0.17, SHADE),
                (0.19, 0.113, 0.13, INK),
            ],
        );
        plate(
            b,
            foot,
            &[
                (0.155, 0.109, 0.107, GOLD),
                (0.2, 0.12, 0.117, f.tint),
                (0.40, 0.162, 0.147, GOLD),
                (0.435, 0.167, 0.15, SHADE),
                (0.45, 0., 0., SHADE),
            ],
        );
        b.oval(
            foot + v(0., 0.446, 0.136),
            v(0.127, 0.126, 0.063),
            6,
            4,
            f.tint,
        );
        b.rotated(
            foot + v(0., 0.46, 0.194),
            Vec3::splat(0.074),
            Quat::from_rotation_z(0.78),
            f.accent,
        );
        b.along(foot + Y * 0.439, v(s * 0.161, 0.81, 0.), 0.176, SHADE);
        let hip = v(0.196 * s, 0.662, -0.038 * s);
        plate(
            b,
            hip,
            &[
                (-0.047, 0.219, 0.24, GOLD),
                (-0.005, 0.211, 0.232, f.tint),
                (0.135, 0.157, 0.183, SHADE),
                (0.15, 0., 0., SHADE),
            ],
        );
    }
    b.cone(Y * 0.772, 0.29, 0.248, 0.12, 10, BRONZE);
    b.cone(Y * 0.808, 0.29, 0.275, 0.039, 10, GOLD);
    b.rotated(
        v(0., 0.837, 0.297),
        v(0.14, 0.14, 0.053),
        Quat::from_rotation_z(0.78),
        f.accent,
    );
}

fn cuirass(m: &mut Model, f: &Form) {
    let b = &mut m.solid;
    let blue = f.tint;
    let edge = mix(blue, [195, 209, 253], 0.54);
    plate(
        b,
        Vec3::ZERO,
        &[
            (0.028, 0.246, 0.21, SHADE),
            (0.188, 0.298, 0.245, GOLD),
            (0.22, 0.311, 0.25, blue),
            (0.475, 0.426, 0.33, edge),
            (0.634, 0.33, 0.236, SHADE),
            (0.686, 0.22, 0.19, PLUME),
            (0.73, 0.253, 0.215, HOLLOW),
            (0.737, 0.01, 0.01, HOLLOW),
        ],
    );
    for s in [-1., 1.] {
        let shoulder = v(0.461 * s, 0.58, 0.);
        plate(
            b,
            shoulder,
            &[
                (-0.176, 0.251, 0.239, SHADE),
                (-0.058, 0.209, 0.22, BRONZE),
                (-0.044, 0.302, 0.278, GOLD),
                (0.005, 0.304, 0.278, blue),
                (0.134, 0.231, 0.228, edge),
                (0.21, 0.092, 0.118, f.accent),
                (0.222, 0., 0., GOLD),
            ],
        );
        b.oval(
            shoulder + v(0., 0.051, 0.244),
            Vec3::splat(0.044),
            7,
            4,
            f.accent,
        );
        b.along(v(0.308 * s, 0.56, 0.18), v(0., 0.414, 0.338), 0.051, GOLD);
        b.along(
            v(0.241 * s, 0.38, 0.212),
            v(0., 0.266, 0.282),
            0.017,
            BRONZE,
        );
    }
    let heart = v(0., 0.429, 0.345);
    b.rotated(
        heart,
        v(0.16, 0.16, 0.042),
        Quat::from_rotation_z(0.78),
        GOLD,
    );
    m.glow.rotated(
        heart + Z * 0.026,
        v(0.10, 0.10, 0.025),
        Quat::from_rotation_z(0.78),
        SOUL,
    );
    m.glow.oval(Y * 0.74, v(0.132, 0.073, 0.13), 8, 4, SOUL);
}

fn helm(m: &mut Model, f: &Form) {
    let b = &mut m.solid;
    let ridge = mix(f.tint, [200, 221, 255], 0.47);
    plate(
        b,
        Vec3::ZERO,
        &[
            (0., 0.188, 0.20, BRONZE),
            (0.035, 0.23, 0.246, f.tint),
            (0.185, 0.305, 0.29, HOLLOW),
            (0.34, 0.302, 0.30, GOLD),
            (0.376, 0.334, 0.326, f.tint),
            (0.481, 0.29, 0.269, ridge),
            (0.544, 0.19, 0.183, GOLD),
            (0.567, 0., 0., GOLD),
        ],
    );
    for s in [-1., 1.] {
        // The visor wraps round the temple, keeping both lit eyes visible
        // beneath the brow in the quarter view used by the card.
        let v = |x, y, z| Vec3::new(s * x, y, z);
        b.quad(
            v(0., 0.15, 0.355),
            v(0.274, 0.191, 0.169),
            v(0.277, 0.352, 0.187),
            v(0., 0.311, 0.366),
            HOLLOW,
        );
        m.glow.quad(
            v(0.035, 0.221, 0.35),
            v(0.215, 0.278, 0.229),
            v(0.246, 0.329, 0.209),
            v(0.035, 0.283, 0.355),
            SOUL,
        );
        b.quad(
            v(0., 0.298, 0.377),
            v(0.28, 0.34, 0.182),
            v(0.28, 0.387, 0.188),
            v(0., 0.354, 0.375),
            GOLD,
        );
        b.tri(
            v(0., 0.349, 0.374),
            v(0.234, 0.391, 0.223),
            v(0., 0.531, 0.192),
            ridge,
        );
        b.quad(
            v(0., 0.012, 0.268),
            v(0.253, 0.056, 0.174),
            v(0.267, 0.209, 0.18),
            v(0., 0.173, 0.372),
            f.tint,
        );
        b.along(v(0., 0.18, 0.37), v(0.27, 0.213, 0.18), 0.028, GOLD);
        b.along(v(0., 0.015, 0.272), v(0.252, 0.056, 0.174), 0.027, BRONZE);
        for i in 0..3 {
            let x = 0.047 + i as f32 * 0.05;
            b.along(
                v(x, 0.078, 0.322 - 0.40 * x),
                v(x, 0.151, 0.372 - 0.58 * x),
                0.015,
                SHADE,
            );
        }
        let ear = v(0.301, 0.275, 0.);
        b.oval(ear, Vec3::new(0.047, 0.12, 0.12), 8, 5, BRONZE);
        b.oval(
            ear + v(0.026, 0., 0.),
            Vec3::new(0.043, 0.089, 0.089),
            8,
            5,
            GOLD,
        );
        let horn = v(0.425, 0.55, -0.132);
        b.tri(
            ear + v(0.019, 0., 0.09),
            ear + v(0.011, 0.104, -0.026),
            horn,
            GOLD,
        );
        b.tri(
            ear + v(0.011, 0.104, -0.026),
            ear + v(-0.06, 0.12, -0.11),
            horn,
            f.accent,
        );
    }
    b.along(v(0., 0.341, 0.37), v(0., 0.56, 0.163), 0.036, GOLD);
    b.rotated(
        v(0., 0.354, 0.385),
        v(0.084, 0.084, 0.043),
        Quat::from_rotation_z(0.78),
        f.accent,
    );
}

fn crest(b: &mut Batch) {
    b.cone(Vec3::ZERO, 0.104, 0.07, 0.118, 8, GOLD);
    // A cockade of lacquered red vanes breaks up the hard metal silhouette.
    let spine = [
        (0., 0.09, 0.046),
        (-0.116, 0.198, 0.084),
        (-0.322, 0.2, 0.097),
        (-0.502, 0.097, 0.092),
        (-0.614, -0.071, 0.064),
        (-0.704, -0.131, 0.001),
    ];
    for p in spine.windows(2) {
        let at = |i: usize, x: f32, y: f32| {
            let (z, height, r) = p[i];
            v(x * r * 0.84, height + y * r, z)
        };
        for s in [-1., 1.] {
            b.quad(
                at(0, s, 0.),
                at(1, s, 0.),
                at(1, 0., 1.),
                at(0, 0., 1.),
                [248, 87, 80],
            );
            b.quad(
                at(0, s, 0.),
                at(1, s, 0.),
                at(1, 0., -1.),
                at(0, 0., -1.),
                PLUME,
            );
        }
    }
}

fn shield(b: &mut Batch, f: &Form) {
    let point = |i: usize, r: f32, z: f32| {
        let (x, y) = (i as f32 * TAU / 24.).sin_cos();
        v(x * r, y * r, z)
    };
    for i in 0..24 {
        let rim = |a, z, c, d, b: &mut Batch, tint| {
            b.quad(
                point(i, a, z),
                point(i + 1, a, z),
                point(i + 1, c, d),
                point(i, c, d),
                tint,
            );
        };
        b.tri(
            Z * 0.112,
            point(i, 0.376, 0.15),
            point(i + 1, 0.376, 0.15),
            BRONZE,
        );
        rim(0.376, 0.15, 0.404, 0.204, b, BRONZE);
        rim(
            0.404,
            0.204,
            0.368,
            0.25,
            b,
            if i % 3 == 0 { f.accent } else { GOLD },
        );
        rim(0.368, 0.25, 0.322, 0.262, b, f.tint);
        rim(0.322, 0.262, 0.301, 0.274, b, GOLD);
        b.tri(
            Z * 0.268,
            point(i, 0.301, 0.274),
            point(i + 1, 0.301, 0.274),
            SHADE,
        );
        if i % 2 == 0 {
            let cardinal = i % 6 == 0;
            b.along(
                point(i, if cardinal { 0.196 } else { 0.24 }, 0.277),
                point(i, 0.284, 0.277),
                if cardinal { 0.036 } else { 0.019 },
                f.accent,
            );
            if cardinal {
                b.rotated(
                    point(i, 0.368, 0.255),
                    v(0.108, 0.108, 0.049),
                    Quat::from_rotation_z(0.78),
                    GOLD,
                );
                b.rotated(
                    point(i, 0.368, 0.286),
                    v(0.052, 0.052, 0.025),
                    Quat::from_rotation_z(0.78),
                    SOUL,
                );
            }
        }
    }
    b.along(Z * 0.289, v(0.151, 0.093, 0.289), 0.045, GOLD);
}

/// The long hand doubles as a blade. The split tip and open lozenge
/// remain legible even while the short hand crosses the shield.
fn sword(m: &mut Model, f: &Form) {
    let b = &mut m.solid;
    b.cone(Y * -0.252, 0.044, 0.044, 0.421, 8, BRONZE);
    b.oval(Y * -0.263, Vec3::splat(0.076), 6, 4, GOLD);
    b.oval(Y * 0.172, Vec3::splat(0.093), 8, 4, GOLD);
    for s in [-1., 1.] {
        b.along(Y * 0.18, v(s * 0.213, 0.119, 0.), 0.054, GOLD);
        b.along(
            v(s * 0.213, 0.119, 0.),
            v(s * 0.253, 0.212, 0.),
            0.042,
            f.accent,
        );
        let edge = v(s * 0.091, 0.286, 0.);
        let neck = v(s * 0.044, 0.771, 0.);
        let spur = v(s * 0.133, 0.939, 0.);
        for face in [-1., 1.] {
            b.quad(
                edge,
                neck,
                v(0., 0.795, face * 0.037),
                v(0., 0.174, face * 0.052),
                if s * face > 0. { f.accent } else { GOLD },
            );
        }
        b.along(neck, spur, 0.046, GOLD);
        b.along(spur, Y * 1.198, 0.048, f.accent);
    }
    m.glow.oval(Y * 0.941, v(0.049, 0.088, 0.043), 6, 4, SOUL);
}

fn piece(part: Part, f: &Form) -> Model {
    let mut m = Model::default();
    let b = &mut m.solid;
    match part {
        Base => base(b, f),
        Cuirass => cuirass(&mut m, f),
        Helm => helm(&mut m, f),
        Crest => crest(b),
        Upper(_) => {
            b.cone(Y * 0.05, 0.105, 0.097, 0.89, 8, SHADE);
            b.cone(Y * 0.62, 0.115, 0.113, 0.105, 8, GOLD);
        }
        Lower(_) => {
            b.oval(Vec3::ZERO, v(0.12, 0.28, 0.12), 8, 4, BRONZE);
            b.cone(Y * 0.14, 0.177, 0.115, 0.69, 8, f.tint);
            for (y, r) in [(0.132, 0.18), (0.805, 0.128)] {
                b.cone(Y * y, r, r - 0.006, 0.094, 8, GOLD);
            }
        }
        Grip(guard) => {
            b.oval(Vec3::ZERO, v(0.13, 0.14, 0.135), 8, 5, SHADE);
            for i in [-1., 0., 1.] {
                b.block(v(0.056 * i, 0., 0.105), v(0.049, 0.15, 0.059), f.tint);
            }
            if guard {
                shield(b, f)
            } else {
                sword(&mut m, f)
            }
        }
        Minute => {
            b.along(Y * -0.091, Y * 0.21, 0.031, f.accent);
            m.glow
                .tri(v(-0.047, 0.173, 0.), Y * 0.268, v(0.047, 0.173, 0.), SOUL);
            b.oval(Vec3::ZERO, Vec3::splat(0.059), 8, 4, GOLD);
        }
    }
    m
}

pub(super) fn rest(f: &Form) -> Model {
    let mut model = Model::default();
    for part in PARTS {
        let part_model = piece(part, f);
        let tr = Swing::default().transform(part);
        model.solid.append(part_model.solid.posed(tr));
        model.glow.append(part_model.glow.posed(tr));
    }
    model
}

pub(super) fn raise(scene: &mut Painter, root: Entity, f: &Form, rank: u8) {
    for part in PARTS {
        let id = scene
            .cmd
            .spawn((
                ChildOf(root),
                Joint { part, rank },
                Swing::default().transform(part),
                Visibility::Inherited,
            ))
            .id();
        scene.creature(id, piece(part, f), true, rank);
    }
}

pub(super) fn pose(
    play: Res<Play>,
    current: Res<Current>,
    mut joints: Query<(&Joint, &mut Transform)>,
) {
    if joints.is_empty() || frozen(&play, &current) {
        return;
    }
    for (joint, mut tr) in &mut joints {
        let swing = if let Some(e) = &play.game.expedition {
            Swing::battle(e, &play.data, joint.rank)
        } else {
            Swing {
                time: play.real_time,
                ..default()
            }
        };
        *tr = swing.transform(joint.part);
    }
}

#[cfg(test)]
mod tests {
    use super::super::{arena, rig::Reach};
    use super::*;
    use first_light::scenario::Walk;

    #[test]
    fn the_hoursmith_alone_uses_the_clock_armor_and_keeps_both_boots_down() {
        let c = Data::bundled().unwrap();
        for (key, form) in &c.look.forms {
            assert_eq!(key == "dial", form.shape == "hoursmith");
        }
        assert_eq!(c.road.species["dial"].avatar, "dial");
        assert_eq!(c.road.species["chime"].avatar, "bell");
        assert_eq!(c.look.forms["chime"].shape, "bell");
        let mesh = super::super::actors::model(&c.look.forms["dial"]);
        assert!(!mesh.glow.empty());
        let mut lo = Vec3::splat(f32::MAX);
        let mut hi = Vec3::splat(f32::MIN);
        for &p in mesh.solid.p.iter().chain(&mesh.glow.p) {
            let x = Vec3::from_array(p);
            assert!(x.is_finite());
            lo = lo.min(x);
            hi = hi.max(x);
        }
        assert!(lo.y.abs() < 0.0001 && (2.2..2.7).contains(&hi.y));
        for side in [-1., 1.] {
            assert!(mesh.solid.p.iter().any(|p| p[1] == 0. && side * p[0] > 0.2));
        }
        let tris = (mesh.solid.p.len() + mesh.glow.p.len()) / 3;
        println!("Rest bounds {lo:.3} to {hi:.3}, {tris} triangles");
        assert!(tris < 6000);
    }

    #[test]
    fn attacks_follow_the_recorded_impact_and_joint_lengths() {
        let c = Data::bundled().unwrap();
        let mut walk = Walk::start(&c, 7);
        walk.opening().unwrap();
        let mut game = walk.stops.remove("moon-dial").unwrap();
        let bounds = Reach::measure(&rest(&c.look.forms["dial"]));
        let mut strikes = vec![];
        for _ in 0..300 {
            let t = game.expedition.as_ref().unwrap();
            assert_eq!(t.foe_key(&c), "dial");
            let swing = Swing::battle(t, &c, 0);
            if swing.hit == 1. {
                let (_, at, heavy, target) = t.enemy_blow.unwrap();
                assert_eq!(at, t.tick);
                assert_eq!(heavy, swing.sweep);
                let (foot, yaw, scale) = arena::hostile(t, 0, t.landmark(&c, t.step).is_some());
                let motion = arena::blow(t, &c, 0, foot, bounds.radius(scale * 1.04));
                let world = motion.rotation * Quat::from_rotation_y(yaw);
                let blade = world * swing.transform(Grip(false)).rotation * Y;
                let slot = t.party.iter().find(|a| a.actor == target).unwrap().slot;
                let aim = (arena::lane(t, slot as usize) - foot).normalize();
                assert!(blade.dot(aim) > 0.5, "sword {blade} points away from {aim}");
                strikes.push(swing.sweep);
            }
            for side in [false, true] {
                let upper = swing.transform(Upper(side));
                let lower = swing.transform(Lower(side));
                let hand = swing.transform(Grip(side));
                assert!(upper.transform_point(Y).distance(lower.translation) < 0.0001);
                assert!(lower.transform_point(Y).distance(hand.translation) < 0.0001);
                for bone in [upper, lower] {
                    assert!((bone.scale.y - 0.38).abs() < 0.0001);
                }
                if side {
                    let pin = hand.transform_point(Z * 0.309);
                    assert!(pin.distance(swing.transform(Minute).translation) < 0.0001);
                }
            }
            if strikes.len() == 2 && swing.hit == 0. {
                break;
            }
            game.advance(&c, 1).unwrap();
        }
        assert_eq!(strikes, [false, true]);
    }
}
