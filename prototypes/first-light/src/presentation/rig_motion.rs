//! Model-independent pose controls, in metres and seconds. The adapter feeds
//! root samples and targets, and supplies the skeleton's rest measurements.
use bevy::prelude::*;
use std::f32::consts::{PI, TAU};

#[derive(Clone, Copy)]
pub(super) struct Bind {
    // The positive-X limb is mirrored to get the other side.
    pub hip: Vec3,
    pub ankle: Vec3,
    pub shoulder: Vec3,
    pub palm: Vec3,
    pub waist: Vec3,
    pub neck: Vec3,
    pub cape: Vec3,
    pub plume: Vec3,
    pub leg: Vec2,
    pub arm: Vec2,
}

pub(super) fn smooth(t: f32) -> f32 {
    let f = t.clamp(0., 1.);
    f * f * (3. - 2. * f)
}

/// Blend the root or a handle to a target. The caller supplies its eased
/// window so the same correction works for approach and release.
pub(super) fn warp(from: Transform, to: Transform, weight: f32) -> Transform {
    let f = weight.clamp(0., 1.);
    Transform {
        translation: from.translation.lerp(to.translation, f),
        rotation: from.rotation.slerp(to.rotation, f),
        scale: from.scale.lerp(to.scale, f),
    }
}

/// On the inside of a bend the front foot reaches an obstacle before the
/// path centre does. Shorten the approach and lengthen the landing stride
/// against the obstacle plane. The airborne apex keeps its original mark.
pub(super) fn vault(root: &mut Transform, obstacle: Transform, tick: u32, span: f32) {
    let normal = obstacle.rotation * Vec3::Z;
    let gap = (root.translation - obstacle.translation).dot(normal);
    let t = tick as f32;
    let takeoff = smooth(t / 8.) * smooth((17. - t) / 6.);
    let landing = smooth((t - 31.) / 7.) * smooth((54. - t) / 13.);
    let stride = |gap: f32| (span * 1.48 - gap).clamp(0., span * 0.93);
    root.translation += normal * (stride(gap) * takeoff - stride(-gap) * landing);
}

pub(super) fn pivot(at: Vec3, rotation: Quat) -> Transform {
    Transform::from_translation(at - rotation * at).with_rotation(rotation)
}

/// A pole determines the bend plane. Preserve the contact when the target
/// exceeds the reach of a stylised limb by distributing extension over both
/// links. Equal endpoints and a pole on the reach axis are both legal.
pub(super) fn bend(start: Vec3, goal: Vec3, lengths: Vec2, pole: Vec3) -> Vec3 {
    let delta = goal - start;
    let distance = delta.length();
    let axis = delta.try_normalize().unwrap_or(Vec3::NEG_Y);
    let bend = (pole - axis * axis.dot(pole))
        .try_normalize()
        .unwrap_or_else(|| axis.any_orthonormal_vector());
    let (upper, lower) = (lengths.x, lengths.y);
    if distance >= upper + lower {
        return start.lerp(goal, upper / (upper + lower));
    }
    let along = if distance < 1e-5 {
        0.
    } else {
        ((upper * upper - lower * lower + distance * distance) / (2. * distance))
            .clamp(-upper, upper)
    };
    start + axis * along + bend * (upper * upper - along * along).max(0.).sqrt()
}

pub(super) fn segment(a: Vec3, b: Vec3) -> Transform {
    let delta = b - a;
    Transform::from_translation((a + b) * 0.5)
        .with_rotation(Quat::from_rotation_arc(
            Vec3::Y,
            delta.try_normalize().unwrap_or(Vec3::Y),
        ))
        .with_scale(Vec3::new(1., delta.length().max(0.0001), 1.))
}

