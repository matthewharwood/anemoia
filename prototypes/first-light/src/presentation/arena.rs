//! Encounter geometry in the outgoing survey cell. Screen left is local
//! -X even after a bend. Endpoints, footsteps, sparks and aim use this basis.
use super::{ENEMY, ally_pos, land::wood, road};
use ArrivalSide::*;
use bevy::prelude::*;
use first_light::{ArrivalSide, Class, Expedition, Phase};
use std::f32::consts::{PI, TAU};

fn ease(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}

/// Rejoin the normal departure marks after the formation dissolves. This
/// also makes the first walking frame independent of the previous fight.
pub(super) fn focus(t: &Expedition) -> f32 {
    if let Some((_, f)) = wood::progress(t) {
        return ease((f - 0.67) / 0.31);
    }
    t.fell_at.map_or(1., |at| {
        1. - ease((t.tick.saturating_sub(at) as f32 - 31.) / 55.)
    })
}

/// The overhead view opens as the front formation settles. Blend the
/// two-handed grip on exactly the same ticks, including the return to walking.
pub(super) fn front_weight(t: &Expedition) -> f32 {
    if t.approach() == Front { focus(t) } else { 0. }
}

fn ring(rank: u8) -> Vec3 {
    let theta = TAU * f32::from(rank) / 6.;
    let z = theta.sin();
    let span = if rank == 4 || rank == 5 { 4.55 } else { 3.56 };
    Vec3::new(span * theta.cos(), 0., 2.48 * z - 0.39)
}

pub(super) fn home(t: &Expedition, rank: u8) -> Vec3 {
    match t.approach() {
        Right => ENEMY,
        Left | Surprise => ENEMY.with_x(-ENEMY.x),
        Front => Vec3::new(0., 0., -2.47),
        Pincer => Vec3::new(if rank == 0 { 3.65 } else { -3.65 }, 0., -0.39),
        Circle => ring(rank),
    }
}

pub(super) fn lane(t: &Expedition, slot: usize) -> Vec3 {
    lane_for(t.approach(), slot)
}
pub(super) fn lane_for(side: ArrivalSide, slot: usize) -> Vec3 {
    match side {
        Right => ally_pos(slot),
        Left | Surprise => {
            // Put frontliners on the threat side without making the party
            // pass through itself. Travel lanes open into two offset rows.
            let a = ally_pos(slot);
            a.with_x(-a.x)
        }
        Front | Circle | Pincer => {
            let front = slot < 3;
            let x = [0., -1.48, 1.48, 0.75, -0.8, 2.1][slot];
            let z = if front { -0.69 } else { 0.87 };
            Vec3::new(x, 0., z + if side == Front { 1.06 } else { 0. })
        }
    }
}
pub(super) fn ally(t: &Expedition, slot: usize) -> Vec3 {
    ally_pos(slot).lerp(lane(t, slot), focus(t))
}
fn bearing(v: Vec3) -> f32 {
    v.x.atan2(v.z)
}
fn turn(from: f32, to: f32, weight: f32) -> f32 {
    from + ((to - from + PI).rem_euclid(TAU) - PI) * weight
}
pub(super) fn ranged(class: Class) -> bool {
    matches!(
        class,
        Class::Ranger | Class::Bellweaver | Class::Lensmaker | Class::Mage
    )
}
pub(super) fn flank(side: ArrivalSide, slot: usize) -> f32 {
    match side {
        Left | Surprise => -1.,
        Pincer | Circle if slot == 1 || slot == 4 => -1.,
        _ => 1.,
    }
}
/// Open the chest to the side camera. The arms supply the draw or chord.
pub(super) fn stance(class: Class, side: ArrivalSide, slot: usize, facing: f32) -> f32 {
    match (class, side) {
        // Stand across the shot. The arrow lies across the chest and
        // starts to the right of the feet, so aim slightly in from there.
        (Class::Ranger, Front) => facing - 1.13,
        (Class::Bellweaver, Front) => PI + 0.84,
        (Class::Ranger | Class::Bellweaver, _) => flank(side, slot) * 0.48,
        _ => facing,
    }
}
pub(super) fn stand(
    t: &Expedition,
    slot: usize,
    step: Vec3,
    angle: f32,
    attack: f32,
    class: Class,
) -> (Vec3, f32) {
    let attack = if ranged(class) { 0. } else { attack };
    if t.trail.is_empty() {
        return (
            step + Vec3::X * attack * 0.75,
            stance(class, Right, slot, angle),
        );
    }
    let side = t.approach();
    let k = focus(t);
    let start = ally_pos(slot);
    let end = lane(t, slot);
    let rank = t
        .party
        .iter()
        .find(|f| f.slot as usize == slot)
        .map_or_else(|| t.target_rank(), |f| t.hit_rank(Some(f.actor)));
    let lunge = (home(t, rank) - end).normalize_or_zero();
    let facing = match side {
        Left | Surprise => -0.99,
        Right => 0.99,
        Front if class == Class::Ranger => bearing(lunge),
        Front => PI,
        Circle | Pincer => bearing(lunge),
    };
    // Blend out of the actual curved walk before rotating to the new threat.
    let mut feet = if wood::progress(t).is_some() {
        step
    } else {
        step + (end - start) * k
    };
    feet += lunge * attack * 0.63;
    let aim = turn(stance(class, side, slot, facing), bearing(lunge), attack);
    (feet, turn(angle, aim, k))
}

