//! Play the bundled roads, including losses. No assignments to level, enemy,
//! unlocks, hit points or journal, and no visits to the user's save paths.
use first_light::{Command::*, *};
use std::collections::BTreeSet;

fn company(c: &Data) -> Game {
    let mut tour = scenario::Walk::start(c, 7);
    tour.opening().unwrap();
    tour.stops["party"].clone()
}

fn checkpoint(c: &Data, g: &Game) -> Game {
    g.validate(c).unwrap();
    let snapshot = ron::to_string(g).unwrap();
    let copy: Game = ron::from_str(&snapshot).unwrap();
    copy.validate(c).unwrap();
    assert_eq!(*g, copy);
    copy
}

#[derive(Default)]
struct Pace {
    fork: f64,
    walk: f64,
    gather: f64,
    battle: f64,
    catch: f64,
    report: f64,
    retread: f64,
    opening: f64,
    home: f64,
}
impl Pace {
    fn first_visits(&self) -> f64 {
        self.fork + self.walk + self.gather + self.battle
    }
    fn total(&self) -> f64 {
        self.first_visits() + self.catch + self.report + self.retread + self.opening + self.home
    }
    fn count(&mut self, t: &Expedition, first: bool) {
        let sec = 1. / (f64::from(HZ) * t.field_rate(1));
        let during = match t.phase {
            Phase::Offer { .. } | Phase::Wax { .. } | Phase::Crossing { .. } => &mut self.report,
            Phase::Fight if t.weak_for > 0 => &mut self.catch,
            _ if t.path().is_none() => &mut self.opening,
            _ if !first => &mut self.retread,
            Phase::Trail { .. } if t.fork_left().is_some() => &mut self.fork,
            Phase::Trail { .. } => &mut self.walk,
            Phase::Forage { .. } => &mut self.gather,
            Phase::Fight => &mut self.battle,
        };
        *during += sec;
    }
}

/// Use the same command entry points as the game. Vary the direction,
/// intervene on the harvest and lamp, try timed attacks, then move on
/// after about a second of reading. This is a scripted pace comparison.
fn act(c: &Data, g: &Game) -> Option<Command> {
    let t = g.expedition.as_ref()?;
    if let Some((remaining, span)) = t.fork_left()
        && 3 * remaining <= 2 * span
    {
        let index = g.memories.len() % 3;
        let way = Turn::ALL[index];
        if t.possible(way) {
            return Some(Steer(way));
        }
        return Turn::ALL
            .into_iter()
            .find(|&way| t.possible(way))
            .map(Steer);
    }
    if t.lantern_window().is_some() {
        return Some(Follow);
    }
    if t.harvest_window() {
        return Some(Gather);
    }
    if t.seam_in() == Some(0) {
        return Some(Assist);
    }
    if t.parry_window() {
        return Some(Parry);
    }
    if t.snare_peak(c) && t.misses == 0 && t.wins.is_multiple_of(2) {
        return Some(Snare);
    }
    if t.phase == (Phase::Crossing { remaining: 3 * HZ }) {
        return Some(Continue);
    }
    None
}

