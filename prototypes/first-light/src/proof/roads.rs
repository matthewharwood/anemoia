//! Locate a requested frame by playing the ordinary rules in memory.
//! Plays out losses, opens reports, and never assigns an HP or journal value.
use super::*;
use first_light::{Command::*, Phase, Turn};

pub(super) fn seek(p: &mut Play, kind: &str) {
    let target = kind.parse::<usize>().ok();
    let guest = kind.strip_prefix("guest-");
    let level = kind
        .strip_prefix("view-")
        .or_else(|| kind.strip_prefix("straight-"))
        .and_then(|k| k.parse::<usize>().ok());
    let heading = kind
        .strip_prefix("heading-")
        .and_then(|k| k.parse::<usize>().ok());
    let ending = kind
        .strip_prefix("ending-")
        .and_then(|k| k.parse::<usize>().ok());
    let book = kind
        .strip_prefix("book-")
        .and_then(|k| k.parse::<usize>().ok());
    let mut found = false;
    for _ in 0..115 {
        p.game.apply(&p.data, Delve(false)).unwrap();
        for _ in 0..180000 {
            let Some(t) = p.game.expedition.as_ref() else {
                break;
            };
            if let Some(story) = t.path() {
                let stop = story.stop;
                let n = p.game.memories.len();
                let first = stop.step == 0;
                let rank = p.data.wood.rank(stop);
                let last = p.data.wood.read(stop).unwrap().0.last(stop);
                let reward = t.phase == Phase::Crossing { remaining: 125 };
                let fork = t.fork_left().is_some();
                let on_road = matches!(t.phase,Phase::Trail{remaining} if remaining==t.forest[t.step].ticks/2);
                let in_fight = t.tick == t.began + 8 && t.phase == Phase::Fight;
                if kind.starts_with("straight-") && level == Some(rank) && first && fork {
                    assert!(t.possible(Turn::Straight), "no straight route for {kind}");
                    p.game.apply(&p.data, Steer(Turn::Straight)).unwrap();
                    continue;
                }
                if guest == Some(t.foe_key(&p.data)) && in_fight
                    || target == Some(n + 1) && fork
                    || heading == Some(rank) && first && fork
                    || ending == Some(rank) && last && reward
                    || book == Some(rank) && stop.step == 10 && fork
                    || level == Some(rank) && first && on_road
                    || match kind {
                        "start" | "read" | "guide" | "open" | "city" | "map" | "foes" | "trips" => {
                            fork
                        }
                        "tired" | "tired-journal" => {
                            // Same natural Auto pick before and after commitment.
                            let line = p.data.wood.read(stop).unwrap().1;
                            let auto = t.forest[t.step].branch();
                            let effect = line.effect(auto, story.offers);
                            if line.by_turn(auto).1 != effect
                                && if kind == "tired" {
                                    fork
                                } else {
                                    reward
                                        && p.game.memories.last().is_some_and(|m| {
                                            m.stop == stop
                                                && m.way == auto
                                                && m.benefit == Some(effect)
                                        })
                                }
                            {
                                eprintln!(
                                    "No caster at choice, {auto:?}: {:?} replaced by {effect:?}",
                                    line.by_turn(auto).1
                                );
                                true
                            } else {
                                false
                            }
                        }
                        "active" => on_road,
                        "fight" => in_fight,
                        "win" => reward,
                        "chest" => reward && t.trail.last().is_some_and(|n| n.chest.is_some()),
                        "mini" => {
                            reward
                                && t.trail
                                    .last()
                                    .is_some_and(|n| n.chest == Some(first_light::Chest::Dragon))
                        }
                        "late" => last && reward,
                        "end" => reward && n == p.data.wood.len(),
                        _ => false,
                    }
                {
                    eprintln!(
                        "Road {kind}, trip {} F{} s{}, {} tick {}, {} {}.{} memories {n}",
                        t.id,
                        t.depth(),
                        t.step + 1,
                        t.foe_key(&p.data),
                        t.tick,
                        rank,
                        stop.street.key(),
                        stop.step + 1
                    );
                    p.game.validate(&p.data).unwrap();
                    found = true;
                    break;
                }
                if matches!(kind, "active" | "win" | "fight") {
                    if fork && t.possible(Turn::Straight) {
                        p.game.apply(&p.data, Steer(Turn::Straight)).unwrap();
                    } else if t.lantern_window().is_some() {
                        p.game.apply(&p.data, Follow).unwrap();
                    }
                }
            }
            p.game.advance(&p.data, 1).unwrap();
        }
        if found {
            break;
        }
        if p.game.expedition.is_some() {
            p.game.apply(&p.data, Retreat).unwrap();
        }
        p.game.apply(&p.data, Dismiss).unwrap();
        if p.game.memories.len() == p.data.wood.len() {
            break;
        }
    }
    assert!(found, "unreached window road {kind}");
}
