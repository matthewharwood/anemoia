//! The stop already lasts two seconds. Sample the pose from its remaining
//! ticks so speed changes, pausing, loading and input cannot retime the payout.
//! Root positions are in the outgoing path frame, limbs in the actor frame.
use super::*;
use first_light::{Expedition, HZ, Turn};
use std::f32::consts::{FRAC_PI_2, PI};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Work {
    Iron,
    Mint,
}
use Work::*;
const Y: Vec3 = Vec3::Y;
const NEAR: f32 = 6.2;
const SIDE: f32 = 1.95;
impl Work {
    fn sign(self) -> f32 {
        if self == Iron { -1. } else { 1. }
    }
    fn base(self) -> Vec3 {
        Vec3::new(self.sign() * SIDE, 0., -NEAR)
    }
    fn contact(self) -> Vec3 {
        let p = self.base() + Vec3::Z * (land::wood::LENGTH * 0.5);
        // Tall centre crystal and inner face of the nearest flowering stem.
        p + if self == Iron {
            Vec3::new(0.06, 1.21, -0.13)
        } else {
            Vec3::new(-0.32, 0.71, 0.24 * 1f32.cos())
        }
    }
    fn head(self) -> Vec3 {
        if self == Iron {
            Vec3::new(0., 0.72, 0.19)
        } else {
            Vec3::new(0., 0.71, 0.)
        }
    }
    fn model(self) -> Model {
        let mut m = Model::default();
        let b = &mut m.solid;
        b.along(-Y * 0.19, Y * 0.72, 0.086, [114, 63, 37]);
        b.orb(-Y * 0.17, Vec3::splat(0.069), GOLD);
        b.cone(Y * 0.20, 0.055, 0.055, 0.15, 8, [212, 119, 54]);
        if self == Iron {
            b.block(Y * 0.72, Vec3::new(0.23, 0.225, 0.35), TILE);
            b.block(
                Y * 0.72 + Vec3::Z * 0.162,
                Vec3::new(0.249, 0.25, 0.056),
                [205, 225, 255],
            );
            b.block(Y * 0.72, Vec3::new(0.238, 0.242, 0.084), GOLD);
            b.along(
                Y * 0.72 - Vec3::Z * 0.1,
                Y * 0.72 - Vec3::Z * 0.33,
                0.135,
                TILE,
            );
            b.along(
                Y * 0.72 - Vec3::Z * 0.33,
                Y * 0.57 - Vec3::Z * 0.48,
                0.083,
                PALE,
            );
            m.glow.block(
                Y * 0.72 + Vec3::Z * 0.135,
                Vec3::new(0.24, 0.235, 0.023),
                [147, 217, 251],
            );
        } else {
            // Brass hook with a crescent edge, curved in the cutting plane.
            b.cone(Y * 0.36, 0.085, 0.054, 0.08, 7, GOLD);
            let point = |i: usize| {
                let a = i as f32 * PI / 9.;
                Vec3::new(0., 0.55 - 0.20 * a.cos(), 0.205 - 0.30 * a.sin())
            };
            b.along(Y * 0.42, point(0), 0.099, GOLD);
            for i in 0..13 {
                let w = 1. - i as f32 / 14.;
                b.along(point(i), point(i + 1), 0.04 + w * 0.092, [180, 247, 212]);
                m.glow.along(
                    point(i) + Vec3::Z * 0.06,
                    point(i + 1) + Vec3::Z * 0.06,
                    0.038 * w,
                    MINT,
                );
            }
            b.along(Y * 0.57, point(7), 0.06, TILE);
        }
        m
    }
}

fn smooth(v: f32) -> f32 {
    let f = v.clamp(0., 1.);
    f * f * (3. - 2. * f)
}
fn time(e: &Expedition) -> Option<f32> {
    if let Phase::Forage { remaining } = e.phase {
        Some(2. - remaining as f32 / HZ as f32)
    } else {
        None
    }
}
fn blend(t: f32) -> f32 {
    smooth(t / 0.41) * smooth((2. - t) / 0.43)
}

// One anticipation and rebound per command beat. Grouping by the nearest
// contact keeps both halves of the swing on the same local clock.
fn contact_beat(t: f32) -> f32 {
    (t * 2.).round().clamp(1., 3.) * 0.5
}