fn run(c: &Data, mut g: Game, label: &str) -> Game {
    let manual = label == "steered";
    let mut commands = 0;
    let mut first_10min = [0_u32; 6];
    let mut fights = 0;
    let mut last_fight = None;
    let mut patterns = BTreeSet::new();
    let (mut next_slice, mut seen_at_hour) = (600, 0);
    let mut previous = 0;
    let mut pace = Pace::default();
    let mut visited = 0;
    let mut seen = BTreeSet::new();
    let mut special = BTreeSet::new();
    let mut here = None;
    let mut first = false;
    let (mut high, mut retries) = (0, 0);
    let mut roll = 0;
    let mut completed = false;
    let mut checked = 0;
    let mut immediate = 0;
    let mut end = false;
    let size = c.wood.len();
    let mut latest = 0;
    let mut species = 0;
    g.apply(c, Delve(true)).unwrap();
    for _ in 0..3_000_000 {
        // A successful catch resolves the encounter inside apply. Observe both
        // input and the next tick, and inspect each new journal record once.
        let before_input = g.memories.len();
        if manual && let Some(cmd) = act(c, &g) {
            let catch = matches!(cmd, Snare);
            g.apply(c, cmd).unwrap();
            if g.memories.len() > before_input {
                immediate += 1;
                if g.memories.len() == size {
                    println!("FINAL {label} on input, catch={catch} {before_input} -> {size}");
                }
            }
            commands += 1;
        }
        if pace.total() >= next_slice as f64 {
            println!(
                "MINUTES,{label},{},{visited},{},{latest},{high},{},{fights},{},{},{retries},{:.1},{:.1},{:.1},{:.1},{:.1},{:.1},{:.1},{:.1},{:.1},{}",
                next_slice / 60,
                visited - previous,
                g.level(c, Person::Hero),
                seen.len(),
                special.len(),
                pace.fork,
                pace.walk,
                pace.gather,
                pace.battle,
                pace.catch,
                pace.report,
                pace.retread,
                pace.opening,
                pace.home,
                patterns.len()
            );
            previous = visited;
            next_slice += 600;
        }
        if let Some(t) = g.expedition.as_ref() {
            if t.tick == 0 {
                roll += 1;
            }

            if here != Some((t.id, t.leg_number())) {
                here = Some((t.id, t.leg_number()));
                first = false;
                if let Some(p) = t.path() {
                    let n = g.memories.len();
                    first = n == visited;
                    if first {
                        let bucket = (pace.total() / 600.) as usize;
                        if let Some(new) = first_10min.get_mut(bucket) {
                            *new += 1;
                        }
                        let q = c.wood.read(p.stop).unwrap().1;
                        let mut set = Turn::ALL.map(|w| q.by_turn(w).1);
                        set.sort();
                        patterns.insert(set);
                        visited += 1;
                        let rank = c.wood.rank(p.stop);
                        if p.stop.step == 0 {
                            println!(
                                "ROAD,{label},{rank},{:?},{:.2},{:.2},{n},{roll},{},{},{high},{},{},{},{}",
                                p.stop.street,
                                pace.total(),
                                pace.first_visits(),
                                t.id,
                                t.depth(),
                                g.level(c, Person::Hero),
                                seen.len(),
                                special.len(),
                                retries
                            );
                        }
                        latest = rank;
                        assert_eq!(Some(p.stop), c.wood.at(n));
                    } else {
                        retries += 1;
                        assert_eq!(visited, n + 1);
                    }
                } else if g.memories.len() == size {
                    end = true;
                }
                if t.depth() > high {
                    high = t.depth();
                    let depth = high;
                    println!(
                        "FLOOR,{label},{:.2},{depth},{roll},{}",
                        pace.total(),
                        g.level(c, Person::Hero)
                    );
                }
            }
            if t.phase == Phase::Fight && last_fight != here {
                last_fight = here;
                fights += 1;
                if seen.insert(t.foe_key(c).to_owned()) {
                    let member = c.wood.0.iter().any(|b| b.resident == t.foe_key(c));
                    if member {
                        special.insert(t.foe_key(c).to_owned());
                    }
                    println!(
                        "ENEMY,{label},{:.2},{latest},{},{},{},{}",
                        pace.total(),
                        t.id,
                        t.depth(),
                        t.foe_key(c),
                        member
                    );
                }
            }
            if pace.total() <= 3600. {
                seen_at_hour = visited;
                species = special.len();
            }
            pace.count(t, first);
            if end && t.phase == Phase::Fight {
                break;
            }
        } else {
            assert!(
                g.again.is_some(),
                "repeat stopped on trip {} after {} memories",
                g.trips,
                g.memories.len()
            );
            pace.home += 1. / f64::from(HZ);
        }
        g.advance(c, 1).unwrap();
        if before_input != g.memories.len() {
            assert_eq!(before_input, checked, "missed a journal update");
            checked += 1;
            assert_eq!(checked, g.memories.len());
            let v = *g.memories.last().unwrap();
            let t = g.expedition.as_ref().unwrap();
            let p = t.path().unwrap();
            assert_eq!(v.chosen, manual);
            assert_eq!(p.stop, v.stop);
            assert_eq!(p.benefit, v.benefit);
            assert_eq!(p.offers, v.offers);
            assert_eq!(Some((p.call, p.reward)), v.rule);
            assert_eq!(v.way, t.trail.last().unwrap().turn);
            if v.stop.step == 11 {
                g = checkpoint(c, &g);
            }
            if g.memories.len() == size {
                completed = true
            }
        }
    }
    println!(
        "SUMMARY {label} stops={visited}/{size} trips={roll} highest_floor={high} level={} species={} street_creatures={} at_hour={} retries={retries} est_x1_s={:.1} first_visits_s={:.1} fork_window_s={:.1} walk_s={:.1} forage_s={:.1} fights_s={:.1} weakened_s={:.1} reports_s={:.1} repeated_legs_s={:.1} before_and_after_s={:.1} home_s={:.1}",
        g.level(c, Person::Hero),
        seen.len(),
        special.len(),
        species,
        pace.total(),
        pace.first_visits(),
        pace.fork,
        pace.walk,
        pace.gather,
        pace.battle,
        pace.catch,
        pace.report,
        pace.retread,
        pace.opening,
        pace.home
    );
    println!(
        "COVERAGE {label} new per 10min={first_10min:?} by_hour={seen_at_hour} rearrangement_independent_choices={} actual_fights={fights} returning_foes={} inputs={commands}",
        patterns.len(),
        fights - seen.len()
    );
    assert!(first_10min.iter().all(|n| *n >= 10));
    assert!(seen_at_hour < size && latest == c.wood.0.len());
    assert_eq!(special.len(), 12);
    assert!(patterns.len() >= 300);
    assert!(
        completed && end,
        "{label} completed={completed} end={end} records={}",
        g.memories.len()
    );
    assert_eq!(checked, size);
    println!(
        "MEMORIES {label} {checked} verified, {immediate} on input and {} on a tick",
        checked - immediate
    );
    assert_eq!(visited, size);
    assert_eq!(g.memories.len(), size);
    assert!(high >= 2);
    g = checkpoint(c, &g);
    g.apply(c, Retreat).unwrap();
    checkpoint(c, &g)
}

