//! Wall-time budgets at 1×. Only the labelled boundary probe gets artificial
//! stats. The companion, solo and gathering samples use real domain inputs.
use first_light::{Command::*, *};
#[test]
fn traversal_nodes_and_pace() {
    let c = Data::bundled().unwrap();
    let mut w = scenario::Walk::start(&c, 7);
    w.opening().unwrap();
    for trial in ["solo", "company", "boundary"] {
        let mut samples = vec![];
        let mut costs = [0.; 6];
        let mut unit = 0u64;
        let mut money = 0u64;
        let mut counts = [0; 9];
        let mut offers = 0;
        let mut paid = 0;
        for seed in 0..if trial == "boundary" { 1 } else { 32 } {
            let mut g = if trial == "company" {
                w.stops["party"].clone()
            } else {
                Game::new(&c, seed, 1)
            };
            g.seed = seed;
            g.apply(&c, Delve(false)).unwrap();
            if trial == "boundary" {
                for f in &mut g.expedition.as_mut().unwrap().party {
                    f.hp = 500_000_000;
                    f.max_hp = f.hp;
                    f.attack = 10_000_000;
                    f.interval = 48;
                }
            }
            let mut start = 0.;
            let mut before_choice = None;
            let mut cost = [0.; 6];
            let mut floor = 1u32;
            let mut actual = 0;
            for _ in 0..1_400_000 {
                let Some(t) = g.expedition.as_ref() else {
                    break;
                };
                if floor != t.depth() {
                    assert_eq!(t.depth(), floor + 1);
                    assert_eq!(t.wins, floor * 3);
                    let stops = &t.trail[t.trail.len() - 4..t.trail.len() - 1];
                    let mut nodes = 0;
                    for visit in stops {
                        assert!(visit.reached && visit.cleared);
                        if let Some(r) = visit.log {
                            assert_eq!(r, LogCrossing::Passed);
                            nodes += 1;
                        }
                        if visit.collected {
                            nodes += 1;
                            unit += visit.harvest.values().copied().sum::<u32>() as u64;
                        }
                        nodes += 1;
                        money += u64::from(visit.finds.get("brass").copied().unwrap_or(0));
                    }
                    assert!((6..=8).contains(&nodes));
                    counts[nodes] += 1;
                    for slot in 0..cost.len() {
                        costs[slot] += cost[slot];
                    }
                    samples.push(start);
                    actual += 1;
                    floor += 1;
                    start = 0.;
                    cost = [0.; 6];
                    if trial == "boundary" && floor == 256 {
                        g.validate(&c).unwrap();
                        break;
                    }
                }
                if t.tower_cache() {
                    if t.phase
                        == (Phase::Offer {
                            remaining: c.road.offer_time * HZ,
                        })
                    {
                        offers += 1;
                        let node = t.trail.last().unwrap();
                        assert!(!node.finds.contains_key("wrap"));
                        // Wayside chests can already contain an offered item.
                        // Compare the actual transaction rather than the total.
                        assert!(before_choice.replace(node.finds.clone()).is_none());
                    }
                    if t.phase == (Phase::Crossing { remaining: 4 * HZ }) {
                        let found = &t.trail.last().unwrap().finds;
                        let mut expected = before_choice.take().unwrap();
                        let item = t.choice.clone().unwrap();
                        assert!(t.automatic && c.road.offers.contains(&item));
                        *expected.entry(item).or_default() += c.road.offer_count;
                        assert_eq!(found, &expected);
                        paid += 1;
                    }
                }
                let phase = match t.phase {
                    Phase::Trail { .. } if t.fork_left().is_some() => 0,
                    Phase::Trail { .. } if t.jump_window().is_some() => 1,
                    Phase::Trail { .. } => 2,
                    Phase::Forage { .. } => 3,
                    Phase::Fight => 4,
                    _ => 5,
                };
                let dt = 1. / (f64::from(HZ) * t.field_rate(1));
                cost[phase] += dt;
                start += dt;
                g.advance(&c, 1).unwrap();
            }
            if trial == "boundary" {
                assert_eq!(actual, 255);
            } else {
                assert!(g.expedition.is_none() && actual >= 1, "{seed}: {trial}");
            }
        }
        samples.sort_by(f64::total_cmp);
        let n = samples.len();
        let total = samples.iter().sum::<f64>();
        let mean = total / n as f64;
        assert!((3.5..=4.5).contains(&(unit as f64 / n as f64)));
        if trial == "boundary" {
            assert_eq!(offers, 256 - first_light::Floor::TOWER_ENTRANCE);
            assert_eq!(paid, offers);
            assert!((57.0..=63.0).contains(&mean));
        } else if trial == "company" {
            assert!((52.0..=75.0).contains(&mean));
        }
        println!(
            "{trial} {paid}/{offers} tower caches n={n} total={total:.1}s mean={:.3}s p10={:.2} median={:.2} p90={:.2} 6/7/8 events={:?} 1x segments [choice/jump/walk/gather/fight/results]={:.2?} materials/floor={:.2} brass/floor={:.2}",
            total / n as f64,
            samples[n / 10],
            samples[n / 2],
            samples[9 * n / 10],
            &counts[6..],
            costs.map(|s| s / n as f64),
            unit as f64 / n as f64,
            money as f64 / n as f64
        );
    }
}