#[derive(Clone, Copy)]
pub(super) struct Job {
    kind: Work,
    at: f32,
    hit: f32,
    double: bool,
}
fn artisan(e: &Expedition, work: Work, except: Option<Person>) -> Option<Person> {
    let lane = if work == Iron { 1 } else { 2 };
    e.party
        .iter()
        .filter(|a| a.hp > 0 && Some(a.actor) != except)
        .min_by_key(|a| {
            (
                a.actor == Person::Copper,
                a.slot % 3 != lane,
                a.slot / 3,
                a.slot,
            )
        })
        .map(|a| a.actor)
}
pub(super) fn job(e: &Expedition, p: Person) -> Option<Job> {
    let at = time(e)?;
    let turn = e.trail.last()?.turn;
    let miner = if turn == Turn::Right {
        None
    } else {
        artisan(e, Iron, None)
    };
    let gatherer = if turn == Turn::Left {
        None
    } else {
        artisan(e, Mint, miner).or(miner)
    };
    let double = miner == gatherer;
    let hit = contact_beat(at);
    let kind = if miner == Some(p) && (!double || hit == 0.5) {
        Iron
    } else if gatherer == Some(p) {
        Mint
    } else {
        return None;
    };
    Some(Job {
        kind,
        at,
        hit,
        double,
    })
}

impl Job {
    pub fn holster(self) -> f32 {
        smooth(self.at.min(2. - self.at) / 0.23)
    }
    fn center(self) -> Vec3 {
        let x = if self.kind == Iron { -0.67 } else { 0.54 };
        Vec3::new(x, 0., self.kind.contact().z - 0.36)
    }
    fn facing(self) -> f32 {
        PI - self.kind.sign() * FRAC_PI_2
    }
    fn contact_at_hand(self) -> Vec3 {
        // Anchor the striking face, not the grip, to the surface.
        let tip = Quat::from_rotation_x(FRAC_PI_2) * self.kind.head();
        Quat::from_rotation_y(-self.facing()) * (self.kind.contact() - self.center()) - tip
    }
    fn draw(self) -> f32 {
        let switch = if self.double {
            smooth(((self.at - 0.75).abs() - 0.02) / 0.16)
        } else {
            1.
        };
        self.holster() * switch
    }
    fn swing(self) -> (f32, f32) {
        let t = self.at - self.hit;
        let recoil = smooth(t / 0.215);
        let drop = smooth((t + 0.225) / 0.225);
        (drop * (1. - recoil), recoil)
    }
    /// Compress the legs before the sickle reaches the stem. The short
    /// two-tool stop releases the support hand before changing sides.
    pub fn kneel(self) -> f32 {
        if self.kind != Mint {
            return 0.;
        }
        let (start, span) = if self.double {
            (0.75, 0.24)
        } else {
            (0.08, 0.41)
        };
        smooth((self.at - start) / span) * smooth((1.93 - self.at) / 0.37)
    }
    pub fn lean(self) -> f32 {
        (self.swing().0 * 0.25 - 0.115) * self.draw() + 0.36 * self.kneel()
    }
    /// Palm targets are in the worker's frame, independent of torso pose.
    /// Take the handle directly from the animated prop and brace the free
    /// hand against the ground while cutting. IK solves back to the shoulder.
    pub fn palm(self, side: f32, free: Transform, rest: Vec3, radius: f32) -> Transform {
        let loose = rig_motion::warp(free, Transform::from_translation(rest), self.holster());
        if self.kind.sign() == -side {
            let mut grip = self.tool();
            grip.scale = Vec3::ONE;
            return rig_motion::warp(loose, grip, blend(self.at) * self.draw());
        }
        let support = Transform::from_xyz(rest.x * 0.78, radius, 0.54)
            .with_rotation(Quat::from_rotation_x(FRAC_PI_2));
        rig_motion::warp(loose, support, self.kneel())
    }
    fn tool(self) -> Transform {
        let arm = -self.kind.sign();
        let hand = self.contact_at_hand();
        let still = Vec3::new(arm * 0.41, 0.60, 0.17);
        let up = if self.kind == Iron {
            Vec3::new(arm * 0.48, 1.44, 0.25)
        } else {
            Vec3::new(arm * 0.61, 1.27, 0.33)
        };
        let (swing, recoil) = self.swing();
        let lift = self.draw();
        let pitch = if self.kind == Iron { -0.51 } else { 0.29 };
        let grip = still.lerp(up.lerp(hand, swing), lift);
        let angle = pitch + (FRAC_PI_2 - pitch) * swing;
        let twist = if self.kind == Mint {
            -0.61 * (1. - swing) + 0.58 * (recoil * PI).sin()
        } else {
            0.
        };
        Transform::from_translation(grip)
            .with_rotation(Quat::from_rotation_y(twist) * Quat::from_rotation_x(angle))
            .with_scale(Vec3::splat((lift * 2.4).min(1.)))
    }
}
pub(super) fn body(e: &Expedition, p: Person, tr: &mut Transform) {
    let Some(t) = time(e) else { return };
    let w = blend(t);
    let Some(j) = job(e, p) else {
        // Waiting walkers fan out ahead, clear of the arm and its target.
        let slot = e.party.iter().find(|a| a.actor == p).map_or(0, |a| a.slot);
        let place = Vec3::new(
            [0., -1.14, 1.14][slot as usize % 3],
            0.,
            3.1 + f32::from(slot / 3) * 1.22,
        );
        tr.translation = tr.translation.lerp(place, w);
        return;
    };
    let mut target = j.center();
    let mut yaw = j.facing();
    if j.double {
        let across = smooth((t - 0.53) / 0.44);
        let center = |kind| Job { kind, ..j }.center();
        target = center(Iron).lerp(center(Mint), across);
        yaw = PI + FRAC_PI_2 * (1. - 2. * across);
    }
    let mark = Transform::from_translation(target).with_rotation(Quat::from_rotation_y(yaw));
    *tr = rig_motion::warp(*tr, mark, w);
}

