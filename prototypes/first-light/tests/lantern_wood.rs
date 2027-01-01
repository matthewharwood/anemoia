//! The short first visit and its compatibility boundary use real authored
//! content. Fixtures and continuations live under target, never /saves.
use Command::*;
use Person::*;
use first_light::*;
use std::collections::BTreeSet;
use std::path::PathBuf;

fn isolated(tag: &str) -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("target")
        .join(format!("wood-check-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    dir.join(format!("{tag}.ron"))
}
fn act(g: &mut Game, c: &Data, cmd: Command) {
    g.apply(c, cmd).unwrap();
    g.validate(c).unwrap();
}
fn until(g: &mut Game, c: &Data, predicate: impl Fn(&Expedition) -> bool) {
    for _ in 0..90 * HZ {
        if g.expedition.as_ref().is_some_and(&predicate) {
            g.validate(c).unwrap();
            return;
        }
        g.advance(c, 1).unwrap();
    }
    panic!("Phase was never reached, latest event {:?}", g.last());
}
fn home(c: &Data) -> Game {
    let mut g = Game::new(c, 7, 200);
    act(&mut g, c, Depart(Route::FirstLight, false));
    g.advance(c, 90 * HZ).unwrap();
    act(&mut g, c, Dismiss);
    act(&mut g, c, Build(Project::Home));
    act(&mut g, c, Delve(false));
    until(&mut g, c, |t| t.wins == 1);
    act(&mut g, c, Retreat);
    act(&mut g, c, Dismiss);
    g
}
fn trust(g: &mut Game, c: &Data, who: Person) {
    act(g, c, Focus(who));
    for _ in 0..c.rules.threshold {
        let answer = c.people[&who].scenes[g.scene(c, who)].trust;
        act(g, c, Reply(answer));
    }
}
#[test]
fn both_choices_need_the_right_witness_and_a_finished_trip() {
    let c = Data::bundled().unwrap();
    for (first, other, clue) in [(Nella, Venn, "turn"), (Venn, Nella, "flame")] {
        let mut g = home(&c);
        trust(&mut g, &c, other);
        trust(&mut g, &c, first);
        act(&mut g, &c, Recruit(first));
        assert_eq!(g.group, [Hero, first]);
        assert!(g.invitation_line(other).unwrap().contains(c.name(first)));
        let before = g.clone();
        assert!(g.apply(&c, Recruit(other)).is_err());
        assert_eq!(g, before);
        act(&mut g, &c, Depart(Route::FirstLight, false));
        until(&mut g, &c, |t| t.wins == 1);
        act(&mut g, &c, Retreat);
        act(&mut g, &c, Dismiss);
        assert!(!g.proof_of_path);
        act(&mut g, &c, Seat(first));
        act(&mut g, &c, Depart(Route::FirstLight, false));
        g.advance(&c, 90 * HZ).unwrap();
        act(&mut g, &c, Dismiss);
        assert!(!g.proof_of_path);
        act(&mut g, &c, Seat(first));
        act(&mut g, &c, Depart(Route::FirstLight, false));
        until(&mut g, &c, |t| t.wins == 3);
        act(&mut g, &c, Retreat);
        assert!(g.proof_of_path && g.receipts[0].summary.contains(clue));
        act(&mut g, &c, Dismiss);
        act(&mut g, &c, Focus(other));
        act(&mut g, &c, Recruit(other));
        assert_eq!(g.group, [Hero, first, other]);
        assert!(g.invitation_line(other).is_none());
        for _ in 0..12 {
            let idx = g.scene(&c, other);
            assert!(idx >= 2, "stranger dialogue repeated");
            act(&mut g, &c, Reply(c.people[&other].scenes[idx].trust));
        }
    }
}

#[test]
fn trail_reloads_each_turn_and_resolves_once_with_real_totals() {
    let c = Data::bundled().unwrap();
    let mut g = Game::new(&c, 7, 200);
    act(&mut g, &c, Depart(Route::FirstLight, false));
    let path = isolated("turns");
    let mut sum = 0;
    let mut hp = 0;
    let mut species = BTreeSet::new();
    for i in 0..3 {
        let t = g.expedition.as_ref().unwrap();
        assert!(matches!(t.phase, Phase::Trail { .. }));
        assert_eq!(t.step, i);
        assert!(t.finds.is_empty());
        assert_eq!(t.skirmish, BattleReport::default());
        assert!(species.insert(t.foe_key(&c).to_owned()));
        if i > 0 {
            assert_eq!(t.party[0].hp, hp);
        }
        let enemy = t.foe_max;
        g.advance(&c, 2 * HZ).unwrap();
        g.save(&path).unwrap();
        let loaded = Game::load(&c, &path).unwrap();
        assert_eq!(g, loaded);
        g = loaded;
        until(&mut g, &c, |t| t.phase == Phase::Fight);
        act(&mut g, &c, Assist);
        until(&mut g, &c, |t| matches!(t.phase, Phase::Crossing { .. }));
        let t = g.expedition.as_ref().unwrap();
        hp = t.party[0].hp;
        assert_eq!(t.skirmish.damage(), enemy);
        assert_eq!(t.finds, t.wave(&c).loot);
        sum += enemy;
        assert_eq!(t.report.as_ref().unwrap().damage(), sum);
        act(&mut g, &c, Pause);
        let snapshot = g.clone();
        g.advance(&c, 20 * HZ).unwrap();
        assert_eq!(g, snapshot);
        assert!(g.apply(&c, Continue).is_err());
        assert_eq!(g, snapshot);
        act(&mut g, &c, Pause);
        act(&mut g, &c, Continue);
    }
    let r = &g.receipts[0];
    assert_eq!(r.reason, Reason::Passage);
    assert_eq!(r.wins, 3);
    assert_eq!(r.report.as_ref().unwrap().damage(), sum);
    assert_eq!(r.report.as_ref().unwrap().party[&Hero].taken, 108 - hp);
    assert_eq!((g.amount("brass"), g.amount("wax")), (8, 2));
    let before = g.clone();
    assert!(g.apply(&c, Continue).is_err());
    assert_eq!(g, before);
}

#[test]
fn route_variation_is_reproducible_and_independent_of_reward_draws() {
    let c = Data::bundled().unwrap();
    let mut orders = BTreeSet::new();
    let mut turns = BTreeSet::new();
    for seed in 0..32 {
        let mut g = Game::new(&c, seed, 100);
        let mut twin = g.clone();
        let streams = g.rng.clone();
        act(&mut g, &c, Depart(Route::FirstLight, false));
        act(&mut twin, &c, Depart(Route::FirstLight, false));
        assert_eq!(g.rng, streams);
        let a = &g.expedition.as_ref().unwrap().forest;
        assert_eq!(*a, twin.expedition.unwrap().forest);
        assert_eq!(a.last().unwrap().foe, "snail");
        orders.insert(a[0].foe.clone());
        turns.insert(a.iter().map(|v| v.left).collect::<Vec<_>>());
    }
    assert_eq!(orders.len(), 2);
    assert!(turns.len() >= 4);
}

#[test]
fn all_roles_have_distinct_kit_and_matching_log_attacks() {
    let c = Data::bundled().unwrap();
    let mut weapons = BTreeSet::new();
    let mut jobs = BTreeSet::new();
    assert_eq!(Class::ALL.len(), 8);
    for &cl in Class::ALL {
        let job = &c.rules.classes[&cl];
        assert!(weapons.insert(&job.weapon) && jobs.insert(&job.title));
        assert!(!job.special.is_empty());
        let mut g = home(&c);
        g.proficiency.insert(cl, c.rules.study_beats);
        if cl != g.hero {
            act(&mut g, &c, Switch(cl));
        }
        act(&mut g, &c, Depart(Route::FirstLight, false));
        until(&mut g, &c, |t| t.skirmish.damage() > 0);
        let t = g.expedition.as_ref().unwrap();
        assert_eq!(t.party[0].class, cl);
        assert!(t.log.iter().any(|v| v.contains(&job.attack)));
    }
}

#[test]
fn old_paused_single_encounter_finishes_before_the_new_route() {
    let c = Data::bundled().unwrap();
    let mut g = Game::new(&c, 7, 100);
    act(&mut g, &c, Depart(Route::FirstLight, false));
    // Build the original single-room layout and omit every new field from disk.
    let t = g.expedition.as_mut().unwrap();
    t.forest.clear();
    t.report = None;
    t.phase = Phase::Fight;
    t.foe_max = t.enemy(&c).hp;
    t.foe_hp = t.foe_max;
    t.attack_in = t.enemy(&c).interval;
    t.began = 0;
    g.paused = true;
    g.version = 1;
    let path = isolated("legacy");
    let s = ron::to_string(&g).unwrap();
    let old=s.replace("first_companion:None,proof_of_path:false,","")
        .replace("forest:[],report:None,skirmish:(party:{},assist:0,best:0),finds:{},caught_here:false,began:0,","");
    for token in [
        "proof_of_path:",
        "forest:",
        "skirmish:",
        "report:",
        "caught_here:",
    ] {
        assert!(!old.contains(token), "unexpected fixture field {token}");
    }
    std::fs::write(&path, &old).unwrap();
    let mut migrated = Game::load(&c, &path).unwrap();
    assert_eq!(migrated.version, 2);
    assert!(migrated.paused);
    let t = migrated.expedition.as_ref().unwrap();
    assert_eq!(t.stages(&c), 1);
    assert_eq!(t.foe_key(&c), "snail");
    assert!(t.report.is_none());
    act(&mut migrated, &c, Pause);
    migrated.advance(&c, HZ * 90).unwrap();
    assert!(migrated.receipts[0].report.is_none());
    assert_eq!(migrated.receipts[0].wins, 1);
    assert_eq!((migrated.amount("brass"), migrated.amount("wax")), (8, 2));
    act(&mut migrated, &c, Dismiss);
    act(&mut migrated, &c, Build(Project::Home));
    act(&mut migrated, &c, Depart(Route::FirstLight, false));
    assert_eq!(migrated.expedition.as_ref().unwrap().stages(&c), 3);
    let next = isolated("continued");
    migrated.save(&next).unwrap();
    assert_eq!(Game::load(&c, &next).unwrap(), migrated);
    assert_eq!(std::fs::read_to_string(path).unwrap(), old);
}
