use first_light::{Command::*, Person::*, *};
fn run(g: &mut Game, c: &Data, until: impl Fn(&Expedition) -> bool) {
    for _ in 0..500_000 {
        if g.expedition.as_ref().is_none_or(&until) {
            return;
        }
        g.advance(c, 1).unwrap();
    }
    panic!("No decision or defeat");
}

#[test]
fn first_floor_builds_the_house_even_on_auto_defeat() {
    let c = Data::bundled().unwrap();
    let mut band = (u32::MAX, 0);
    for seed in 1..=128 {
        let mut g = Game::new(&c, seed, 1);
        g.apply(&c, Delve(false)).unwrap();
        run(&mut g, &c, |_| false);
        g.validate(&c).unwrap();
        let r = &g.receipts[0];
        assert_eq!(r.reason, Reason::Defeat);
        assert!(r.wins >= 3 && r.depth >= 2, "seed {seed} / {r:?}");
        band = (band.0.min(r.wins), band.1.max(r.wins));
        assert!(r.party.iter().all(|p| p.hp == 0));
        assert_eq!(r.before, Some(Stacks::new()));
        for (item, n) in &r.earned {
            assert_eq!(g.amount(item), n / 2);
        }
        assert_eq!(r.first_light_xp, 3);
        assert_eq!(g.members[&Hero].xp, r.wins + 3);
        assert_eq!(r.levels.get(&Hero), Some(&(0, 1)));
        g.apply(&c, Dismiss).unwrap();
        g.apply(&c, Build(Project::Home)).unwrap();
        assert!(g.built(Project::Home));
    }
    println!("128 unattended solo descents. Wins {band:?}. All could build.");
}

#[test]
fn idle_floors_are_sparse_repeatable_and_never_stop_at_a_full_bag() {
    let c = Data::bundled().unwrap();
    let mut w = first_light::scenario::Walk::start(&c, 113);
    w.opening().unwrap();
    let mut g = w.stops["party"].clone();
    let receipts = g.receipts.len();
    for p in &g.group {
        g.members.get_mut(p).unwrap().xp = 200;
    }
    g.apply(&c, Delve(true)).unwrap();
    let mut turns = vec![];
    let mut prior = None;
    for i in 0..12 {
        let t = g.expedition.as_ref().unwrap();
        assert_eq!(t.step, i % 3);
        assert_eq!(t.depth() as usize, 1 + i / 3);
        let v = t.survey.as_ref().unwrap();
        assert_eq!(v.cells.len(), 4);
        if let Some(prev) = prior {
            let a: anemoia::world::Address = prev;
            let b = v.cells[t.step];
            assert_eq!((a.x(), a.z()), (b.x(), b.z()));
        }
        prior = Some(v.cells[t.step + 1]);
        turns.push(t.foe_key(&c).to_string());
        assert!(matches!(t.phase, Phase::Trail { .. }));
        run(&mut g, &c, |t| matches!(t.phase, Phase::Crossing { .. }));
        g.validate(&c).unwrap();
        if i == 4 {
            let file =
                std::env::temp_dir().join(format!("grove-sparse-{}.ron", std::process::id()));
            g.save(&file).unwrap();
            let h = Game::load(&c, &file).unwrap();
            std::fs::remove_file(&file).unwrap();
            assert_eq!(g, h);
            g = h;
        }
        g.apply(&c, Continue).unwrap();
    }
    assert!(turns.contains(&"crown".into()));
    run(&mut g, &c, |_| false);
    g.validate(&c).unwrap();
    let r = &g.receipts[0];
    assert!(r.depth > 4 && r.reason == Reason::Defeat);
    println!(
        "Experienced party reached floor {} and cleared {} lanterns.",
        r.depth, r.wins
    );
    g.advance(&c, c.road.repeat_time * HZ).unwrap();
    assert_eq!(g.expedition.as_ref().unwrap().depth(), 1);
    assert_eq!(g.receipts.len(), receipts + 1);
}

