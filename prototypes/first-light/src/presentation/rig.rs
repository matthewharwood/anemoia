//! Adapter for the field skeleton. Generate one immutable pose per actor and
//! simulation tick, then let the mesh bindings consume the same transforms.
//! Neither mesh handles nor interpolation state are part of the save.
use super::{land::wood, rig_motion::*, *};
use first_light::{ArrivalSide, Class, Expedition, FieldEffect, Fighter, HZ, content::Form};
use std::f32::consts::{PI, TAU};

#[cfg(test)]
#[path = "rig_tests.rs"]
mod tests;

#[derive(Component)]
pub(super) struct Bone(Entity, Joint);

/// Radius at striking height, measured once at spawn. A broad shell or
/// projected snout needs more room than the usual one-metre target.
#[derive(Component, Clone, Copy)]
pub(super) struct Reach(f32);

impl Reach {
    pub(super) fn measure(model: &Model) -> Self {
        let squared = model
            .solid
            .p
            .iter()
            .filter(|p| (0.38..=1.4).contains(&p[1]))
            .map(|[x, _, z]| x * x + z * z)
            .fold(0., f32::max);
        Self(squared.sqrt())
    }

    pub(super) fn radius(self, scale: f32) -> f32 {
        self.0 * scale
    }

    fn padding(self, scale: f32) -> f32 {
        (self.radius(scale) - 1.).clamp(0., 0.88)
    }
}

#[derive(Clone, Copy)]
enum Joint {
    Waist,
    Chest,
    Head,
    Cape,
    Plume,
    Thigh(usize),
    Shin(usize),
    Boot(usize),
    Upper(usize),
    Lower(usize),
    Palm(usize),
    Gear,
    Weapon,
}
use Joint::*;

#[derive(Default)]
struct Pose {
    waist: Transform,
    chest: Transform,
    head: Transform,
    cape: Transform,
    plume: Transform,
    gear: Transform,
    weapon: Transform,
    arms: [[Transform; 3]; 2],
    legs: [[Transform; 3]; 2],
}
impl Pose {
    fn get(&self, joint: Joint) -> Transform {
        match joint {
            Waist => self.waist,
            Chest => self.chest,
            Head => self.head,
            Cape => self.cape,
            Plume => self.plume,
            Gear => self.gear,
            Weapon => self.weapon,
            Thigh(i) => self.legs[i][0],
            Shin(i) => self.legs[i][1],
            Boot(i) => self.legs[i][2],
            Upper(i) => self.arms[i][0],
            Lower(i) => self.arms[i][1],
            Palm(i) => self.arms[i][2],
        }
    }
}

/// A unit link starts at -Y/2 and ends at +Y/2. Keep a small overlap at
/// the joint to close bends without making the sleeve a single rubber tube.
fn link(width: f32, tint: Tint, cuff: Option<Tint>) -> Model {
    let mut m = Model::default();
    let b = &mut m.solid;
    b.cone(Vec3::NEG_Y * 0.54, width, width * 0.83, 1.08, 7, tint);
    b.oval(Vec3::Y * 0.49, Vec3::new(width, 0.23, width), 7, 4, tint);
    if let Some(trim) = cuff {
        b.cone(Vec3::Y * 0.14, width * 0.97, width * 0.95, 0.14, 7, trim);
    }
    m
}

pub(super) fn attach(
    scene: &mut Painter,
    body: Entity,
    skin: Entity,
    f: &Form,
    who: Person,
    play: &Play,
) {
    scene.cmd.entity(body).insert(Rig::default());
    if play.game.expedition.is_some() {
        harvest::attach(scene, skin, who);
    }
    if who == Person::Copper {
        scene.model(skin, actors::clothing(who, &play.game));
        return;
    }
    let mut add = |joint, mesh: Model| {
        if mesh.solid.empty() && mesh.glow.empty() {
            return;
        }
        let id = scene
            .cmd
            .spawn((
                ChildOf(skin),
                Bone(body, joint),
                Transform::default(),
                Visibility::Inherited,
            ))
            .id();
        scene.model(id, mesh);
    };
    let layers = actors::layers(f, who, &play.game);
    add(Waist, layers.waist);
    add(Chest, layers.chest);
    add(Head, layers.head);
    add(Cape, layers.cape);
    add(Plume, layers.plume);
    add(Gear, actors::accessories(who, &play.game, &play.data));
    add(Weapon, actors::weapon(who, &play.game, &play.data));
    for (i, side) in [-1., 1.].into_iter().enumerate() {
        add(Thigh(i), link(0.111, mix(f.tint, INK, 0.46), None));
        add(Shin(i), link(0.091, WOOD, Some(INK)));
        add(Boot(i), actors::boot(who, &play.game));
        add(Upper(i), link(0.106, f.tint, None));
        add(Lower(i), link(0.094, f.tint, Some(f.accent)));
        let mut palm = Model::default();
        let color = if who == Person::Sela && side < 0. {
            [20, 114, 93]
        } else {
            actors::complexion(f)
        };
        palm.solid
            .orb(Vec3::ZERO, Vec3::splat(actors::PALM_RADIUS), color);
        actors::wrist(&mut palm, who, &play.game, side, Vec3::ZERO);
        add(Palm(i), palm);
    }
}