/// Exact critically damped step. Target changes preserve both value and
/// velocity, including a second blow while the body is still recovering.
#[derive(Clone, Copy, Default)]
pub(super) struct Spring {
    pub value: Vec3,
    pub velocity: Vec3,
}
impl Spring {
    pub fn track(&mut self, goal: Vec3, gain: f32, dt: f32) -> Vec3 {
        let offset = self.value - goal;
        let impulse = self.velocity + gain * offset;
        let retention = (-gain * dt).exp();
        self.value = goal + (offset + impulse * dt) * retention;
        self.velocity = (self.velocity - impulse * (gain * dt)) * retention;
        self.value
    }
}

#[derive(Default)]
pub(super) struct Hit {
    pub spine: Spring,
    pub neck: Spring,
    pub pelvis: Spring,
    age: f32,
}
impl Hit {
    pub fn impulse(&mut self, source: Vec3, strength: f32) {
        let axis = Vec3::Y.cross(source).try_normalize().unwrap_or(Vec3::X);
        let force = strength.clamp(0., 1.);
        self.age = 0.;
        // Pelvis recoils away. Head and chest curl over the contact first.
        self.pelvis.velocity -= axis * (force * 6.);
        self.spine.velocity += (axis * 12. + Vec3::Y * axis.z * 4.) * force;
        self.neck.velocity += axis * (force * 8.);
    }
    pub fn advance(&mut self, dt: f32) {
        // The variable gain is sampled on the simulation clock, even when
        // the renderer sees several ticks at once or attaches mid-hit.
        let mut remaining = dt;
        while remaining > 0.00001 {
            let step = remaining.min(1. / first_light::HZ as f32);
            let gain = 0.42 + smooth(self.age / 0.31) * 0.58;
            self.spine.track(Vec3::ZERO, 20. * gain, step);
            self.neck.track(Vec3::ZERO, 25. * gain, step);
            self.pelvis.track(Vec3::ZERO, 17. * gain, step);
            self.age += step;
            remaining -= step;
        }
    }
}

/// Force moves from the push-off foot up through the body into the wrist.
/// The weapon has a shorter, later release than the weight shift.
#[derive(Clone, Copy, Default)]
pub(super) struct Strike {
    pub foot: f32,
    pub hip: f32,
    pub torso: f32,
    pub hand: f32,
}
impl Strike {
    pub fn at(t: f32) -> Self {
        let wave = |start, peak, end| {
            smooth((t - start) / (peak - start)) * smooth((end - t) / (end - peak))
        };
        Self {
            foot: wave(0., 5., 18.),
            hip: wave(2., 8., 22.),
            torso: wave(4., 11., 25.),
            hand: wave(6., 14., 27.),
        }
    }
}

/// Per-rig state, reconstructed from the simulation clock on a seek. This
/// keeps paused and late-joining actors in the correct part of their jump.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum JumpStage {
    #[default]
    Grounded,
    Windup,
    Launch,
    Hang,
    Descent,
    Recovery,
}
impl JumpStage {
    fn airborne(self) -> bool {
        matches!(self, Self::Launch | Self::Hang | Self::Descent)
    }
}

/// One jump uses the same clock as obstacle scoring. Tuck and altitude
/// are constant through the apex. Compression scales with the drop.
#[derive(Clone, Copy, Default)]
pub(super) struct Leap {
    pub stage: JumpStage,
    pub lead: f32,
    pub height: f32,
    pub compression: f32,
    pub tuck: f32,
    pub side: f32,
    pub turn: f32,
}
impl Leap {
    pub fn at(tick: u32, height: f32, side: f32, spin: f32) -> Self {
        use JumpStage::*;
        let t = tick as f32;
        let (stage, altitude, compression) = match tick {
            0..=9 => (Windup, 0., 0.22 * smooth(t / 6.) * smooth((9. - t) / 3.)),
            10..=21 => (
                Launch,
                EaseFunction::QuadraticOut.sample_clamped((t - 9.) / 13.),
                0.,
            ),
            22..=28 => (Hang, 1., 0.),
            29..=39 => (
                Descent,
                1. - EaseFunction::QuadraticIn.sample_clamped((t - 28.) / 12.),
                0.,
            ),
            40..=53 => {
                let crush = (height * 0.33).clamp(0.08, 0.38);
                (
                    Recovery,
                    0.,
                    crush * smooth((t - 40.) / 4.) * smooth((54. - t) / 10.),
                )
            }
            _ => return Self::default(),
        };
        let drift = smooth((t - 28.) / 12.) * smooth((54. - t) / 14.);
        Self {
            stage,
            lead: side,
            height: altitude * height,
            compression,
            tuck: smooth((t - 9.) / 12.) * smooth((40. - t) / 12.),
            side: side * drift,
            turn: spin * smooth((t - 28.) / 9.) * smooth((49. - t) / 12.),
        }
    }
}

