//! Fourth playtest checks, using the native chapter and in-memory visits.
use first_light::{Command::*, *};

fn company(c: &Data) -> Game {
    let mut w = scenario::Walk::start(c, 7);
    w.opening().unwrap();
    w.stops["party"].clone()
}
fn reload(g: &Game, c: &Data) -> Game {
    g.validate(c).unwrap();
    let bytes = ron::to_string(g).unwrap();
    let restored: Game = ron::from_str(&bytes).unwrap();
    restored.validate(c).unwrap();
    assert_eq!(*g, restored);
    restored
}

#[test]
fn actual_guard_is_individual_limited_and_saved() {
    let c = Data::bundled().unwrap();
    let mut g = company(&c);
    g.apply(&c, Delve(false)).unwrap();
    assert!(g.apply(&c, Follow).is_err());
    while g.expedition.as_ref().unwrap().lantern_window().is_none() {
        g.advance(&c, 1).unwrap();
    }
    for (guard, dead, want) in [
        (0, false, Some(8)),
        (52, false, Some(8)),
        (58, false, Some(2)),
        (60, false, Some(0)),
        (10, true, None),
        (12, true, None),
    ] {
        let mut v = g.clone();
        let member = &mut v.expedition.as_mut().unwrap().party[0];
        member.guard = guard;
        if dead {
            member.hp = 0;
        }
        let before = v.expedition.as_ref().unwrap().party.clone();
        v.apply(&c, Follow).unwrap();
        assert!(v.apply(&c, Follow).is_err());
        let mut v = reload(&v, &c);
        let t = v.expedition.as_ref().unwrap();
        for (old, f) in before.iter().zip(&t.party) {
            let expected = (old.hp > 0).then(|| 8.min(60 - old.guard));
            assert_eq!(expected, f.lantern_gain);
            assert_eq!(old.guard + expected.unwrap_or_default(), f.guard);
        }
        let f = &t.party[0];
        assert_eq!(f.lantern_gain, want);
        println!(
            "{} living={} Guard {guard} -> {} gain {want:?}",
            c.name(f.actor),
            !dead,
            f.guard
        );
        while v
            .expedition
            .as_ref()
            .is_some_and(|t| t.wins == 0 || t.step == 0)
        {
            v.advance(&c, 1).unwrap();
        }
        if let Some(t) = &v.expedition {
            assert!(!t.guided);
            assert!(t.party.iter().all(|f| f.lantern_gain.is_none()));
        }
    }
}

#[test]
fn every_combat_tick_is_exactly_on_its_own_pip() {
    let c = Data::bundled().unwrap();
    for assist in [false, true] {
        let mut g = company(&c);
        let mut counts = [0u32; 3];
        let mut completions = [0u32; 3];
        let mut longest = [0u32; 3];
        let mut resumes = [0u32; 3];
        for _ in 0..14 {
            g.apply(&c, Delve(false)).unwrap();
            let mut beats = 0;
            let mut hits = 0;
            let mut last = 0;
            for _ in 0..36000 {
                let Some(t) = g.expedition.as_ref() else {
                    break;
                };
                let kind = match t.landmark(&c, t.step) {
                    Some(Chest::Dragon) => 1,
                    Some(Chest::Vesper) => 2,
                    _ => 0,
                };
                let mark = t.encounter_pip(&c, t.step);
                let before = t.floor_fraction(&c);
                if t.phase == Phase::Fight {
                    assert_eq!(before.to_bits(), mark.to_bits());
                    counts[kind] += 1;
                    if t.last_hit != last {
                        hits += 1;
                        last = t.last_hit;
                    }
                    if beats == 1 && completions[kind] == 0 {
                        g.apply(&c, Pause).unwrap();
                        g.advance(&c, 30).unwrap();
                        g = reload(&g, &c);
                        assert_eq!(g.expedition.as_ref().unwrap().floor_fraction(&c), mark);
                        g.apply(&c, Pause).unwrap();
                    }
                    if assist && beats == 18 {
                        g.apply(&c, Assist).unwrap();
                    }
                    beats += 1;
                    if g.expedition.as_ref().unwrap().phase == Phase::Fight {
                        g.advance(&c, 1).unwrap();
                    }
                    if let Some(after) = &g.expedition {
                        assert_eq!(
                            after.floor_fraction(&c),
                            mark,
                            "combat and first reward must coincide"
                        );
                        if after.phase != Phase::Fight {
                            assert!(after.foe_hp == 0);
                            completions[kind] += 1;
                            longest[kind] = longest[kind].max(hits);
                            if completions[kind] == 1 {
                                println!(
                                    "assist={assist} floor {} section {} {kind} pip={mark:.7} frozen ticks={beats}, attacks={hits}",
                                    after.depth(),
                                    after.step + 1
                                );
                            }
                            beats = 0;
                            hits = 0;
                            last = 0;
                        }
                    }
                } else {
                    let depth = t.depth();
                    let previous = t.phase.clone();
                    g.advance(&c, 1).unwrap();
                    if let Some(after) = &g.expedition
                        && after.depth() == depth
                    {
                        let diff = after.floor_fraction(&c) - before;
                        assert!((0.0..0.002).contains(&diff), "{previous:?} jump {diff}");
                        if matches!(previous,Phase::Crossing {remaining:n} if n==4*HZ) {
                            assert!(diff > 0.);
                            resumes[kind] += 1;
                            if resumes.iter().all(|v| *v > 0) {
                                break;
                            }
                        }
                    }
                }
            }
            if resumes.iter().all(|v| *v > 0) {
                break;
            }
            if g.expedition.is_some() {
                g.apply(&c, Retreat).unwrap();
            }
            g.apply(&c, Dismiss).unwrap();
        }
        println!(
            "assist={assist} samples {counts:?}, clears {completions:?}, resumed {resumes:?}, attack maxima {longest:?}"
        );
        assert!(resumes.iter().all(|v| *v > 0));
        assert!(longest.iter().all(|v| *v >= 2));
    }
}