#[test]
fn retreat_after_first_floor_keeps_everything_and_satisfies_the_witness() {
    let c = Data::bundled().unwrap();
    let mut g = Game::new(&c, 7, 0);
    g.apply(&c, Delve(false)).unwrap();
    run(&mut g, &c, |e| e.wins == 3);
    g.apply(&c, Retreat).unwrap();
    assert_eq!(g.receipts[0].earned, g.receipts[0].kept);
    g.apply(&c, Dismiss).unwrap();
    g.apply(&c, Build(Project::Home)).unwrap();
    g.apply(&c, Delve(false)).unwrap();
    run(&mut g, &c, |e| e.wins == 1);
    g.apply(&c, Retreat).unwrap();
    g.apply(&c, Dismiss).unwrap();
    g.apply(&c, Focus(Venn)).unwrap();
    while g.can_recruit(&c, Venn).is_err() {
        let scene = g.scene(&c, Venn);
        g.apply(&c, Reply(c.people[&Venn].scenes[scene].trust))
            .unwrap();
    }
    g.apply(&c, Recruit(Venn)).unwrap();
    let prior = g.store.clone();
    g.apply(&c, Delve(false)).unwrap();
    run(&mut g, &c, |e| e.depth() == 2 && e.wins > 3);
    g.apply(&c, Retreat).unwrap();
    assert!(g.proof_of_path);
    let r = &g.receipts[0];
    assert_eq!(r.before.as_ref(), Some(&prior));
    for (k, n) in &r.kept {
        assert_eq!(g.amount(k), prior.get(k).copied().unwrap_or(0) + n);
    }
    assert_eq!(r.first_light_xp, 0);
    assert_eq!(r.wins, 4);
    assert_eq!(g.members[&Hero].xp, 11);
    assert_eq!(g.level(&c, Hero), 1);
    // Six on the first floor, one for the rescue, four together.
    // One more reaches the threshold with no second introductory payment.
    g.apply(&c, Dismiss).unwrap();
    g.apply(&c, Delve(false)).unwrap();
    run(&mut g, &c, |e| e.wins == 1);
    g.apply(&c, Retreat).unwrap();
    assert_eq!(g.receipts[0].first_light_xp, 0);
    assert_eq!(g.members[&Hero].xp, 12);
    assert_eq!(g.receipts[0].levels.get(&Hero), Some(&(1, 2)));
    g.validate(&c).unwrap();
}

#[test]
fn timed_actions_have_windows_cost_nothing_and_cannot_be_spammed() {
    let c = Data::bundled().unwrap();
    let mut g = Game::new(&c, 205, 1);
    g.apply(&c, Delve(false)).unwrap();
    assert!(g.apply(&c, Follow).is_err());
    run(&mut g, &c, |e| e.lantern_window().is_some());
    g.apply(&c, Follow).unwrap();
    assert_eq!(g.expedition.as_ref().unwrap().party[0].guard, 20);
    assert!(g.apply(&c, Follow).is_err());
    assert!(g.apply(&c, Parry).is_err());
    run(&mut g, &c, Expedition::parry_window);
    let mut missed = g.clone();
    g.apply(&c, Parry).unwrap();
    assert!(g.apply(&c, Parry).is_err());
    for visit in [&mut g, &mut missed] {
        run(visit, &c, |e| e.turn > 0);
    }
    assert!(g.expedition.unwrap().party[0].guard > missed.expedition.unwrap().party[0].guard);
}