#[test]
fn roads_auto() {
    let c = Data::bundled().unwrap();
    let mut g = run(&c, company(&c), "party");
    let before = g.memories.clone();
    g.apply(&c, Dismiss).unwrap();
    g.apply(&c, Delve(true)).unwrap();
    // Every visitor must remain available to catch, even after the final
    // street. Sample three clears and a defeat across repeated expeditions.
    let mut revisits = BTreeSet::new();
    let mut last = None;
    for _ in 0..2_000_000 {
        if let Some(t) = g.expedition.as_ref() {
            assert!(t.path().is_none());
            if t.phase == Phase::Fight && last != Some((t.id, t.leg_number())) {
                last = Some((t.id, t.leg_number()));
                if c.wood.0.iter().any(|s| s.resident == t.foe_key(&c)) {
                    revisits.insert(t.foe_key(&c).to_owned());
                    if revisits.len() == 1 {
                        g = checkpoint(&c, &g);
                    }
                }
                if revisits.len() == 12
                    && revisits
                        .iter()
                        .all(|s| g.seen.get(s).copied().unwrap_or(0) >= 6)
                {
                    break;
                }
            }
        }
        g.advance(&c, 1).unwrap();
    }
    assert_eq!(revisits.len(), 12);
    assert!(revisits.iter().all(|s| g.seen[s] >= 6));
    assert_eq!(g.memories, before);
    println!("REMATCH {revisits:?} all at mastery, no journal mutation");
    checkpoint(&c, &g);
}
#[test]
fn meadow_auto() {
    let c = Data::bundled().unwrap();
    run(&c, Game::new(&c, 23, 0), "meadow");
}

#[test]
fn steering_uses_real_commands_through_the_end() {
    let c = Data::bundled().unwrap();
    let g = run(&c, company(&c), "steered");
    let lights = g.memories.iter().filter(|m| m.lit).count();
    assert!(lights > 0 && lights < g.memories.len());
    assert!(
        Turn::ALL
            .iter()
            .all(|turn| g.memories.iter().any(|m| m.way == *turn))
    );
    println!(
        "Steered {} junctions, {lights} earned lights",
        g.memories.len()
    );
}

