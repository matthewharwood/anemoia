//! The second First Light playtest. Drive the same domain as the handheld controls.
use first_light::{Command::*, *};

// ARE-319 supersedes the former continuously moving combat bar. Keep the
// strict every-tick assertions on every travel, gathering and reward phase.
fn check_meter(t: &Expedition, c: &Data, previous: f64, f: f64) {
    assert!(
        f >= previous,
        "went backwards on {:?} at {}",
        t.phase,
        t.tick
    );
    if t.phase == Phase::Fight {
        assert_eq!(f, t.encounter_pip(c, t.step));
    } else if f == t.encounter_pip(c, t.step)
        && (matches!(t.phase,Phase::Crossing{remaining} if remaining==4*HZ)
            || matches!(t.phase,Phase::Offer{remaining} if remaining==c.road.offer_time*HZ))
    {
        // At the instant of victory the first reward frame starts at the pip.
        assert_eq!(f, previous);
    } else {
        assert!(f > previous, "{} stagnant at {f} in {:?}", t.tick, t.phase);
    }
}
fn fresh(c: &Data) -> Game {
    let mut g = Game::new(c, 113, 0);
    g.apply(c, Delve(false)).unwrap();
    g
}
fn roundtrip(g: &Game, c: &Data) -> Game {
    let decoded: Game = ron::from_str(&ron::to_string(g).unwrap()).unwrap();
    decoded.validate(c).unwrap();
    assert_eq!(*g, decoded);
    decoded
}
#[test]
fn three_real_turns_and_mineral_or_mint_once() {
    let c = Data::bundled().unwrap();
    for legacy in [false, true] {
        let mut start = fresh(&c);
        if legacy {
            start.expedition.as_mut().unwrap().trail[0].verge = None;
        }
        let contact = if legacy { HZ } else { 3 * HZ / 2 };
        let mut cells = vec![];
        for way in Turn::ALL {
            let mut g = start.clone();
            g.apply(&c, Steer(way)).unwrap();
            let e = g.expedition.as_ref().unwrap();
            assert_eq!(e.trail[0].turn, way);
            assert_eq!(e.survey.as_ref().unwrap().cells[1], e.trail[0].to);
            assert!(!cells.contains(&e.trail[0].to));
            cells.push(e.trail[0].to);
            let copy = roundtrip(&g, &c);
            assert!(g.apply(&c, Steer(way)).is_err());
            assert_eq!(copy, g);
            let ticks = g.expedition.as_ref().unwrap().forest[0].ticks;
            g.advance(&c, ticks - ticks / 3 - 1).unwrap();
            assert!(g.expedition.as_ref().unwrap().pack.is_empty());
            g = roundtrip(&g, &c);
            g.advance(&c, 1).unwrap();
            let e = g.expedition.as_ref().unwrap();
            assert_eq!(e.phase, Phase::Forage { remaining: HZ * 2 });
            assert!(e.pack.is_empty() && !e.can_catch() && e.finds.is_empty());
            let before = e.clone();
            let xp = g.members.clone();
            for cmd in [Assist, Snare, Parry, Flash, Gather, Follow, Continue] {
                assert!(g.apply(&c, cmd).is_err());
            }
            g.advance(&c, contact - 1).unwrap();
            assert!(g.expedition.as_ref().unwrap().pack.is_empty());
            g = roundtrip(&g, &c);
            g.advance(&c, 1).unwrap();
            let e = g.expedition.as_ref().unwrap();
            assert_eq!(
                e.phase,
                Phase::Forage {
                    remaining: 2 * HZ - contact
                }
            );
            let goods = e.pack.clone();
            assert_eq!(goods, e.trail[0].harvest);
            let qty = goods.values().sum::<u32>();
            if legacy || way == Turn::Straight {
                assert_eq!(qty, 2);
            } else {
                assert!((1..=3).contains(&qty));
            }
            if legacy {
                assert_eq!(
                    goods.get("ore").copied().unwrap_or(0),
                    (1 - way.delta()) as u32
                );
                assert_eq!(
                    goods.get("herb").copied().unwrap_or(0),
                    (1 + way.delta()) as u32
                );
            } else {
                assert_eq!(e.trail[0].verge.unwrap().pieces as u32, qty);
                let expect = match way {
                    Turn::Left => (qty, 0),
                    Turn::Right => (0, qty),
                    Turn::Straight => (1, 1),
                };
                assert_eq!(
                    (
                        goods.get("ore").copied().unwrap_or(0),
                        goods.get("herb").copied().unwrap_or(0)
                    ),
                    expect
                );
            }
            g = roundtrip(&g, &c);
            g.advance(&c, 2 * HZ - contact).unwrap();
            let after = g.expedition.as_ref().unwrap();
            assert_eq!(
                after.phase,
                Phase::Trail {
                    remaining: ticks / 3
                }
            );
            assert_eq!(after.party, before.party);
            assert_eq!(after.report, before.report);
            assert_eq!(after.attack_in, before.attack_in);
            assert_eq!(after.foe_hp, before.foe_hp);
            assert_eq!(after.wins, 0);
            assert!(after.finds.is_empty());
            assert_eq!(after.trail[0].harvest, goods);
            assert_eq!(g.members, xp);
            g.advance(&c, ticks / 3).unwrap();
            assert_eq!(g.expedition.as_ref().unwrap().phase, Phase::Fight);
            println!(
                "legacy={legacy} {way:?}: independent two-second stop {goods:?}, then fight at tick {}. No attacks, XP, catch or clear.",
                g.expedition.as_ref().unwrap().tick
            );
            assert_eq!(g.expedition.as_ref().unwrap().pack, goods);
            g.apply(&c, Retreat).unwrap();
            assert_eq!(g.receipts[0].kept, goods);
            assert_eq!(g.receipts[0].trail[0].harvest, goods);
            roundtrip(&g, &c);
        }
    }
}
#[test]
fn no_input_past_two_floor_boundaries_then_defeat_or_voluntary_exit() {
    let c = Data::bundled().unwrap();
    let mut w = first_light::scenario::Walk::start(&c, 113);
    w.opening().unwrap();
    let mut g = w.stops["party"].clone();
    for p in &g.group {
        g.members.get_mut(p).unwrap().xp = 200;
    }
    g.apply(&c, Delve(false)).unwrap();
    let mut boundaries = Vec::new();
    let mut last = 0;
    for _ in 0..(HZ * 3600) {
        let Some(t) = &g.expedition else { break };
        if t.depth() != last {
            last = t.depth();
            assert_eq!(t.wins, (last - 1) * 3);
            boundaries.push((last, t.wins));
            let mut copy = roundtrip(&g, &c);
            if last == 3 {
                copy.apply(&c, Retreat).unwrap();
                let r = &copy.receipts[0];
                assert_eq!(r.depth, 3);
                assert_eq!(r.reason, Reason::Retreat);
                assert_eq!(r.earned, r.kept);
                roundtrip(&copy, &c);
            }
        }
        g.advance(&c, 1).unwrap();
    }
    assert!(g.expedition.is_none() && boundaries.len() >= 3);
    let r = &g.receipts[0];
    assert_eq!(r.reason, Reason::Defeat);
    let mut sum = Stacks::new();
    for f in &r.trail {
        assert!(!f.chosen && f.collected == (f.section != 1));
        for (key, n) in f.finds.iter().chain(&f.harvest) {
            *sum.entry(key.clone()).or_default() += n;
        }
    }
    assert_eq!(sum, r.earned);
    assert_eq!(
        r.trail.iter().filter(|x| x.cleared).count(),
        r.wins as usize
    );
    println!(
        "Unattended (floor,clears) {boundaries:?}, defeated on {} with {} clears. Manual copy kept all at floor 3.",
        r.depth, r.wins
    );
    let mut invalid = g.clone();
    invalid.receipts[0].trail[0].to = invalid.receipts[0].trail[0].from;
    assert!(invalid.validate(&c).is_err());
    roundtrip(&g, &c);
}
#[test]
fn travel_gathering_and_rewards_move_the_meter_and_fights_hold_the_pip() {
    let c = Data::bundled().unwrap();
    let mut w = first_light::scenario::Walk::start(&c, 113);
    w.opening().unwrap();
    let mut g = w.stops["party"].clone();
    for p in &g.group {
        g.members.get_mut(p).unwrap().xp = 200;
    }
    g.apply(&c, Delve(false)).unwrap();
    let mut stages = std::collections::BTreeSet::new();
    let mut last = -1.;
    let mut total = 0;
    loop {
        let e = g.expedition.as_ref().unwrap();
        if e.depth() > 1 {
            assert_eq!(e.wins, 3);
            break;
        }
        total += 1;
        let f = e.floor_fraction(&c);
        check_meter(e, &c, last, f);
        assert!(f < 1.);
        last = f;
        let kind = format!("{:?}", e.phase)
            .split_whitespace()
            .next()
            .unwrap()
            .to_owned();
        if stages.insert(kind) {
            g.apply(&c, Pause).unwrap();
            g.advance(&c, HZ).unwrap();
            assert_eq!(g.expedition.as_ref().unwrap().floor_fraction(&c), last);
            g.apply(&c, Pause).unwrap();
        }
        g.advance(&c, 1).unwrap();
    }
    for kind in ["Trail", "Forage", "Fight", "Crossing"] {
        assert!(stages.contains(kind))
    }
    println!("{total} sampled ticks across {stages:?}, pause checked in each. Reset at floor 2.");
}
#[test]
fn auto_offer_wax_and_crossing_preserve_forward_progress_on_arcade() {
    let c = Data::bundled().unwrap();
    let mut w = first_light::scenario::Walk::start(&c, 7);
    w.opening().unwrap();
    let mut g = w.stops["sun"].clone();
    g.apply(&c, Depart(Route::Arcade, false)).unwrap();
    let mut previous = -1.;
    let mut counts = std::collections::BTreeMap::new();
    loop {
        let t = g.expedition.as_ref().unwrap();
        if t.step > 2 {
            break;
        }
        assert!(t.tick < 60 * HZ * 6);
        // The Arcade's first two fights are ordinary crossings. Only
        // Market roof has both the timed offer and the wax opportunity.
        let f = t.floor_fraction(&c);
        check_meter(t, &c, previous, f);
        previous = f;
        if t.step < 2 {
            assert!(!matches!(t.phase, Phase::Offer { .. } | Phase::Wax { .. }));
            g.advance(&c, 1).unwrap();
            continue;
        }
        assert_eq!(t.wave(&c).name, "Market roof");
        let tag = format!("{:?}", t.phase)
            .split_whitespace()
            .next()
            .unwrap()
            .to_owned();
        let n = counts.entry(tag).or_insert(0u32);
        *n += 1;
        if *n == HZ {
            g.apply(&c, Pause).unwrap();
            g.advance(&c, HZ * 2).unwrap();
            assert_eq!(g.expedition.as_ref().unwrap().floor_fraction(&c), previous);
            g.apply(&c, Pause).unwrap();
        }
        g.advance(&c, 1).unwrap();
    }
    assert_eq!(counts["Offer"], c.road.offer_time * HZ);
    assert_eq!(counts["Wax"], c.road.gather_time * HZ);
    assert_eq!(counts["Crossing"], HZ * 4);
    println!(
        "Rain Arcade · observed ticks per phase {counts:?}, each frozen for two seconds on pause."
    );
}

