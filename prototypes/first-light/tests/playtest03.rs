//! Third playtest. Use fully isolated domain instances and the real chapter.
use first_light::{Command::*, *};

fn climb(c: &Data, seed: u64) -> Game {
    let mut g = Game::new(c, seed, 100);
    g.apply(c, Delve(false)).unwrap();
    g
}

fn fight(c: &Data) -> Game {
    let mut g = climb(c, 7);
    for _ in 0..12 * HZ {
        if g.expedition.as_ref().unwrap().phase == Phase::Fight {
            return g;
        }
        g.advance(c, 1).unwrap();
    }
    panic!("No encounter after approach")
}

#[test]
fn seam_bonus_and_snare_band_do_not_grant_automatic_success() {
    let c = Data::bundled().unwrap();
    let mut regular = fight(&c);
    let mut precise = regular.clone();
    let cut = 3 * HZ / 5;
    regular.expedition.as_mut().unwrap().party[0].next = cut + 1;
    precise.expedition.as_mut().unwrap().party[0].next = cut;
    for g in [&mut regular, &mut precise] {
        g.apply(&c, Assist).unwrap();
        assert!(g.apply(&c, Assist).is_err());
    }
    let a = regular.expedition.as_ref().unwrap();
    let b = precise.expedition.as_ref().unwrap();
    let bonus = (b.foe_max / 6).clamp(8, 60) / 4;
    assert_eq!(b.foe_hp + bonus, a.foe_hp);
    assert!(b.cues.iter().any(|e| e.effect == FieldEffect::Seam(bonus)));
    let mut g = fight(&c);
    assert!(g.apply(&c, Snare).is_err());
    let t = g.expedition.as_mut().unwrap();
    t.window_seen = true;
    t.foe_hp = 1;
    let span = c.road.catch_time * HZ;
    for (remaining, peak) in [
        (span, false),
        (span / 2 + 1, false),
        (span / 2, true),
        (span / 4, true),
        (span / 4 - 1, false),
        (0, false),
    ] {
        t.weak_for = remaining;
        assert_eq!(t.snare_peak(&c), peak);
        assert_eq!(t.can_catch(), remaining != 0);
        let chance = t.snare_chance(&c);
        assert_eq!(chance, c.road.catch_chance + if peak { 18 } else { 0 });
        assert!(chance < 100);
    }
    t.weak_for = span / 2;
    t.cooldown = 1;
    assert!(!t.can_catch());
    assert!(!t.snare_peak(&c));
    t.cooldown = 0;
    g.apply(&c, Snare).unwrap();
    assert!(
        g.expedition
            .as_ref()
            .unwrap()
            .cues
            .iter()
            .any(|e| e.effect == FieldEffect::SnareFocus)
    );
}

#[test]
fn stand_firm_spends_magic_and_empty_hands_can_still_attack() {
    let c = Data::bundled().unwrap();
    let mut g = fight(&c);
    let t = g.expedition.as_mut().unwrap();
    let f = &mut t.party[0];
    assert_eq!(f.special_name(&c), "Stand firm");
    f.special_in = 1;
    f.mp = f.mp_cost();
    assert!(f.mp > 0);
    let armor = f.guard;
    g.advance(&c, 1).unwrap();
    let t = g.expedition.as_mut().unwrap();
    let prev = t.foe_hp;
    let f = &mut t.party[0];
    assert_eq!(f.mp, 0);
    assert_eq!(f.guard, armor + 4);
    let when = f.last_special;
    f.special_in = 1;
    f.next = 1;
    g.advance(&c, 1).unwrap();
    let t = g.expedition.as_ref().unwrap();
    assert_eq!(t.party[0].guard, armor + 4);
    assert_eq!(t.party[0].last_special, when);
    assert!(t.foe_hp < prev);
    g.validate(&c).unwrap();
}

