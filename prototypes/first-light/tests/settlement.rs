//! Property checks for the boundary between a pack, a return and the city.
use Command::*;
use Person::*;
use first_light::{scenario::Walk, *};

fn capture_and_fall(c: &Data, mut g: Game) -> Game {
    // Leave the lens and its fitted capture safely in reserve. The two remaining
    // fighters face the cistern without armour or help.
    g.apply(c, Seat(Nella)).unwrap();
    g.apply(c, Depart(Route::Arcade, false)).unwrap();
    for _ in 0..1800 {
        let Some(t) = &g.expedition else { break };
        if t.can_catch() && t.step < 3 {
            g.apply(c, Snare).unwrap();
        }
        g.advance(c, 6).unwrap();
    }
    assert!(g.reading);
    g
}

#[test]
fn death_draws_once_per_new_catch_excluding_storage_and_sockets() {
    let c = Data::bundled().unwrap();
    let mut lost = 0;
    let mut kept = 0;
    let mut mixed = 0;
    for seed in 0..25 {
        let mut w = Walk::start(&c, seed);
        w.full().unwrap();
        let before = w.stops["case"].clone();
        let mut expected = before.rng.fate.clone();
        let g = capture_and_fall(&c, before.clone());
        let r = &g.receipts[0];
        assert_eq!(r.reason, Reason::Defeat);
        assert!(r.catches.len() >= 2);
        let mut gone = 0;
        for v in &r.catches {
            let roll = expected.percent();
            assert_eq!(v.roll, Some(roll));
            assert_eq!(v.lost, roll <= 50);
            assert_eq!(g.captures.contains_key(&v.specimen.id), !v.lost);
            if v.lost {
                lost += 1;
                gone += 1;
            } else {
                kept += 1;
            }
        }
        mixed += u32::from(gone > 0 && gone < r.catches.len());
        assert_eq!(g.rng.fate, expected);
        for (k, n) in &r.earned {
            assert_eq!(g.amount(k), before.amount(k) + n / 2);
        }
        for (id, old) in &before.captures {
            assert_eq!(old, &g.captures[id]);
        }
        assert!(g.captures.values().any(|s| s.fitted == Some(Nella)));
        g.validate(&c).unwrap();
    }
    println!("25 deaths. {kept} carried home, {lost} escaped, {mixed} mixed outcomes.");
    assert!(lost > 0 && kept > 0 && mixed > 0);
}

#[test]
fn live_and_settled_saves_round_trip_without_redrawing() {
    let c = Data::bundled().unwrap();
    let mut w = Walk::start(&c, 7);
    w.full().unwrap();
    let file = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join(format!("target/verify/{}.ron", uuid::Uuid::new_v4()));
    for g in w.stops.values() {
        g.save(&file).unwrap();
        let mut copy = Game::load(&c, &file).unwrap();
        assert_eq!(g, &copy);
        let mut normal = g.clone();
        normal.advance(&c, HZ * 200).unwrap();
        copy.advance(&c, HZ * 200).unwrap();
        assert_eq!(copy, normal);
    }
    let g = capture_and_fall(&c, w.stops["case"].clone());
    g.save(&file).unwrap();
    let mut restored = Game::load(&c, &file).unwrap();
    restored.advance(&c, 10000).unwrap();
    assert_eq!(g, restored);
    restored.apply(&c, Dismiss).unwrap();
    let dismissed = restored.clone();
    assert!(restored.apply(&c, Dismiss).is_err());
    assert_eq!(dismissed, restored);
    std::fs::remove_file(file).unwrap();
}

#[test]
fn passage_halves_stacks_but_never_tosses_a_catch() {
    let c = Data::bundled().unwrap();
    for seed in 0..20 {
        let mut g = Game::new(&c, seed, 0);
        let fate = g.rng.fate.clone();
        g.apply(&c, Depart(Route::FirstLight, false)).unwrap();
        for _ in 0..800 {
            let Some(t) = &g.expedition else { break };
            if t.can_catch() {
                g.apply(&c, Snare).unwrap();
            }
            g.advance(&c, 6).unwrap();
        }
        let r = &g.receipts[0];
        assert_eq!(r.reason, Reason::Passage);
        assert_eq!(r.catches.len(), 3);
        assert!(r.catches.iter().all(|v| v.roll.is_none() && !v.lost));
        assert_eq!(g.captures.len(), 3);
        assert_eq!(g.rng.fate, fate);
        assert!(g.afford(&c.rules.costs[&Project::Home].cost));
    }
}

#[test]
fn social_randomness_does_not_advance_the_pack_or_battle_streams() {
    let c = Data::bundled().unwrap();
    let mut w = Walk::start(&c, 7);
    w.opening().unwrap();
    let mut a = w.stops["lantern"].clone();
    let mut b = a.clone();
    a.apply(&c, Focus(Nella)).unwrap();
    a.apply(&c, AutoTalk(true)).unwrap();
    a.advance(&c, 60 * HZ).unwrap();
    assert_ne!(a.rng.social, b.rng.social);
    for g in [&mut a, &mut b] {
        g.apply(&c, Depart(Route::FirstLight, false)).unwrap();
        g.advance(&c, 80 * HZ).unwrap();
    }
    assert_eq!(a.receipts, b.receipts);
    assert_eq!(a.rng.fate, b.rng.fate);
    assert_eq!(a.rng.battle, b.rng.battle);
}