#[derive(Component, Default)]
pub(super) struct Rig {
    pose: Pose,
    tick: Option<u32>,
    shot: Option<Shot>,
    gait: Gait,
    slope: Quat,
    cape: Spring,
    plume: Spring,
    strike: Spring,
    hit: Hit,
    target: Option<(u32, Transform, f32)>,
    // The actual final world mark survives rotation of the local trail.
    death: Option<Transform>,
}

/// Two visits in a proof sequence can share an expedition id, party and
/// tick while using different branches. Do not reuse frozen limb targets
/// across the two world frames. A real pause keeps the whole pose intact.
#[derive(PartialEq)]
struct Shot {
    route: Option<(anemoia::world::Address, ArrivalSide)>,
    phase: Option<Phase>,
    actor: Option<(u8, bool)>,
}

fn mirror(point: Vec3, side: f32) -> Vec3 {
    point.with_x(point.x * side)
}

fn foot_mark(
    e: &Expedition,
    f: &Fighter,
    progress: Option<(&first_light::ForestLeg, f32)>,
) -> Transform {
    let slot = usize::from(f.slot);
    let origin = ally_pos(slot);
    let (pos, yaw) = progress.map_or((origin, 0.91), |(leg, time)| {
        let end = if time > 0.66 {
            arena::lane(e, slot)
        } else {
            origin
        };
        wood::marcher(leg, slot, time, end)
    });
    let (mut pos, yaw) = arena::stand(e, slot, pos, yaw, 0., f.class);
    // Open the three files while crossing the wide trunk. Share this
    // approach with standing, airborne and just-restored poses.
    if wood::bough::present(e)
        && let Some(tree) = wood::obstacle(e)
    {
        let dz = pos.z - tree.translation.z;
        let spread = smooth((6.4 - dz) / 3.1) * smooth((dz + 4.0) / 2.8);
        pos.x += pos.x * spread * 0.39;
    }
    // The old walk raises the entire model on each step. Our rise is
    // applied to the pelvis after computing the two contact marks.
    let mut mark =
        Transform::from_translation(pos.with_y(0.)).with_rotation(Quat::from_rotation_y(yaw));
    harvest::body(e, f.actor, &mut mark);
    wood::place(e, &mut mark);
    mark
}

/// Surveyed crossroads have a raised, round brass pad over the dirt.
/// Average its rim over a boot sole instead of snapping to the vertical edge.
/// Other surfaces can provide a contact point and a normal in this same frame.
fn support(position: Vec3) -> (f32, Vec3) {
    let p = position.with_y(0.);
    let radial = p - (p / wood::LENGTH).round() * wood::LENGTH;
    let edge = ((1.35 + 0.13 - radial.length()) / 0.26).clamp(0., 1.);
    let height = 0.025 * smooth(edge);
    let slope = 0.025 * 6. * edge * (1. - edge) / 0.26;
    (
        height,
        (Vec3::Y + radial.normalize_or_zero() * slope).normalize(),
    )
}

fn variation(seed: u32) -> (f32, f32) {
    let mut r = Dice(seed.wrapping_mul(0x9e37_79b9));
    let side = if r.f() < 0.5 { -1. } else { 1. };
    let spin = if r.f() < 0.5 { -1. } else { 1. };
    (side, spin)
}

const VAULT_HEIGHT: f32 = 0.86;

