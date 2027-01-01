//! Unit fixtures isolate one rule by changing only the offered perk,
//! enemy or readiness counter. The integration suite plays the real roads.
use super::*;
use crate::Command::*;

fn junction(c: &Data) -> Game {
    let mut walk = crate::scenario::Walk::start(c, 7);
    walk.opening().unwrap();
    let mut g = walk.stops["party"].clone();
    g.apply(c, Delve(true)).unwrap();
    for _ in 0..60000 {
        if g.expedition.as_ref().is_some_and(|t| t.path().is_some()) {
            return g;
        }
        g.advance(c, 1).unwrap();
    }
    panic!("First junction never opened");
}
fn status(g: &Game) -> &Expedition {
    g.expedition.as_ref().unwrap()
}
fn live(g: &mut Game) -> &mut Expedition {
    g.expedition.as_mut().unwrap()
}
fn story(t: &mut Expedition) -> &mut TrailStory {
    t.trail.last_mut().unwrap().story.as_mut().unwrap()
}
fn fight(c: &Data, g: &mut Game) {
    for _ in 0..2400 {
        if status(g).phase == Phase::Fight {
            return;
        }
        g.advance(c, 1).unwrap();
    }
    panic!("No arrival")
}

#[test]
fn root_delays_a_surprise_and_a_regular_foe_by_full_seconds() {
    let c = Data::bundled().unwrap();
    let g = junction(&c);
    for side in [ArrivalSide::Left, ArrivalSide::Surprise] {
        let mut base = None;
        for roots in 0..=2 {
            let mut v = g.clone();
            v.apply(&c, Steer(Turn::Left)).unwrap();
            let t = live(&mut v);
            t.trail.last_mut().unwrap().side = side;
            for _ in 0..roots {
                t.apply_boon(Boon::Root);
            }
            fight(&c, &mut v);
            let before = status(&v).attack_in;
            assert_eq!(before, *base.get_or_insert(before) + roots * HZ);
            story(live(&mut v)).call = Signal::Strike;
            story(live(&mut v)).reward = Boon::Root;
            v.apply(&c, Assist).unwrap();
            assert_eq!(status(&v).attack_in, before + HZ);
            println!(
                "{side:?} {roots} delays: {before} ticks plus {} on assist",
                HZ
            );
        }
    }
}

#[test]
fn flash_cancels_a_turn_without_spending_a_first_hit_or_counting_toward_two() {
    let c = Data::bundled().unwrap();
    let mut base = junction(&c);
    base.apply(&c, Steer(Turn::Right)).unwrap();
    fight(&c, &mut base);
    for surge in [false, true] {
        let mut v = base.clone();
        let t = live(&mut v);
        let foe = if surge { "otter" } else { "pipit" };
        t.forest[t.step].foe = foe.into();
        t.trail.last_mut().unwrap().foe = foe.into();
        story(t).call = Signal::Second;
        story(t).reward = Boon::Mantle;
        assert!(t.has_boon(Boon::Aegis));
        t.flash = true;
        v.apply(&c, Flash).unwrap();
        for turn in 1..=3 {
            live(&mut v).attack_in = 1;
            v.advance(&c, 1).unwrap();
            let t = status(&v);
            let count = if turn == 1 && surge { 1 } else { turn - 1 };
            assert_eq!(t.turn, turn);
            assert_eq!(t.path().unwrap().blows, count);
            assert_eq!(t.path().unwrap().lit, count == 2);
            if turn == 1 + u32::from(!surge) {
                assert!(t.log.iter().any(|l| l.contains("path stopped 8")));
            }
            let copy: Game = ron::from_str(&ron::to_string(&v).unwrap()).unwrap();
            assert_eq!(&copy, &v);
            v = copy;
        }
        assert_eq!(
            status(&v)
                .log
                .iter()
                .filter(|s| s.contains("path stopped"))
                .count(),
            1
        );
        println!("{foe}: 3 turns, first real blow protected, second earned light");
    }
}