/// Matched fresh climbs. Compare paid construction with an otherwise
/// identical profile. Never compare two different seed streams as a gate test.
#[test]
fn cinderback_pressure_and_house_control() {
    use std::collections::{BTreeMap, BTreeSet};
    let c = Data::bundled().unwrap();
    let mut openings = BTreeSet::new();
    let mut encounters = BTreeMap::new();
    let mut hp = Vec::new();
    let mut defeats = BTreeMap::new();
    let mut wins = BTreeMap::new();
    for seed in 1..=128 {
        let mut g = climb(&c, seed);
        openings.insert(
            g.expedition
                .as_ref()
                .unwrap()
                .forest
                .iter()
                .map(|l| l.foe.clone())
                .collect::<Vec<_>>(),
        );
        for _ in 0..HZ * 300 {
            let Some(t) = g.expedition.as_ref() else {
                break;
            };
            if t.phase == Phase::Fight && t.began == t.tick {
                *encounters.entry(t.foe_key(&c).to_string()).or_insert(0) += 1;
                if t.foe_key(&c) == "thorn" {
                    hp.push(t.party[0].hp);
                }
            }
            g.advance(&c, 1).unwrap();
        }
        let r = &g.receipts[0];
        *wins.entry(r.wins).or_insert(0) += 1;
        *defeats
            .entry(r.trail.last().unwrap().foe.clone())
            .or_insert(0) += 1;
        assert!(r.wins >= 3 && r.depth >= 2);
        g.apply(&c, Dismiss).unwrap();
        let mut same = g.clone();
        same.apply(&c, Build(Project::Home)).unwrap();
        for game in [&mut g, &mut same] {
            game.apply(&c, Delve(false)).unwrap();
        }
        // Ship and building discovery may have different narrative events.
        // Neither can buff the first enemy or reduce the solo hero's HP.
        let (before, after) = (
            g.expedition.as_ref().unwrap(),
            same.expedition.as_ref().unwrap(),
        );
        assert_eq!(before.foe_hp, after.foe_hp);
        assert_eq!(before.party, after.party);
        assert_eq!(before.foe_attack(&c), after.foe_attack(&c));
        for game in [&mut g, &mut same] {
            game.advance(&c, HZ * 300).unwrap();
        }
        let a = &g.receipts[0];
        let b = &same.receipts[0];
        assert_eq!(a.wins, b.wins, "house changed wins for {seed}");
        assert_eq!(a.party, b.party);
        assert_eq!(a.reason, b.reason);
    }
    hp.sort();
    assert!(
        openings.len() >= 12
            && encounters.contains_key("hopper")
            && encounters.contains_key("chime")
    );
    assert!(wins.len() > 1 && *wins.last_key_value().unwrap().0 > 3);
    assert!(hp.len() >= 16 && hp[hp.len() / 2] > 42, "{hp:?}");
    println!(
        "128 Auto openings: {} orders, {encounters:?}, wins {wins:?}, defeats {defeats:?}. Cinderback entries {} HP min {:?} median {:?} max {:?}. Same solo wins, result and final party with and without house.",
        openings.len(),
        hp.len(),
        hp.first(),
        hp.get(hp.len() / 2),
        hp.last()
    );
}