/// Sample ground in world space and separate airborne spin from heading.
/// Only one living runner turns, so the rest of the formation stays legible.
fn footing(e: &Expedition, who: Person, feet: Vec3, leap: Leap) -> (f32, Vec3, f32) {
    let Some(mut tree) = wood::obstacle(e).filter(|_| wood::bough::present(e)) else {
        let (height, normal) = support(feet);
        return (height, normal, 0.);
    };
    wood::place(e, &mut tree);
    let z = (feet - tree.translation).dot(tree.rotation * Vec3::Z);
    let (bark, up) = wood::bough::support(z);
    let (mut height, mut normal) = if bark > 0. {
        (bark, tree.rotation * up)
    } else {
        support(feet)
    };
    let Some(age) = e.jump_age() else {
        return (height, normal, 0.);
    };
    // Carry the launch elevation through the hang. Ease down to the
    // surface under each row, including the sloped root for the rear file.
    let loft = match leap.stage {
        JumpStage::Launch | JumpStage::Hang => 1.,
        JumpStage::Descent => leap.height / VAULT_HEIGHT,
        _ => 0.,
    };
    height += (wood::bough::RISE - height) * loft;
    normal = normal.lerp(Vec3::Y, loft).normalize_or_zero();
    let spin = if (11..38).contains(&age)
        && let Some(lead) = e
            .party
            .iter()
            .filter(|f| f.hp > 0 && f.actor != Person::Copper)
            .min_by_key(|f| (f.actor != Person::Hero, f.slot))
        && lead.actor == who
    {
        let (_, sign) = variation(e.forest[e.step].seed ^ u32::from(lead.slot));
        sign * TAU * smooth((age as f32 - 10.) / 28.)
    } else {
        0.
    };
    (height, normal, spin)
}

/// Fit both the live and previous root to the same takeoff path. Cold
/// attachment mid-jump must not mistake a root correction for a sprint.
fn jump_mark(e: &Expedition, slot: u8, seed: u32, age: u32, mark: &mut Transform) -> Leap {
    let (side, spin) = variation(seed ^ u32::from(slot));
    let mut leap = Leap::at(age, VAULT_HEIGHT, side, spin);
    // Stagger neighbouring knees and the balancing arms without changing
    // the shared obstacle clock or the landing's independent random draws.
    leap.lead = if (seed ^ u32::from(slot)).is_multiple_of(2) {
        1.
    } else {
        -1.
    };
    if let Some(mut branch) = wood::obstacle(e) {
        wood::place(e, &mut branch);
        vault(mark, branch, age, actors::BIND.hip.y);
    }
    if wood::bough::present(e) {
        // The extra drop deepens knee compression. Absorb it with a small
        // follow-through in the hips, leaving the landing boot in contact.
        let k = (age as f32 - 44.) / 10.;
        let rebound = (PI * k.clamp(0., 1.)).sin().powi(2);
        let strength = 0.075 + 0.068 * ((seed ^ u32::from(slot)) % 7) as f32 / 6.;
        if age >= 40 {
            leap.compression = leap.compression * 1.19 - strength * rebound;
        }
    }
    mark.translation += mark.rotation * Vec3::X * (leap.side * 0.14);
    mark.rotation *= Quat::from_rotation_y(leap.turn * 0.50);
    leap
}

/// Spin during the high part of the fall and land upright for the bounce.
/// Both direction draws are local to the leg and survive replay or reload.
pub(super) fn canopy_drop(seed: u32, progress: f32, ambush: bool) -> (f32, f32, f32) {
    let (side, spin) = variation(seed);
    let descent = (progress / 0.69).clamp(0., 1.);
    let recovery = ((progress - 0.69) / 0.31).clamp(0., 1.);
    let bounce = (PI * recovery).sin().max(0.);
    let apex = 0.24 + 0.19 * (seed % 13) as f32 / 12.;
    let height = 4.65 * (1. - descent * descent) + apex * bounce;
    // Both arrivals resolve in the advertised lane but can touch down
    // either side of the final mark before returning to it.
    let distance = if ambush { 3.2 } else { 4.9 };
    let drift =
        distance * (1. - descent).powi(2) + side * 0.54 * smooth(descent) * (1. - smooth(recovery));
    let bank = spin * (-TAU * (1. - smooth(descent / 0.90)) + 0.35 * bounce);
    (drift, height, bank)
}

