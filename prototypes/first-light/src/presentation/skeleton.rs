//! The Cairn keeper climbs through its own patch of road. One local rig
//! serves live combat, frozen inspection and equipped companions. Its only
//! clock is the recorded position along the trail (including pause/reload).
use super::{Current, Painter, Play, frozen, land::wood, mesh::*};
use bevy::prelude::*;
use first_light::{ArrivalSide, content::Form};
use std::f32::consts::{PI, TAU};
const X: Vec3 = Vec3::X;
const Y: Vec3 = Vec3::Y;
const Z: Vec3 = Vec3::Z;

#[derive(Component, Clone, Copy)]
pub(super) enum Part {
    Mouth,
    Clod(u8),
    Skull,
    Ribcage,
    Hips,
    Upper(f32),
    Lower(f32),
    Hand(f32),
    Thigh(f32),
    Shin(f32),
    Foot(f32),
}
use Part::*;

fn bones() -> impl Iterator<Item = Part> {
    [Skull, Ribcage, Hips].into_iter().chain(
        [-1., 1.]
            .into_iter()
            .flat_map(|s| [Upper(s), Lower(s), Hand(s), Thigh(s), Shin(s), Foot(s)]),
    )
}

fn ease(t: f32, a: f32, b: f32) -> f32 {
    let k = ((t - a) / (b - a)).clamp(0., 1.);
    k * k * (3. - 2. * k)
}
fn span(from: Vec3, to: Vec3) -> Transform {
    let d = to - from;
    Transform {
        translation: from,
        rotation: Quat::from_rotation_arc(Y, d.normalize()),
        scale: Vec3::new(1., d.length(), 1.),
    }
}
/// Joint of two equal-length bones, kept on the same side of the bend
/// plane. A hand or foot is pinned at the end of the chain during a pull.
fn joint(a: Vec3, b: Vec3, length: f32, pole: Vec3) -> Vec3 {
    let d = b - a;
    let out = pole
        .reject_from_normalized(d.normalize())
        .normalize_or_zero();
    a + d * 0.5 + out * (length * length - 0.25 * d.length_squared()).max(0.).sqrt()
}

