use super::*;
use ArrivalSide::*;

fn round(c: &Data, side: ArrivalSide) -> Expedition {
    let mut g = Game::new(c, 11, 0);
    g.apply(c, Command::Delve(false)).unwrap();
    let mut t = g.expedition.unwrap();
    t.trail.last_mut().unwrap().side = side;
    t.phase = Phase::Fight;
    t.tick = t.began;
    t.foe_max = 137;
    t.foe_hp = 137;
    t.form_opponents();
    t
}
#[test]
fn lethal_hits_and_overkill_never_spill_or_inflate_performance() {
    let c = Data::bundled().unwrap();
    for side in [Pincer, Circle] {
        let mut t = round(&c, side);
        let mut total = 0;
        let mut assigned = vec![];
        for rank in 0..side.bodies() {
            let hp = t.enemy_health(rank);
            total += hp;
            let old = t.opponents.clone();
            assert_eq!(rank, t.target_rank());
            t.tick += 7;
            t.strike(&c, 999, Some(Person::Hero));
            assert_eq!(t.hit_rank(Some(Person::Hero)), rank);
            assert_eq!(t.last_struck_at(rank), Some(t.tick));
            assert_eq!(t.enemy_health(rank), 0);
            assert_eq!(
                old.iter().zip(&t.opponents).filter(|(a, b)| a != b).count(),
                1
            );
            assert_eq!(t.skirmish.party[&Person::Hero].damage, total);
            assert_eq!(t.foe_max - t.foe_hp, total);
            assert_eq!(t.remaining_enemies(), usize::from(side.bodies() - rank - 1));
            if t.foe_hp > 0 {
                assert!(t.enemy_alive(t.next_attacker()));
                assert!(!t.can_catch());
            }
            assigned.push(hp);
            assert!(t.formation_ok());
            let copy: Expedition = ron::from_str(&ron::to_string(&t).unwrap()).unwrap();
            assert_eq!(copy, t);
        }
        assert_eq!(total, t.foe_max);
        assert_eq!(t.skirmish.best, *assigned.iter().max().unwrap());
        println!("{side:?} assigned {assigned:?}, overkill 999 each, recorded {total}");
    }
}
#[test]
fn reconstructing_legacy_swarms_keeps_all_health_totals_and_last_target_net() {
    let c = Data::bundled().unwrap();
    for side in [Circle, Pincer] {
        let mut t = round(&c, side);
        for hp in 0..=137 {
            t.foe_hp = hp;
            t.form_opponents();
            assert!(t.formation_ok());
            assert_eq!(hp, t.opponents.iter().sum::<u32>());
        }
        let rank = side.bodies() - 1;
        t.foe_hp = t.enemy_limit(rank);
        t.form_opponents();
        assert!(!t.can_catch());
        t.strike(&c, t.foe_hp - 1, None);
        assert!(t.can_catch() && t.target_rank() == rank);
        assert_eq!(t.skirmish.assist, t.enemy_limit(rank) - 1);
        t.opponents[0] = 1;
        assert!(!t.formation_ok());
    }
}
#[test]
fn two_moves_for_every_species_and_secondary_hits_through_two_armour() {
    let c = Data::bundled().unwrap();
    let sample = round(&c, Right);
    for key in c.road.species.keys() {
        let mut t = sample.clone();
        t.forest[0].foe.clone_from(key);
        let (main, _) = t.enemy_move(&c);
        t.foe_hits(&c);
        let (second, strong) = t.enemy_move(&c);
        assert_ne!(main, second, "{key}");
        assert!(strong, "no second move for {key}");
        t.foe_hits(&c);
        assert_eq!(t.turn, 2);
        assert!(t.enemy_blow.unwrap().2);
    }
    let mut t = sample;
    t.forest[0].foe = "burr".into();
    t.party[0].guard = 0;
    t.party[0].armor = 3;
    let start = t.party[0].hp;
    t.foe_hits(&c);
    let first = t.party[0].hp;
    t.foe_hits(&c);
    assert_eq!(first - t.party[0].hp, start - first + 2);
    println!(
        "Two distinct blows per species across {} profiles",
        c.road.species.len()
    );
}