// The hand wave peaks at tick 14 and the inertial blend takes another
// two ticks. Anticipate the scheduled blow so contact lands on the cue.
const CONTACT: u32 = 16;

fn attack_age(e: &Expedition, f: &Fighter) -> Option<u32> {
    let who = f.actor;
    let recent = e
        .cues
        .iter()
        .find_map(|c| {
            matches!(c.effect, FieldEffect::Strike(Some(p), _) if p == who).then_some(c.at)
        })
        .or_else(|| e.action.filter(|(p, _)| *p == who).map(|(_, t)| t))
        .and_then(|at| e.tick.checked_sub(at))
        .filter(|age| *age < 28 - CONTACT);
    if let Some(age) = recent {
        return Some(CONTACT + age);
    }
    if e.phase != Phase::Fight || e.weak_for > 0 || e.foe_hp == 0 {
        return None;
    }
    CONTACT.checked_sub(f.next)
}

/// Fit the approach to the actual target and to the equipped reach. Bound
/// the lunge for the rear line. Across a whole formation, the streak still
/// bridges the gap. A cast never surrenders its firing position.
fn attack_mark(mark: Transform, enemy: Vec3, class: Class, padding: f32) -> Transform {
    if arena::ranged(class) {
        return mark;
    }
    let delta = (enemy - mark.translation).with_y(0.);
    let reach = match class {
        Class::Guard => 2.04,
        Class::Rogue => 1.17,
        Class::Chimeguard => 1.49,
        _ => 1.73,
    };
    let step = (delta.length() - reach - padding).clamp(0., 1.38);
    let yaw = delta.x.atan2(delta.z) - 0.15;
    Transform::from_translation(mark.translation + delta.normalize_or_zero() * step)
        .with_rotation(Quat::from_rotation_y(yaw))
}

/// Recover the formation mark from the recorded clearing when the game
/// starts later in a run. No current-leg heading is involved.
fn death_mark(e: &Expedition, f: &Fighter) -> Transform {
    let slot = usize::from(f.slot);
    let track = f
        .downed_at
        .and_then(|(_, index)| e.trail.get(index.checked_sub(1)?));
    if let Some(stop) = track {
        let cell = |p: anemoia::world::Address| {
            wood::tile(IVec2::new(i32::from(p.x()) - 127, i32::from(p.z()) - 127))
        };
        let (a, b) = (cell(stop.from), cell(stop.to));
        let forward = (b - a).normalize_or_zero();
        let turn = Quat::from_rotation_y((-forward.x).atan2(-forward.z));
        let base = arena::lane_for(stop.side, slot);
        let facing = match stop.side {
            ArrivalSide::Left | ArrivalSide::Surprise => -0.99,
            ArrivalSide::Front => PI,
            _ => 0.99 * arena::flank(stop.side, slot),
        };
        let yaw = arena::stance(f.class, stop.side, slot, facing);
        return Transform::from_translation((a + b) * 0.5 + turn * base)
            .with_rotation(turn * Quat::from_rotation_y(yaw));
    }
    // An authored, continuous walk (including the Orrery) has no survey.
    // Rebuild its earlier world-space origin even if the new wave is live.
    if e.trail.is_empty()
        && !e.forest.is_empty()
        && let Some((_, index)) = f.downed_at
        && (1..=e.forest.len()).contains(&index)
    {
        let position = ally_pos(slot) - Vec3::Z * ((index - 1) as f32 * wood::LENGTH);
        return Transform::from_translation(position).with_rotation(Quat::from_rotation_y(
            arena::stance(f.class, ArrivalSide::Right, slot, 0.91),
        ));
    }
    // Older saves have no per-actor history. Anchor to one known clearing
    // on first attachment and never let a moving root drive the corpse.
    let mut root = Transform::from_translation(arena::lane(e, slot)).with_rotation(
        Quat::from_rotation_y(0.99 * arena::flank(e.approach(), slot)),
    );
    wood::place(e, &mut root);
    root
}

fn fallen(mark: Transform, age: u32, seed: u32) -> Transform {
    let (side, spin) = variation(seed);
    let progress = smooth(age as f32 / 32.);
    let bounce = (PI * (age as f32 - 32.).clamp(0., 10.) / 10.).sin().max(0.);
    let mut body = mark;
    body.rotation *= Quat::from_rotation_y(progress * side * 0.86);
    super::fallen_pose(&mut body, age);
    body.rotation *= Quat::from_rotation_y(spin * (0.44 * progress + 0.19 * bounce));
    body.translation.y += 0.083 * bounce;
    body
}

