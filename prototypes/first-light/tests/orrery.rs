//! ARE-377. Traverse the authored doors without the map rules of Lantern Wood.
use first_light::{Command::*, scenario::Walk, *};

fn restore(g: &Game, c: &Data) -> Game {
    let saved = ron::to_string(g).unwrap();
    let loaded: Game = ron::from_str(&saved).unwrap();
    loaded.validate(c).unwrap();
    assert_eq!(g, &loaded);
    loaded
}

#[test]
fn bridge_carries_both_visits_manual_or_auto_without_extra_encounters() {
    let c = Data::bundled().unwrap();
    let mut walk = Walk::start(&c, 91);
    walk.opening().unwrap();
    for (stop, sun) in [("party", false), ("moon", true)] {
        for manual in [false, true] {
            let mut g = walk.stops[stop].clone();
            g.apply(&c, Depart(Route::Orrery, false)).unwrap();
            let mut addresses = vec![];
            let mut steps = [0; 2];
            let mut enemies = Vec::new();
            for _ in 0..120 * HZ {
                let Some(t) = &g.expedition else { break };
                assert!(t.walks_dial());
                assert!(t.survey.is_none() && t.trail.is_empty());
                assert!(t.fork_left().is_none());
                if let Phase::Trail { remaining } = t.phase {
                    let n = t.step;
                    steps[n] += 1;
                    if steps[n] == 1 {
                        assert_eq!(remaining, t.forest[n].ticks);
                        addresses.push(g.here());
                        assert_eq!(n, t.wins as usize);
                    }
                    if remaining == t.forest[n].ticks / 2 {
                        g.apply(&c, Pause).unwrap();
                        let frozen = restore(&g, &c);
                        g.advance(&c, 180).unwrap();
                        assert_eq!(frozen, g);
                        g = frozen;
                        g.apply(&c, Pause).unwrap();
                    }
                } else if t.phase == Phase::Fight && t.tick == t.began {
                    enemies.push(t.foe_key(&c).to_owned());
                } else if manual && t.step == 0 && matches!(t.phase, Phase::Crossing { .. }) {
                    g.apply(&c, Continue).unwrap();
                    continue;
                }
                g.advance(&c, 1).unwrap();
            }
            assert_eq!(steps, [5 * HZ, 6 * HZ]);
            assert_eq!(addresses.len(), 2);
            assert_ne!(addresses[0], addresses[1]);
            assert_eq!(enemies, ["snail", "dial"]);
            assert!(g.expedition.is_none() && g.reading);
            assert_eq!(g.receipts[0].reason, Reason::Passage);
            assert!(g.has("read_dial"));
            assert_eq!(g.has("sun_seen"), sun);
            assert_eq!(g.here(), c.home());
            restore(&g, &c);
            eprintln!("{stop} manual={manual}, walk {steps:?}, fights {enemies:?}, sun={sun}");
        }
    }
}
#[test]
fn old_saved_dial_fights_stay_in_combat_and_pay_the_same_rewards() {
    let c = Data::bundled().unwrap();
    let mut walk = Walk::start(&c, 7);
    walk.opening().unwrap();
    for name in ["moon-dial", "sun-dial"] {
        let mut current = walk.stops[name].clone();
        let mut older = current.clone();
        let run = older.expedition.as_mut().unwrap();
        assert_eq!(run.phase, Phase::Fight);
        // Empty path is the legacy direct-entry encoding. Keep all combat,
        // progression, RNG and settlement state untouched.
        run.forest.clear();
        older = restore(&older, &c);
        assert!(!older.expedition.as_ref().unwrap().walks_dial());
        for g in [&mut older, &mut current] {
            g.advance(&c, HZ * 90).unwrap();
            assert!(g.reading);
            assert_eq!(g.receipts[0].reason, Reason::Passage);
        }
        assert_eq!(older, current);
    }
    let mut broken = walk.stops["orrery-entry"].clone();
    broken.expedition.as_mut().unwrap().forest[1].ticks = 1;
    assert!(broken.validate(&c).is_err());
}