#[test]
fn a_retreat_retries_the_same_question_and_win_saves_only_once() {
    let c = Data::bundled().unwrap();
    let mut g = company(&c);
    g.apply(&c, Delve(true)).unwrap();
    while g.next_memory(&c).is_none() || g.expedition.as_ref().and_then(Expedition::path).is_none()
    {
        g.advance(&c, 1).unwrap();
    }
    let next = g.next_memory(&c).unwrap();
    assert_eq!(next.street, Street::Post);
    g.apply(&c, Steer(Turn::Right)).unwrap();
    let mut g = checkpoint(&c, &g);
    assert!(g.apply(&c, Steer(Turn::Left)).is_err());
    g.apply(&c, Retreat).unwrap();
    assert!(g.memories.is_empty());
    g.apply(&c, Dismiss).unwrap();
    g.apply(&c, Delve(false)).unwrap();
    assert_eq!(g.next_memory(&c), Some(next));
    g.apply(&c, Steer(Turn::Left)).unwrap();
    while g.expedition.as_ref().unwrap().lantern_window().is_none() {
        g.advance(&c, 1).unwrap();
    }
    for lit in [false, true] {
        let mut v = g.clone();
        if lit {
            v.apply(&c, Follow).unwrap();
            v = checkpoint(&c, &v);
            assert!(v.apply(&c, Follow).is_err());
        }
        while v.expedition.as_ref().unwrap().phase != Phase::Fight {
            v.advance(&c, 1).unwrap();
        }
        assert_eq!(v.expedition.as_ref().unwrap().light_expired(), !lit);
        while v.memories.is_empty() {
            v.advance(&c, 1).unwrap();
        }
        let mut v = checkpoint(&c, &v);
        let m = v.memories[0];
        assert!(m.chosen);
        assert_eq!((m.stop, m.way, m.lit), (next, Turn::Left, lit));
        while v.expedition.as_ref().unwrap().step == 0 {
            v.advance(&c, 1).unwrap();
        }
        assert_eq!(v.memories, vec![m]);
        assert_ne!(v.next_memory(&c), Some(next));
        checkpoint(&c, &v);
    }
}