struct Frame {
    who: Person,
    tick: u32,
    dt: f32,
    mark: Transform,
    jump: Leap,
    strike: Strike,
    padding: f32,
    job: Option<harvest::Job>,
}

impl Rig {
    fn update(
        &mut self,
        play: &Play,
        who: Person,
        root: &mut Transform,
        vis: &mut Visibility,
        mut padding: f32,
    ) {
        let run = play.game.expedition.as_ref();
        let member = run.and_then(|e| e.party.iter().find(|f| f.actor == who));
        let period = play.data.rules.beat_seconds * HZ;
        let tick = if let Some(e) = run {
            e.tick
        } else if let Some(practice) = &play.game.practice {
            period.saturating_sub(practice.next)
        } else {
            return;
        };
        let shot = Shot {
            route: run
                .and_then(|e| e.trail.last())
                .map(|stop| (stop.to, stop.side)),
            phase: run.map(|e| e.phase.clone()),
            actor: member.map(|f| (f.slot, f.hp > 0)),
        };
        let previous = self.tick;
        if previous == Some(tick) && self.shot.as_ref() == Some(&shot) {
            return;
        }
        let elapsed = previous.map_or(1, |old| {
            if tick < old && run.is_none() {
                tick + period.saturating_sub(old)
            } else {
                tick.saturating_sub(old)
            }
        });
        // A replay seek should seed the current shot, not simulate a stride
        // between unrelated locations. Normal speed changes keep the state.
        if elapsed == 0 || (elapsed > HZ / 2 && self.death.is_none()) {
            *self = Self::default();
        }
        self.shot = Some(shot);
        let dt = elapsed.clamp(1, HZ / 3) as f32 / HZ as f32;
        if let (Some(e), Some(f)) = (run, member)
            && f.hp == 0
        {
            let (at, index) = f.downed_at.unwrap_or_else(|| {
                let latest = e
                    .cues
                    .iter()
                    .find(|c| c.target == Some(who) && matches!(c.effect, FieldEffect::Harm(1..)));
                (
                    latest.map_or(tick.saturating_sub(42), |c| c.at),
                    e.clearing_number(),
                )
            });
            let age = if f.downed_at.is_none() && tick < 42 {
                42
            } else {
                tick.saturating_sub(at)
            };
            if self.death.is_none() {
                let mark = if self.tick.is_some() && e.clearing_number() == index && age < HZ / 2 {
                    root.with_translation(root.translation.with_y(0.))
                } else {
                    death_mark(e, f)
                };
                self.death = Some(mark);
                if self.tick.is_none() && who != Person::Copper {
                    self.solve(
                        play,
                        Frame {
                            who,
                            tick: 0,
                            dt,
                            mark: Transform::IDENTITY,
                            jump: Leap::default(),
                            strike: Strike::default(),
                            padding: 0.,
                            job: None,
                        },
                    );
                }
            }
            *root = fallen(self.death.unwrap(), age, at ^ u32::from(f.slot));
            // Survey tiles can be reused directly above another floor.
            let previous_room = e.trail.is_empty()
                && e.forest.is_empty()
                && index > 0
                && index != e.clearing_number();
            *vis = if previous_room
                || index
                    .checked_sub(1)
                    .and_then(|n| e.trail.get(n))
                    .is_some_and(|s| s.floor != e.depth())
            {
                Visibility::Hidden
            } else {
                Visibility::Inherited
            };
            self.tick = Some(tick);
            return;
        }
        if self.death.take().is_some() {
            *self = Self {
                shot: self.shot.take(),
                ..default()
            };
        }
        *vis = Visibility::Inherited;
        let class = actors::armament(who, &play.game, &play.data);
        let mut leap = Leap::default();
        let mut job = None;
        let (mut mark, enemy, age) = if let (Some(e), Some(f)) = (run, member) {
            let progress = wood::progress(e);
            let mut mark = foot_mark(e, f, progress);
            let enemy = wood::world(e, arena::home(e, e.hit_rank(Some(who))));
            if let Some((leg, t)) = progress {
                if let Some(age) = e.jump_age() {
                    leap = jump_mark(e, f.slot, leg.seed, age, &mut mark);
                }
                if self.tick.is_none() && matches!(e.phase, Phase::Trail { .. }) {
                    let before = (t - 1. / leg.ticks.max(1) as f32).max(0.);
                    let mut prior = foot_mark(e, f, Some((leg, before)));
                    if let Some(age) = e.jump_age().and_then(|t| t.checked_sub(1)) {
                        jump_mark(e, f.slot, leg.seed, age, &mut prior);
                    }
                    let phase = wood::gait(usize::from(f.slot), t).0 / std::f32::consts::TAU;
                    let speed = mark.translation.distance(prior.translation)
                        * HZ as f32
                        * play.field_rate() as f32;
                    self.gait.start(prior, phase, speed);
                }
            }
            job = harvest::job(e, who);
            self.impact(e, f, mark, dt);
            (mark, enemy, attack_age(e, f))
        } else {
            let yaw = arena::stance(class, ArrivalSide::Right, 0, 0.91);
            (
                Transform::from_translation(ally_pos(0)).with_rotation(Quat::from_rotation_y(yaw)),
                ENEMY,
                Some((tick + CONTACT) % period.max(1)),
            )
        };
        let strike = age.map_or_else(Strike::default, |t| Strike::at(t as f32));
        if let Some(age) = age
            && !arena::ranged(class)
        {
            let at = tick.saturating_sub(age);
            let destination = attack_mark(mark, enemy, class, padding);
            self.target = Some(match self.target {
                // A retarget during the wind-up should turn the stroke,
                // never jump between two opposing sides of a formation.
                Some((start, previous, reach)) if start == at => {
                    let k = 1. - (-20. * dt).exp();
                    (
                        at,
                        warp(previous, destination, k),
                        reach + (padding - reach) * k,
                    )
                }
                _ => (at, destination, padding),
            });
        }
        let wave = Vec3::new(strike.hip, strike.torso, strike.hand);
        let action = if self.tick.is_none() {
            self.strike.value = wave;
            wave
        } else {
            self.strike.track(wave, 58., dt)
        };
        let strike = Strike {
            hip: action.x,
            torso: action.y,
            hand: action.z,
            ..strike
        };
        if let Some((_, target, width)) = self.target {
            padding = width;
            mark = warp(mark, target, 0.37 * strike.hip + 0.63 * strike.torso);
        }
        let mut spin = 0.;
        if let Some(e) = run.filter(|e| wood::cell(e).is_some()) {
            let (height, normal, turn) = footing(e, who, mark.translation, leap);
            spin = turn;
            mark.translation.y += height;
            self.slope = align(self.slope, normal, dt);
            mark.rotation = self.slope * mark.rotation;
        }
        *root = mark;
        if who == Person::Copper {
            if job.is_none() {
                root.translation.y +=
                    0.22 + 0.12 * (tick as f32 * 2.65 / HZ as f32).sin() + 0.47 * leap.height;
            }
            root.rotation *= Quat::from_scaled_axis(self.hit.spine.value);
        } else {
            root.translation += mark.rotation * Vec3::Y * leap.height;
            self.solve(
                play,
                Frame {
                    who,
                    tick,
                    dt,
                    mark,
                    jump: leap,
                    strike,
                    padding,
                    job,
                },
            );
            // Local airborne turn only. Feeding it into locomotion would
            // mistake a pirouette for a sharp change of walking direction.
            root.rotation *= Quat::from_rotation_y(spin);
        }
        self.tick = Some(tick);
    }

