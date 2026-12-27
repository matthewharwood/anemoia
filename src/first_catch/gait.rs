//! Unscripted counterpart of web/src/encounter/traveller.ts. A foot stays at
//! its last world contact until toe-off. Looking around can turn the hips
//! without twisting the planted ankle. The guided take keeps its authored IK.
use super::{Take, View};
use bevy::prelude::*;
use std::f32::consts::{PI, TAU};

fn turn(from: f32, to: f32) -> f32 {
    (to - from).sin().atan2((to - from).cos())
}
fn front(yaw: f32) -> Vec2 {
    Vec2::new(yaw.sin(), -yaw.cos())
}
fn side(i: usize) -> f32 {
    if i == 0 { -1. } else { 1. }
}
fn stance(origin: Vec2, forward: Vec2, s: f32) -> Vec2 {
    origin + forward.perp() * (s * 0.103) + forward * (0.161 + s * 0.009)
}
#[derive(Default, Clone, Copy)]
struct Sole {
    at: Vec2,
    height: f32,
    yaw: f32,
    tilt: f32,
    bank: f32,
    lift: f32,
    flex: f32,
}
impl Sole {
    fn plant(t: &Take, at: Vec2, yaw: f32) -> Self {
        let f = front(yaw);
        let heel = t.ground(at - f * 0.033);
        let ball = t.ground(at + f * 0.132);
        let side = f.perp() * 0.037;
        let bank = ((t.ground(at + side) - t.ground(at - side)) / 0.074).clamp(-0.15, 0.15);
        let tilt = (ball - heel).atan2(0.165).clamp(-0.223, 0.223);
        let height = t
            .ground(at)
            .max(heel + 0.030 * tilt)
            .max(ball - 0.136 * tilt)
            + 0.007;
        Self {
            at,
            height,
            yaw,
            tilt,
            bank,
            ..default()
        }
    }
}
struct Step {
    i: usize,
    start: Sole,
    end: Sole,
    age: f32,
    duration: f32,
}
impl Step {
    fn pose(&self, speed: f32) -> Sole {
        if self.age >= self.duration {
            return self.end;
        }
        let u = self.age / self.duration;
        let v = u * u * (3. - 2. * u);
        let arch = (PI * u).sin().max(0.);
        let (a, b) = (self.start, self.end);
        let lift =
            arch.powf(1.52) * (0.03 + 0.039 * speed.min(1.) + (a.height - b.height).abs() * 0.31);
        Sole {
            at: a.at.lerp(b.at, v),
            height: a.height.lerp(b.height, v) + lift,
            yaw: a.yaw + turn(a.yaw, b.yaw) * v,
            tilt: a.tilt.lerp(b.tilt, v) - 0.224 * (TAU * u).sin() * arch,
            bank: a.bank.lerp(b.bank, v) + side(self.i) * 0.062 * arch,
            lift,
            flex: 0.231 * arch * (1. - v),
        }
    }
}

