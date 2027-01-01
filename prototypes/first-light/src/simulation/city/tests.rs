use super::*;
use crate::Command::*;
use Project::*;

#[test]
fn new_warrior_is_separate_and_older_saves_gain_her_record() {
    let c = Data::bundled().unwrap();
    let mut walk = crate::scenario::Walk::start(&c, 7);
    walk.full().unwrap();
    let mut g = walk.stops["venn"].clone();
    assert_eq!(c.name(Person::Sela), "Sela");
    assert_eq!(c.name(Person::Kiva), "Kiva");
    assert_ne!(
        c.people[&Person::Sela].avatar,
        c.people[&Person::Kiva].avatar
    );
    assert!(g.present(&c, Person::Kiva));
    g.apply(&c, Focus(Person::Kiva)).unwrap();
    for _ in 0..c.rules.threshold {
        g.apply(&c, Reply(0)).unwrap();
    }
    g.apply(&c, Recruit(Person::Kiva)).unwrap();
    assert!(g.joined(Person::Kiva));
    g.validate(&c).unwrap();

    let mut old = walk.stops["venn"].clone();
    old.people.remove(&Person::Kiva);
    old.members.remove(&Person::Kiva);
    let path = std::env::temp_dir().join(format!("first-light-kiva-{}.ron", std::process::id()));
    old.save(&path).unwrap();
    let restored = Game::load(&c, &path).unwrap();
    std::fs::remove_file(path).unwrap();
    assert!(restored.people.contains_key(&Person::Kiva));
    assert_eq!(restored.people[&Person::Sela], old.people[&Person::Sela]);
}

fn ward(c: &Data) -> Game {
    let mut walk = crate::scenario::Walk::start(c, 7);
    walk.opening().unwrap();
    let mut g = walk.stops["party"].clone();
    g.store.insert("brass".into(), 300);
    g.store.insert("wax".into(), 40);
    g
}

#[test]
fn previous_houses_keep_their_residents_without_a_new_search() {
    let c = Data::bundled().unwrap();
    let mut walk = crate::scenario::Walk::start(&c, 7);
    walk.full().unwrap();
    let old = &walk.stops["stall"];
    assert!(old.built(Stall) && old.present(&c, Person::Sela));
    // The previous version did not save a crew or a pending rescue.
    let fields = ron::to_string(old).unwrap().replace("sela_due:false,", "");
    assert!(!fields.contains("sela_due:") && !fields.contains("construction:"));
    let mut restored: Game = ron::from_str(&fields).unwrap();
    restored.validate(&c).unwrap();
    assert_eq!(&restored, old);
    restored.sync_clock(&c, restored.time + 500);
    assert!(restored.present(&c, Person::Sela));
    assert!(restored.construction.is_none());
    assert_eq!(restored.store, old.store);
    assert_eq!(restored.people, old.people);
}

#[test]
fn each_specialist_has_a_distinct_house_and_a_named_resident() {
    let c = Data::bundled().unwrap();
    let mut names = std::collections::BTreeSet::new();
    for &p in Project::ALL.iter() {
        let (name, role) = p.specialist();
        assert!(names.insert(name));
        assert!(c.rules.classes.contains_key(&role));
        assert!(!p.trade().is_empty());
        assert_ne!(c.rules.costs[&p].flag, "");
    }
}