    fn impact(&mut self, e: &Expedition, f: &Fighter, mark: Transform, dt: f32) {
        let hit = e.cues.iter().find_map(|cue| {
            if cue.target != Some(f.actor)
                || self.tick.is_some_and(|then| cue.at <= then)
                || e.tick.saturating_sub(cue.at) > 35
            {
                return None;
            }
            match cue.effect {
                FieldEffect::Harm(damage @ 1..) => Some((cue.at, damage, cue.foe)),
                _ => None,
            }
        });
        if let Some((at, damage, rank)) = hit {
            let since = (e.tick - at) as f32 / HZ as f32;
            self.hit.advance((dt - since).max(0.));
            let enemy = wood::world(e, arena::home(e, rank));
            let source = mark.rotation.inverse() * (enemy - mark.translation);
            let severity = damage as f32 / f.max_hp.max(1) as f32;
            self.hit.impulse(source, 0.39 + severity * 2.6);
            self.hit.advance(since);
        } else {
            self.hit.advance(dt);
        }
    }

    fn solve(&mut self, play: &Play, frame: Frame) {
        let Frame {
            tick,
            dt,
            mark,
            jump,
            strike,
            job,
            ..
        } = frame;
        let bind = actors::BIND;
        let steps = self
            .gait
            .advance(&bind, mark, dt, play.field_rate() as f32, jump);
        let pose = &mut self.pose;
        let kneel = job.map_or(0., harvest::Job::kneel);
        let working = job.map_or(0., harvest::Job::lean);
        let breath = (tick as f32 * 2.65 / HZ as f32).sin() * 0.011;
        let compression = jump.compression
            + kneel * 0.37
            + strike.foot * 0.055
            + self.hit.pelvis.value.length() * 0.29;
        let shift =
            Vec3::Y * (steps.rise + breath - compression * bind.hip.y) + Vec3::Z * (0.086 * kneel);
        let hips = Vec3::new(
            0.08 * kneel,
            steps.twist - 0.31 * strike.hip,
            0.047 * steps.pace,
        ) + self.hit.pelvis.value;
        pose.waist = pivot(bind.hip.with_x(0.), Quat::from_scaled_axis(hips));
        pose.waist.translation += shift;
        let spine = steps.lean
            + Vec3::new(
                working + 0.19 * strike.torso + 0.47 * jump.compression + 0.16 * jump.tuck,
                -steps.twist * 0.84 - 0.40 * strike.torso + 0.085 * jump.tuck * jump.lead,
                -0.05 * steps.pace,
            )
            + self.hit.spine.value;
        pose.chest = pivot(bind.waist, Quat::from_scaled_axis(spine));
        pose.chest.translation += pose.waist.transform_point(bind.waist) - bind.waist;
        let head = spine * 0.43 + self.hit.neck.value;
        pose.head = pivot(bind.neck, Quat::from_scaled_axis(head));
        pose.head.translation += pose.chest.transform_point(bind.neck) - bind.neck;

        // The roots follow their sockets exactly. Undriven tips trail the
        // chest and head with different masses, even after the feet stop.
        let tail = self.cape.track(
            Vec3::new(
                0.64 * steps.effort + 0.53 * jump.tuck + 0.34 * kneel,
                -spine.y * 1.64,
                0.37 * steps.pace + 1.18 * spine.z,
            ),
            10.5,
            dt,
        );
        let tuft = self.plume.track(
            Vec3::new(
                -0.58 * steps.effort + 0.31 * jump.tuck,
                0.7 * steps.pace,
                -1.8 * head.z,
            ),
            15.,
            dt,
        );
        pose.cape = pose.chest * pivot(bind.cape, Quat::from_scaled_axis(tail));
        pose.plume = pose.head * pivot(bind.plume, Quat::from_scaled_axis(tuft));

        let palms = pose.grip(play, &frame, &steps, &bind);
        for (i, side) in [-1., 1.].into_iter().enumerate() {
            let mut boot = steps.feet[i];
            // The heel of the driving foot rises first. The ball stays
            // pinned while the kinetic chain travels up through the hips.
            if i == 0 {
                boot = boot
                    * pivot(
                        Vec3::Z * bind.ankle.y,
                        Quat::from_rotation_x(0.38 * strike.foot),
                    );
            }
            let ankle = boot.transform_point(Vec3::Y * bind.ankle.y);
            let hip = pose.waist.transform_point(mirror(bind.hip, side));
            let knee = bend(hip, ankle, bind.leg, Vec3::new(side * 0.28, 0., 1.));
            pose.legs[i] = [segment(hip, knee), segment(knee, ankle), boot];
            let shoulder = pose.chest.transform_point(mirror(bind.shoulder, side));
            let palm = palms[i];
            let pole = Vec3::new(side * 0.62, -0.8, -0.55);
            let elbow = bend(shoulder, palm.translation, bind.arm, pole);
            pose.arms[i] = [
                segment(shoulder, elbow),
                segment(elbow, palm.translation),
                palm,
            ];
        }
    }
}

