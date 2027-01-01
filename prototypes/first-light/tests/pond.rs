//! The first house, three salvage categories and the wishing pond share real
//! inventory stacks. Save fixtures always live under this crate's target.
use first_light::{Command::*, Person::*, content::LootKind, scenario::Walk, *};
use std::path::PathBuf;
fn file(name: &str) -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("target")
        .join(format!("pond-check-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    dir.join(format!("{name}.ron"))
}
fn climb(g: &mut Game, c: &Data) {
    g.apply(c, Depart(Route::FirstLight, false)).unwrap();
    g.advance(c, 90 * HZ).unwrap();
    assert!(g.reading);
    g.apply(c, Dismiss).unwrap();
}
fn home(c: &Data, seed: u64) -> Game {
    let mut g = Game::new(c, seed, 100);
    climb(&mut g, c);
    g.apply(c, Build(Project::Home)).unwrap();
    g
}
fn cast(k: &str, landing: [i16; 2]) -> Command {
    Toss {
        item: k.into(),
        landing,
    }
}
fn reject(g: &mut Game, c: &Data, cmd: Command) {
    let before = g.clone();
    assert!(g.apply(c, cmd).is_err());
    assert_eq!(g, &before, "a rejected transaction changed the visit");
}
#[test]
fn clear_one_encounter_on_each_route_and_bring_back_the_three_categories() {
    let c = Data::bundled().unwrap();
    let mut w = Walk::start(&c, 7);
    w.full().unwrap();
    for &route in Route::ALL {
        for manual in [false, true] {
            let mut g = w.game.clone();
            g.apply(&c, Depart(route, false)).unwrap();
            for _ in 0..120 * HZ {
                if g.expedition.as_ref().unwrap().wins == 1 {
                    break;
                }
                g.advance(&c, 1).unwrap();
            }
            assert_eq!(g.expedition.as_ref().unwrap().wins, 1);
            if manual {
                g.apply(&c, Retreat).unwrap();
            } else {
                g.advance(&c, 240 * HZ).unwrap();
            }
            let r = &g.receipts[0];
            assert_eq!(r.route, route);
            for kind in [LootKind::Junk, LootKind::Ore, LootKind::Equipment] {
                assert!(
                    r.kept
                        .iter()
                        .any(|(k, &n)| c.rules.items[k].kind == kind && n > 0),
                    "{route:?} missing {kind:?}"
                );
            }
            for (k, n) in &r.earned {
                assert_eq!(
                    r.kept.get(k).copied().unwrap_or(0),
                    if manual { *n } else { *n / 2 }
                );
            }
            g.validate(&c).unwrap();
        }
    }
}
#[test]
fn a_house_spends_only_wood_and_stone_and_preserves_the_other_loot() {
    let c = Data::bundled().unwrap();
    let mut g = Game::new(&c, 7, 100);
    climb(&mut g, &c);
    assert_eq!((g.amount("wood"), g.amount("rock")), (3, 2));
    assert!(g.offerings(&c).is_empty());
    reject(&mut g, &c, cast("wood", [0, 0]));
    let mut short = g.clone();
    short.store.insert("rock".into(), 1);
    reject(&mut short, &c, Build(Project::Home));
    let mut expected = g.store.clone();
    expected.remove("wood");
    expected.remove("rock");
    g.apply(&c, Build(Project::Home)).unwrap();
    assert_eq!(g.store, expected);
    assert_eq!(g.offerings(&c), ["pebble"]);
    let armor = g.fighter(&c, Hero).armor;
    g.apply(&c, Equip(Hero, "wrap".into())).unwrap();
    assert_eq!(g.fighter(&c, Hero).armor, armor + 3);
    assert_eq!(g.amount("ore"), 1);
    g.apply(&c, Build(Project::Glassworks)).unwrap();
    climb(&mut g, &c);
    climb(&mut g, &c);
    let n = g.amount("ore");
    g.apply(&c, Refine).unwrap();
    assert_eq!(g.amount("ore"), n - 1);
}
#[test]
fn misses_worn_gear_last_keepsakes_and_ore_are_safe() {
    let c = Data::bundled().unwrap();
    let mut g = home(&c, 15);
    for at in [[299, 0], [0, 212], [-298, 211], [i16::MIN, i16::MAX]] {
        reject(&mut g, &c, cast("pebble", at));
    }
    for k in ["bad", "wrap", "ore", "wax", "brass", "wood", "rock", "lens"] {
        reject(&mut g, &c, cast(k, [0, 0]));
    }
    g.apply(&c, Equip(Hero, "wrap".into())).unwrap();
    reject(&mut g, &c, cast("wrap", [0, 0]));
    climb(&mut g, &c);
    g.apply(&c, cast("wrap", [0, 0])).unwrap();
    assert_eq!(g.members[&Hero].kit[&Slot::Coat], "wrap");
    g.apply(&c, Craft("tracing".into())).unwrap();
    reject(&mut g, &c, cast("tracing", [0, 0]));
    g.apply(&c, Craft("tracing".into())).unwrap();
    g.apply(&c, cast("tracing", [0, 0])).unwrap();
    assert_eq!(g.amount("tracing"), 1);
    reject(&mut g, &c, cast("tracing", [0, 0]));
    g.apply(&c, Depart(Route::FirstLight, false)).unwrap();
    reject(&mut g, &c, cast("pebble", [0, 0]));
}
#[test]
fn each_throw_commits_once_aim_is_a_bonus_and_the_fifth_promises_gold() {
    let c = Data::bundled().unwrap();
    let mut g = home(&c, 7);
    for _ in 1..5 {
        climb(&mut g, &c);
    }
    assert_eq!(g.amount("pebble"), 5);
    let rng = g.rng.clone();
    let path = file("committed");
    let mut previous = 0;
    for i in 1..=5 {
        let old = g.clone();
        let mut edge = old.clone();
        edge.apply(&c, cast("pebble", [298, 0])).unwrap();
        g.apply(&c, cast("pebble", [0, 0])).unwrap();
        let r = g.pond.last.as_ref().unwrap();
        let wide = edge.pond.last.as_ref().unwrap();
        assert_eq!((r.glint, r.brass), (wide.glint, wide.brass + 1));
        assert_eq!(g.pond.throws, i);
        assert_eq!(g.amount("pebble") + 1, old.amount("pebble"));
        assert_eq!(g.amount("brass"), old.amount("brass") + r.brass);
        assert_eq!(g.rng, rng);
        if r.glint == Glint::Gold {
            assert_eq!(i, 5);
            previous = i;
            let gift = r.gift.as_ref().unwrap();
            assert_eq!(g.amount(gift), old.amount(gift) + 1);
        }
        g.save(&path).unwrap();
        let mut again = Game::load(&c, &path).unwrap();
        again.advance(&c, HZ * 3).unwrap();
        assert_eq!(g, again);
    }
    assert_eq!(previous, 5);
    assert_eq!(g.pond.since_gold, 0);
    reject(&mut g, &c, cast("pebble", [0, 0]));
}
#[test]
fn brass_is_a_one_time_gesture_and_never_replaces_a_personal_gift_or_proof() {
    let c = Data::bundled().unwrap();
    let mut g = home(&c, 7);
    reject(&mut g, &c, Tip(Nella));
    g.apply(&c, Delve(false)).unwrap();
    g.advance(&c, 480 * HZ).unwrap();
    g.apply(&c, Dismiss).unwrap();
    reject(&mut g, &c, Tip(Nella));
    for p in [Nella, Venn] {
        g.apply(&c, Focus(p)).unwrap();
        reject(&mut g, &c, Tip(p));
        g.apply(&c, Reply(c.people[&p].scenes[0].trust)).unwrap();
        let funds = g.amount("brass");
        g.apply(&c, Tip(p)).unwrap();
        assert_eq!(g.amount("brass"), funds - c.rules.pond.tip);
        assert!(g.people[&p].tipped && !g.people[&p].gift);
        assert_eq!(g.people[&p].trust, 2);
        reject(&mut g, &c, Tip(p));
        if p == Nella {
            g.apply(&c, Recruit(p)).unwrap();
        }
    }
    g.apply(&c, Craft("tracing".into())).unwrap();
    g.apply(&c, Gift(Venn)).unwrap();
    assert_eq!(g.people[&Venn].trust, 4);
    reject(&mut g, &c, Recruit(Venn));
    climb(&mut g, &c);
    g.apply(&c, Recruit(Venn)).unwrap();
    let path = file("trust");
    g.save(&path).unwrap();
    let mut again = Game::load(&c, &path).unwrap();
    assert_eq!(again, g);
    reject(&mut again, &c, Tip(Venn));
}
#[test]
fn an_earned_old_foundation_migrates_only_once_without_rewriting_receipts() {
    let c = Data::bundled().unwrap();
    let mut g = Game::new(&c, 7, 100);
    climb(&mut g, &c);
    g.version = 1;
    g.store.retain(|k, _| matches!(k.as_str(), "wax" | "brass"));
    for receipt in &mut g.receipts {
        receipt.kept.retain(|k, _| g.store.contains_key(k));
        receipt.earned.retain(|k, _| g.store.contains_key(k));
    }
    let original = file("before");
    let s = ron::to_string(&g)
        .unwrap()
        .replace("pond:(throws:0,since_gold:0,last:None),", "")
        .replace("tipped:false,", "");
    assert!(!s.contains("pond:") && !s.contains("tipped:"));
    std::fs::write(&original, &s).unwrap();
    let mut upgraded = Game::load(&c, &original).unwrap();
    assert_eq!(upgraded.receipts, g.receipts);
    assert_eq!((upgraded.amount("wood"), upgraded.amount("rock")), (3, 2));
    upgraded.apply(&c, Build(Project::Home)).unwrap();
    assert_eq!(upgraded.store, g.store);
    let continued = file("after");
    upgraded.save(&continued).unwrap();
    assert_eq!(Game::load(&c, &continued).unwrap(), upgraded);
    assert_eq!(std::fs::read_to_string(original).unwrap(), s);
}

#[test]
fn a_handful_costs_only_junk_and_preserves_the_order_of_individual_wishes() {
    let c = Data::bundled().unwrap();
    let mut sample = home(&c, 7);
    reject(
        &mut sample,
        &c,
        Handful {
            count: 2,
            landing: [0, 0],
        },
    );
    for _ in 1..=5 {
        climb(&mut sample, &c);
    }
    for n in [0, HANDFUL + 1] {
        reject(
            &mut sample,
            &c,
            Handful {
                count: n,
                landing: [0, 0],
            },
        );
    }
    reject(
        &mut sample,
        &c,
        Handful {
            count: HANDFUL,
            landing: [600, 0],
        },
    );
    let mut multiple = 0;
    for seed in 0..120 {
        let mut single = sample.clone();
        single.seed = seed;
        let mut many = single.clone();
        let mut gifts = vec![];
        let landing = if seed % 2 == 0 { [48, 0] } else { [100, 9] };
        for _ in 0..HANDFUL {
            single.apply(&c, cast("pebble", landing)).unwrap();
            gifts.extend(single.pond.last.as_ref().unwrap().gifts().cloned());
        }
        many.apply(
            &c,
            Handful {
                count: HANDFUL,
                landing,
            },
        )
        .unwrap();
        assert_eq!(many.pond.throws, single.pond.throws);
        assert_eq!(many.pond.since_gold, single.pond.since_gold);
        assert_eq!(many.store, single.store);
        assert_eq!(many.rng, single.rng);
        let payout = many.pond.last.as_ref().unwrap();
        assert_eq!(payout.brass, many.amount("brass") - sample.amount("brass"));
        assert_eq!(payout.glint, Glint::Gold);
        assert_eq!(payout.gifts().cloned().collect::<Vec<_>>(), gifts);
        multiple += usize::from(gifts.len() > 1);
        assert_eq!(many.sequence, sample.sequence + 1);
        many.validate(&c).unwrap();
    }
    assert!(multiple > 0);
    println!("120 paired sets of 5 tosses. {multiple} sets returned more than one keepsake.");
}
