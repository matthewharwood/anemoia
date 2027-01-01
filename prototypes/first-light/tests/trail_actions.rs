//! New road decisions use only the current visit. Desktop replay and
//! the domain both round-trip the same state, including queued inputs.
use first_light::{Command::*, *};
fn reload(g: &Game, c: &Data) -> Game {
    let same: Game = ron::from_str(&ron::to_string(g).unwrap()).unwrap();
    same.validate(c).unwrap();
    assert_eq!(*g, same);
    same
}
fn ready(c: &Data, seed: u64) -> Game {
    let mut g = Game::new(c, seed, 100);
    g.apply(c, Delve(false)).unwrap();
    g
}
fn run(g: &Game) -> &Expedition {
    g.expedition.as_ref().unwrap()
}
#[test]
fn paired_active_and_auto_steps_use_the_same_time_and_one_brass_on_contact() {
    let c = Data::bundled().unwrap();
    for seed in 0..12 {
        let mut g = ready(&c, seed);
        assert!(g.apply(&c, Jump).is_err());
        for _ in 0..30 * HZ {
            if run(&g).jump_window().is_some() {
                break;
            }
            g.advance(&c, 1).unwrap();
        }
        let t = run(&g);
        let n = t.trail.len() - 1;
        assert_eq!(n, 1);
        let (left, span) = t.jump_window().unwrap();
        assert_eq!(left, span);
        assert!((1.85..=1.95).contains(&(left as f64 / (t.field_rate(1) * HZ as f64))));
        assert_eq!(t.lantern_window(), None);
        assert_eq!(t.trail[n].log, Some(LogCrossing::Ahead));
        let auto_before = t.pack.clone();
        let mut skip = g.clone();
        skip.advance(&c, left).unwrap();
        assert!(skip.apply(&c, Jump).is_err());
        skip.advance(&c, 21).unwrap();
        assert_eq!(run(&skip).trail[n].log, Some(LogCrossing::Ahead));
        skip.advance(&c, 33).unwrap();
        let pass = run(&skip);
        assert_eq!(pass.trail[n].log, Some(LogCrossing::Passed));
        assert_eq!(pass.pack, auto_before);
        for delay in [0, left - 1] {
            let mut active = g.clone();
            active.advance(&c, delay).unwrap();
            active.apply(&c, Jump).unwrap();
            assert!(active.apply(&c, Jump).is_err());
            active.apply(&c, Pause).unwrap();
            let paused = reload(&active, &c);
            active.advance(&c, 60).unwrap();
            assert_eq!(paused, active);
            active.apply(&c, Pause).unwrap();
            active.advance(&c, left - delay + 21).unwrap();
            active = reload(&active, &c);
            assert_eq!(run(&active).jump_age(), Some(21));
            assert_eq!(run(&active).pack, auto_before);
            active.advance(&c, 1).unwrap();
            let mut bumped = auto_before.clone();
            *bumped.entry("brass".into()).or_default() += 1;
            assert_eq!(run(&active).pack, bumped);
            assert_eq!(run(&active).trail[n].log, Some(LogCrossing::Jumped));
            active = reload(&active, &c);
            active.advance(&c, 32).unwrap();
            let t = run(&active);
            assert_eq!(t.jump_age(), None);
            assert_eq!(t.phase, pass.phase);
            assert_eq!(t.party, pass.party);
            assert_eq!(t.pack, bumped);
            assert_eq!(t.wins, 1);
            active.apply(&c, Retreat).unwrap();
            assert_eq!(active.receipts[0].kept, bumped);
            reload(&active, &c);
        }
    }
}
#[test]
fn all_three_inputs_remain_independent_and_pay_once_even_across_a_save() {
    let c = Data::bundled().unwrap();
    for way in Turn::ALL {
        let mut g = ready(&c, 777);
        g.apply(&c, Steer(way)).unwrap();
        let span = run(&g).forest[0].ticks;
        g.advance(&c, span - span / 3).unwrap();
        assert_eq!(run(&g).phase, Phase::Forage { remaining: 120 });
        for mask in 0u8..8 {
            let mut live = g.clone();
            let mut resume = g.clone();
            for tick in 0..120 {
                assert_eq!(live, resume);
                let index = tick / 30;
                if index < 3 && tick % 30 == 7 {
                    for a in [&mut live, &mut resume] {
                        if mask & (1 << index) != 0 {
                            a.apply(&c, Gather).unwrap();
                            let after = run(a);
                            assert!(after.contact_window().is_none());
                            assert!(a.apply(&c, Gather).is_err());
                        }
                    }
                    resume = reload(&resume, &c);
                }
                if tick < 90 {
                    assert!(run(&live).pack.is_empty());
                }
                if tick == 90 {
                    resume = reload(&resume, &c);
                }
                live.advance(&c, 1).unwrap();
                resume.advance(&c, 1).unwrap();
            }
            let t = run(&live);
            let stop = &t.trail[0];
            assert_eq!(stop.contacts(), mask.count_ones());
            assert_eq!(stop.verge.unwrap().taps, mask);
            assert!(stop.collected);
            assert_eq!(stop.harvest, t.pack);
            assert_eq!(t.wins, 0);
            assert_eq!(t.tick, span - span / 3 + 120);
            assert_eq!(run(&g).party, t.party);
            assert_eq!(run(&g).foe_hp, t.foe_hp);
            assert_eq!(resume, live);
            assert!(resume.apply(&c, Gather).is_err());
            reload(&resume, &c);
        }
    }
}