#[test]
fn approaches_are_reachable_replayable_and_preserve_recorded_legacy_sides() {
    use ArrivalSide::*;
    let c = Data::bundled().unwrap();
    let mut kinds = [0_u32; 6];
    let mut keepers = [false; 2];
    let mut legacy = false;
    for seed in 1..=48 {
        let mut g = company(&c);
        g.seed = seed;
        g.apply(&c, Delve(false)).unwrap();
        let mut left = false;
        let mut first_done = false;
        for _ in 0..27000 {
            let Some(t) = g.expedition.as_ref() else {
                break;
            };
            if let Some(h) = t.breaking_ground()
                && h > 0.43
            {
                assert!(t.lantern_window().is_none());
                let side = match t.approach() {
                    Left => 0,
                    Right => 1,
                    _ => panic!("pack or dropped skeleton"),
                };
                if !keepers[side] {
                    let mut copy = reload(&g, &c);
                    copy.apply(&c, Pause).unwrap();
                    copy.advance(&c, HZ).unwrap();
                    assert_eq!(copy.expedition.unwrap().breaking_ground(), Some(h));
                    keepers[side] = true;
                }
            }
            if t.tick == t.began && t.phase == Phase::Fight {
                let side = t.approach();
                if t.depth() == 1 {
                    left |= side == Left;
                }
                if t.depth() == 2 && !first_done {
                    assert!(left, "no left on floor one for seed {seed}");
                    first_done = true;
                }
                kinds[match side {
                    Left => 0,
                    Right => 1,
                    Front => 2,
                    Pincer => 3,
                    Circle => 4,
                    Surprise => 5,
                }] += 1;
                if !legacy && matches!(side, Front | Pincer | Circle) {
                    let mut old = g.clone();
                    let e = old.expedition.as_mut().unwrap();
                    let saved = e.forest[e.step].side(e.depth());
                    e.trail.last_mut().unwrap().side = saved;
                    assert_eq!(reload(&old, &c).expedition.unwrap().approach(), saved);
                    legacy = true;
                }
            }
            g.advance(&c, 1).unwrap();
        }
        assert!(first_done);
    }
    println!(
        "48 visits, [L,R,ahead,pincer,ring,surprise] {kinds:?}, keeper left/right {keepers:?}"
    );
    assert!(kinds.iter().all(|n| *n > 0) && legacy && keepers == [true, true]);
}

/// These files came from an untouched pre-roads simulation using the
/// bundled walkthrough and seed 7. Neither is a player profile.
#[test]
fn continue_pre_roads_in_flight_without_reassigning_a_side_or_paying_twice() {
    let c = Data::bundled().unwrap();
    let dir =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/before-window-roads");
    for (file, trip, floor, tick, foe, hp, next, way) in [
        ("guided.ron", 5, 1, 153, "skimmer", 37, 92, Turn::Straight),
        ("fight.ron", 6, 2, 6008, "crown", 136, 107, Turn::Left),
    ] {
        let source = dir.join(file);
        let original = std::fs::read(&source).unwrap();
        let mut g = Game::load(&c, &source).unwrap();
        let t = g.expedition.as_ref().unwrap();
        assert_eq!((t.id, t.depth(), t.tick), (trip, floor, tick));
        assert_eq!((t.foe_key(&c), t.foe_hp, t.attack_in), (foe, hp, next));
        let n = t.trail.last().unwrap();
        assert!(n.chosen && n.committed && t.guided && t.path().is_none());
        assert_eq!((t.approach(), n.turn), (ArrivalSide::Right, way));
        assert_eq!(
            t.party.iter().map(|p| p.guard).collect::<Vec<_>>(),
            [8, 8, 20]
        );
        assert!(t.party.iter().all(|p| p.lantern_gain.is_none()));
        assert!(g.memories.is_empty());
        assert!(g.apply(&c, Follow).is_err());
        let mut g = reload(&g, &c);
        let mut checked = false;
        for _ in 0..HZ * 90 {
            let t = g.expedition.as_ref().unwrap();
            if t.path().is_some() {
                assert_eq!(
                    t.path().unwrap().stop,
                    Stop {
                        street: Street::Post,
                        step: 0
                    }
                );
                assert!(!t.guided);
                if t.lantern_window().is_some() {
                    let guards = t.party.clone();
                    g.apply(&c, Follow).unwrap();
                    for (old, new) in guards.iter().zip(&g.expedition.as_ref().unwrap().party) {
                        assert_eq!(
                            new.lantern_gain,
                            (old.hp > 0).then_some(8.min(60 - old.guard))
                        );
                    }
                    assert!(g.apply(&c, Follow).is_err());
                    checked = true;
                    break;
                }
            } else {
                assert_eq!(t.approach(), ArrivalSide::Right);
            }
            g.advance(&c, 1).unwrap();
        }
        assert!(checked, "no next light for {file}");
        reload(&g, &c);
        assert_eq!(std::fs::read(&source).unwrap(), original);
        println!(
            "{file} resumed trip {trip} tick {tick} {foe} HP {hp} Right, kept 8/8/20, first new light credited once"
        );
    }
}