#[test]
fn six_slots_move_swap_and_persist_with_distinct_attack_timers() {
    let c = Data::bundled().unwrap();
    let mut w = first_light::scenario::Walk::start(&c, 7);
    w.opening().unwrap();
    let mut g = w.stops["party"].clone();
    g.apply(&c, Place(Nella, 5)).unwrap();
    g.apply(&c, Place(Venn, 5)).unwrap();
    g.apply(&c, Place(Copper, 4)).unwrap();
    assert_eq!(g.position(Venn), Some(5));
    assert_eq!(g.position(Copper), Some(4));
    assert_eq!(g.group.first(), Some(&Nella));
    assert!(g.apply(&c, Place(Venn, 6)).is_err());
    g.validate(&c).unwrap();
    g.apply(&c, Delve(false)).unwrap();
    run(&mut g, &c, |e| e.phase == Phase::Fight);
    let knight = &g.expedition.as_ref().unwrap().party[3];
    assert_eq!(knight.slot, 5);
    assert_ne!(knight.next, knight.special_in);
    g.advance(&c, 54).unwrap();
    let t = g.expedition.as_ref().unwrap();
    assert!(t.party[3].last_special.is_some() && t.party[3].next > 0);
    assert!(t.party[0].guard >= 7);
}

#[test]
fn old_paused_fight_recovers_its_lanes_without_writing_to_the_source() {
    let c = Data::bundled().unwrap();
    let mut w = first_light::scenario::Walk::start(&c, 19);
    w.opening().unwrap();
    let mut g = w.stops["party"].clone();
    g.formation = None;
    g.apply(&c, Depart(Route::FirstLight, false)).unwrap();
    run(&mut g, &c, |t| t.phase == Phase::Fight);
    g.advance(&c, 31).unwrap();
    g.apply(&c, Pause).unwrap();
    let original = g.clone();
    assert!(g.group.len() >= 3);
    for f in &mut g.expedition.as_mut().unwrap().party {
        f.slot = 0; // default value of a missing field in the old format
    }
    let file = std::env::temp_dir().join(format!("grove-held-{}.ron", std::process::id()));
    g.save(&file).unwrap();
    let before = std::fs::read(&file).unwrap();
    let mut restored = Game::load(&c, &file).unwrap();
    assert_eq!(restored, original);
    assert_eq!(std::fs::read(&file).unwrap(), before);
    std::fs::remove_file(file).unwrap();
    restored.apply(&c, Pause).unwrap();
    run(&mut restored, &c, |_| false);
    assert_eq!(restored.receipts[0].reason, Reason::Passage);
    assert_eq!(restored.receipts[0].wins, 3);
}

#[test]
fn the_parry_warning_and_effect_follow_the_next_living_target() {
    let c = Data::bundled().unwrap();
    let mut w = first_light::scenario::Walk::start(&c, 112);
    w.opening().unwrap();
    let mut g = w.stops["party"].clone();
    g.apply(&c, Delve(false)).unwrap();
    run(&mut g, &c, |t| t.phase == Phase::Fight);
    for (foe, turns, slot) in [
        ("rime", 0, g.group.len() - 1),
        ("thorn", 1, 2),
        ("thorn", 0, 1),
    ] {
        let mut test = g.clone();
        let t = test.expedition.as_mut().unwrap();
        t.forest[0].foe = foe.into();
        t.turn = turns;
        t.attack_in = 1;
        t.party[0].hp = 0;
        let who = Some(t.party[slot].actor);
        assert_eq!(t.next_target(&c), who);
        test.apply(&c, Parry).unwrap();
        test.advance(&c, 1).unwrap();
        let t = test.expedition.as_ref().unwrap();
        for cue in &t.cues {
            if matches!(cue.effect, FieldEffect::Parry | FieldEffect::Harm(_)) {
                assert_eq!(cue.target, who);
            }
        }
        assert!(t.cues.iter().any(|v| v.effect == FieldEffect::Parry));
    }
    let t = g.expedition.as_mut().unwrap();
    t.forest[0].foe = "rime".into();
    t.attack_in = 1;
    t.interrupt = true;
    g.apply(&c, Parry).unwrap();
    g.advance(&c, 1).unwrap();
    let cues = &g.expedition.as_ref().unwrap().cues;
    assert!(cues.iter().any(|v| v.effect == FieldEffect::Repel));
    assert!(!cues.iter().any(|v| v.effect == FieldEffect::Parry));
}