impl Pose {
    fn grip(&mut self, play: &Play, frame: &Frame, steps: &Steps, bind: &Bind) -> [Transform; 2] {
        let who = frame.who;
        let class = actors::armament(who, &play.game, &play.data);
        let run = play.game.expedition.as_ref();
        let side = run.map_or(1., |e| {
            arena::flank(e.approach(), play.game.position(who).unwrap_or(0))
        });
        let front = run.map_or(0., arena::front_weight);
        let attack = frame.strike.hand;
        let stride = steps.pace;
        let (mut weapon, palms) =
            if let Some((tr, both)) = actors::strings(class, side, attack, stride, front) {
                (tr, both)
            } else {
                let mut tr = actors::grip(who, &play.game, &play.data, attack, stride);
                tr.translation.z += 0.11 * stride + 0.10 * attack;
                tr.translation.y += (0.10 - 0.07 * frame.jump.lead) * frame.jump.tuck;
                if !arena::ranged(class) {
                    // A wide opponent is already inside the point of the
                    // blade. Cut across the high rim instead of burying
                    // the hilt in it. Keep the same hand/weapon socket.
                    let upper = frame.padding * attack;
                    tr.translation += Vec3::new(0., 0.19, -0.19) * upper;
                    tr.rotation = Quat::from_rotation_x(-0.56 * upper) * tr.rotation;
                }
                let mut free = mirror(bind.palm, -1.);
                free.z -= 0.21 * stride + attack * 0.11;
                free.y += (0.14 + 0.10 * frame.jump.lead) * frame.jump.tuck;
                free.z += 0.22 * frame.jump.lead * frame.jump.tuck;
                (tr, [free, tr.translation])
            };
        // Move both hands and instrument by the same correction. A long
        // shaft has to clear the floor even during the deepest crouch.
        let carry = if arena::ranged(class) {
            let rotation = self.chest.rotation.slerp(Quat::IDENTITY, 0.78);
            let mut carry = pivot(bind.waist, rotation);
            carry.translation += self.chest.transform_point(bind.waist) - bind.waist;
            carry
        } else {
            self.chest
        };
        weapon = carry * weapon;
        let clearance = match class {
            Class::Guard | Class::Lensmaker => (weapon.rotation * Vec3::Y).y * 0.77 + 0.05,
            Class::Ranger => 0.85,
            _ => 0.,
        };
        let lift = Vec3::Y * (clearance - weapon.translation.y).max(0.);
        weapon.translation += lift;
        let holster = frame.job.map_or(0., harvest::Job::holster);
        self.weapon = weapon;
        self.weapon.scale = Vec3::splat((1. - holster).max(0.001));
        self.gear = self.chest;
        if matches!(class, Class::Guard | Class::Chimeguard | Class::Rogue) {
            self.gear.translation += self.chest.rotation * (palms[0] - mirror(bind.palm, -1.));
        }
        self.gear.scale = self.weapon.scale;
        std::array::from_fn(|i| {
            let s = if i == 0 { -1. } else { 1. };
            let grip = Transform::from_translation(carry.transform_point(palms[i]) + lift)
                .with_rotation(weapon.rotation);
            frame.job.map_or(grip, |j| {
                j.palm(s, grip, mirror(bind.palm, s), actors::PALM_RADIUS)
            })
        })
    }
}

type Opponents<'w, 's> = Query<
    'w,
    's,
    (&'static Body, &'static Reach, &'static Transform),
    (Without<Rig>, Without<Bone>),
>;

pub(super) fn pose(
    play: Res<Play>,
    current: Res<Current>,
    enemies: Opponents,
    mut actors: Query<(&Body, &mut Rig, &mut Transform, &mut Visibility)>,
    mut links: Query<(&Bone, &mut Transform), Without<Rig>>,
) {
    if frozen(&play, &current) {
        return;
    }
    for (body, mut rig, mut root, mut vis) in &mut actors {
        if let Some(who) = body.actor {
            let rank = play
                .game
                .expedition
                .as_ref()
                .map_or(0, |e| e.hit_rank(Some(who)));
            let padding = enemies
                .iter()
                .find(|(enemy, _, _)| enemy.rank == rank)
                .map_or(0., |(_, reach, enemy)| reach.padding(enemy.scale.x));
            rig.update(&play, who, &mut root, &mut vis, padding);
        }
    }
    for (Bone(id, joint), mut tr) in &mut links {
        if let Ok((_, rig, _, _)) = actors.get(*id) {
            *tr = rig.pose.get(*joint);
        }
    }
}