/// Stress only. The huge health and attack keep the test pilot alive past
/// a whole lattice cycle. They are never given to actual characters.
#[test]
fn wood_reuses_the_full_height_sweep_then_returns_from_floor_512() {
    let c = Data::bundled().unwrap();
    let mut g = fresh(&c);
    let fighter = &mut g.expedition.as_mut().unwrap().party[0];
    fighter.hp = 500_000_000;
    fighter.max_hp = fighter.hp;
    fighter.attack = 4_000_000;
    let mut last = 0;
    let mut trace = vec![];
    for _ in 0..2_000_000 {
        let t = g.expedition.as_ref().expect("unattended journey ended");
        if last != t.depth() {
            let y = t.survey.as_ref().unwrap().cells[0].y();
            assert_eq!(t.depth(), last + 1);
            assert_eq!(t.wins, last * 3);
            last = t.depth();
            if [1, 253, 254, 255, 256, 507, 508, 509, 510, 512].contains(&last) {
                trace.push((last, y));
                g.validate(&c).unwrap();
            }
            if last == 512 {
                break;
            }
        }
        g.advance(&c, 1).unwrap();
    }
    assert_eq!(
        trace,
        [
            (1, 1),
            (253, 253),
            (254, 254),
            (255, 253),
            (256, 252),
            (507, 1),
            (508, -1),
            (509, 1),
            (510, 2),
            (512, 4)
        ]
    );
    let mut g = roundtrip(&g, &c);
    let t = g.expedition.as_ref().unwrap();
    assert_eq!(t.wins, 1533);
    assert!(t.trail.iter().all(|v| !v.chosen));
    assert!(t.trail.iter().any(|v| v.side == ArrivalSide::Surprise));
    assert!(t.trail.iter().any(|v| v.side == ArrivalSide::Right));
    assert!(t.trail.iter().any(|v| v.side == ArrivalSide::Left));
    println!(
        "Amplified test pilot only. No inputs for {} ticks. (Floor, height) {trace:?}. {} clears. Manual retreat now.",
        t.tick, t.wins
    );
    g.apply(&c, Retreat).unwrap();
    assert_eq!(g.receipts[0].reason, Reason::Retreat);
    assert_eq!(g.receipts[0].earned, g.receipts[0].kept);
    roundtrip(&g, &c);
}