#[derive(Default)]
pub(super) struct Gait {
    last: Option<Vec2>,
    velocity: Vec2,
    heading: f32,
    ground: f32,
    swing: f32,
    step: Option<Step>,
    feet: [Sole; 2],
    skeleton: Option<Skeleton>,
}
impl Gait {
    pub fn update(&mut self, t: &Take, view: &View, dt: f32) {
        let at = view.position.xz();
        let yaw = view.forward.x.atan2(-view.forward.z);
        if self
            .last
            .is_none_or(|old| old.distance_squared(at) > 1.25 * 1.25)
        {
            self.skeleton.get_or_insert_with(|| Skeleton::read(t));
            self.velocity = Vec2::ZERO;
            self.heading = yaw;
            self.feet = [0, 1].map(|i| {
                Sole::plant(
                    t,
                    stance(at, front(self.heading), side(i)),
                    self.heading + side(i) * 0.081,
                )
            });
            self.ground = (self.feet[0].height + self.feet[1].height) * 0.5;
            self.step = None;
            self.swing = 0.;
            self.last = Some(at);
            return;
        }
        if dt <= 0. {
            return;
        }
        let damp = |hz: f32| 1. - (-dt * hz).exp();
        let old = self.last.replace(at).unwrap();
        self.velocity = self.velocity.lerp((at - old) / dt, damp(18.));
        let speed = self.velocity.length();
        self.heading += turn(self.heading, yaw).clamp(-4.2 * dt, 4.2 * dt);
        let f = front(self.heading);
        let desired = [0, 1].map(|i| stance(at, f, side(i)));
        if self.step.is_none() {
            let need = [0, 1].map(|i| {
                self.feet[i].at.distance(desired[i])
                    + 0.128 * turn(self.feet[i].yaw, self.heading + side(i) * 0.087).abs()
            });
            let i = usize::from(need[1] > need[0]);
            if need[i] > 0.028 + 0.121 * speed.min(1.15) {
                let span = (0.565 - speed * 0.179).clamp(0.194, 0.492);
                let lead = (span * 0.897).min(0.254 / speed.max(0.01));
                self.step = Some(Step {
                    i,
                    start: self.feet[i],
                    end: Sole::plant(
                        t,
                        desired[i] + lead * self.velocity,
                        self.heading + side(i) * 0.081,
                    ),
                    age: 0.,
                    duration: if speed < 0.1 { 0.372 } else { span },
                })
            }
        }
        if let Some(s) = &mut self.step {
            s.age += dt;
            self.feet[s.i] = s.pose(speed);
            if s.age >= s.duration {
                self.step = None;
            }
        }
        // Only pull a contact in if a reversal would overextend a leg.
        for (foot, goal) in self.feet.iter_mut().zip(desired) {
            if foot.at.distance_squared(goal) > 0.379 * 0.379 {
                foot.at = goal + (foot.at - goal).clamp_length_max(0.379);
                if foot.lift == 0. {
                    *foot = Sole::plant(t, foot.at, foot.yaw);
                }
            }
        }
        let [a, b] = self.feet;
        self.ground = self
            .ground
            .lerp((a.height + b.height - a.lift - b.lift) * 0.5, damp(13.));
        self.swing = self
            .swing
            .lerp(((a.at - b.at).dot(f) * 2.42).clamp(-1., 1.), damp(13.));
    }
}