#[test]
fn each_mining_window_is_single_use_optional_and_replayable() {
    let c = Data::bundled().unwrap();
    let mut first = Vec::new();
    for way in Turn::ALL {
        let mut bonuses = 0;
        let mut sequence = Vec::new();
        for seed in 0..48 {
            let mut g = climb(&c, seed);
            g.apply(&c, Steer(way)).unwrap();
            for _ in 0..12 * HZ {
                if matches!(g.expedition.as_ref().unwrap().phase, Phase::Forage { .. }) {
                    break;
                }
                g.advance(&c, 1).unwrap();
            }
            assert!(g.apply(&c, Gather).is_err());
            g.advance(&c, 2 * HZ / 5).unwrap();
            let mut idle = g.clone();
            g.apply(&c, Gather).unwrap();
            assert!(g.apply(&c, Gather).is_err());
            let mut restored: Game = ron::from_str(&ron::to_string(&g).unwrap()).unwrap();
            restored.validate(&c).unwrap();
            for played in [&mut restored, &mut g, &mut idle] {
                played.advance(&c, 90 - 2 * HZ / 5).unwrap();
                played.validate(&c).unwrap();
                let t = played.expedition.as_ref().unwrap();
                assert!(t.trail[0].collected);
                assert_eq!(t.wins, 0);
                assert!(played.apply(&c, Gather).is_err());
            }
            assert_eq!(g, restored);
            let base = idle.expedition.as_ref().unwrap().trail[0]
                .harvest
                .values()
                .sum::<u32>();
            if way == Turn::Straight {
                assert_eq!(base, 2)
            } else {
                assert!((1..=3).contains(&base));
            }
            let t = g.expedition.as_ref().unwrap();
            let node = &t.trail[0];
            let got = u32::from(node.extra_pick);
            assert_eq!(node.harvest.values().sum::<u32>(), base + got);
            assert_eq!(node.contacts(), 1);
            assert_eq!(t.pack, node.harvest);
            bonuses += got;
            sequence.push(got);
            g.apply(&c, Retreat).unwrap();
            g.validate(&c).unwrap();
        }
        if first.is_empty() {
            first = sequence;
        } else {
            assert_eq!(sequence, first, "the same stop must use the same draw");
        }
        eprintln!(
            "{way:?}: {bonuses}/48 extra (paired seeds 0..47), all 48 Auto gathered without a fight"
        );
        assert!(bonuses > 0 && bonuses < 48);
    }
}

#[test]
fn two_bells_in_nine_rooms_then_keep_climbing() {
    let c = Data::bundled().unwrap();
    let mut w = first_light::scenario::Walk::start(&c, 7);
    w.opening().unwrap();
    let mut g = w.stops["party"].clone();
    let mut echoes = 0;
    let mut won = false;
    for try_index in 1..=5 {
        g.apply(&c, Delve(false)).unwrap();
        let mut chests = 0;
        for _ in 0..HZ * 450 {
            let Some(t) = g.expedition.as_ref() else {
                break;
            };
            if t.phase == Phase::Fight && t.tick == t.began {
                eprintln!(
                    "run {try_index} floor {} encounter {} {} party HP {:?}",
                    t.depth(),
                    t.step + 1,
                    t.foe_key(&c),
                    t.party.iter().map(|p| p.hp).collect::<Vec<_>>()
                );
            }
            if t.tick == t.last_hit
                && t.cues
                    .iter()
                    .any(|e| e.at == t.tick && matches!(e.effect, FieldEffect::Echo(_)))
            {
                echoes += 1;
            }
            if t.fell_at == Some(t.tick)
                && let Some(chest) = &t.trail.last().unwrap().chest
            {
                assert_eq!(t.finds[chest.prize()], 1);
                if *chest != Chest::Wayside {
                    chests += 1;
                    assert_eq!(chest.prize(), if t.wins == 5 { "coil" } else { "twilight" });
                    let checkpoint: Game = ron::from_str(&ron::to_string(&g).unwrap()).unwrap();
                    checkpoint.validate(&c).unwrap();
                    assert_eq!(g, checkpoint);
                }
            }
            if t.depth() == 4 {
                assert_eq!(t.wins, 9);
                assert_eq!(chests, 2);
                assert!(echoes > 0);
                g.apply(&c, Retreat).unwrap();
                assert!(g.receipts[0].kept.contains_key("twilight"));
                assert_eq!(g.receipts[0].kept["coil"], 1);
                won = true;
                break;
            }
            g.advance(&c, 1).unwrap();
        }
        g.apply(&c, Dismiss).unwrap();
        if won {
            break;
        }
        g.validate(&c).unwrap();
    }
    assert!(
        won,
        "a prepared party must be able to return with both chests"
    );
    eprintln!("Echo cuts recorded {echoes}");
    g.apply(&c, Equip(Person::Hero, "coil".into())).unwrap();
    assert!(g.fighter(&c, Person::Hero).drake_edge);
    g.validate(&c).unwrap();
}
#[test]
fn wayside_chests_vary_without_reseeding_battle() {
    let c = Data::bundled().unwrap();
    let mut hits = 0;
    for seed in 0..64 {
        let mut g = climb(&c, seed);
        let mut replay = g.clone();
        for h in [&mut g, &mut replay] {
            for _ in 0..HZ * 80 {
                if h.expedition.as_ref().unwrap().wins == 1 {
                    break;
                }
                h.advance(&c, 1).unwrap();
            }
        }
        assert_eq!(g, replay);
        let t = g.expedition.as_ref().unwrap();
        if t.trail[0].chest == Some(Chest::Wayside) {
            hits += 1;
            assert_eq!(t.finds["polish"], 1);
        }
    }
    eprintln!("{hits}/64 first clearings had a wayside chest");
    assert!(hits > 0 && hits < 64);
}

