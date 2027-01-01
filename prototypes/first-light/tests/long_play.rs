use Command::*;
use Person::*;
use first_light::{scenario::Walk, *};

#[test]
fn equipment_forecast_matches_real_change_for_every_available_slot() {
    let c = Data::bundled().unwrap();
    let mut w = Walk::start(&c, 7);
    w.full().unwrap();
    let mut checks = 0;
    for snapshot in w
        .stops
        .values()
        .filter(|g| !g.reading && g.expedition.is_none() && g.practice.is_none())
    {
        for p in Person::ALL.iter().copied().filter(|p| snapshot.joined(*p)) {
            for (key, item) in &c.rules.items {
                let Some(slot) = item.slot else {
                    continue;
                };
                let shown = snapshot.compare(&c, p, key);
                let mut after = snapshot.clone();
                let cmd = if snapshot.members[&p].kit.get(&slot) == Some(key) {
                    Remove(p, slot)
                } else {
                    Equip(p, key.clone())
                };
                let actual = after.apply(&c, cmd).ok().map(|_| after.fighter(&c, p));
                assert_eq!(shown, actual, "{p:?} {key}");
                checks += 1;
            }
        }
    }
    assert!(checks > 150);
    println!("{checks} loadout previews checked.");
    let mut g = w.stops["case"].clone();
    let id = g
        .captures
        .values()
        .find(|s| s.fitted == Some(Nella))
        .unwrap()
        .id;
    g.apply(&c, Remove(Nella, Slot::Tool)).unwrap();
    assert_eq!(g.captures[&id].fitted, None);
    assert_eq!(g.fighter(&c, Nella).talent, None);
    assert!(g.apply(&c, Fit(id, Some(Nella))).is_err());
}

#[test]
fn real_time_practice_has_a_counter_window_and_never_auto_switches() {
    let c = Data::bundled().unwrap();
    let mut w = Walk::start(&c, 7);
    w.full().unwrap();
    let mut g = w.stops["study"].clone();
    let old = g.clone();
    assert!(g.apply(&c, Counter).is_err());
    assert_eq!(old, g);
    g.advance(&c, HZ * 2).unwrap();
    g.apply(&c, Counter).unwrap();
    assert_eq!(g.proficiency[&Class::Bellweaver], 2);
    assert_eq!(g.hero, Class::Warden);
    g.advance(&c, HZ * 6).unwrap();
    assert_eq!(g.proficiency[&Class::Bellweaver], 3);
    assert!(g.practice.is_none());
    assert_eq!(g.hero, Class::Warden);
    g.apply(&c, Switch(Class::Bellweaver)).unwrap();
    assert_eq!(g.hero, Class::Bellweaver);
}

#[test]
fn a_full_day_of_auto_play_has_bounded_history_and_reopens() {
    let c = Data::bundled().unwrap();
    let mut w = Walk::start(&c, 7);
    w.full().unwrap();
    let mut g = w.stops["mastery"].clone();
    let seed = g.rng.fate.clone();
    let first = g.trips;
    let amount = g.amount("brass");
    g.apply(&c, Depart(Route::Arcade, true)).unwrap();
    g.advance(&c, HZ * 3600 * 24).unwrap();
    g.validate(&c).unwrap();
    assert!(g.trips - first > 500);
    assert_eq!(g.receipts.len(), 64);
    assert_eq!(g.journal.len(), 120);
    assert_eq!(g.rng.fate, seed);
    assert!(
        g.receipts
            .iter()
            .all(|r| r.log.len() <= 16 && r.catches.is_empty() && r.automatic)
    );
    assert_eq!(
        g.receipts
            .iter()
            .map(|r| r.id)
            .collect::<std::collections::BTreeSet<_>>()
            .len(),
        64
    );
    assert!(g.amount("brass") > amount);
    let save = ron::to_string(&g).unwrap();
    let mut reopened: Game = ron::from_str(&save).unwrap();
    reopened.validate(&c).unwrap();
    reopened.sync_clock(&c, g.time + 86400);
    assert_eq!(g.trips, reopened.trips);
    assert_eq!(g.store, reopened.store);
    assert_eq!(g.expedition, reopened.expedition);
    println!(
        "24 simulated hours, {} starts, {} bytes in compact RON. No climb income on the next 24h clock jump.",
        g.trips - first,
        save.len()
    );
}

#[test]
fn each_city_street_and_tower_layer_is_reachable_only_through_doors() {
    use anemoia::world::Address;
    let c = Data::bundled().unwrap();
    assert_eq!(c.world.cards().len(), 9);
    assert!(c.world.disconnected().is_empty());
    assert!(Address::at(255, 0, 0).is_none());
    assert!(Address::at(254, 254, 254).is_some());
    assert!(Address::at(0, -1, 0).is_some());
    let mut w = Walk::start(&c, 7);
    w.full().unwrap();
    assert_eq!(
        w.game
            .progress
            .visits(c.world.at(Address::at(127, 13, 127).unwrap()).unwrap().id),
        1
    );
    assert!(c.world.at(Address::at(127, 12, 127).unwrap()).is_none());
    let before = w.game.clone();
    assert!(w.act(Travel("school".to_string())).is_err());
    assert_eq!(before, w.game);
    w.run(Route::Gutter).unwrap();
    assert!(
        w.game
            .progress
            .visited(c.world.at(Address::at(128, 3, 127).unwrap()).unwrap().id)
    );
}