#[test]
fn every_path_effect_has_an_observable_result_and_no_second_award() {
    let c = Data::bundled().unwrap();
    let mut g = junction(&c);
    g.apply(&c, Steer(Turn::Straight)).unwrap();
    fight(&c, &mut g);
    let base = status(&g);
    use Boon::*;
    for &b in Boon::ALL {
        let mut t = base.clone();
        let n = t.party.len();
        for f in &mut t.party {
            f.hp = f.max_hp / 3;
            f.guard = 1;
            f.next = 101;
            f.special_in = 151;
        }
        t.party[0].hp = 1;
        let total = |e: &Expedition| e.party.iter().map(|a| a.hp).sum::<u32>();
        let before = total(&t);
        t.foe_hp = t.foe_max / 3;
        t.attack_in = 115;
        let s = story(&mut t);
        s.call = Signal::Lantern;
        s.reward = b;
        s.benefit = Some(if b == Snare { Tonic } else { Snare });
        let chance = t.snare_chance(&c);
        t.answer(Signal::Lantern);
        let once = t.clone();
        t.answer(Signal::Lantern);
        assert_eq!(once, t);
        assert!(t.has_boon(b));
        match b {
            Mantle => assert!(t.party.iter().all(|f| f.guard == 6)),
            Rampart => {
                assert_eq!(t.party[0].guard, 15);
                assert_eq!(t.party[n - 1].guard, 1);
            }
            Cover => {
                assert_eq!(t.party[0].guard, 1);
                assert_eq!(t.party[n - 1].guard, 15);
            }
            Spring => assert_eq!(total(&t) - before, 5 * n as u32),
            Tonic => assert_eq!(total(&t) - before, 18),
            Fire => assert_eq!(t.road_hit(1), 2),
            Opening => {
                assert_eq!(t.road_hit(0), 12);
                t.skirmish.party.entry(Person::Hero).or_default().hits = 1;
                assert_eq!(t.road_hit(1), 0);
            }
            Pursuit => {
                assert_eq!(t.road_hit(0), 6);
                t.foe_hp = t.foe_max;
                assert_eq!(t.road_hit(0), 0);
            }
            Root => assert_eq!(t.attack_in, 175),
            Fleet => assert!(t.party.iter().all(|f| f.next == 71)),
            Spark => assert!(t.party.iter().all(|f| f.special_in == 91)),
            Volley => {
                assert_eq!(t.road_hit(n - 1), 5);
                assert_eq!(t.road_hit(0), 0);
            }
            Might => {
                assert_eq!(t.road_hit(0), 4);
                assert_eq!(t.road_hit(n - 1), 0);
            }
            Bloom => {
                t.road_cast();
                assert_eq!(total(&t) - before, 6);
            }
            Mercy => {
                assert_eq!(t.road_hit(0), 6);
                t.party[0].hp = t.party[0].max_hp;
                assert_eq!(t.road_hit(0), 0);
            }
            Snare => assert_eq!(t.snare_chance(&c), (chance + 10).min(100)),
            Aegis | Veil => {
                let strength = t.foe_attack(&c);
                let stopped = if b == Veil {
                    strength / 2
                } else {
                    8.min(strength)
                };
                t.attack_in = 1;
                let mut v = g.clone();
                v.expedition = Some(t);
                v.advance(&c, 1).unwrap();
                assert!(
                    status(&v)
                        .log
                        .iter()
                        .any(|s| s.contains(&format!("path stopped {stopped}")))
                );
            }
        }
    }
    println!("{} distinct effects with repeat rejection", Boon::ALL.len());
}