#[test]
fn house_then_a_real_rescue_and_only_then_two_individual_contacts() {
    use Person::*;
    let c = Data::bundled().unwrap();
    let mut w = scenario::Walk::start(&c, 7);
    w.opening().unwrap();
    let mut g = w.stops["empty-house"].clone();
    assert!(g.built(Project::Home) && g.rescue_due);
    for who in [Venn, Nella] {
        assert!(!g.present(&c, who));
        assert!(g.apply(&c, Focus(who)).is_err());
        assert!(g.apply(&c, Recruit(who)).is_err());
    }
    // Pre-change houses were already occupied. Never send those residents away.
    let old = ron::ser::to_string(&g)
        .unwrap()
        .replace("rescue_due:true,", "")
        .replace("rescued:false,", "");
    let old: Game = ron::de::from_str(&old).unwrap();
    old.validate(&c).unwrap();
    assert!(!old.rescue_due && old.present(&c, Nella) && old.present(&c, Venn));
    g.apply(&c, Delve(false)).unwrap();
    g.apply(&c, Retreat).unwrap();
    assert!(!g.receipts[0].rescued && g.rescue_due);
    g.apply(&c, Dismiss).unwrap();
    for stop in ["search", "saved-two", "rescue-return", "lantern"] {
        let actual = &w.stops[stop];
        let copy: Game = ron::de::from_str(&ron::ser::to_string(actual).unwrap()).unwrap();
        copy.validate(&c).unwrap();
        assert_eq!(actual, &copy);
        let away = copy.expedition.is_some();
        assert_eq!(copy.rescue_due, away);
        for who in [Nella, Venn] {
            assert_eq!(copy.present(&c, who), !away);
            assert!(!copy.joined(who) && !copy.people[&who].met && copy.people[&who].trust == 0);
        }
        if !away {
            assert!(copy.receipts[0].rescued && copy.receipts[0].wins == 1);
        }
    }
    let mut continued = w.stops["search"].clone();
    continued.advance(&c, HZ * 480).unwrap();
    assert_eq!(continued.receipts[0].reason, Reason::Defeat);
    assert!(continued.receipts[0].rescued && !continued.rescue_due);
    continued.apply(&c, Dismiss).unwrap();
    continued.apply(&c, Delve(false)).unwrap();
    continued.apply(&c, Retreat).unwrap();
    assert!(!continued.receipts[0].rescued);
    continued.validate(&c).unwrap();
}

