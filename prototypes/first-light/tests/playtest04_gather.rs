//! Pre-fifth-playtest visits use the single-window contract even when they
//! continue in a build that supports three contacts. Exercise all 1,152 stops.
use first_light::{Command::*, *};
#[test]
fn node_replay() {
    let c = Data::bundled().unwrap();
    assert_eq!(Expedition::HARVEST_ODDS, 65);
    for seed in 0..192 {
        for way in Turn::ALL {
            let mut g = Game::new(&c, seed, 1);
            g.apply(&c, Delve(false)).unwrap();
            g.apply(&c, Steer(way)).unwrap();
            // Old saves omitted the new per-stop data entirely.
            g.expedition.as_mut().unwrap().trail[0].verge = None;
            g.validate(&c).unwrap();
            let walk = g.expedition.as_ref().unwrap().forest[0].ticks;
            g.advance(&c, walk - walk / 3).unwrap();
            for timed in [false, true] {
                let mut v = g.clone();
                let tick = |v: &Game| v.expedition.as_ref().unwrap().tick;
                let start = tick(&v);
                for left in (1..=2 * HZ).rev() {
                    let t = v.expedition.as_ref().unwrap();
                    assert_eq!(t.phase, Phase::Forage { remaining: left });
                    let hit = timed && left <= HZ + 1;
                    assert_eq!(t.harvest_window(), !hit && left > 60 && left <= 96);
                    assert_eq!(t.trail[0].collected, left <= 60);
                    if timed && left == 62 {
                        v.apply(&c, Gather).unwrap();
                        assert!(v.apply(&c, Gather).is_err());
                        if seed == 7 {
                            v = ron::from_str(&ron::to_string(&v).unwrap()).unwrap();
                        }
                    }
                    v.advance(&c, 1).unwrap();
                }
                let t = v.expedition.as_ref().unwrap();
                assert_eq!(
                    t.phase,
                    Phase::Trail {
                        remaining: walk / 3
                    }
                );
                assert_eq!(t.tick - start, 120);
                assert_eq!(t.pack, t.trail[0].harvest);
                assert_eq!(t.wins, 0);
                assert_eq!(t.trail[0].timed_pick, timed);
                assert_eq!(
                    t.pack.values().sum::<u32>(),
                    2 + u32::from(t.trail[0].extra_pick)
                );
                println!(
                    "sample {seed} {way:?} {timed} {walk} {start} {} {:?}",
                    t.tick, t.pack
                );
            }
        }
    }
}
