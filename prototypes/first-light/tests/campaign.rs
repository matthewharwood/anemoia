use Command::*;
use Person::*;
use first_light::{scenario::Walk, *};

fn data() -> Data {
    Data::bundled().unwrap()
}

#[test]
fn chapter_is_replayable_from_nothing() {
    let c = data();
    for seed in [0, 1, 7, 11, 73, 94, 2026] {
        let mut w = Walk::start(&c, seed);
        w.full().unwrap_or_else(|e| panic!("seed {seed}: {e}"));
        assert_eq!(w.stops["wall"].receipts[0].reason, Reason::Defeat);
        assert!(w.game.has("school_bell"));
        assert_eq!(w.game.hero, Class::Chimeguard);
        assert_eq!(
            (&*w.game.children[0].name, &*w.game.children[1].name),
            ("Iris", "Rowan")
        );
        assert_eq!(w.game, w.replay.play(&c).unwrap());
        assert_eq!(w.game.book.len(), 1);
        let archive = ron::ser::to_string(&w.game).unwrap();
        let restored: Game = ron::from_str(&archive).unwrap();
        assert_eq!(w.game, restored);
    }
}
#[test]
fn no_adjacency_teleport_and_no_duplicate_credit() {
    let c = data();
    let mut w = Walk::start(&c, 91);
    assert!(w.game.store.is_empty() && w.game.buildings.is_empty());
    assert_eq!(w.game.group, [Hero]);
    assert!(w.act(Travel("street".into())).is_err());
    assert!(w.act(Focus(Nella)).is_err());
    assert!(w.act(Depart(Route::School, false)).is_err());
    assert!(w.act(Build(Project::Home)).is_err());
    w.act(Depart(Route::FirstLight, false)).unwrap();
    w.ticks(5000).unwrap();
    assert_eq!(w.game.amount("brass"), 8);
    assert_eq!(w.game.amount("wax"), 2);
    let receipt = w.game.clone();
    assert!(w.act(Retreat).is_err());
    w.ticks(5000).unwrap();
    assert_eq!(w.game, receipt);
    w.series([Dismiss, Build(Project::Home)]).unwrap();
    assert!(w.act(Build(Project::Home)).is_err());
    assert_eq!(w.game.amount("wax"), 2);
    assert_eq!(w.game.amount("brass"), 8);
    assert_eq!((w.game.amount("wood"), w.game.amount("rock")), (0, 0));
    assert!(w.game.rescue_due && !w.game.present(&c, Nella) && !w.game.present(&c, Venn));
    w.rescue().unwrap();
    assert!(w.game.present(&c, Nella) && w.game.present(&c, Venn));
    assert!(!w.game.joined(Venn));
    assert!(w.act(Recruit(Nella)).is_err());
    w.act(Travel("street".into())).unwrap();
    assert!(w.act(Travel("latch".into())).is_err());
}
#[test]
fn hold_repeat_manual_and_clock_are_independent() {
    let c = data();
    let mut w = Walk::start(&c, 1);
    w.series([Depart(Route::FirstLight, true), Pause]).unwrap();
    let held = w.game.expedition.clone();
    w.wait(86400).unwrap();
    w.ticks(1000).unwrap();
    assert_eq!(w.game.expedition, held);
    w.act(Pause).unwrap();
    w.ticks(HZ * 180).unwrap();
    assert!(w.game.receipts.len() >= 2);
    if w.game.reading {
        w.act(Dismiss).unwrap();
    } else {
        w.series([Retreat, Dismiss]).unwrap();
    }
    let old = w.game.amount("brass");
    w.act(Depart(Route::FirstLight, false)).unwrap();
    for _ in 0..2500 {
        if w.game.expedition.as_ref().unwrap().wins > 0 {
            break;
        }
        w.ticks(1).unwrap();
    }
    w.act(Retreat).unwrap();
    assert_eq!(
        w.game.amount("brass"),
        old + c.road.routes[&Route::FirstLight].waves[0].loot["brass"]
    );
    assert!(w.game.again.is_none());
}
#[test]
fn only_the_right_person_can_build_trust() {
    let c = data();
    let mut w = Walk::start(&c, 14);
    w.run(Route::FirstLight).unwrap();
    w.act(Build(Project::Home)).unwrap();
    w.rescue().unwrap();
    w.act(Focus(Nella)).unwrap();
    let no = (c.people[&Nella].scenes[0].trust + 1) % 3;
    w.act(Reply(no)).unwrap();
    assert_eq!(w.game.people[&Nella].trust, 0);
    w.act(AutoTalk(true)).unwrap();
    w.ticks(HZ * 480).unwrap();
    assert_eq!(w.game.people[&Nella].trust, c.rules.maximum);
    assert!(!w.game.people[&Nella].joined);
    assert!(w.act(Invite(Nella)).is_err());
    w.series([Recruit(Nella), Focus(Venn)]).unwrap();
    assert!(w.act(Invite(Nella)).is_err());
    assert_eq!(w.game.people[&Venn].trust, 0);
    assert_eq!(w.game.people[&Nella].trust, c.rules.maximum);
    assert_eq!(w.game.focus, Some(Venn));
    assert_eq!(w.game.children.len(), 0);
}
#[test]
fn independent_waits_and_growth_survive_reload() {
    let c = data();
    let mut w = Walk::start(&c, 18);
    w.opening().unwrap();
    w.run(Route::FirstLight).unwrap();
    w.act(Build(Project::Bedroom)).unwrap();
    for p in [Nella, Venn] {
        w.talk(p, c.rules.maximum).unwrap();
        w.act(Invite(p)).unwrap();
        assert!(w.act(Invite(p)).is_err());
    }
    w.act(Depart(Route::FirstLight, false)).unwrap();
    let t = w.game.expedition.clone();
    w.wait(599).unwrap();
    assert!(w.game.children.is_empty());
    let mut copy = w.game.clone();
    w.wait(1).unwrap();
    copy.sync_clock(&c, w.game.time + 30);
    assert_eq!(w.game.children, copy.children);
    assert_eq!(w.game.children.len(), 2);
    assert_eq!(w.game.expedition, t);
    let child = &w.game.children[0];
    assert_eq!(child.level, 0);
    assert!(
        child
            .growth(&c)
            .iter()
            .zip(c.rules.classes[&child.class].per_level)
            .all(|(v, n)| *v > n * 100)
    );
    w.series([Retreat, Dismiss]).unwrap();
    assert!(w.act(Invite(Nella)).is_err());
    let id = w.game.children[0].id;
    w.act(Welcome(id)).unwrap();
    assert!(w.act(Welcome(id)).is_err());
    w.act(Invite(Nella)).unwrap();
    w.act(Practice(Class::Bellweaver)).unwrap();
    w.ticks(60 * HZ).unwrap();
    assert_eq!(w.game.hero, Class::Warden);
    w.act(Switch(Class::Bellweaver)).unwrap();
    w.wait(WAIT).unwrap();
    assert_eq!(w.game.children.last().unwrap().hero, Class::Warden);
    let mut count = [0; 5];
    for n in 1..=100 {
        count[Tier::of(n) as usize] += 1;
    }
    assert_eq!(count, [50, 25, 15, 8, 2]);
    assert_eq!(c.classes.len(), 36);
}
#[test]
fn pairing_is_irreversible_only_on_success() {
    let c = data();
    let mut w = Walk::start(&c, 7);
    w.full().unwrap();
    let mut g = w.stops["case"].clone();
    let fitted = g.captures.values().find(|x| x.fitted.is_some()).unwrap().id;
    let a = g
        .captures
        .values()
        .find(|x| x.species == "louse" && x.fitted.is_none())
        .unwrap()
        .id;
    let b = g
        .captures
        .values()
        .find(|x| x.species == "snail")
        .unwrap()
        .id;
    let before = g.clone();
    assert!(g.apply(&c, Breed(fitted, b)).is_err());
    assert!(g.apply(&c, Breed(a, a)).is_err());
    assert!(g.compatible(&c, a, b).is_ok());
    assert_eq!(before, g);
    g.apply(&c, Breed(a, b)).unwrap();
    assert!(!g.captures.contains_key(&a) && !g.captures.contains_key(&b));
    assert!(g.apply(&c, Breed(a, b)).is_err());
    assert_eq!(g.book.len(), 1);
    assert_eq!(g.captures[&fitted].fitted, Some(Nella));
    assert!(g.captures.contains_key(&g.book[0].offspring));
}
#[test]
fn equal_ticks_at_different_present_rates() {
    let c = data();
    let mut w = Walk::start(&c, 10);
    w.opening().unwrap();
    w.act(Depart(Route::Arcade, true)).unwrap();
    let mut reference = w.game.clone();
    reference.advance(&c, HZ * 120).unwrap();
    for hz in [30, 60, 75, 144] {
        let mut g = w.game.clone();
        for i in 0..hz * 120 {
            g.advance(&c, (i + 1) * HZ / hz - i * HZ / hz).unwrap();
        }
        assert_eq!(reference, g);
    }
}
#[test]
fn unattended_first_home_works_across_seeds() {
    let c = data();
    for seed in 0..256 {
        let mut g = Game::new(&c, seed, 10);
        g.apply(&c, Depart(Route::FirstLight, false)).unwrap();
        g.advance(&c, HZ * 90).unwrap();
        assert!(g.reading && g.has("first_light"), "seed {seed}");
        assert_eq!(g.receipts[0].reason, Reason::Passage);
        g.apply(&c, Dismiss).unwrap();
        g.apply(&c, Build(Project::Home)).unwrap();
        assert!(g.rescue_due);
        g.apply(&c, Delve(false)).unwrap();
        g.advance(&c, HZ * 480).unwrap();
        assert!(g.reading && g.receipts[0].rescued);
        assert!(g.present(&c, Nella) && g.present(&c, Venn));
        assert!(
            g.people
                .values()
                .all(|b| !b.met && !b.joined && b.trust == 0)
        );
    }
}

#[test]
fn invalid_history_and_phase_are_rejected_before_rendering_or_ticking() {
    let c = data();
    let mut w = Walk::start(&c, 7);
    w.full().unwrap();
    let mut g = w.stops["book"].clone();
    g.book[0].second.species = "unknown".into();
    assert!(g.validate(&c).is_err());
    let mut g = w.stops["book"].clone();
    g.book[0].first.id = g.book[0].second.id;
    assert!(g.validate(&c).is_err());
    let mut g = w.stops["loot"].clone();
    g.expedition.as_mut().unwrap().phase = Phase::Offer { remaining: 0 };
    assert!(g.validate(&c).is_err());
    let mut g = w.stops["solo"].clone();
    g.expedition.as_mut().unwrap().party[0].hp = 0;
    assert!(g.validate(&c).is_err());
    let mut g = w.stops["manual"].clone();
    g.receipts.front_mut().unwrap().catches[0].specimen.species = "unknown".into();
    assert!(g.validate(&c).is_err());
    let mut g = w.game.clone();
    g.children[0].rolls[1] = 0;
    assert!(g.validate(&c).is_err());
}