/// Branch from an earned state rather than assigning floors, levels or
/// memory entries. Every option must be reachable on some real approach,
/// win at least once, and resolve to its own line in the journal.
#[test]
fn every_path_has_a_playable_answer() {
    let c = Data::bundled().unwrap();
    let total = c.wood.len() * 3;
    assert_eq!(total, 1296);
    let mut cleared = BTreeSet::new();
    let mut answers = BTreeSet::new();
    let mut failures = 0;
    let mut blocked = 0;
    let mut runs = 0;
    for seed in [7, 42, 28, 96, 10, 5] {
        if cleared.len() == total {
            break;
        }
        runs += 1;
        let mut tour = scenario::Walk::start(&c, seed);
        tour.opening().unwrap();
        let mut g = tour.stops["party"].clone();
        g.apply(&c, Delve(true)).unwrap();
        let mut last = None;
        for _ in 0..1_000_000 {
            if g.memories.len() == c.wood.len() || cleared.len() == total {
                break;
            }
            if let Some(t) = &g.expedition
                && let Some(p) = t.path()
                && t.fork_left().is_some()
                && last != Some((t.id, t.leg_number()))
            {
                last = Some((t.id, t.leg_number()));
                let index = g.memories.len();
                let (_, question) = c.wood.read(p.stop).unwrap();
                let available = t.party.iter().any(|a| a.hp > 0 && a.mp >= a.mp_cost());
                let offers = p.offers.expect("new fork has a saved preview");
                assert_eq!(offers, question.offers(available, p.reward));
                assert_eq!(offers.into_iter().collect::<BTreeSet<_>>().len(), 3);
                if !available {
                    assert!(
                        !offers
                            .iter()
                            .any(|v| matches!(v, Boon::Spark | Boon::Bloom))
                    );
                }
                for (i, way) in Turn::ALL.into_iter().enumerate() {
                    if cleared.contains(&(index, i)) {
                        continue;
                    }
                    if !t.possible(way) {
                        blocked += 1;
                        continue;
                    }
                    let mut copy = g.clone();
                    copy.apply(&c, Pause).unwrap();
                    let before = copy.clone();
                    copy.advance(&c, HZ * 8).unwrap();
                    assert_eq!(before, copy);
                    copy.apply(&c, Steer(way)).unwrap();
                    assert!(!copy.paused);
                    let target = question.by_turn(way);
                    let live = copy.expedition.as_ref().unwrap();
                    if available || !matches!(target.1, Boon::Spark | Boon::Bloom) {
                        assert_eq!(offers[i], target.1);
                    }
                    assert_eq!(live.path().unwrap().benefit, Some(offers[i]));
                    assert_eq!(live.trail.last().unwrap().turn, way);
                    for _ in 0..HZ * 100 {
                        if copy.memories.len() > index || copy.expedition.is_none() {
                            break;
                        }
                        if let Some(cmd) = act(&c, &copy) {
                            copy.apply(&c, cmd).unwrap();
                        }
                        copy.advance(&c, 1).unwrap();
                    }
                    if let Some(m) = copy.memories.get(index) {
                        let (_, saved) = c.wood.read(m.stop).unwrap();
                        assert!(m.chosen);
                        assert_eq!(m.way, way);
                        assert_eq!(m.stop, p.stop);
                        assert_eq!(m.offers, Some(offers));
                        assert_eq!(m.benefit, Some(offers[i]));
                        assert_eq!(saved.by_turn(m.way).2, target.2);
                        assert!(answers.insert(target.2.trim()));
                        cleared.insert((index, i));
                    } else {
                        failures += 1;
                    }
                }
            }
            // Advance the reference journey with Auto. Every additional
            // trip draws its own terrain, unlike the three trial forks.
            g.advance(&c, 1).unwrap();
        }
        println!(
            "BRANCHES seed={seed} answers={}/{total} blocked approaches={blocked} failed clears={failures}",
            answers.len()
        );
    }
    let missing = (0..total)
        .map(|k| (k / 3, k % 3))
        .filter(|v| !cleared.contains(v))
        .collect::<Vec<_>>();
    println!(
        "BRANCHES {runs} journeys, {} different earned answers",
        answers.len()
    );
    assert!(
        missing.is_empty(),
        "Unproven junctions and directions {missing:?}"
    );
    assert_eq!(answers.len(), total);
}

#[test]
fn optional_goals_evolve_without_forcing_a_whole_street_in_one_direction() {
    let mut c = Data::bundled().unwrap();
    let mut all = BTreeSet::new();
    let mut spans = 0;
    for b in &mut c.wood.0 {
        let mut goals = BTreeSet::new();
        let mut gifts = BTreeSet::new();
        for i in 0..b.forks.len() {
            let objective = b.rule_at(i);
            if i % 3 == 0 {
                assert!(
                    goals.insert(objective.0),
                    "{} repeats {:?}",
                    b.title,
                    objective.0
                );
                assert!(
                    gifts.insert(objective.1),
                    "{} repeats {:?}",
                    b.title,
                    objective.1
                );
                all.insert(objective.0);
                spans += 1;
            } else {
                assert_eq!(objective, b.rule_at(i - 1));
            }
        }
        assert_eq!(goals.len(), 4);
        assert!(
            goals.iter().any(|s| matches!(
                s,
                Signal::Lantern
                    | Signal::Pick
                    | Signal::Parry
                    | Signal::Strike
                    | Signal::Seam
                    | Signal::Catch
            )),
            "no hands-on goal in {}",
            b.title
        );
        b.changes.clear();
        assert!((0..b.forks.len()).all(|i| b.rule_at(i) == b.rule));
    }
    assert_eq!(all.len(), Signal::ALL.len());
    println!(
        "{spans} authored three-crossing goals. {} distinct calls. Earlier one-rule books stay stable.",
        all.len()
    );
}