#[test]
fn unattended_choices_do_not_leave_an_offer_or_wax_waiting() {
    let mut c = Data::bundled().unwrap();
    // Exercise both timers in the endless policy even though the shipped
    // wood currently uses plain reports and the Arcade owns the offer.
    let roof = &mut c.road.routes.get_mut(&Route::FirstLight).unwrap().waves[1];
    roof.offer = true;
    roof.gather = true;
    let mut g = fresh(&c);
    let mut reached = [false; 3];
    for _ in 0..20000 {
        let t = g.expedition.as_ref().unwrap();
        match t.phase {
            Phase::Offer { .. } => reached[0] = true,
            Phase::Wax { .. } => reached[1] = true,
            _ if t.depth() > 1 => {
                reached[2] = true;
                break;
            }
            _ => {}
        }
        g.advance(&c, 1).unwrap()
    }
    assert!(reached.into_iter().all(|v| v));
    assert!(g.expedition.as_ref().unwrap().automatic);
    println!(
        "Injected timed choice and wax on wood section 2 · Auto selected and continued through floor 1."
    );
}

#[test]
fn unseen_choices_do_not_consume_turns_or_alter_reward_streams() {
    let c = Data::bundled().unwrap();
    let mut g = fresh(&c);
    let mut twin = g.clone();
    for _ in 0..200 {
        let t = g.expedition.as_ref().unwrap();
        for way in Turn::ALL {
            assert!(t.possible(way));
        }
    }
    let turn = g.expedition.as_ref().unwrap().forest[0].branch();
    g.apply(&c, Steer(turn)).unwrap();
    for game in [&mut twin, &mut g] {
        game.advance(&c, 10 * 60 * HZ).unwrap();
    }
    assert_eq!(twin.receipts[0].kept, g.receipts[0].kept);
    assert_eq!(twin.receipts[0].report, g.receipts[0].report);
    assert_eq!(twin.rng, g.rng);
}