// Offsets are measured directly from the exported armature, in metres.
// Do not retune the solver when an artist adjusts a shin in Blender.
struct Skeleton {
    waist: Vec3,
    thighs: [Vec3; 2],
    upper: [Vec3; 2],
    lower: [Vec3; 2],
}
impl Skeleton {
    fn read(t: &Take) -> Self {
        let joint = |key: &str| {
            let i = t
                .tracks
                .iter()
                .position(|c| c.id == "Walker" && c.key == key)
                .expect("missing Walker joint");
            t.pose(i, 3.9).0.translation
        };
        Self {
            waist: joint("Waist"),
            thighs: [joint("ThighL"), joint("ThighR")],
            upper: [joint("ShinL"), joint("ShinR")],
            lower: [joint("FootL"), joint("FootR")],
        }
    }
}
struct Leg {
    thigh: Quat,
    shin: Quat,
    ankle: Quat,
    flex: f32,
    hem: Vec2,
    sway: f32,
}
pub(super) struct Body {
    root: Transform,
    waist: f32,
    legs: [Leg; 2],
}
impl Gait {
    pub fn solve(&self, age: f32) -> Option<Body> {
        let rig = self.skeleton.as_ref()?;
        let at = self.last?;
        let root = Transform::from_xyz(at.x, self.ground, at.y)
            .with_rotation(Quat::from_rotation_y(-self.heading));
        let mut waist = 0.883 + 0.004 * (age * 1.71).cos();
        let anchors = [0, 1].map(|i| {
            let toe = self.feet[i];
            let target = root.rotation.inverse()
                * (Vec3::new(toe.at.x, toe.height + 0.074, toe.at.y) - root.translation);
            let rest = rig.waist.with_y(0.) + rig.thighs[i];
            let r = rig.upper[i].length() + rig.lower[i].length() - 0.002;
            let reach = (r * r - rest.xz().distance_squared(target.xz()))
                .max(0.1)
                .sqrt();
            waist = waist.min(target.y - rest.y + reach);
            target - rest
        });
        let legs = [0, 1].map(|i| {
            let sole = self.feet[i];
            let upper = rig.upper[i];
            let lower = rig.lower[i];
            let delta = anchors[i] - Vec3::Y * waist;
            let d = delta
                .length()
                .clamp(0.0001, upper.length() + lower.length() - 0.0001);
            let axis = delta.normalize_or_zero();
            let pole = Vec3::new(side(i) * 0.084, 0., -1.)
                .reject_from_normalized(axis)
                .normalize_or_zero();
            let along = (upper.length_squared() - lower.length_squared() + d * d) / (2. * d);
            let high =
                axis * along + pole * (upper.length_squared() - along * along).max(0.).sqrt();
            let low = axis * d - high;
            let thigh = Quat::from_rotation_arc(upper.normalize(), high.normalize());
            let calf = Quat::from_rotation_arc(lower.normalize(), low.normalize());
            let foot =
                Quat::from_euler(EulerRot::YXZ, self.heading - sole.yaw, sole.tilt, sole.bank);
            let knee_z = rig.waist.z + rig.thighs[i].z + high.z;
            let sway = self.swing * side(i);
            Leg {
                thigh,
                shin: thigh.inverse() * calf,
                ankle: calf.inverse() * foot,
                flex: sole.flex,
                hem: Vec2::new(
                    -0.254 + 0.14 * sole.lift + 0.015 * sway.max(0.) + 0.003 * (2.17 * age).sin(),
                    -0.007 + ((knee_z + 0.035) * 0.223).min(0.057) + 0.005 * (2.42 * age).sin(),
                ),
                sway,
            }
        });
        Some(Body { root, waist, legs })
    }
}
impl Body {
    pub fn apply(&self, key: &str, pose: &mut Transform) {
        let leg = &self.legs[usize::from(key.ends_with('R'))];
        match key {
            "@" => *pose = self.root,
            "Waist" => pose.translation.y = self.waist,
            "ThighL" | "ThighR" => pose.rotation = leg.thigh,
            "ShinL" | "ShinR" => pose.rotation = leg.shin,
            "FootL" | "FootR" => pose.rotation = leg.ankle,
            "ToeL" | "ToeR" => pose.rotation = Quat::from_rotation_x(leg.flex),
            "HemL" | "HemR" => {
                pose.translation.y = leg.hem.x;
                pose.translation.z = leg.hem.y;
                pose.rotation = Quat::from_rotation_x(-0.045 * leg.sway)
                    * Quat::from_rotation_z(0.028 * leg.sway);
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn knees_aim_at_their_own_ankles_during_a_turn() {
        let t = Take::load().unwrap();
        let mut gait = Gait::default();
        let mut v = View::default();
        let mut planted = 0;
        let mut stride = [0.; 2];
        let mut worst = 0f32;
        for frame in 0..1140 {
            let age = frame as f32 / 120.;
            let u = (age - 0.7).clamp(0., 4.1);
            let p = Vec2::new((u * 1.33).sin() * 0.48, -1.14 * u);
            v.orient(
                Vec3::new(p.x, 1.32 + t.ground(p), p.y),
                (age - 4.6).clamp(0., 1.) * 2.8,
                -1.54,
            );
            let old = gait.feet;
            gait.update(&t, &v, 1. / 120.);
            let body = gait.solve(age).unwrap();
            let rig = gait.skeleton.as_ref().unwrap();
            for (i, leg) in body.legs.iter().enumerate() {
                let sole = gait.feet[i];
                let hip = rig.waist.with_y(body.waist) + rig.thighs[i];
                let calf = leg.thigh * leg.shin;
                let ankle = body
                    .root
                    .transform_point(hip + leg.thigh * rig.upper[i] + calf * rig.lower[i]);
                let target = Vec3::new(sole.at.x, sole.height + 0.074, sole.at.y);
                worst = worst.max(ankle.distance(target));
                assert!(ankle.is_finite() && leg.ankle.is_normalized());
                if frame > 0 && old[i].at == sole.at && sole.lift == 0. {
                    planted += 1;
                }
                if sole.lift > stride[i] {
                    stride[i] = sole.lift;
                }
                if frame > 884 {
                    assert!(sole.lift == 0.);
                    assert!((sole.height - t.ground(sole.at)).abs() < 0.037);
                }
            }
        }
        assert!(worst < 0.001, "joint error {worst}m");
        assert!(planted > 1000 && stride.iter().all(|v| *v > 0.061));
    }
}