#[test]
fn road_damage_follows_the_living_line_and_own_hp() {
    use Boon::*;
    let c = Data::bundled().unwrap();
    let mut g = junction(&c);
    g.apply(&c, Steer(Turn::Straight)).unwrap();
    fight(&c, &mut g);
    let mut t = status(&g).clone();
    assert!(t.party.len() >= 2);
    let last = t.party.len() - 1;
    story(&mut t).lit = false;
    for (boon, front, back) in [(Might, 4, 0), (Volley, 0, 5)] {
        let mut line = t.clone();
        story(&mut line).benefit = Some(boon);
        assert_eq!(line.road_hit(0), front);
        assert_eq!(line.road_hit(last), back);
        line.party[0].hp = 0;
        assert_eq!(
            line.road_hit(1),
            if last == 1 { front + back } else { front }
        );
        for f in &mut line.party[2..] {
            f.hp = 0;
        }
        assert_eq!(line.road_hit(1), front + back);
    }
    story(&mut t).benefit = Some(Mercy);
    t.party[0].max_hp = 100;
    t.party[0].hp = 50;
    t.foe_hp = t.foe_max / 3;
    assert_eq!(t.road_hit(0), 0);
    t.party[0].hp = 49;
    t.foe_hp = t.foe_max;
    assert_eq!(t.road_hit(0), 6);
    for b in [Opening, Volley, Might, Mercy] {
        assert!(b.short().contains("Auto"));
        assert!(b.detail().contains("Auto") && b.detail().contains("Strike is unchanged"));
    }
}

#[test]
fn tonic_prediction_agrees_on_ties_caps_and_fallen_travellers() {
    let c = Data::bundled().unwrap();
    let mut g = junction(&c);
    let t = live(&mut g);
    t.party.truncate(2);
    assert_eq!(t.party.len(), 2);
    for (first, last, index, expected) in
        [(0, 0, 1, 0), (9, 9, 1, 9), (20, 18, 0, 18), (0, 8, 1, 8)]
    {
        for (f, missing) in t.party.iter_mut().zip([first, last]) {
            f.hp = f.max_hp - missing;
        }
        assert_eq!(t.tonic_preview(), Some((t.party[index].actor, expected)));
        let before: Vec<_> = t.party.iter().map(|p| p.hp).collect();
        t.apply_boon(Boon::Tonic);
        assert_eq!(t.party[index].hp, before[index] + expected);
        assert_eq!(t.party[1 - index].hp, before[1 - index]);
    }
    t.party[0].hp = 0;
    t.party[1].hp = t.party[1].max_hp - 4;
    assert_eq!(t.tonic_preview(), Some((t.party[1].actor, 4)));
    t.apply_boon(Boon::Tonic);
    assert_eq!(t.party[0].hp, 0);
    assert_eq!(t.party[1].hp, t.party[1].max_hp);
}

#[test]
fn turn_lights_match_the_previous_clear_and_the_available_exits() {
    use Signal::*;
    let c = Data::bundled().unwrap();
    let g = junction(&c);
    let t = status(&g);
    for prior in [
        None,
        Some(Turn::Left),
        Some(Turn::Straight),
        Some(Turn::Right),
    ] {
        for (signal, fixed) in [
            (Left, Some(Turn::Left)),
            (Straight, Some(Turn::Straight)),
            (Right, Some(Turn::Right)),
            (Repeat, None),
            (Change, None),
        ] {
            let mut available = false;
            for way in Turn::ALL {
                let expected = match signal {
                    Repeat => prior == Some(way),
                    Change => prior.is_some() && prior != Some(way),
                    _ => fixed == Some(way),
                };
                assert_eq!(signal.accepts_turn(prior, way), expected);
                available |= expected && t.possible(way);
            }
            assert_eq!(
                t.reachable_light(&c, signal, prior),
                if available { signal } else { Lantern }
            );
        }
    }
}

#[test]
fn optional_lights_use_live_context_and_expire_gracefully() {
    let c = Data::bundled().unwrap();
    let mut g = junction(&c);
    let mut v = g.clone();
    let t = live(&mut v);
    for f in &mut t.party {
        f.mp = 0;
    }
    t.party[1].hp = 0;
    t.trail.last_mut().unwrap().section = 1;
    use Signal::*;
    for opt in [Pick, Group, Alone, Escort, Repeat, Change, Cast] {
        assert_eq!(t.reachable_light(&c, opt, None), Lantern, "{opt:?}");
    }
    assert!(!status(&g).light_expired());
    g.apply(&c, Steer(Turn::Left)).unwrap();
    for call in [Left, Right, Straight, Repeat, Change] {
        story(live(&mut g)).call = call;
        assert!(status(&g).light_expired());
    }
    story(live(&mut g)).call = Lantern;
    assert!(!status(&g).light_expired());
    fight(&c, &mut g);
    assert!(status(&g).light_expired());
    story(live(&mut g)).call = Pick;
    assert!(status(&g).light_expired());
    story(live(&mut g)).call = Seam;
    assert!(!status(&g).light_expired());
    live(&mut g).helped = true;
    assert!(status(&g).light_expired());
}