struct Rig {
    age: f32, // 0 underground .. 1 combat
    near: f32,
    chest: Vec3,
    tilt: Quat,
    hips: Vec3,
    open: f32,
}
impl Rig {
    fn at(age: f32, near: f32) -> Self {
        // The first hand rakes toward the lens. The skull follows through
        // the cavity and the trailing knee tucks before the final push.
        let reach = ease(age, 0.01, 0.19);
        let rake = ease(age, 0.22, 0.4);
        let lift = ease(age, 0.34, 0.60);
        let crawl = ease(age, 0.52, 0.80);
        let stand = ease(age, 0.74, 0.985);
        let tilt = Quat::from_rotation_x(1.24 - 0.22 * rake - 0.86 * stand);
        let chest = Vec3::new(
            0.095 * near * (rake - crawl),
            -1.12 + 0.51 * reach + 1.10 * lift + 0.23 * crawl + 0.59 * stand,
            -0.21 + 0.28 * rake + 0.38 * crawl - 0.42 * stand,
        );
        let hips = chest - tilt * Y * 0.53;
        let open = (0.18 * reach + 0.82 * rake) * (1. - ease(age, 0.84, 1.));
        Self {
            age,
            near,
            chest,
            tilt,
            hips,
            open,
        }
    }
    fn arm(&self, s: f32) -> (Vec3, Vec3, Vec3, Quat) {
        let f = self.age;
        let shoulder = self.chest + self.tilt * Y * 0.13 + X * (0.30 * s);
        let plant = ease(f, 0.21, 0.40);
        let rise = ease(f, 0.69, 0.93);
        let ready = Vec3::new(0.46 * s, 0.95, 0.42);
        let (w, angle) = if s == self.near {
            let up = ease(f, 0.01, 0.185);
            let a = Vec3::new(0.195 * s, -0.53 + up * 0.998, 0.075);
            let b = Vec3::new(0.61 * s, 0.105, 0.69);
            (
                a.lerp(b, plant).lerp(ready, rise),
                1.51 * plant - 0.28 * rise,
            )
        } else {
            let before = Vec3::new(0.19 * s, -0.70, 0.);
            let pull = ease(f, 0.34, 0.49);
            let crawl = ease(f, 0.49, 0.68);
            (
                before
                    .lerp(Vec3::new(0.38 * s, 0.37, 0.4), pull)
                    .lerp(Vec3::new(0.39 * s, 0.09, 0.99), crawl)
                    .lerp(ready, ease(f, 0.72, 0.94)),
                0.7 + 0.8 * crawl - 0.43 * rise,
            )
        };
        let elbow = joint(shoulder, w, 0.5, Vec3::new(s, -0.6, -0.54));
        (
            shoulder,
            elbow,
            w,
            Quat::from_rotation_x(angle)
                * Quat::from_rotation_y(if s == self.near { 0.48 * s } else { 0. }),
        )
    }
    fn leg(&self, s: f32) -> (Vec3, Vec3, Vec3) {
        let hip = self.hips + X * (s * 0.145);
        let f = self.age;
        let delay = if s == self.near { 0. } else { 0.09 };
        let fold = ease(f, 0.54 + delay, 0.78 + delay);
        let push = ease(f, 0.79, 0.98);
        let foot = (hip - Vec3::new(0., 0.52, 0.48))
            .lerp(Vec3::new(0.24 * s, 0.1, -0.12), fold)
            .lerp(Vec3::new(0.22 * s, 0.095, -0.1 * s), push);
        let knee = joint(hip, foot, 0.39, Vec3::new(0.42 * s, -0.12, 1.));
        (hip, knee, foot)
    }
    fn world(&self, part: Part) -> Transform {
        match part {
            Mouth => {
                // Begin at the wrist's intersection with the ground. The
                // near edge stays under the pulling hand as the soil parts.
                let k = 1. - ease(self.age, 0.20, 0.42);
                Transform::from_xyz(self.near * 0.234 * k, 0.067, -0.09 + 0.176 * k)
                    .with_scale(Vec3::new(self.open, 1., self.open))
            }
            Clod(i) => {
                let theta = f32::from(i) * TAU / 11.;
                let k = ease(
                    self.age,
                    0.21 + 0.008 * f32::from(i),
                    0.53 + 0.014 * f32::from(i),
                );
                let scale = (PI * k).sin().max(0.);
                let radius = 0.27 + 0.93 * k;
                Transform::from_xyz(
                    radius * theta.sin(),
                    0.05 + (0.31 + 0.27 * theta.cos().abs()) * scale,
                    radius * theta.cos() - 0.11,
                )
                .with_rotation(Quat::from_rotation_x(k * 8. + theta))
                .with_scale(Vec3::splat(scale))
            }
            Ribcage => Transform::from_translation(self.chest).with_rotation(self.tilt),
            Hips => Transform::from_translation(self.hips).with_rotation(self.tilt),
            Skull => {
                let nod = 0.32 * (ease(self.age, 0.47, 0.62) - ease(self.age, 0.63, 0.85));
                Transform::from_translation(self.chest + self.tilt * Y * 0.45).with_rotation(
                    Quat::from_rotation_x(0.09 - nod) * Quat::from_rotation_y(self.near * 0.17),
                )
            }
            Upper(s) | Lower(s) | Hand(s) => {
                let (a, b, c, q) = self.arm(s);
                match part {
                    Upper(_) => span(a, b),
                    Lower(_) => span(b, c),
                    _ => Transform::from_translation(c).with_rotation(q),
                }
            }
            Thigh(s) | Shin(s) | Foot(s) => {
                let (a, b, c) = self.leg(s);
                match part {
                    Thigh(_) => span(a, b),
                    Shin(_) => span(b, c),
                    _ => Transform::from_translation(c),
                }
            }
        }
    }
}
fn shape(part: Part, f: &Form) -> Model {
    let mut model = Model::default();
    let b = &mut model.solid;
    let v = Vec3::new;
    let bone = f.tint;
    let eye = f.accent;
    let soot = [27, 19, 42];
    let scarf = [188, 54, 48];
    match part {
        Mouth => {
            // A broken, earthen lip over the road plane. Dark concentric
            // terraces read as a shaft, not the gold travel ring.
            b.cone(Vec3::ZERO, 0.92, 0.94, 0.018, 16, [78, 42, 40]);
            b.cone(Y * 0.02, 0.79, 0.8, 0.008, 16, soot);
            b.cone(Y * 0.03, 0.57, 0.58, 0.004, 16, [9, 9, 24]);
            for j in 0..13 {
                let a = TAU * j as f32 / 13.;
                let at = Vec3::new(0.89 * a.sin(), 0.036, 0.89 * a.cos());
                b.oval(
                    at,
                    v(0.18, 0.075 + a.cos() * 0.024, 0.14),
                    6,
                    3,
                    if j % 2 == 0 {
                        [108, 67, 47]
                    } else {
                        [153, 90, 45]
                    },
                );
            }
        }
        Clod(i) => b.block(
            Vec3::ZERO,
            v(0.145, 0.12, 0.10),
            if i % 2 == 0 { WOOD } else { [204, 128, 57] },
        ),
        Skull => {
            b.oval(Y * 0.055, v(0.385, 0.342, 0.349), 13, 9, bone);
            b.oval(Z * 0.08 - Y * 0.07, v(0.341, 0.144, 0.267), 11, 5, bone);
            b.block(v(0., -0.187, 0.155), v(0.42, 0.128, 0.24), soot);
            for i in -2..=2 {
                b.block(
                    v(i as f32 * 0.082, -0.18, 0.271),
                    v(0.067, 0.087, 0.104),
                    bone,
                );
            }
            for s in [-1., 1.] {
                let at = v(s * 0.156, 0.058, 0.282);
                b.orb(at, v(0.132, 0.125, 0.089), soot);
                model.glow.orb(at + Z * 0.086, v(0.043, 0.052, 0.032), eye);
                b.orb(v(0.03 * s, -0.075, 0.346), v(0.027, 0.039, 0.018), soot);
                b.orb(v(0.352 * s, -0.049, 0.02), Vec3::splat(0.051), GOLD);
            }
            b.cone(Y * 0.248, 0.327, 0.271, 0.07, 13, scarf);
            b.cone(Y * 0.319, 0.275, 0.122, 0.081, 13, [140, 44, 48]);
            b.orb(v(0., 0.276, 0.298), v(0.074, 0.072, 0.028), GOLD);
        }
        Ribcage => {
            b.along(-Y * 0.54, Y * 0.30, 0.10, bone);
            b.along(-X * 0.32 + Y * 0.13, X * 0.32 + Y * 0.13, 0.088, bone);
            for i in 0..3 {
                let y = 0.068 - 0.129 * i as f32;
                let r = 0.26 - 0.024 * i as f32;
                for s in [-1., 1.] {
                    b.along(Y * y, v(s * r, y, 0.), 0.068, bone);
                    b.along(
                        v(s * r, y, 0.),
                        v(s * 0.73 * r, y - 0.027, 0.153),
                        0.064,
                        bone,
                    );
                    b.along(
                        v(s * 0.73 * r, y - 0.027, 0.153),
                        v(0., y - 0.045, 0.19),
                        0.073,
                        bone,
                    );
                }
            }
            b.along(v(0., 0.12, 0.192), v(0., -0.27, 0.192), 0.08, bone);
            b.oval(Y * 0.177, v(0.283, 0.096, 0.213), 10, 5, scarf);
            b.along(v(-0.08, 0.19, -0.12), v(-0.29, 0.09, -0.54), 0.13, scarf);
            model.glow.orb(v(0., 0.075, 0.221), Vec3::splat(0.059), eye);
        }
        Hips => {
            b.orb(Vec3::ZERO, v(0.236, 0.11, 0.14), bone);
            b.cone(Y * 0.035, 0.231, 0.219, 0.09, 10, WOOD);
            b.block(v(0., 0.08, 0.20), v(0.107, 0.09, 0.042), GOLD);
        }
        Thigh(_) | Upper(_) | Lower(_) | Shin(_) => {
            b.orb(Vec3::ZERO, Vec3::splat(0.085), bone);
            b.orb(Y, Vec3::splat(0.075), bone);
            if matches!(part, Lower(_) | Shin(_)) {
                for s in [-1., 1.] {
                    b.along(X * s * 0.04, Y + X * s * 0.025, 0.049, bone);
                }
                b.cone(Y * 0.69, 0.084, 0.08, 0.15, 8, GOLD);
                if matches!(part, Lower(_)) {
                    model.glow.cone(Y * 0.734, 0.085, 0.085, 0.061, 8, eye);
                }
            } else {
                b.cone(Vec3::ZERO, 0.073, 0.052, 1., 7, bone);
            }
        }
        Hand(s) => {
            b.orb(Y * 0.112, v(0.131, 0.145, 0.08), bone);
            model
                .glow
                .orb(v(0., 0.126, 0.081), v(0.04, 0.053, 0.02), eye);
            for i in -1..=2 {
                let j = i as f32 - 0.5;
                let tip = v(j * 0.13, 0.456 - j.abs() * 0.049, 0.046);
                b.along(v(j * 0.060, 0.17, 0.), tip, 0.054, bone);
                b.along(tip, tip + v(0., 0.02, 0.085), 0.048, bone);
            }
            b.along(Y * 0.088, v(-s * 0.223, 0.185, 0.079), 0.067, bone);
        }
        Foot(_) => {
            b.orb(v(0., 0., 0.078), v(0.125, 0.085, 0.185), bone);
            for i in -1..=1 {
                b.block(
                    v(i as f32 * 0.078, -0.024, 0.23),
                    v(0.067, 0.068, 0.14),
                    bone,
                );
            }
        }
    }
    model
}