#[test]
fn one_crew_one_payment_and_one_offline_arrival() {
    let c = Data::bundled().unwrap();
    let mut g = ward(&c);
    let start = g.clone();
    assert!(g.apply(&c, Build(Orchard)).is_err());
    assert_eq!(g, start);
    g.apply(&c, Build(Apiary)).unwrap();
    assert_eq!(
        g.amount("brass"),
        start.amount("brass") - c.rules.costs[&Apiary].cost["brass"]
    );
    assert!(!g.built(Apiary));
    let due = g.time + Apiary.build_seconds();
    assert_eq!(g.construction, Some((Apiary, due)));
    g.validate(&c).unwrap();
    let paid = g.clone();
    assert!(g.apply(&c, Build(Apiary)).is_err());
    assert!(g.apply(&c, Build(Orchard)).is_err());
    assert_eq!(g, paid);
    g.sync_clock(&c, due - 1);
    assert!(!g.built(Apiary));
    let mut resumed: Game = ron::from_str(&ron::to_string(&g).unwrap()).unwrap();
    resumed.validate(&c).unwrap();
    resumed.sync_clock(&c, due + 600);
    assert!(resumed.built(Apiary) && resumed.has(&c.rules.costs[&Apiary].flag));
    assert_eq!(resumed.construction, None);
    assert_eq!(resumed.store, paid.store);
    assert_eq!(resumed.sequence, paid.sequence + 1);
    let finished = resumed.clone();
    resumed.sync_clock(&c, due);
    assert!(resumed.apply(&c, Build(Apiary)).is_err());
    assert_eq!(resumed, finished);
    resumed.apply(&c, Build(Orchard)).unwrap();
    resumed.validate(&c).unwrap();
}

#[test]
fn specialists_change_receipts_and_future_party_only() {
    let c = Data::bundled().unwrap();
    let mut g = ward(&c);
    let base = g.fighter(&c, Person::Hero);
    g.apply(&c, Build(Stall)).unwrap();
    assert!(g.sela_due && !g.present(&c, Person::Sela));
    assert!(g.apply(&c, Focus(Person::Sela)).is_err());
    g.store.insert("ore".into(), 2);
    g.store.insert("polish".into(), 1);
    let empty = g.clone();
    assert!(g.apply(&c, Craft("blade".into())).is_err());
    assert_eq!(g, empty);
    // A workshop built while away cannot change deployed fighter snapshots.
    g.apply(&c, Build(Weavery)).unwrap();
    g.apply(&c, Depart(Route::FirstLight, false)).unwrap();
    let deployed = g.expedition.as_ref().unwrap().party.clone();
    g.sync_clock(&c, g.time + Weavery.build_seconds());
    assert_eq!(g.expedition.as_ref().unwrap().party, deployed);
    assert_eq!(g.fighter(&c, Person::Hero).max_hp, base.max_hp + 9);
    g.apply(&c, Retreat).unwrap();
    assert!(g.sela_due);
    g.apply(&c, Dismiss).unwrap();
    for p in [Apiary, Orchard, Herbary, Stable] {
        g.apply(&c, Build(p)).unwrap();
        g.sync_clock(&c, g.time + p.build_seconds());
        g.validate(&c).unwrap();
    }
    let upgraded = g.fighter(&c, Person::Hero);
    assert_eq!(upgraded.mp, base.mp + 10);
    assert_eq!(upgraded.interval, base.interval.saturating_sub(10).max(48));
    let inventory = g.store.clone();
    g.apply(&c, Depart(Route::FirstLight, false)).unwrap();
    g.apply(&c, Retreat).unwrap();
    assert_eq!(g.store, inventory, "An empty retreat cannot farm wages");
    g.apply(&c, Dismiss).unwrap();
    g.apply(&c, Depart(Route::FirstLight, false)).unwrap();
    for _ in 0..(120 * HZ) {
        if g.expedition.as_ref().is_some_and(|t| t.wins > 0) {
            break;
        }
        g.advance(&c, 1).unwrap();
    }
    let expedition = g.expedition.as_ref().unwrap();
    assert!(expedition.wins > 0);
    let mut haul = expedition.pack.clone();
    add(&mut haul, "wax", 2);
    add(&mut haul, "brass", 6);
    g.apply(&c, Retreat).unwrap();
    assert_eq!(g.receipts[0].kept, haul);
    assert_eq!(g.receipts[0].earned, haul);
    assert!(!g.sela_due && g.present(&c, Person::Sela));
    g.apply(&c, Dismiss).unwrap();
    g.apply(&c, Craft("blade".into())).unwrap();
    g.validate(&c).unwrap();
}