#[test]
fn a_fork_is_a_preview_until_the_player_or_auto_commits() {
    let c = Data::bundled().unwrap();
    let mut auto_ways = std::collections::BTreeSet::new();
    let mut sides = std::collections::BTreeSet::new();
    for seed in 1..=60 {
        let mut g = Game::new(&c, seed, 0);
        g.apply(&c, Delve(false)).unwrap();
        let t = g.expedition.as_ref().unwrap();
        let ticks = t.fork_left().unwrap().0;
        let planned = t.forest[0].branch();
        let mut early = g.clone();
        early.apply(&c, Retreat).unwrap();
        let node = &early.receipts[0].trail[0];
        assert!(!node.committed && !node.chosen && !node.reached && node.harvest.is_empty());
        g.advance(&c, ticks - 1).unwrap();
        assert!(!g.expedition.as_ref().unwrap().trail[0].committed);
        g.advance(&c, 1).unwrap();
        let t = g.expedition.as_ref().unwrap();
        assert!(t.fork_left().is_none());
        let edge = t.trail[0].clone();
        assert!(edge.committed && !edge.chosen && !edge.reached);
        assert_eq!(edge.turn, planned);
        assert_eq!(edge.to, t.survey.as_ref().unwrap().cells[1]);
        auto_ways.insert(planned.label());
        sides.insert(edge.side.text());
        assert!(g.apply(&c, Steer(Turn::Left)).is_err());
        g.apply(&c, Retreat).unwrap();
        assert_eq!(g.receipts[0].trail[0], edge);
    }
    assert_eq!(auto_ways.len(), 3);
    assert_eq!(sides.len(), 2);
    println!(
        "60 untouched junctions recorded at expiry: {auto_ways:?}. Floor one entrants: {sides:?}"
    );
}