/// Damp a contact normal in world space, independent of the actor's yaw.
/// A 90° turn from ground to wall uses the same alignment as a gentle bank.
pub(super) fn align(previous: Quat, normal: Vec3, dt: f32) -> Quat {
    let target = Quat::from_rotation_arc(Vec3::Y, normal.try_normalize().unwrap_or(Vec3::Y));
    previous.slerp(target, 1. - (-24. * dt).exp())
}

#[derive(Clone, Copy, Default)]
struct Foot {
    pin: Option<Transform>,
    last: Option<Transform>,
    release: Option<Transform>,
    settling: Option<(Transform, f32)>,
}
impl Foot {
    fn rest(&mut self, mark: Transform, dt: f32, span: f32) -> Transform {
        if let Some(last) = self.last
            && self.settling.is_none()
            && (last.translation.distance(mark.translation) > 0.008 * span
                || last.rotation.dot(mark.rotation).abs() < 0.998)
        {
            self.settling = Some((last, 0.));
        }
        if let Some((from, age)) = &mut self.settling {
            self.pin = None;
            *age = (*age + dt / 0.135).min(1.);
            if *age < 1. {
                let mut tr = warp(*from, mark, smooth(*age));
                tr.translation += mark.rotation * Vec3::Y * (0.076 * span * (*age * PI).sin());
                return tr;
            }
            self.settling = None;
        }
        self.pin = Some(mark);
        mark
    }
}

/// Each phase is a full left-right cycle measured along the *actual* route,
/// including lateral motion on a bend and the approach to a harvest node.
#[derive(Default)]
pub(super) struct Gait {
    last_root: Option<Transform>,
    previous_stage: JumpStage,
    phase: f32,
    feet: [Foot; 2],
    speed: f32,
    lean: Spring,
}
#[derive(Default)]
pub(super) struct Steps {
    pub feet: [Transform; 2],
    pub twist: f32,
    pub lean: Vec3,
    pub rise: f32,
    pub pace: f32,
    pub effort: f32,
}

pub(super) fn cycle_length(speed: f32, leg: f32) -> f32 {
    // Longer airborne intervals absorb sprint speed. Ground contact stays
    // inside the leg's reach instead of scaling with playback speed.
    (leg * 1.18 + 0.405 * speed).min(leg * 7.2)
}

impl Gait {
    pub fn start(&mut self, root: Transform, phase: f32, speed: f32) {
        self.last_root = Some(root);
        self.phase = phase;
        self.speed = speed;
    }