#[derive(Component)]
pub(super) struct Limb(Person, Part);
#[derive(Clone, Copy)]
enum Part {
    Tool(Work),
    Chip(Work, u8),
}
pub(super) fn attach(scene: &mut Painter, root: Entity, actor: Person) {
    let mut add = |part: Part, m: Model| {
        let id = scene
            .cmd
            .spawn((
                ChildOf(root),
                Limb(actor, part),
                Transform::IDENTITY,
                Visibility::Hidden,
            ))
            .id();
        scene.model(id, m);
    };
    for kind in [Iron, Mint] {
        add(Part::Tool(kind), kind.model());
        for i in 0..6 {
            let mut chip = Model::default();
            if kind == Iron {
                chip.glow.block(
                    Vec3::ZERO,
                    Vec3::new(0.065, 0.11, 0.06),
                    if i % 2 == 0 { LIGHT } else { [166, 221, 255] },
                );
            } else {
                chip.glow
                    .oval(Vec3::ZERO, Vec3::new(0.048, 0.123, 0.041), 5, 3, MINT);
            }
            add(Part::Chip(kind, i), chip);
        }
    }
}
#[derive(Component)]
pub(super) struct Node(Turn, Work);
pub(super) fn nodes(scene: &mut Painter, root: Entity) {
    for (way, work) in [
        (Turn::Left, Iron),
        (Turn::Straight, Iron),
        (Turn::Straight, Mint),
        (Turn::Right, Mint),
    ] {
        let rot = Quat::from_rotation_y(-way.delta() as f32 * FRAC_PI_2);
        let id = scene
            .cmd
            .spawn((
                ChildOf(root),
                Node(way, work),
                Transform::from_translation(rot * work.base()).with_rotation(rot),
                Visibility::Inherited,
            ))
            .id();
        scene.model(id, land::wood::outcrop(work == Iron));
    }
}
fn pose_part(part: Part, work: Option<Job>) -> Option<Transform> {
    match part {
        Part::Tool(kind) => work
            .filter(|j| j.kind == kind && j.draw() > 0.02)
            .map(Job::tool),
        Part::Chip(kind, i) => {
            let j = work.filter(|j| j.kind == kind)?;
            let f = (j.at - j.hit) / 0.225;
            if !(0.0..1.0).contains(&f) {
                return None;
            }
            let a = f32::from(i) * 2.4;
            let arc = (f * PI).sin();
            let start = j.contact_at_hand() + Quat::from_rotation_x(FRAC_PI_2) * kind.head();
            let end = Vec3::new(0., 0.85, -0.28);
            let point = start.lerp(end, f * f)
                + Vec3::new(0.32 * a.sin(), 0.48 + 0.24 * a.cos(), 0.3 * a.cos()) * arc;
            Some(
                Transform::from_translation(point)
                    .with_rotation(Quat::from_rotation_z(a + f * 6.))
                    .with_scale(Vec3::splat(1. - f * f)),
            )
        }
    }
}
pub(super) fn pose(
    play: Res<Play>,
    current: Res<Current>,
    mut parts: Query<(&Limb, &mut Transform, &mut Visibility)>,
    mut nodes: Query<(&Node, &mut Transform), Without<Limb>>,
) {
    if frozen(&play, &current) {
        return;
    }
    let run = play.game.expedition.as_ref();
    for (Limb(who, part), mut tr, mut vis) in &mut parts {
        if let Some(value) = pose_part(*part, run.and_then(|e| job(e, *who))) {
            *tr = value;
            *vis = Visibility::Inherited;
        } else {
            *vis = Visibility::Hidden;
        }
    }
    if let Some(e) = run
        && let Some(stop) = e.trail.last()
    {
        for (Node(way, work), mut tr) in &mut nodes {
            if *way != stop.turn {
                continue;
            }
            // Hold the surface at full height until this tool's last
            // contact. An early collapse makes the later cuts hit air.
            let (elapsed, finish) =
                time(e).map_or((-1., if stop.collected { 1. } else { -1. }), |t| {
                    let solo = stop.turn == Turn::Straight
                        && e.party.iter().filter(|f| f.hp > 0).count() == 1;
                    let (first, last) = match (*work, solo) {
                        (Iron, true) => (0.5, 0.5),
                        (Mint, true) => (1., 1.5),
                        _ => (0.5, 1.5),
                    };
                    (t - contact_beat(t).clamp(first, last), t - last)
                });
            let rot = Quat::from_rotation_y(-way.delta() as f32 * FRAC_PI_2);
            let shake = smooth(elapsed / 0.07) * smooth((0.24 - elapsed) / 0.17);
            tr.rotation = rot * Quat::from_rotation_z(shake * 0.18 * work.sign());
            tr.scale.y = 1. - smooth(finish / 0.29) * if *work == Iron { 0.36 } else { 0.68 };
        }
    }
}