/// Radial paths stay separate all the way from the trees to the attack
/// marks. The coordinated strike rotates through the visible ring.
pub(super) fn entry(t: &Expedition, rank: u8, progress: f32) -> road::Arrival {
    if t.forest.get(t.step).is_some_and(|leg| leg.foe == "marrow") {
        // The soil stays attached to the cell. The limbs supply the motion.
        return road::Arrival {
            offset: Vec3::ZERO,
            bank: 0.,
            ash: 0.,
        };
    }
    let mut a = road::arrival(t, progress);
    let facing = t.approach();
    let f = ((progress - 0.68) / 0.30).clamp(0., 1.);
    let travel = 1. - ease(f);
    match facing {
        Front => {
            // The head-on approach has depth, without side drift.
            a.offset = Vec3::new(0., a.offset.y * 0.65, -7.5 * travel);
        }
        Pincer | Circle => {
            let outward = home(t, rank).normalize_or_zero();
            // On the near arc, ground travel starts just below the
            // framing line. The far arc runs down the whole trail.
            let distance = if outward.z > 0.4 { 2.1 } else { 4.5 };
            a.offset = outward * (distance * travel);
            a.offset.y = 0.45 * (f * PI).sin().max(0.)
                + (rank as f32 * 1.2 + f * 9.).sin().abs() * 0.18 * travel;
            a.bank = outward.x * (f * PI).sin() * 0.32;
            a.ash = (1.03 - 3.7 * f).max(0.);
        }
        Left | Right => {
            a.offset.x = a.offset.x.signum() * 4.7 * travel;
            a.ash = (1.03 - 3.4 * f).max(0.);
        }
        Surprise => {}
    }
    a
}