    pub fn advance(
        &mut self,
        bind: &Bind,
        root: Transform,
        dt: f32,
        speedup: f32,
        jump: Leap,
    ) -> Steps {
        let span = bind.hip.y;
        let last = self.last_root.replace(root).unwrap_or(root);
        let up = root.rotation * Vec3::Y;
        let delta = (root.translation - last.translation).reject_from_normalized(up);
        let heading = (last.rotation.inverse() * root.rotation).to_scaled_axis().y;
        let distance = delta.length().hypot(heading * bind.ankle.x);
        let inverse = root.rotation.inverse();
        let velocity = delta * (speedup / dt.max(0.001));
        let direction = velocity.try_normalize().unwrap_or(root.rotation * Vec3::Z);
        let target_speed = velocity.length();
        let acceleration = (target_speed - self.speed) / dt.max(0.001);
        self.speed += (target_speed - self.speed) * (1. - (-18. * dt).exp());
        let length = cycle_length(self.speed, span);
        let advance = distance / length;
        // Resume *on* a contact, even if a fast frame crossed the exact
        // landing tick. Otherwise the knees can fold with both boots aloft.
        if jump.stage == JumpStage::Recovery && self.previous_stage != JumpStage::Recovery {
            self.phase = 0.;
        } else {
            self.phase = (self.phase + advance).fract();
        }
        self.previous_stage = jump.stage;
        let carry = smooth(self.speed / (span * 4.)) * (1. - jump.tuck);
        let turn = (heading / dt.max(0.001)).clamp(-3., 3.);
        let drive = inverse * direction;
        let lean = self.lean.track(
            Vec3::new(
                0.18 * drive.z * carry + 0.08 * (acceleration / 30.).clamp(-1., 1.),
                0.,
                -0.105 * drive.x * carry - 0.085 * turn * carry,
            ),
            19.,
            dt,
        );
        let support = (span * 1.04 / length).min(0.56);
        let phase = TAU * (self.phase - support * 0.5);
        let pace = -phase.sin() * carry;
        let mut steps = Steps {
            twist: pace * 0.25,
            lean,
            rise: 0.075 * span * carry * phase.sin().powi(2),
            pace,
            effort: carry,
            ..default()
        };
        let reach = support * length * 0.5 * smooth(self.speed / (span * 1.8));
        for (index, foot) in self.feet.iter_mut().enumerate() {
            let side = if index == 0 { -1. } else { 1. };
            let phase = (self.phase + index as f32 * 0.5).fract();
            let mut goal = root;
            goal.translation += root.rotation * Vec3::X * side * bind.ankle.x;
            let still = distance < span * 0.001 && turn.abs() < 0.08;
            let neutral = goal;
            let mut world = if still && !jump.stage.airborne() {
                foot.rest(goal, dt, span)
            } else {
                foot.settling = None;
                if phase < support {
                    if phase < advance {
                        // A skipped swing at fast playback is still a new plant.
                        foot.pin = None;
                    }
                    foot.release = None;
                    goal.translation += direction * reach * (1. - 2. * phase / support);
                    *foot.pin.get_or_insert(goal)
                } else {
                    if let Some(pin) = foot.pin.take() {
                        foot.release = Some(pin);
                    }
                    let travel = (phase - support) / (1. - support);
                    let lift = (PI * travel).sin() * (0.09 + 0.18 * carry);
                    goal.translation +=
                        direction * reach * (2. * smooth(travel) - 1.) + up * (lift * span);
                    goal.rotation *= Quat::from_rotation_x(1.8 * lift * (PI * travel).cos());
                    if let Some(pin) = foot.release {
                        let mut arc = warp(pin, goal, smooth(travel / 0.19));
                        arc.translation += up * up.dot(goal.translation - arc.translation);
                        arc
                    } else {
                        goal
                    }
                }
            };
            if jump.stage.airborne() {
                foot.pin = None;
                foot.release = None;
                let leg = jump.lead * side;
                let lift = if leg < 0. { 0.34 } else { 0.21 };
                let mut tucked = neutral;
                tucked.translation += root.rotation * Vec3::new(0., lift, 0.46 * leg) * span;
                tucked.rotation *= Quat::from_rotation_x(0.64 * (0.8 - leg * 0.6));
                world = warp(world, tucked, jump.tuck);
            }
            foot.last = Some(world);
            steps.feet[index] =
                Transform::from_translation(inverse * (world.translation - root.translation))
                    .with_rotation(inverse * world.rotation);
        }
        steps
    }
}