#[test]
fn tool_heads_meet_the_rendered_node_in_the_outgoing_frame() {
    use first_light::{Command::*, Data, Game};
    let c = Data::bundled().unwrap();
    for way in Turn::ALL {
        let mut g = Game::new(&c, 7, 1);
        g.apply(&c, Delve(false)).unwrap();
        g.apply(&c, Steer(way)).unwrap();
        let leg = &g.expedition.as_ref().unwrap().forest[0];
        g.advance(&c, leg.ticks - leg.ticks / 3).unwrap();
        let mut contacts = vec![];
        for _ in 0..120 {
            let t = g.expedition.as_ref().unwrap();
            let j = job(t, Person::Hero).unwrap();
            if way == Turn::Straight && j.at < 1. {
                assert!(pose_part(Part::Chip(Mint, 0), Some(j)).is_none());
            }
            if (j.at - j.hit).abs() < 0.001 {
                assert!(pose_part(Part::Chip(j.kind, 0), Some(j)).is_some());
                let side = -j.kind.sign();
                let palms = actors::strings(first_light::Class::Ranger, 1., 1., 0., 0.)
                    .unwrap()
                    .1;
                let free = Transform::from_translation(palms[usize::from(side > 0.)]);
                let palm = j.palm(side, free, Vec3::ZERO, 0.115);
                assert!(palm.translation.distance(j.tool().translation) < 0.001);
                if j.kind == Mint {
                    let brace = j.palm(-side, free, Vec3::ZERO, 0.115);
                    assert!((brace.translation.y - 0.115).abs() < 0.001);
                }
                let mut tr = Transform::default();
                body(t, Person::Hero, &mut tr);
                land::wood::place(t, &mut tr);
                let contact = tr.transform_point(j.tool().transform_point(j.kind.head()));
                let at = land::wood::world(t, j.kind.contact());
                assert!(contact.distance(at) < 0.001, "{way:?} {contact:?} {at:?}");
                assert!((at - tr.translation).normalize().dot(tr.rotation * Vec3::Z) > 0.66);
                println!(
                    "{way:?} {:?} at {:.3}s error {:.6} m",
                    j.kind,
                    j.hit,
                    contact.distance(at)
                );
                contacts.push(j.kind);
            }
            g.advance(&c, 1).unwrap();
        }
        assert_eq!(
            contacts,
            match way {
                Turn::Left => vec![Iron; 3],
                Turn::Right => vec![Mint; 3],
                Turn::Straight => vec![Iron, Mint, Mint],
            }
        );
        assert!(job(g.expedition.as_ref().unwrap(), Person::Hero).is_none());
    }
}

#[test]
fn two_workers_stay_at_opposite_nodes_for_all_three_beats() {
    use first_light::{Command::*, Data, Game};
    let data = Data::bundled().unwrap();
    let mut game = Game::new(&data, 7, 1);
    game.apply(&data, Delve(false)).unwrap();
    game.apply(&data, Steer(Turn::Straight)).unwrap();
    let e = game.expedition.as_mut().unwrap();
    let mut worker = e.party[0].clone();
    worker.actor = Person::Nella;
    worker.slot = 2;
    e.party.push(worker);
    for elapsed in [30, 60, 90] {
        e.phase = Phase::Forage {
            remaining: 120 - elapsed,
        };
        for (who, kind) in [(Person::Hero, Iron), (Person::Nella, Mint)] {
            let j = job(e, who).unwrap();
            assert_eq!(j.kind, kind);
            assert!(!j.double);
            assert_eq!(j.at, j.hit);
            let mut root = Transform::IDENTITY;
            body(e, who, &mut root);
            let at = root.transform_point(j.tool().transform_point(kind.head()));
            assert!(at.distance(kind.contact()) < 0.001);
            assert!(pose_part(Part::Chip(kind, 0), Some(j)).is_some());
        }
    }
}