#[test]
fn a_party_without_spell_points_sees_usable_timing_before_committing() {
    let c = Data::bundled().unwrap();
    let mut g = junction(&c);
    let mut t = g.expedition.take().unwrap();
    let original = t.path().unwrap();
    let (book, _) = c.wood.read(original.stop).unwrap();
    assert_eq!(book.rule_at(usize::from(original.stop.step)).1, Boon::Spark);
    for f in &mut t.party {
        f.mp = f.mp_cost().saturating_sub(1);
    }
    // A fallen caster with enough MP cannot use a quicker special.
    let inactive = t.party.last_mut().unwrap();
    inactive.hp = 0;
    inactive.mp = inactive.mp_cost();
    g.name_street(&c, &mut t);
    let adjusted = t.path().unwrap();
    assert_eq!(adjusted.reward, Boon::Fleet);
    assert_eq!(adjusted.call, original.call);
    assert_eq!(adjusted.stop, original.stop);
    assert!(!adjusted.lit);
    assert!(!t.trail.last().unwrap().committed);
    assert_eq!(t.available_bonus(Boon::Root), Boon::Root);
    let mut reread: Expedition = ron::from_str(&ron::to_string(&t).unwrap()).unwrap();
    assert_eq!(reread.path(), Some(adjusted));
    let active = &mut reread.party[0];
    active.mp = active.mp_cost();
    assert_eq!(reread.available_bonus(Boon::Spark), Boon::Spark);
    assert_eq!(
        reread.path(),
        Some(adjusted),
        "never reprice the current goal"
    );
    println!(
        "No usable MP => Act sooner. One living caster at cost => Special sooner. An offered choice survives a reload."
    );
}

#[test]
fn preview_commit_and_history_use_the_same_three_offers_even_after_a_reload() {
    use Boon::*;
    let mut c = Data::bundled().unwrap();
    let mut g = junction(&c);
    let mut run = g.expedition.take().unwrap();
    assert_eq!(run.path().unwrap().stop, c.wood.at(0).unwrap());
    let fork = &mut c.wood.0[0].forks[0];
    // The obvious fallback for a caster can already be the next option.
    fork.1.1 = Spark;
    fork.2.1 = Fleet;
    fork.3.1 = Bloom;
    assert_eq!(fork.offers(true, Tonic), [Spark, Fleet, Bloom]);
    assert_eq!(fork.offers(false, Root), [Fire, Fleet, Mantle]);
    assert_eq!(fork.offers(false, Mantle), [Root, Fleet, Spring]);
    assert_eq!(fork.effect(Turn::Left, None), Spark);
    run.party.iter_mut().for_each(|a| a.mp = 0);
    g.name_street(&c, &mut run);
    let offers = [Root, Fleet, Mantle];
    assert_eq!(run.path().unwrap().offers, Some(offers));
    g.expedition = Some(run);
    let mut reread: Game = ron::from_str(&ron::to_string(&g).unwrap()).unwrap();
    let t = live(&mut reread);
    t.party[0].mp = t.party[0].mp_cost();
    let until_hit = t.attack_in;
    reread.apply(&c, Steer(Turn::Left)).unwrap();
    assert_eq!(status(&reread).path().unwrap().benefit, Some(Root));
    assert_eq!(status(&reread).attack_in, until_hit + HZ);
    let mut reread: Game = ron::from_str(&ron::to_string(&reread).unwrap()).unwrap();
    for _ in 0..HZ * 70 {
        if !reread.memories.is_empty() {
            break;
        }
        reread.advance(&c, 1).unwrap();
    }
    let record = reread.memories[0];
    assert_eq!(record.way, Turn::Left);
    assert_eq!(record.offers, Some(offers));
    assert_eq!(record.benefit, Some(Root));
    println!(
        "No MP collision, Left/straight/right = {offers:?}. Committed Root added one second. Journal matched."
    );
}