#[test]
fn six_slots_two_fingers_and_the_forecast_survive_rotation_and_resume() {
    use Person::*;
    let c = Data::bundled().unwrap();
    let mut w = first_light::scenario::Walk::start(&c, 7);
    w.opening().unwrap();
    let start = w.stops["party"].clone();
    let mut g = first_light::scenario::outfitted(&c, start.clone()).unwrap();
    // XP from seven second-clear retreats changes base attributes as well.
    // Use removal commands at the new level and compare the same earners.
    let mut bare = g.clone();
    for &slot in Slot::ALL {
        bare.apply(&c, Remove(Hero, slot)).unwrap();
    }
    bare.apply(&c, Remove(Nella, Slot::Head)).unwrap();
    bare.apply(&c, Remove(Venn, Slot::Boots)).unwrap();
    for who in [Hero, Nella, Venn] {
        assert_eq!(bare.members[&who].kit, start.members[&who].kit);
        assert_eq!(bare.level(&c, who), g.level(&c, who));
    }
    let base = bare.fighter(&c, Hero);
    let f = g.fighter(&c, Hero);
    assert_eq!(g.members[&Hero].kit.len(), 6);
    assert_eq!(
        (f.max_hp, f.guard, f.attack, f.armor, f.magic),
        (
            base.max_hp + 24,
            base.guard + 5,
            base.attack + 3,
            base.armor + 4,
            base.magic + 6
        )
    );
    assert!(f.interval < base.interval);
    assert_eq!(g.fighter(&c, Nella).mp, bare.fighter(&c, Nella).mp + 5);
    assert_eq!(g.fighter(&c, Venn).guard, bare.fighter(&c, Venn).guard + 6);
    let snapshot = g.clone();
    assert!(
        g.apply(&c, EquipAt(Hero, "stride".into(), Slot::Ring))
            .is_err()
    );
    assert!(
        g.apply(&c, EquipAt(Hero, "brook".into(), Slot::Tool))
            .is_err()
    );
    assert!(
        g.apply(&c, EquipAt(Hero, "ember".into(), Slot::Band))
            .is_err()
    );
    assert_eq!(snapshot, g);
    let mut count = 0;
    for who in [Hero, Nella, Venn] {
        for k in &c.rules.trail_gear {
            for &slot in Slot::ALL {
                let same = g.members[&who].kit.get(&slot) == Some(k);
                let shown = g.preview_fit(&c, who, k, slot, same);
                let mut after = g.clone();
                let cmd = if same {
                    Remove(who, slot)
                } else {
                    EquipAt(who, k.clone(), slot)
                };
                let actual = after.apply(&c, cmd).ok().map(|_| after.fighter(&c, who));
                assert_eq!(shown.map(|(f, _)| f), actual, "{who:?} {k} {slot:?}");
                assert_eq!(actual.is_some(), slot.accepts(c.rules.items[k].slot));
                after.validate(&c).unwrap();
                count += 1;
            }
        }
    }
    let before = g.amount("ember");
    g.apply(&c, EquipAt(Hero, "brook".into(), Slot::Band))
        .unwrap();
    assert_eq!(g.members[&Hero].kit[&Slot::Ring], "basalt");
    assert_eq!(g.amount("ember"), before + 1);
    g.apply(&c, EquipAt(Hero, "brook".into(), Slot::Ring))
        .unwrap();
    assert_eq!(g.amount("brook"), 0);
    let fighter = g.fighter(&c, Hero);
    assert_eq!(fighter.mp, base.mp + 8);
    g.apply(&c, Delve(false)).unwrap();
    let play: Game = ron::from_str(&ron::to_string(&g).unwrap()).unwrap();
    assert_eq!(g, play);
    play.validate(&c).unwrap();
    let actor = play
        .expedition
        .as_ref()
        .unwrap()
        .party
        .iter()
        .find(|f| f.actor == Hero)
        .unwrap();
    assert_eq!(actor.mp, fighter.mp);
    assert_eq!(actor.attack, fighter.attack);
    assert_eq!(actor.max_hp, fighter.max_hp);
    eprintln!(
        "7 real forest returns, 6 worn positions, {count} compatibility and swap checks, two matching rings, mid-expedition RON resume."
    );
}