/// Simulated time drives both sides of contact. The main attack rocks back
/// and pounces. The secondary coils sideways, slices across, then unwinds.
/// Only the live attacker winds up. Contact keeps the original victim even
/// after the attack counter has advanced or someone fell.
pub(super) fn blow(
    t: &Expedition,
    c: &first_light::Data,
    rank: u8,
    origin: Vec3,
    radius: f32,
) -> Transform {
    if t.phase != Phase::Fight || !t.enemy_alive(rank) {
        return Transform::IDENTITY;
    }
    let recovery = t
        .enemy_blow
        .filter(|&(r, tick, _, _)| r == rank && t.tick.saturating_sub(tick) < 18);
    let (secondary, who, wind, hit) = if let Some((_, tick, strong, target)) = recovery {
        (
            strong,
            target,
            0.,
            1. - ease(t.tick.saturating_sub(tick) as f32 / 18.),
        )
    } else if rank == t.next_attacker() && t.attack_in <= 26 {
        let Some(target) = t.next_target(c) else {
            return Transform::IDENTITY;
        };
        let phase = 1. - t.attack_in as f32 / 26.;
        let strike = ease((phase - 0.59) / 0.41);
        (
            t.enemy_move(c).1,
            target,
            ease(phase / 0.59) * (1. - strike),
            strike,
        )
    } else {
        return Transform::IDENTITY;
    };
    let slot = t
        .party
        .iter()
        .find(|a| a.actor == who)
        .map_or(0, |f| f.slot as usize);
    let origin = origin.with_y(0.);
    let dir = (lane(t, slot) - origin).normalize_or_zero();
    // Sweep the attacker's measured body along its aim. Stop at the
    // first occupied lane, even when a ranged attack points at the rear.
    // A large shell already beside the party can use the anticipation
    // and head dip without hiding the victim behind a whole-body lunge.
    let clearance = (radius + 0.46).max(0.94);
    let mut reach: f32 = if secondary { 1.54 } else { 1.12 };
    for member in t.party.iter().filter(|f| f.hp > 0 || f.actor == who) {
        let gap = lane(t, member.slot as usize) - origin;
        let along = gap.dot(dir);
        let lateral = gap - dir * along;
        let overlap = clearance * clearance - lateral.length_squared();
        if along > 0. && overlap > 0. {
            reach = reach.min((along - overlap.sqrt()).max(0.));
        }
    }
    let drive = 0.45 + 0.55 * ease(reach / 0.8);
    let sweep = if secondary {
        (hit * 0.72 - wind * 0.61) * drive
    } else {
        0.
    };
    let pitch = if secondary {
        0.16 * hit * drive - 0.15 * wind
    } else {
        0.36 * hit * drive - 0.30 * wind
    };
    let lift = (hit * (1. - hit)) * if secondary { 0.48 } else { 0.97 };
    let axis = Vec3::Y.cross(dir);
    Transform {
        translation: dir * (reach * hit - wind * 0.28) + Vec3::Y * lift + axis * (sweep * 0.32),
        rotation: Quat::from_rotation_y(sweep) * Quat::from_axis_angle(axis, pitch),
        scale: Vec3::new(
            1. + wind * 0.075,
            1. - wind * 0.13 + hit * 0.025,
            1. + wind * 0.075,
        ),
    }
}

pub(super) fn hostile(t: &Expedition, rank: u8, boss: bool) -> (Vec3, f32, f32) {
    let side = t.approach();
    let mut foot = home(t, rank);
    let mut size = match side {
        Circle => {
            if rank == 0 {
                0.67
            } else if foot.z > 0. {
                0.46
            } else {
                0.55
            }
        }
        Pincer => {
            if rank == 0 {
                0.75
            } else {
                0.69
            }
        }
        _ => 1.,
    };
    let angle = match side {
        Left | Surprise => {
            if boss {
                0.58
            } else {
                1.08
            }
        }
        Right => {
            if boss {
                -0.58
            } else {
                -1.08
            }
        }
        Front => 0.,
        _ => bearing(-foot),
    };
    let direction = if side.bodies() > 1 {
        (-foot).normalize_or_zero()
    } else {
        (lane(t, 0) - foot).normalize_or_zero()
    };
    if let Some(hit) = t.last_struck_at(rank) {
        let a = (t.tick.saturating_sub(hit) as f32 / 18.).min(1.);
        foot -= direction * (PI * a).sin() * 0.33;
    }

    if side.bodies() > 1 {
        let drift = t.tick as f32 * 0.031 + f32::from(rank) * 1.25;
        foot += direction * drift.sin() * 0.12;
        size *= 1. + drift.cos() * 0.018;
    }
    (foot, angle, size)
}