pub(super) fn rest(f: &Form) -> Model {
    let mut m = Model::default();
    let rig = Rig::at(1., -1.);
    for part in bones() {
        let piece = shape(part, f);
        let tr = rig.world(part);
        m.solid.append(piece.solid.posed(tr));
        m.glow.append(piece.glow.posed(tr));
    }
    m
}
pub(super) fn raise(scene: &mut Painter, root: Entity, f: &Form) {
    for part in bones().chain([Mouth]).chain((0..11).map(Clod)) {
        let id = scene
            .cmd
            .spawn((
                ChildOf(root),
                part,
                Transform::default(),
                Visibility::Hidden,
            ))
            .id();
        scene.creature(id, shape(part, f), !matches!(part, Mouth | Clod(_)), 0);
    }
}
pub(super) fn pose(
    play: Res<Play>,
    current: Res<Current>,
    mut parts: Query<(&Part, &mut Transform, &mut Visibility)>,
) {
    if parts.is_empty() || frozen(&play, &current) {
        return;
    }
    let Some(t) = play.game.expedition.as_ref() else {
        return;
    };
    let age = if wood::progress(t).is_some() {
        t.breaking_ground().unwrap_or(0.)
    } else {
        1.
    };
    let rig = Rig::at(
        age,
        if t.approach() == ArrivalSide::Left {
            -1.
        } else {
            1.
        },
    );
    for (&part, mut tr, mut vis) in &mut parts {
        let next = rig.world(part);
        let on = age > 0. && next.scale.min_element() > 0.005;
        *vis = if on {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        if on {
            *tr = next;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_hand_leads_the_breach_and_every_segment_meets_at_its_joint() {
        for side in [-1., 1.] {
            let first = Rig::at(0.18, side);
            let dig = Rig::at(0.4, side);
            let pull = Rig::at(0.62, side);
            let up = Rig::at(1., side);
            let hand = first.world(Hand(side)).translation;
            assert!(hand.y > 0.43 && first.world(Skull).translation.y < -0.4);
            let wrist = Vec3::new(hand.x, 0.06, hand.z);
            assert!(wrist.distance(first.world(Mouth).translation) < first.open);
            assert!(first.open < 0.2 && dig.open > 0.99 && dig.chest.y < 0.);
            assert!(pull.chest.y > 0.4 && pull.hips.y < 0.32 && pull.open > 0.99);
            assert!(up.open == 0. && up.hips.y > 0.72);
            println!(
                "side={side} hand={hand:.3}, opening {:.3}->{:.3}, crawl hips y {:.3}, up {:.3}",
                first.open, dig.open, pull.hips.y, up.hips.y
            );
            for i in 0..=300 {
                let now = Rig::at(i as f32 / 300., side);
                for s in [-1., 1.] {
                    for (a, b) in [
                        (Upper(s), Lower(s)),
                        (Lower(s), Hand(s)),
                        (Thigh(s), Shin(s)),
                        (Shin(s), Foot(s)),
                    ] {
                        let bone = now.world(a);
                        let dist = bone.transform_point(Y).distance(now.world(b).translation);
                        assert!(
                            dist < 0.0001 && bone.scale.y < 0.65,
                            "age {i}: {dist}, {}",
                            bone.scale.y
                        );
                    }
                }
            }
        }
    }
}