#[test]
fn the_whole_junk_pile_preserves_singles_gold_and_protected_stock() {
    let c = Data::bundled().unwrap();
    let mut w = first_light::scenario::Walk::start(&c, 7);
    w.opening().unwrap();
    let mut g = first_light::scenario::at_water(&c, w.stops["party"].clone()).unwrap();
    let earned = g.junk(&c);
    assert!(
        ["pebble", "chip", "oldkey"]
            .iter()
            .all(|&k| earned.contains_key(k))
    );
    assert!(g.amount("wax") > 0 && g.amount("ore") > 0 && g.amount("wrap") > 0);
    // Stress the former u8 limit with an isolated stock fixture.
    g.store.insert("pebble".into(), 303);
    let junk = g.junk(&c);
    let mut test = g.clone();
    for id in [
        "wax", "ore", "wrap", "brass", "wood", "oldkey", "lens", "missing", "rock", "glass", "herb",
    ] {
        let mut items = junk.clone();
        items.insert(
            id.to_owned(),
            if id == "oldkey" { g.amount(id) + 1 } else { 1 },
        );
        assert!(
            test.apply(
                &c,
                Wish {
                    items,
                    landing: [0, 0],
                    arc: ThrowArc::Skip
                }
            )
            .is_err()
        );
        assert_eq!(test, g);
    }
    assert!(
        test.apply(
            &c,
            Wish {
                items: junk.clone(),
                landing: [300, 0],
                arc: ThrowArc::Low
            }
        )
        .is_err()
    );
    assert_eq!(test, g);
    let mut singles = g.clone();
    let mut gifts = vec![];
    for id in ["pebble", "chip", "oldkey"] {
        for _ in 0..junk[id] {
            singles
                .apply(
                    &c,
                    Toss {
                        item: id.into(),
                        landing: [0, 0],
                    },
                )
                .unwrap();
            gifts.extend(singles.pond.last.as_ref().unwrap().gifts().cloned());
        }
    }
    for arc in [ThrowArc::Skip, ThrowArc::Low, ThrowArc::Loft] {
        let mut group = g.clone();
        group
            .apply(
                &c,
                Wish {
                    items: junk.clone(),
                    landing: [0, 0],
                    arc,
                },
            )
            .unwrap();
        assert_eq!(group.store, singles.store);
        assert_eq!(group.pond.throws, singles.pond.throws);
        assert_eq!(group.pond.since_gold, singles.pond.since_gold);
        assert_eq!(group.junk_count(&c), 0);
        let paid = group.pond.last.as_ref().unwrap();
        assert_eq!(paid.count, g.junk_count(&c));
        assert_eq!(paid.arc, arc);
        assert_eq!(paid.contents, junk);
        assert_eq!(paid.brass, group.amount("brass") - g.amount("brass"));
        assert_eq!(paid.gifts().cloned().collect::<Vec<_>>(), gifts);
        let resumed: Game = ron::from_str(&ron::to_string(&group).unwrap()).unwrap();
        resumed.validate(&c).unwrap();
        assert_eq!(group, resumed);
        let mut again = resumed.clone();
        assert!(
            again
                .apply(
                    &c,
                    Wish {
                        items: junk.clone(),
                        landing: [0, 0],
                        arc
                    }
                )
                .is_err()
        );
        assert_eq!(again, resumed);
        eprintln!(
            "{arc:?}  {} items = {} brass + {} gifts, exact match with singles. Earned {earned:?}",
            paid.count,
            paid.brass,
            gifts.len()
        );
    }
}

#[test]
fn harvest_first_and_last_tick_match_the_display_and_reload() {
    let c = Data::bundled().unwrap();
    let mut arrival = climb(&c, 7);
    arrival.apply(&c, Steer(Turn::Right)).unwrap();
    for _ in 0..12 * HZ {
        if matches!(
            arrival.expedition.as_ref().unwrap().phase,
            Phase::Forage { .. }
        ) {
            break;
        }
        arrival.advance(&c, 1).unwrap();
    }
    for elapsed in [
        0, 6, 7, 29, 30, 31, 36, 37, 59, 60, 61, 66, 67, 89, 90, 91, 119,
    ] {
        let mut g = arrival.clone();
        g.advance(&c, elapsed).unwrap();
        let open = elapsed < 90 && elapsed % 30 >= 7;
        assert_eq!(g.expedition.as_ref().unwrap().harvest_window(), open);
        let mut resume: Game = ron::from_str(&ron::to_string(&g).unwrap()).unwrap();
        for player in [&mut g, &mut resume] {
            let before = player.clone();
            assert_eq!(player.apply(&c, Gather).is_ok(), open);
            if !open {
                assert_eq!(*player, before);
            }
            assert!(player.apply(&c, Gather).is_err());
            player.advance(&c, 2 * HZ - elapsed).unwrap();
            let stop = &player.expedition.as_ref().unwrap().trail[0];
            assert!(stop.collected);
            assert_eq!(stop.timed_pick, open);
            if !open {
                assert!(!stop.extra_pick);
            }
            player.validate(&c).unwrap();
        }
        assert_eq!(resume, g);
        eprintln!("Harvest tick {elapsed} of 120: accepted {open}, identical after reload");
    }
}