/// Keep the near edge of a surround clear of the action strip. Follow
/// the same easing curve as the party so there is no cut on either end.
pub(super) fn camera(t: &Expedition, tr: &mut Transform) {
    // Give the branch its own sightline. The usual low pursuit camera puts
    // the entire log behind the party on straight roads.
    if t.jump_contact().is_some()
        && let Some((leg, at)) = wood::progress(t)
    {
        let w = ease((at - 0.22) / 0.13) * (1. - ease((at - 0.55) / 0.11));
        if w > 0. {
            let z = wood::LENGTH * (1. - wood::smooth(at));
            let turn = Quat::from_rotation_y(wood::local_yaw(leg, z));
            let focus = wood::position(leg, z);
            let raised = Transform::from_translation(focus + turn * Vec3::new(-0.85, 4.77, 5.32))
                .looking_at(focus + turn * Vec3::new(0., 0.59, -1.61), Vec3::Y);
            tr.translation = tr.translation.lerp(raised.translation, w);
            tr.rotation = tr.rotation.slerp(raised.rotation, w);
        }
    }
    if let Some((leg, f)) = wood::progress(t)
        && leg.foe == "marrow"
    {
        // Look past the shoulder toward the break in the soil. Clear
        // the outgoing camera axis again before the first attack.
        let k = ease((f - 0.674) / 0.11) * (1. - ease((f - 0.90) / 0.1));
        if k > 0. {
            let side = home(t, 0).x.signum();
            let aim = tr.translation + *tr.forward() * 9.14;
            tr.translation += Vec3::new(1.92 * side, 0.94, -0.48) * k;
            tr.look_at(aim + Vec3::new(0.46 * side, -0.39, 0.) * k, Vec3::Y);
        }
        return;
    }
    let bulk = t
        .party
        .iter()
        .filter(|actor| actor.hp > 0)
        .map(|f| 1. + f32::from(f.talent.is_some()) * 0.58)
        .sum::<f32>();
    let extra = (match t.approach() {
        Circle => 2.86,
        Pincer => 1.34,
        Front => 1.92,
        _ => 0.28,
    } + ((bulk - 1.) * 0.235).min(1.66))
        * focus(t);
    if extra <= 0. {
        return;
    }
    let aim = tr.translation + *tr.forward() * 9.14;
    tr.translation += Vec3::new(0., extra, extra * 0.32);
    // Leave a band above a head-on approach for the health and catch UI.
    let offset = if t.approach() == Front { 0.12 } else { -0.17 };
    tr.look_at(aim + Vec3::Y * (extra * offset), Vec3::Y);
}

#[test]
fn ranged_casts_hold_their_marks_while_melee_still_advances() {
    use first_light::{Command::Delve, Data, Game};
    let data = Data::bundled().unwrap();
    let mut g = Game::new(&data, 1, 0);
    g.apply(&data, Delve(false)).unwrap();
    let e = g.expedition.as_mut().unwrap();
    e.phase = Phase::Fight;
    for side in [Right, Left, Surprise, Front, Pincer, Circle] {
        e.trail.last_mut().unwrap().side = side;
        for slot in 0..6 {
            let stand_at = |class, h| stand(e, slot, ally_pos(slot), 0.91, h, class);
            for class in [
                Class::Ranger,
                Class::Bellweaver,
                Class::Lensmaker,
                Class::Mage,
            ] {
                assert_eq!(stand_at(class, 0.), stand_at(class, 1.));
            }
            let sword = |h| stand_at(Class::Warden, h).0;
            assert!((sword(0.).distance(sword(1.)) - 0.63).abs() < 0.001);
        }
    }
}

#[test]
fn six_independent_lanes_close_into_a_ring_without_a_handoff_jump() {
    use first_light::{Command::Delve, Data, Game};
    let data = Data::bundled().unwrap();
    let mut g = Game::new(&data, 1, 0);
    g.apply(&data, Delve(false)).unwrap();
    let e = g.expedition.as_mut().unwrap();
    for side in [Left, Right, Front, Pincer, Circle, Surprise] {
        e.trail.last_mut().unwrap().side = side;
        let mut last = vec![];
        for i in 0..side.bodies() {
            let end = home(e, i);
            let start = entry(e, i, 0.78);
            let final_mark = entry(e, i, 1.);
            assert!(
                final_mark.offset.length() < 0.001
                    && final_mark.bank.abs() < 0.001
                    && final_mark.ash <= 0.
            );
            match side {
                Front => assert!(start.offset.z < -4. && start.offset.x.abs() < 0.0001),
                Left => assert!(start.offset.x < -2.),
                Right => assert!(start.offset.x > 2.),
                Surprise => assert!(start.offset.x < -2. && start.offset.y > 4.),
                Pincer | Circle => assert!(end.dot(start.offset) > 1.),
            }
            for prev in &last {
                assert!(end.distance(*prev) > 1.8);
            }
            last.push(end);
        }
        if side == Circle {
            for i in 0..6 {
                let a = last[i];
                let b = last[(i + 1) % 6];
                assert!(a.cross(b).y < -0.5);
            }
        }
        if side == Pincer {
            assert!(last[0].x * last[1].x < -8.);
        }
    }
}
