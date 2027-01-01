//! Mark a place beside the wearer, without inheriting their sword swing,
//! scaled breath, turn inertia or fall. Fliers orbit a shoulder. Weight-bearing
//! companions bound along the ground beside the rear foot.
use super::{Body, Current, Model, Play, arena, frozen, land::wood};
use bevy::prelude::*;
use first_light::{ArrivalSide, Person};

#[derive(Component)]
pub(super) struct Partner {
    who: Person,
    flies: bool,
    scale: f32,
    base: f32,
}
impl Partner {
    pub(super) fn measure(who: Person, model: &Model, shape: &str) -> Self {
        let flies = matches!(
            shape,
            "louse"
                | "moth"
                | "orb"
                | "bell"
                | "knell"
                | "vesper"
                | "kite"
                | "wisp"
                | "pipit"
                | "rook"
        );
        let mut lo = Vec3::splat(f32::MAX);
        let mut hi = Vec3::splat(f32::MIN);
        for &p in &model.solid.p {
            let point = Vec3::from_array(p);
            lo = lo.min(point);
            hi = hi.max(point);
        }
        let span = (hi - lo).max_element().max(0.1);
        let scale =
            ((if flies { 0.46 } else { 0.58 }) / span).min(if flies { 0.211 } else { 0.27 });
        Self {
            who,
            flies,
            scale,
            base: if lo.y.is_finite() && lo.y.abs() < 8. {
                lo.y
            } else {
                0.
            },
        }
    }
}
// Place battle companions in the gaps between silhouettes, independent
// of a wearer's attack yaw. Mirror the flanks when attacked from the left.
// Ground creatures step forward into view, fliers hold an open shoulder.
fn station(side: ArrivalSide, slot: u8, flies: bool) -> Vec3 {
    use ArrivalSide::*;
    let across = match side {
        Circle | Pincer | Front => {
            if matches!(slot, 1 | 4) {
                -1.
            } else {
                1.
            }
        }
        Left | Surprise => {
            if slot != 0 {
                1.
            } else {
                -1.
            }
        }
        Right => {
            if slot != 0 {
                -1.
            } else {
                1.
            }
        }
    };
    if flies {
        // Let the leader's companion clear a low opponent's head on entry.
        let flank = matches!(side, Left | Surprise | Right);
        let altitude = if flank && slot == 0 { 0.57 } else { 0. };
        Vec3::new(across * 0.69, altitude, 0.17)
    } else if side == Circle && slot < 3 {
        // The near pair's number plates project onto the outside ankles.
        // Keep the three ground companions on the inside of that ring.
        let across = [0., 0.59, -0.59][usize::from(slot)];
        Vec3::new(across, 0., if slot == 0 { 1.08 } else { 0.82 })
    } else {
        Vec3::new(
            across * 0.51,
            0.,
            if matches!(side, Left | Right | Surprise) {
                0.44
            } else {
                0.74
            },
        )
    }
}

pub(super) fn pose(
    play: Res<Play>,
    current: Res<Current>,
    actors: Query<(&Body, &Transform, &Visibility)>,
    mut pairs: Query<(&Partner, &mut Transform, &mut Visibility), Without<Body>>,
) {
    if frozen(&play, &current) {
        return;
    }
    let run = play.game.expedition.as_ref();
    for (pair, mut tr, mut visible) in &mut pairs {
        let Some((_, mark, shown)) = actors
            .iter()
            .find(|(body, _, _)| body.actor == Some(pair.who))
        else {
            *visible = Visibility::Hidden;
            continue;
        };
        let fighter = run.and_then(|e| e.party.iter().find(|a| a.actor == pair.who));
        if fighter.is_some_and(|f| f.hp == 0) {
            *visible = Visibility::Hidden;
            continue;
        }
        *visible = *shown;
        let slot = fighter.map_or(0, |a| a.slot);
        let side = if matches!(slot, 1 | 3 | 4) { -1. } else { 1. };
        let time = run.map_or(play.real_time, |e| e.tick as f32 / first_light::HZ as f32);
        let phase = time * 2.35 + slot as f32 * 1.24;
        let direction = (mark.rotation * Vec3::Z).with_y(0.).normalize_or_zero();
        let beside = Vec3::Y.cross(direction) * side;
        let gait = if run.is_some_and(|e| matches!(e.phase, first_light::Phase::Trail { .. })) {
            (phase * 3.9).sin().abs()
        } else {
            0.
        };
        let alert = fighter.and_then(|f| f.last_special).map_or(0., |at| {
            let dt = run.unwrap().tick.saturating_sub(at) as f32 / 34.;
            (dt.min(1.) * std::f32::consts::PI).sin()
        });
        let following = beside * 0.51 - direction * 0.49;
        let offset = run.map_or(following, |t| {
            let open = wood::rotation(t) * station(t.approach(), slot, pair.flies);
            following.lerp(open, arena::focus(t))
        });
        let mut p = mark.translation + offset + beside * phase.cos() * 0.042;
        if pair.flies {
            p.y += 1.12 + phase.sin() * 0.085 + alert * 0.2;
        } else {
            p.y = p.y.max(0.) + 0.02 + 0.13 * gait + 0.16 * alert;
        }
        p.y -= pair.base * pair.scale;
        *tr = Transform::from_translation(p)
            .with_rotation(Quat::from_rotation_y(
                direction.x.atan2(direction.z) - side * (0.18 + 0.15 * phase.cos()),
            ))
            .with_scale(Vec3::splat(pair.scale));
    }
}
