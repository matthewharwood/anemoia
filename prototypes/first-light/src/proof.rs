//! Native frame checks restore states that a real run reached. They never write a profile.
#[cfg(test)]
mod continuity;
pub(crate) mod film;
mod roads;
use super::desktop::{Panel, Play, Walker};
use super::presentation::output::Offscreen;
use bevy::{
    prelude::*,
    render::view::screenshot::{Capturing, Screenshot, save_to_disk},
};
use first_light::{Game, Person, Project};
use std::{
    collections::{BTreeMap, VecDeque},
    path::PathBuf,
};
type Stops = BTreeMap<&'static str, Game>;
pub fn state(stops: &mut Stops, name: &str) -> first_light::Result<Game> {
    let at = match name {
        "people-pickup" | "people-recover" | "people-ready" | "people-trade" | "people-due" => {
            "return-proof"
        }
        "waiting-switched" => "waiting",
        "street-early" => "lantern",
        "street-ready" | "street-pickup" | "plan-pickup" | "plan-recover" => "return-proof",
        "sweep-pause" | "sweep-impact" | "sweep-start" => "meadow",
        "rescue-walk" | "rescue-pause" | "rescue-contact" | "rescue-ore" | "rescue-mint"
        | "rescue-last" | "rescue-after" | "rescue-bag" => "empty-house",
        "armor-idle" | "armor-lift" | "armor-contact" | "armor-recover" | "armor-cleave"
        | "armor-coil" | "armor-follow" | "armor-bestiary" => "moon-dial",
        "armor-noon" => "sun-dial",
        name if name.starts_with("orrery-") => "orrery-entry",
        "armor-capture" => "case",
        k if k.starts_with("vault-") => "party",
        k if k.starts_with("paired-") => "case",
        k if k.starts_with("road-") => "party",
        k if loadout_sample(k).is_some() || k == "venn-blade" || approach_sample(k).is_some() => {
            "party"
        }
        "plots" | "plot-future" | "plot-1" | "plot-2" | "plot-3" | "plot-4" | "plot-5"
        | "plot-6" | "plot-7" | "plot-8" | "plot-9" => "lantern",
        "plot-ready" => "return-proof",
        "city-portal" | "city-plan" | "city-work" | "city-crew" | "city-workshop" => "venn",
        "city-wish" | "city-paid" | "city-funded" | "city-walk" | "city-copper" | "city-tinker"
        | "city-rescued" | "bench-short" | "people-stall" => "return-proof",
        "plot-built" | "plot-works" | "plot-copper" | "plot-home" => "venn",
        "drop" | "alight" | "glide" | "hop" | "roll-in" | "mine" | "mined" | "bend-l"
        | "bend-s" | "bend-r" | "turn-l" | "turn-s" | "turn-r" | "floor-100" | "floor-51"
        | "floor-4" | "floor-10" | "floor-gather" | "floor-fights" | "tower-start" => "meadow",
        "pip" | "pip-mini" | "pip-boss" | "mini-boss" | "dragon" | "echo-ready" | "boss"
        | "boss-chest" | "lantern-lit" | "lantern-limits" => "party",
        "cache" | "day-clock" | "night-clock" | "evening-clock" | "dawn-clock" => "meadow",
        "name" | "ask-nella" | "meet-nella" | "staff" | "ray" | "hearth" => "nella",
        "date-you" | "date-end" | "date-wide" => "date",
        "blink" | "blink-nella" => "nella",
        "sela" | "sela-profile" | "sela-blink" => "stall",
        "kiva" | "kiva-profile" => "venn",
        "compare-pair" | "compare-hero" | "compared" | "gear-set" | "gear-ring" | "gear-band"
        | "gear-boots" | "gear-hood" | "gear-bag" | "junk-list" | "junk-all" | "junk-low"
        | "junk-high" | "junk-paid" | "shore" => "party",
        k if k.starts_with("ashore-") => "party",
        "board" | "craft" | "gear" | "projects" | "tower" | "keeper" | "people" | "chart"
        | "journal" | "help" | "stores" | "family" | "growth" | "bestiary" | "history"
        | "invite" => "venn",
        "tower-first" | "tower-expanded" | "bench-blade" => "party",
        "city-nella" | "people-venn" | "bench-early" => "left-behind",
        "case-open" => "case",
        "case-found" => "manual",
        "archive" | "archive-balance" | "archive-catches" | "return-journal" => "manual",
        "solo-performance" => "return",
        "venn-weapon" | "venn-thrust" | "venn-gear" => "defeat",
        "profile-gear" => "party",
        "profile-creature" => "case",
        "live-log" => "market",
        "wood-receipt" | "receipt-map" | "early-map" | "route-live" | "fallen-pair" => "meadow",
        "offer-late" | "offer-held" | "retreat-offer" => "loot",
        "retreat-wax" => "wax",
        "retreat-fight" => "market",
        "build" => "foundation",
        "title" | "overhead" | "orbit" | "landed" | "outro" | "prelude" | "junction" | "mint"
        | "seam" | "spring" | "intro" | "threshold" | "unbroken" | "approach" | "parry" | "hit"
        | "embers" | "report" | "deeper" | "trail-bag" | "fall" | "bag" | "wood-map"
        | "wood-guide" | "wood-creature" => "meadow",
        "meadow-sign" | "high-stair" | "high-cloud" => "meadow",
        "roadside" | "ward-end" | "ward-far" | "ward-near" | "ward-sign" | "ward-oblique"
        | "ward-raised" => "lantern",
        "kit-venn" | "party-nella" | "party-venn" | "party-joined" | "gear-nella"
        | "gear-spare" => "party",
        "gear-first" | "bench-first" | "people-first" | "city-first" => "lantern",
        "pond" | "skip" | "splash" | "coins" | "wish" => "lantern",
        "inside" | "early-menu" | "choice" => "lantern",
        "performance" | "receipt" | "battle-log" => "defeat",
        "level-up" | "profile" | "loss" => "meadow",
        _ => name,
    };
    stops.get(at).cloned().ok_or_else(|| {
        format!(
            "No such rehearsal {name}. Available checkpoints are {:?}",
            stops.keys()
        )
    })
}
fn loadout_sample(key: &str) -> Option<first_light::Class> {
    let role = key
        .strip_prefix("rig-")
        .or_else(|| key.strip_prefix("stance-"))?;
    let role = role.split_once('_').map_or(role, |(class, _)| class);
    first_light::Class::ALL
        .iter()
        .copied()
        .find(|id| id.key().eq_ignore_ascii_case(role))
}
pub(crate) fn approach_sample(key: &str) -> Option<first_light::ArrivalSide> {
    use first_light::ArrivalSide::*;
    match key
        .split_once('_')
        .map_or(key, |(name, _)| name)
        .trim_start_matches("paired-")
        .trim_start_matches("close-")
        .trim_start_matches("enter-")
    {
        "west" | "marrow" => Some(Left),
        "ahead" => Some(Front),
        "east" | "far-marrow" => Some(Right),
        "pincer" => Some(Pincer),
        "circle" => Some(Circle),
        "ambush" => Some(Surprise),
        _ => None,
    }
}
fn seek_approach(p: &mut Play, key: &str, side: first_light::ArrivalSide) {
    use first_light::{Command::*, Phase};
    for _ in 0..40 {
        p.game.apply(&p.data, Delve(false)).unwrap();
        for _ in 0..24000 {
            let Some(t) = p.game.expedition.as_ref() else {
                break;
            };
            if t.approach() == side
                && t.landmark(&p.data, t.step).is_none()
                && (t.foe_key(&p.data) == "marrow") == key.ends_with("marrow")
            {
                let d = t.began as i64 - t.tick as i64;
                let ready = if key.starts_with("enter-") {
                    matches!(t.phase,Phase::Trail{remaining} if remaining==t.forest[t.step].ticks/3)
                } else if key.starts_with("close-") {
                    d == if side == first_light::ArrivalSide::Surprise {
                        22
                    } else {
                        49
                    }
                } else {
                    d == -12
                };
                if ready {
                    eprintln!(
                        "sample {key}: trip {} F{} s{} {} tick {} -> battle {} / {side:?}",
                        t.id,
                        t.depth(),
                        t.step + 1,
                        t.foe_key(&p.data),
                        t.tick,
                        t.began
                    );
                    p.game.validate(&p.data).unwrap();
                    return;
                }
            }
            p.game.advance(&p.data, 1).unwrap();
        }
        if p.game.expedition.is_some() {
            p.game.apply(&p.data, Retreat).unwrap();
        }
        p.game.apply(&p.data, Dismiss).unwrap();
    }
    panic!("could not locate {key}");
}
// Reproduce the seed-43 catch through normal play with one companion.
// No grant, save edits or forced combat outcome.
fn crown_sweep(c: &first_light::Data, key: &str) -> Game {
    use first_light::{Command::*, HZ, Phase, scenario::Walk};
    let mut w = Walk::start(c, 43);
    w.act(Delve(false)).unwrap();
    for _ in 0..180 * HZ {
        if w.game.expedition.as_ref().unwrap().wins == 3 {
            break;
        }
        w.ticks(1).unwrap();
    }
    w.series([Retreat, Dismiss, Build(Project::Home)]).unwrap();
    w.rescue().unwrap();
    w.talk(Person::Nella, c.rules.threshold).unwrap();
    w.series([Recruit(Person::Nella), Delve(false)]).unwrap();
    let offset = match key {
        "sweep-pause" => 362,
        "sweep-start" => 422,
        _ => 470,
    };
    for _ in 0..260 * HZ {
        let t = w.game.expedition.as_ref().unwrap();
        if t.wins == 5 && t.phase == Phase::Fight && t.tick == t.began + offset {
            assert_eq!(t.foe_key(c), "crown");
            assert!(t.can_catch());
            if key == "sweep-pause" {
                w.act(Pause).unwrap();
            }
            w.game.validate(c).unwrap();
            return w.game;
        }
        w.ticks(1).unwrap();
    }
    panic!("seed-43 Crowned snail not reached")
}

pub fn select(p: &mut Play, key: &str) {
    use Panel::*;
    use Person::*;
    let contact = match key {
        "people-pickup" => Some("plan-pickup"),
        "people-recover" => Some("plan-recover"),
        "people-ready" => Some("city-funded"),
        "people-trade" => Some("city-wish"),
        "people-due" => Some("city-tinker"),
        _ => None,
    };
    if let Some(stop) = contact {
        select(p, stop);
        p.go(Companions);
        return;
    }
    p.proof_clock = match key {
        "day-clock" => Some((17, 59)),
        "night-clock" => Some((18, 0)),
        "evening-clock" => Some((5, 59)),
        "dawn-clock" => Some((6, 0)),
        _ => None,
    };
    p.passage = None;
    p.curtain = None;
    if matches!(key, "sweep-pause" | "sweep-start" | "sweep-impact") {
        p.game = crown_sweep(&p.data, key);
    }
    // Seed 43, first rescue fork. Use the same clock for each comparison.
    if let Some(tick) = match key {
        "rescue-bag" => Some(190),
        "rescue-ore" => Some(249),
        "rescue-mint" => Some(279),
        "rescue-last" => Some(309),
        "rescue-after" => Some(428),
        _ => None,
    } {
        use first_light::{Command, Turn};
        let g = &mut p.game;
        g.apply(&p.data, Command::Delve(false)).unwrap();
        g.apply(&p.data, Command::Steer(Turn::Straight)).unwrap();
        g.advance(&p.data, tick).unwrap();
        g.validate(&p.data).unwrap();
    }
    if matches!(key, "rescue-walk" | "rescue-pause" | "rescue-contact") {
        use first_light::{Command, HZ, Phase, Turn};
        let g = &mut p.game;
        g.apply(&p.data, Command::Delve(false)).unwrap();
        g.apply(&p.data, Command::Steer(Turn::Straight)).unwrap();
        g.advance(&p.data, HZ).unwrap();
        if key == "rescue-contact" {
            for _ in 0..15 * HZ {
                if g.expedition
                    .as_ref()
                    .is_some_and(|t| t.phase == Phase::Fight)
                {
                    break;
                }
                g.advance(&p.data, 1).unwrap();
            }
            assert!(
                g.expedition
                    .as_ref()
                    .is_some_and(|t| t.phase == Phase::Fight)
            );
        }
        if key != "rescue-walk" {
            g.apply(&p.data, Command::Pause).unwrap();
        }
    }
    if let Some(at) = key.strip_prefix("orrery-") {
        use first_light::Phase;
        let mut found = false;
        for _ in 0..5000 {
            let Some(t) = &p.game.expedition else { break };
            found = match at {
                "entry" => true,
                "ferns" => t.step == 0 && matches!(t.phase, Phase::Trail { remaining: 150 }),
                "arch" => t.step == 1 && matches!(t.phase, Phase::Trail { remaining: 288 }),
                "stars" => t.step == 1 && matches!(t.phase, Phase::Trail { remaining: 180 }),
                "arrival" => t.step == 1 && matches!(t.phase, Phase::Trail { remaining: 54 }),
                _ => false,
            };
            if found {
                break;
            }
            p.game.advance(&p.data, 1).unwrap();
        }
        assert!(found, "did not reach {key}");
        p.game.validate(&p.data).unwrap();
    }
    if matches!(
        key,
        "armor-lift"
            | "armor-contact"
            | "armor-recover"
            | "armor-cleave"
            | "armor-coil"
            | "armor-follow"
    ) {
        // Advance from a real Orrery checkpoint. Keep the combat clock,
        // wounds, attack index and hero reactions together.
        let run = p.game.expedition.as_ref().unwrap();
        assert_eq!(run.foe_key(&p.data), "dial");
        let delay = match key {
            "armor-lift" => run.attack_in.saturating_sub(11),
            "armor-recover" => run.attack_in + 10,
            "armor-coil" => (run.attack_in + run.foe_interval(&p.data)).saturating_sub(11),
            "armor-cleave" => run.attack_in + run.foe_interval(&p.data),
            "armor-follow" => run.attack_in + run.foe_interval(&p.data) + 6,
            _ => run.attack_in,
        };
        p.game.advance(&p.data, delay).unwrap();
        p.game.validate(&p.data).unwrap();
    }
    // Isolate silhouette from progression and gear. These are wardrobe
    // studies of all eight rigs, not class unlocks in a saved visit.
    if let Some(label) = key.strip_prefix("road-") {
        roads::seek(p, label);
        if matches!(label, "read" | "chest" | "mini") {
            p.game.apply(&p.data, first_light::Command::Pause).unwrap();
        }
    }
    if let Some(label) = key.strip_prefix("vault-") {
        use first_light::{Command, LogCrossing, Turn};
        let tree = label.starts_with("tree-");
        let label = label.strip_prefix("tree-").unwrap_or(label);
        let label = if let Some((seed, at)) = label.split_once('_') {
            p.game = Game::new(&p.data, seed.parse().unwrap(), 1);
            at
        } else {
            label
        };
        p.game.apply(&p.data, Command::Delve(false)).unwrap();
        let mut reached = false;
        for _ in 0..18000 {
            let Some(t) = p.game.expedition.as_ref() else {
                break;
            };
            if tree && t.jump_contact().is_some() && t.fork_left().is_some() {
                p.game
                    .apply(&p.data, Command::Steer(Turn::Straight))
                    .unwrap();
                continue;
            }
            if t.jump_window()
                .is_some_and(|(left, span)| left <= span * 2 / 3)
            {
                if label == "prompt" {
                    reached = true;
                    break;
                }
                if label != "pass" {
                    p.game.apply(&p.data, Command::Jump).unwrap();
                }
            }
            let t = p.game.expedition.as_ref().unwrap();
            if match label {
                "prompt" => false,
                "pass" => t
                    .trail
                    .last()
                    .is_some_and(|n| n.log == Some(LogCrossing::Passed)),
                _ => t.jump_age() == Some(label.parse::<u32>().unwrap()),
            } {
                reached = true;
                break;
            }
            p.game.advance(&p.data, 1).unwrap();
        }
        assert!(reached, "{label}");
        if tree {
            let run = p.game.expedition.as_ref().unwrap();
            let leg = &run.forest[run.step];
            assert_eq!(leg.turn, Some(Turn::Straight));
            let f = run.party.iter().find(|f| f.actor == Person::Hero).unwrap();
            println!(
                "Tree leg {} ticks {} hero slot {}",
                leg.seed, leg.ticks, f.slot
            );
        }
        p.game.validate(&p.data).unwrap();
    }
    if let Some(side) = approach_sample(key) {
        if key.starts_with("paired-") {
            // These specimens and tools are earned in the normal walkthrough.
            let mut available = p
                .game
                .captures
                .values()
                .filter(|s| s.fitted.is_none())
                .map(|s| s.id)
                .collect::<Vec<_>>();
            for actor in [Venn, Hero] {
                if !p.game.members[&actor]
                    .kit
                    .contains_key(&first_light::Slot::Tool)
                {
                    use first_light::Command::{Craft, Equip};
                    if p.game.amount("lens") == 0 {
                        p.game.apply(&p.data, Craft("lens".into())).unwrap();
                    }
                    p.game.apply(&p.data, Equip(actor, "lens".into())).unwrap();
                }
                let id = available.pop().expect("an unused specimen");
                p.game
                    .apply(&p.data, first_light::Command::Fit(id, Some(actor)))
                    .unwrap();
            }
            assert_eq!(
                p.game
                    .captures
                    .values()
                    .filter(|s| s.fitted.is_some())
                    .count(),
                3
            );
        }
        seek_approach(p, key, side);
        if key.starts_with("paired-") {
            for actor in &p.game.expedition.as_ref().unwrap().party {
                let id = actor.actor;
                let shape = p
                    .game
                    .captures
                    .values()
                    .find(|s| s.fitted == Some(id))
                    .map(|s| s.species.as_str());
                eprintln!("pair {id:?} slot {} + {shape:?}", actor.slot);
            }
            if let Some((_, moment)) = key.split_once('_') {
                let mut found = false;
                for _ in 0..60 * first_light::HZ {
                    let Some(t) = &p.game.expedition else { break };
                    if t.phase != first_light::Phase::Fight {
                        break;
                    }
                    found = match moment {
                        "wind" => t.attack_in == 11,
                        "strike" => t.last_struck_at(0) == Some(t.tick),
                        "fall" => t.enemy_falls[0].is_some_and(|at| t.tick == at + 15),
                        "contact" => t.enemy_blow.is_some_and(|(_, at, _, _)| t.tick == at),
                        _ => false,
                    };
                    if found {
                        break;
                    }
                    p.game.advance(&p.data, 1).unwrap();
                }
                assert!(found, "missing paired sample {key}");
                p.game.validate(&p.data).unwrap();
            }
        }
    }
    if let Some(role) = loadout_sample(key) {
        p.game.proficiency.insert(role, p.data.rules.study_beats);
        p.game.hero = role;
        if key.starts_with("stance-") {
            let view = if let Some(label) = key.strip_suffix("_party") {
                // Keep the visit's ordinary Venn / Nella / hero formation to
                // check occlusion. The other films isolate one weapon.
                label
            } else {
                p.game.group = vec![Hero];
                p.game.formation = None;
                key
            };
            if let Some((_, direction)) = view.split_once('_') {
                let side = approach_sample(direction).expect("unknown stance bearing");
                seek_approach(p, &format!("close-{direction}"), side);
            } else {
                p.game
                    .apply(&p.data, first_light::Command::Delve(false))
                    .unwrap();
                for _ in 0..12 * first_light::HZ {
                    if p.game
                        .expedition
                        .as_ref()
                        .is_some_and(|t| t.phase == first_light::Phase::Fight)
                    {
                        break;
                    }
                    p.game.advance(&p.data, 1).unwrap();
                }
                p.game.advance(&p.data, 8).unwrap();
            }
        }
    }
    if key == "venn-blade" {
        p.game.store.insert("blade".into(), 1);
        p.game
            .apply(&p.data, first_light::Command::Equip(Venn, "blade".into()))
            .unwrap();
    }
    if matches!(
        key,
        "floor-100" | "floor-51" | "floor-4" | "floor-10" | "floor-gather" | "floor-fights"
    ) {
        // Navigation stress fixture only. Amplified test pilot, unmodified
        // live route generator, real Auto travel and fights on all 100 floors.
        use first_light::Command;
        p.game.apply(&p.data, Command::Delve(false)).unwrap();
        let f = &mut p.game.expedition.as_mut().unwrap().party[0];
        f.hp = 50_000_000;
        f.max_hp = f.hp;
        f.attack = 4_000_000;
        for _ in 0..480_000 {
            if p.game.expedition.as_ref().unwrap().wins >= 300 {
                break;
            }
            p.game.advance(&p.data, 1).unwrap();
        }
        p.game.apply(&p.data, Command::Retreat).unwrap();
        assert_eq!(p.game.receipts[0].depth, 100);
        p.game.validate(&p.data).unwrap();
    }
    if let Some((species, at)) = match key {
        "drop" => Some(("burr", 82)),
        "alight" => Some(("burr", 87)),
        "glide" => Some(("skimmer", 83)),
        "hop" => Some(("hopper", 83)),
        "roll-in" => Some(("snail", 81)),
        _ => None,
    } {
        use first_light::Command;
        // Pick a real trip with this first opponent, then stop on approach.
        p.game = (0..512)
            .find_map(|seed| {
                let mut g = Game::new(&p.data, seed, 0);
                g.apply(&p.data, Command::Delve(false)).unwrap();
                let t = g.expedition.as_ref().unwrap();
                if t.foe_key(&p.data) != species {
                    return None;
                }
                let ticks = t.forest[0].ticks * at / 100 + 2 * first_light::HZ;
                g.advance(&p.data, ticks).unwrap();
                g.validate(&p.data).unwrap();
                Some(g)
            })
            .expect("a real trip with the requested entrance");
    }
    if matches!(
        key,
        "pip"
            | "pip-mini"
            | "pip-boss"
            | "mini-boss"
            | "dragon"
            | "echo-ready"
            | "boss"
            | "boss-chest"
            | "cache"
    ) {
        use first_light::{Chest, Command, Phase};
        let (goal, prize) = match key {
            "pip" => (1, None),
            "mini-boss" | "pip-mini" => (5, None),
            "dragon" | "echo-ready" => (5, Some(Chest::Dragon)),
            "boss" | "pip-boss" => (9, None),
            "boss-chest" => (9, Some(Chest::Vesper)),
            _ => (1, Some(Chest::Wayside)),
        };
        let mut found = false;
        for i in 0..if key == "cache" { 96 } else { 12 } {
            if key == "cache" {
                p.game = Game::new(&p.data, i, 0);
            }
            p.game.apply(&p.data, Command::Delve(false)).unwrap();
            for _ in 0..first_light::HZ * 450 {
                let Some(run) = p.game.expedition.as_ref() else {
                    break;
                };
                if key == "echo-ready" {
                    if run.phase == Phase::Fight
                        && run.weak_for == 0
                        && run.foe_hp > 25
                        && run
                            .party
                            .iter()
                            .any(|f| f.hp > 0 && f.next >= 26 && run.echo_ready(f))
                    {
                        found = true;
                        break;
                    }
                } else if prize.is_some()
                    && run.wins == goal
                    && run.phase == (Phase::Crossing { remaining: 92 })
                {
                    found = run.trail.last().unwrap().chest == prize;
                    if found || key == "cache" {
                        break;
                    }
                }
                if prize.is_none()
                    && run.wins + 1 == goal
                    && if key.starts_with("pip") {
                        run.tick + 45 == run.began
                    } else {
                        run.phase == Phase::Fight && run.tick >= run.began + 26
                    }
                {
                    // Sample a surviving run as well as the earlier lethal
                    // boss clip. No stat changes or forced hit outcomes.
                    if key == "pip-boss" {
                        let mut future = p.game.clone();
                        while future.expedition.as_ref().is_some_and(|v| v.wins < goal) {
                            future.advance(&p.data, 1).unwrap();
                        }
                        if future.expedition.is_none() {
                            p.game = future;
                            continue;
                        }
                    }
                    found = true;
                    break;
                }
                p.game.advance(&p.data, 1).unwrap();
            }
            if found {
                break;
            }
            if key != "cache" {
                p.game.apply(&p.data, Command::Dismiss).unwrap();
            }
        }
        assert!(found, "{key} could not be reached");
        p.game.validate(&p.data).unwrap();
    }
    if key == "fallen-pair" {
        // Pose regression fixture. Use the live three-person squad. Only this
        // screenshot forces the recorded HP state and Rime opponent.
        let mut run = first_light::scenario::Walk::start(&p.data, 113);
        run.opening().unwrap();
        p.game = run.stops["party"].clone();
        p.game
            .apply(&p.data, first_light::Command::Delve(false))
            .unwrap();
        let t = p.game.expedition.as_mut().unwrap();
        t.forest[0].foe = "rime".into();
        t.foe_hp = t.foe_life(&p.data);
        t.foe_max = t.foe_hp;
        t.attack_in = 83;
        t.tick = t.began + 50;
        t.phase = first_light::Phase::Fight;
        for f in &mut t.party {
            f.hp = u32::from(f.actor == Venn);
        }
    }
    // The saved checkpoint is the exact frame the creature falls. Move
    // within the same offer so a frozen shot shows the fully dealt cards.
    if let Some(t) = &p.game.expedition
        && let first_light::Phase::Offer { remaining } = t.phase
    {
        let n = remaining.saturating_sub(1).min(first_light::HZ);
        p.game.advance(&p.data, n).expect("draw the offer");
    }
    if matches!(key, "offer-late" | "offer-held") {
        let Some(first_light::Phase::Offer { remaining }) =
            p.game.expedition.as_ref().map(|t| &t.phase)
        else {
            panic!("expected offer")
        };
        p.game
            .advance(&p.data, remaining.saturating_sub(first_light::HZ))
            .unwrap();
        if key == "offer-held" {
            p.game.apply(&p.data, first_light::Command::Pause).unwrap();
        }
    }
    if key == "threshold" || key == "unbroken" {
        p.passage = Some(crate::desktop::Passage::preview(if key == "threshold" {
            0.235
        } else {
            0.54
        }));
    }
    if matches!(
        key,
        "wood-receipt"
            | "receipt-map"
            | "early-map"
            | "route-live"
            | "junction"
            | "mine"
            | "mined"
            | "bend-l"
            | "bend-s"
            | "bend-r"
            | "turn-l"
            | "turn-s"
            | "turn-r"
            | "mint"
            | "seam"
            | "spring"
            | "approach"
            | "lantern-lit"
            | "lantern-limits"
            | "parry"
            | "hit"
            | "embers"
            | "report"
            | "deeper"
            | "trail-bag"
            | "fall"
            | "bag"
            | "wood-map"
            | "wood-guide"
            | "wood-creature"
            | "level-up"
            | "profile"
            | "loss"
    ) {
        use first_light::{Command, Phase};
        p.game.apply(&p.data, Command::Delve(false)).unwrap();
        if let Some(way) = match key {
            "bend-r" | "turn-r" | "mint" => Some(first_light::Turn::Right),
            "bend-s" | "turn-s" | "spring" => Some(first_light::Turn::Straight),
            "mine" | "mined" | "bend-l" | "turn-l" | "seam" => Some(first_light::Turn::Left),
            _ => None,
        } {
            p.game.apply(&p.data, Command::Steer(way)).unwrap();
        }
        for _ in 0..24_000 {
            let Some(t) = &p.game.expedition else {
                break;
            };
            if matches!(key, "lantern-lit" | "lantern-limits") && t.lantern_window().is_some() {
                if key == "lantern-limits" {
                    // Only this frame probe places one ally near the cap and one down.
                    let party = &mut p.game.expedition.as_mut().unwrap().party;
                    party[1].guard = 58;
                    party[2].hp = 0;
                }
                p.game.apply(&p.data, Command::Follow).unwrap();
                p.game.advance(&p.data, 8).unwrap();
                break;
            }
            if key == "mined" && t.harvest_window() {
                p.game.apply(&p.data, Command::Gather).unwrap();
                continue;
            }
            if match key {
                "mine" => t.harvest_window(),
                "mined" => matches!(t.phase, Phase::Forage { remaining: 21 }),
                "route-live" => t.step == 2 && t.depth() == 1 && t.phase == Phase::Fight,
                "junction" => t.tick == 36,
                "bend-l" | "bend-s" | "bend-r" => t.tick == t.forest[t.step].ticks / 2,
                "turn-l" | "turn-s" | "turn-r" => t.phase == Phase::Fight,
                "mint" | "seam" | "spring" => matches!(t.phase, Phase::Forage { remaining: 30 }),
                "approach" => t.lantern_window().is_some() && t.tick > 125,
                "hit" => t.last_hit != 0 && t.tick - t.last_hit == 3,
                "parry" => t.parry_window() && t.attack_in == 28,
                "embers" | "report" => {
                    matches!(t.phase,Phase::Crossing{remaining} if remaining==if key=="embers"{219}else{133})
                }
                "deeper" | "trail-bag" | "wood-map" | "wood-guide" | "wood-creature" => {
                    t.depth() == 2 && t.phase == Phase::Fight && t.attack_in == 48
                }
                _ => false,
            } {
                break;
            }
            p.game.advance(&p.data, 1).unwrap();
        }
        if key == "bag" {
            p.game.apply(&p.data, Command::Dismiss).unwrap();
        }
    }
    if key == "compared" {
        // Generate the comparison with real inputs. End the second trip
        // earlier but help on its first fight to exercise both directions.
        use first_light::{Command, Phase};
        for goal in [2, 1] {
            p.game
                .apply(&p.data, Command::Delve(false))
                .expect("revisit the wood");
            let mut assisted = false;
            for _ in 0..24_000 {
                let t = p
                    .game
                    .expedition
                    .as_ref()
                    .expect("stay on the selected route");
                if t.wins == goal {
                    break;
                }
                if goal == 1 && !assisted && t.phase == Phase::Fight {
                    p.game.apply(&p.data, Command::Assist).unwrap();
                    assisted = true;
                }
                p.game.advance(&p.data, 1).unwrap();
            }
            assert_eq!(p.game.expedition.as_ref().unwrap().wins, goal);
            p.game.apply(&p.data, Command::Retreat).unwrap();
            if goal == 2 {
                p.game.apply(&p.data, Command::Dismiss).unwrap();
            }
        }
    }
    if matches!(
        key,
        "gear-set"
            | "gear-ring"
            | "gear-band"
            | "gear-boots"
            | "gear-hood"
            | "gear-bag"
            | "profile-gear"
    ) {
        p.game = first_light::scenario::outfitted(&p.data, p.game.clone()).expect("study outfit");
    }
    p.arc = first_light::ThrowArc::Skip;
    if key.starts_with("junk-") || key == "shore" || key.starts_with("ashore-") {
        p.game =
            first_light::scenario::at_water(&p.data, p.game.clone()).expect("mixed wish rehearsal");
    }
    if matches!(key, "city-work" | "city-crew" | "city-workshop") {
        p.game
            .apply(&p.data, first_light::Command::Build(Project::Apiary))
            .expect("commission the apiary");
        let seconds = Project::Apiary.build_seconds();
        let elapsed = if key == "city-workshop" {
            seconds
        } else {
            seconds / 3
        };
        p.game.sync_clock(&p.data, p.game.time + elapsed);
    }
    // Spend only the junk and funds earned on the missing-turn route.
    if matches!(
        key,
        "city-wish"
            | "city-paid"
            | "city-funded"
            | "city-walk"
            | "city-copper"
            | "city-tinker"
            | "city-rescued"
            | "bench-short"
            | "people-stall"
    ) {
        use first_light::{Command, HZ, ThrowArc};
        let g = &mut p.game;
        g.apply(&p.data, Command::Recruit(Venn)).unwrap();
        if key != "city-wish" {
            let wish = Command::Wish {
                items: g.junk(&p.data),
                landing: [0, 0],
                arc: ThrowArc::Loft,
            };
            g.apply(&p.data, wish).unwrap();
        }
        if matches!(
            key,
            "city-tinker" | "city-rescued" | "bench-short" | "people-stall"
        ) {
            g.apply(&p.data, Command::Build(Project::Stall)).unwrap();
        }
        if matches!(key, "city-rescued" | "bench-short" | "people-stall") {
            g.apply(&p.data, Command::Delve(false)).unwrap();
            for _ in 0..HZ * 90 {
                if g.expedition.as_ref().is_some_and(|t| t.wins > 0) {
                    break;
                }
                g.advance(&p.data, 1).unwrap();
            }
            g.apply(&p.data, Command::Retreat).unwrap();
            assert!(!g.sela_due);
            if key != "city-rescued" {
                g.apply(&p.data, Command::Dismiss).unwrap();
            }
            if key == "bench-short" {
                g.apply(&p.data, Command::Build(Project::Apiary)).unwrap();
            }
        }
    }
    if matches!(
        key,
        "street-early" | "street-ready" | "street-pickup" | "plan-pickup" | "plan-recover"
    ) {
        use first_light::{Command, ShoreCast, ThrowArc};
        let g = &mut p.game;
        if key != "street-early" {
            g.apply(&p.data, Command::Recruit(Venn)).unwrap();
            g.apply(
                &p.data,
                Command::Launch(ShoreCast {
                    items: g.junk(&p.data),
                    aim: if key == "plan-recover" {
                        [179, 299]
                    } else {
                        [0, 0]
                    },
                    arc: ThrowArc::Loft,
                    drop: false,
                }),
            )
            .unwrap();
            if key == "street-ready" {
                g.apply(&p.data, Command::CollectShore).unwrap();
            }
        }
        if key.starts_with("street-") {
            g.apply(&p.data, Command::Travel("street".into())).unwrap();
        }
        g.validate(&p.data).unwrap();
    }
    if key == "waiting-switched" {
        use first_light::{Class, Command, HZ};
        let g = &mut p.game;
        let due = g.people[&Nella].expecting.as_ref().unwrap().due;
        g.sync_clock(&p.data, due);
        g.apply(&p.data, Command::Welcome(g.children.last().unwrap().id))
            .unwrap();
        g.apply(&p.data, Command::Invite(Nella)).unwrap();
        g.apply(&p.data, Command::Practice(Class::Bellweaver))
            .unwrap();
        g.advance(&p.data, HZ * 60).unwrap();
        g.apply(&p.data, Command::Switch(Class::Bellweaver))
            .unwrap();
        g.validate(&p.data).unwrap();
        assert!(g.people[&Nella].expecting.is_some());
    }
    p.walker = Walker::new(&p.data, &p.game);
    let pane = match key {
        "plan-pickup" | "plan-recover" => Projects,
        "title" => Title,
        "retreat-offer" | "retreat-wax" | "retreat-fight" => Leave,
        "plots" | "plot-ready" | "plot-future" | "plot-built" => Plots,
        "city-wish" | "city-funded" => Board,
        "city-paid" => Pond,
        "city-plan" | "city-work" | "city-copper" | "city-tinker" => Projects,
        "tower-first" | "tower-start" => Tower,
        "tower-expanded" => Survey(first_light::Route::FirstLight, None),
        "early-map" | "receipt-map" | "floor-100" | "floor-51" | "floor-4" | "floor-10"
        | "floor-gather" | "floor-fights" => {
            Survey(first_light::Route::FirstLight, Some(p.game.receipts[0].id))
        }
        k if matches!(k, "road-open" | "road-tired-journal") || k.starts_with("road-book-") => {
            WindowRoads
        }
        "road-guide" => Journal,
        "road-map" | "road-city" => Chart,
        "road-foes" => Bestiary,
        "road-trips" => Chronicles,
        "route-live" => Chart,
        "board" | "early-menu" => Board,
        "choice" => Companions,
        "pond" | "skip" | "splash" | "coins" | "wish" | "junk-list" | "junk-all" | "junk-low"
        | "junk-high" | "junk-paid" => Pond,
        k if k.starts_with("ashore-") => Pond,
        "left-behind" | "return-proof" | "heard-venn" => Talk(Venn),
        "craft" => Craft,
        "gear" | "gear-first" | "gear-spare" | "gear-set" | "gear-ring" | "gear-band"
        | "gear-boots" | "gear-hood" => Gear(Hero),
        "gear-bag" => Stores,
        "gear-nella" => Gear(Nella),
        "bench-first" => Craft,
        "people-first" | "people-venn" => Companions,
        "bench-blade" | "bench-early" | "bench-short" => Craft,
        "city-nella" => Board,
        "city-first" => Board,
        "bag" | "trail-bag" => Stores,
        "kit-venn" | "venn-blade" => Gear(Venn),
        k if k.starts_with("rig-") => Gear(Hero),
        "roadside" => Talk(Venn),
        "projects" => Projects,
        "tower" => Tower,
        "keeper" => Keeper,
        "people" | "people-stall" => Companions,
        "profile" | "profile-gear" => Profile(Hero),
        "venn-weapon" | "venn-thrust" | "venn-gear" => Profile(Venn),
        "profile-creature" => Profile(Nella),
        "archive" | "archive-balance" | "archive-catches" => Archive(p.game.receipts[0].id),
        "return-journal" => Journal,
        "live-log" => Trace(p.game.expedition.as_ref().unwrap().id, true),
        "solo-performance" => Results(p.game.receipts[0].id, true),
        "compare-pair" => Compare(Venn, Nella),
        "compare-hero" => Compare(Hero, Nella),
        "chart" | "wood-map" => Chart,
        "wood-guide" => Journal,
        "wood-creature" => Bestiary,
        "journal" | "wall" => Journal,
        "history" => Chronicles,
        "performance" | "compared" => Results(p.game.receipts[0].id, true),
        "battle-log" => Trace(p.game.receipts[0].id, true),
        "bestiary" | "armor-bestiary" => Bestiary,
        "armor-capture" => Case,
        "growth" => Growth(p.game.children[0].id),
        "stores" => Stores,
        "neutral" | "trust" => Answer(Person::Nella, p.game.last().unwrap_or_default().into()),
        "pair" => {
            let (mut a, mut b) = (0, 0);
            for v in p.game.captures.values().filter(|v| v.fitted.is_none()) {
                if v.species == "louse" && a == 0 {
                    a = v.id;
                }
                if v.species == "snail" && b == 0 {
                    b = v.id;
                }
            }
            p.marks = vec![a, b];
            ConfirmBreed(a, b)
        }
        "help" => Help,
        "case" | "case-open" | "case-found" => Case,
        "build" => ConfirmBuild(Project::Home),
        "date" | "date-end" | "date-you" | "date-wide" => Visit(Nella, first_light::Bond::Date),
        "long-way" => Visit(Venn, first_light::Bond::Date),
        "bird" => Visit(Nella, first_light::Bond::Friends),
        "cups" => Visit(Sela, first_light::Bond::Friends),
        "invite" => ConfirmInvite(Venn),
        "nella" | "name" | "ask-nella" | "meet-nella" | "hearth" => Talk(Nella),
        "staff" | "ray" => Profile(Nella),
        "venn" => Talk(Venn),
        "blink" | "blink-nella" => Talk(Nella),
        "sela" | "sela-blink" => Talk(Sela),
        "sela-profile" => Profile(Sela),
        "kiva" => Talk(Kiva),
        "kiva-profile" => Profile(Kiva),
        "party" | "party-nella" | "party-venn" | "party-joined" => Crew,
        "book" => Book,
        "waiting" | "waiting-switched" | "family" | "iris" => Family,
        "rowan" => Arrival(p.game.children.last().unwrap().id),
        "mastery" => Classes,
        _ => World,
    };
    if key == "case-found" && p.game.reading {
        p.game
            .apply(&p.data, first_light::Command::Dismiss)
            .unwrap();
    }
    if matches!(key, "kiva" | "kiva-profile") {
        p.game
            .apply(&p.data, first_light::Command::Focus(Kiva))
            .unwrap();
    }
    p.go(pane);
    match key {
        "plan-pickup" | "plan-recover" => {
            p.selected = p.sites().iter().position(|&p| p == Project::Stall).unwrap();
        }
        "road-tired-journal" => {
            let m = p.game.memories.last().expect("earned road entry");
            p.page = p.data.wood.rank(m.stop) - 1;
            p.selected = usize::from(m.stop.step);
            p.controls.restore = Some(crate::desktop::Action::Select(p.selected));
        }
        "road-city" => p.selected = 1,
        "armor-capture" => {
            let i = p
                .game
                .captures
                .values()
                .position(|a| a.species == "dial")
                .expect("the capture checkpoint includes a caught Hoursmith");
            p.page = i / 6;
            p.selected = i % 6;
        }
        "venn-gear" | "profile-gear" | "profile-creature" => p.page = 1,
        "archive-catches" | "archive-balance" => {
            let r = &p.game.receipts[0];
            let items = r.kept.values().filter(|&&n| n > 0).count();
            if key == "archive-catches" {
                p.page = items / 8;
                p.selected = items % 8;
            } else {
                let kept = r.catches.iter().filter(|a| !a.lost).count();
                p.page = (items + kept).div_ceil(8).max(1);
            }
        }
        "plots" | "plot-ready" => p.selected = 0,
        "plot-future" => p.selected = 8,
        "plot-built" => p.selected = 2,
        "city-plan" | "city-work" | "city-copper" | "city-tinker" => {
            let plan = if matches!(key, "city-copper" | "city-tinker") {
                Project::Stall
            } else {
                Project::Apiary
            };
            p.selected = p.sites().iter().position(|&b| b == plan).unwrap();
        }
        _ => {}
    }
    if let Some(id) = match key {
        "gear-ring" | "gear-band" => Some("brook"),
        "gear-boots" => Some("greaves"),
        "gear-hood" => Some("bellcap"),
        _ => None,
    } {
        p.selected = p
            .gear_rows(Hero)
            .iter()
            .position(|(k, _)| k.as_str() == id)
            .unwrap();
        if key == "gear-band" {
            p.ring_hand = Some(first_light::Slot::Band);
        }
    }
    if key == "gear-bag" {
        p.filter = Some(first_light::content::LootKind::Equipment);
    }
    if key == "people-stall" {
        p.selected = p
            .data
            .people
            .keys()
            .copied()
            .filter(|&who| p.game.present(&p.data, who))
            .position(|who| who == Sela)
            .unwrap();
    }
    if key == "people-venn" {
        p.selected = 1;
    }
    if matches!(key, "bench-blade" | "bench-short") {
        let row = p.work_recipes().iter().position(|k| *k == "blade").unwrap();
        (p.page, p.selected) = (row / 6, row % 6);
    }
    if key == "case-open" {
        let index = p
            .game
            .captures
            .values()
            .position(|a| a.fitted.is_none())
            .unwrap();
        p.selected = index % 6;
        p.page = index / 6;
        p.target = Nella;
    }
    if let Some(state) = key.strip_prefix("ashore-") {
        use first_light::{Command, ShoreCast, ThrowArc};
        let (aim, drop, age) = match state {
            "miss" => ([179, 299], false, 0.81),
            "recover" => ([179, 299], false, 3.0),
            "bounce" => ([0, 272], false, 0.8),
            "drift" => ([0, 272], false, 1.22),
            "drop" => ([0, 0], true, 0.66),
            "rise" => ([0, 0], false, 1.93),
            "coins" | "bank" => ([0, 0], false, 3.),
            _ => panic!("Unknown shore check"),
        };
        let before = p.game.amount("brass");
        p.game
            .apply(
                &p.data,
                Command::Launch(ShoreCast {
                    items: p.wish_items(),
                    aim,
                    arc: ThrowArc::Skip,
                    drop,
                }),
            )
            .unwrap();
        assert_eq!(p.game.amount("brass"), before);
        p.cast_age = Some(age);
        if state == "bank" {
            p.game.apply(&p.data, Command::CollectShore).unwrap();
            assert!(p.game.amount("brass") > before);
        }
        p.game.validate(&p.data).unwrap();
    } else if key.starts_with("junk-") {
        use crate::desktop::{Action, WishSize};
        use first_light::ThrowArc;
        p.arc = if key == "junk-low" {
            ThrowArc::Low
        } else {
            ThrowArc::Loft
        };
        if key != "junk-list" {
            p.perform(Action::PlanWish(WishSize::All)).unwrap();
        }
        if !matches!(key, "junk-list" | "junk-all") {
            p.game
                .apply(
                    &p.data,
                    first_light::Command::Wish {
                        items: p.wish_items(),
                        landing: [0, 0],
                        arc: p.arc,
                    },
                )
                .unwrap();
            p.cast_age = Some(if key == "junk-paid" { 3.0 } else { 0.42 });
        }
    } else if key == "city-paid" {
        p.arc = first_light::ThrowArc::Loft;
        p.cast_age = Some(3.);
    } else if p.panel == Pond && key != "pond" {
        p.game
            .apply(
                &p.data,
                first_light::Command::Toss {
                    item: "pebble".into(),
                    landing: [0, 0],
                },
            )
            .expect("rehearsal offering");
        p.cast_age = Some(match key {
            "skip" => 0.31,
            "splash" => 1.19,
            "coins" => 1.88,
            _ => 2.8,
        });
    }
    match key {
        "floor-51" | "floor-gather" | "floor-fights" => p.page = 49,
        "floor-4" => p.page = 96,
        "floor-10" => p.page = 90,
        _ => {}
    }
    if key == "early-map" {
        p.page = p.game.receipts[0].depth.saturating_sub(1) as usize;
    }
    p.lost = matches!(key, "risk" | "loss");
    if key == "risk" {
        p.page = 1;
    }
    if key == "high-cloud" {
        p.real_time = 12.;
    } else if key == "high-stair" {
        p.real_time = 0.;
    }
    p.arrivals = if key == "ward-raised" { 1.82 } else { 10. };
    use crate::presentation::land::plots as ward;
    let lot = match key {
        "plot-works" => Some(0),
        "plot-copper" => Some(2),
        "plot-home" => Some(4),
        "city-portal" | "city-crew" | "city-workshop" => Some(ward::lot_for(Project::Apiary)),
        _ => key
            .strip_prefix("plot-")
            .and_then(|i| i.parse::<usize>().ok())
            .and_then(|v| v.checked_sub(1))
            .filter(|&v| v < 9),
    };
    let look = match key {
        _ if lot.is_some() => lot.map(|i| {
            (
                ward::landing(i) + Vec3::new(-0.2, 1.72, 5.),
                ward::site(i) + Vec3::Y * 0.5,
            )
        }),
        "city-plan" | "city-work" | "city-copper" | "city-tinker" => {
            let i = ward::lot_for(p.sites()[p.selected]);
            Some((ward::landing(i) + Vec3::Y * 1.72, ward::site(i) + Vec3::Y))
        }
        "shore" => Some((
            Vec3::new(1.51, 1.72, 7.5),
            super::presentation::land::SHORE + Vec3::Y * 0.18,
        )),
        "ward-near" => Some((
            Vec3::new(5.32, 1.65, 1.90),
            super::presentation::land::VENN + Vec3::Y * 1.24,
        )),
        "ward-far" => Some((
            Vec3::new(0.8, 1.7, 6.59),
            super::presentation::land::VENN + Vec3::Y * 1.54,
        )),
        "high-stair" | "high-cloud" => Some((Vec3::new(-1.2, 1.72, 5.4), Vec3::new(0., 14., -31.))),
        "meadow-sign" | "ward-sign" => Some((
            Vec3::new(3.16, 1.64, -5.74),
            super::presentation::land::SIGN + Vec3::Y * 1.42,
        )),
        "ward-oblique" => Some((Vec3::new(6.4, 1.7, -5.72), Vec3::new(1.95, 1.41, -10.1))),
        _ => None,
    };
    if let Some((here, there)) = look {
        p.walker.eye = here;
        p.walker.face(there);
    }
    if key == "city-walk" {
        let i = ward::lot_for(Project::Stall);
        p.walker.eye = super::presentation::land::SHORE + Vec3::Y * 1.72;
        p.walker.face(ward::landing(i));
        p.perform(crate::desktop::Action::WalkPlot(i)).unwrap();
    }

    p.intro = match key {
        "overhead" => 0.12,
        "prelude" => 1.1,
        "intro" => 6.21,
        "orbit" => 2.42,
        "landed" => 4.55,
        "outro" => 7.84,
        _ => 10.,
    };
    p.panel_age = if key == "level-up" {
        1.6
    } else if p.panel.conversation().is_some() {
        8.
    } else if p.game.reading {
        3.
    } else {
        1.1
    };
    if let Some(time) = portrait_instant(key) {
        p.real_time = time;
    }
    p.selected_for = 1.;
    use crate::desktop::Line;
    p.line = match key {
        "left-behind" => Line::Hurt,
        "heard-venn" => Line::Promise,
        "name" => Line::AskName,
        "ask-nella" | "blink" | "blink-nella" => Line::Ask,
        "sela" | "sela-blink" | "kiva" => Line::Introduced,
        "meet-nella" => Line::Introduced,
        "hearth" => Line::Welcome,
        "date-you" => Line::Outing(1),
        "date-end" | "date-wide" => Line::Outing(2),
        _ => p.line,
    };
    if matches!(key, "party-nella" | "party-venn") {
        p.perform(crate::desktop::Action::Ally(if key == "party-nella" {
            Nella
        } else {
            Venn
        }))
        .unwrap();
    }
    p.joined_at = (key == "party-joined").then_some((Nella, p.real_time));
    p.topic = match key {
        "floor-gather" => 12,
        "floor-fights" => 11,
        "staff" | "venn-weapon" => 0,
        "ray" | "venn-thrust" => 1,
        _ => 2,
    };
    p.show_portrait = key != "date-wide";
    p.gained = u32::from(key == "trust");
    p.trust_recipient = p.panel.conversation().filter(|_| p.gained > 0);
    p.warmth = if key == "trust" { 1.42 } else { 0. };
    if key == "inside" {
        p.walker.eye = Vec3::new(-3.48, 1.61, -4.59);
        p.walker.face(Vec3::new(-3.22, 1.185, -6.88));
    }
    p.toast_for = 0.;
    if let Some(pt) = p.portrait().and_then(|x| p.actor_at(x)) {
        p.walker.face(pt + Vec3::Y * 1.37);
    }
}

#[derive(Resource)]
pub struct Shots {
    pub queue: VecDeque<(String, Game)>,
    dir: PathBuf,
    frames: u32,
    waiting: bool,
}
impl Shots {
    pub fn new(mut stops: Stops, request: &str, dir: PathBuf) -> first_light::Result<Self> {
        let mut queue = VecDeque::new();
        let labels = if request == "all" {
            let mut v = stops.keys().copied().collect::<Vec<_>>();
            v.extend([
                "board",
                "early-menu",
                "gear-first",
                "bench-first",
                "people-first",
                "city-first",
                "city-nella",
                "bench-early",
                "people-venn",
                "gear-nella",
                "gear-spare",
                "gear-set",
                "gear-ring",
                "gear-band",
                "gear-boots",
                "gear-hood",
                "gear-bag",
                "archive",
                "archive-balance",
                "archive-catches",
                "return-journal",
                "solo-performance",
                "venn-weapon",
                "venn-thrust",
                "venn-gear",
                "profile-gear",
                "profile-creature",
                "live-log",
                "armor-idle",
                "armor-lift",
                "armor-contact",
                "armor-recover",
                "armor-coil",
                "armor-cleave",
                "armor-follow",
                "armor-noon",
                "armor-bestiary",
                "armor-capture",
                "compare-hero",
                "compare-pair",
                "party-nella",
                "party-venn",
                "party-joined",
                "bench-blade",
                "case-found",
                "case-open",
                "name",
                "meet-nella",
                "ask-nella",
                "staff",
                "ray",
                "hearth",
                "date-you",
                "date-end",
                "date-wide",
                "title",
                "overhead",
                "prelude",
                "intro",
                "orbit",
                "landed",
                "outro",
                "junction",
                "bend-l",
                "bend-s",
                "bend-r",
                "turn-l",
                "turn-s",
                "turn-r",
                "mine",
                "mined",
                "mini-boss",
                "dragon",
                "boss",
                "boss-chest",
                "cache",
                "drop",
                "alight",
                "glide",
                "hop",
                "roll-in",
                "mint",
                "seam",
                "spring",
                "threshold",
                "unbroken",
                "roadside",
                "approach",
                "hit",
                "parry",
                "embers",
                "report",
                "deeper",
                "fall",
                "bag",
                "trail-bag",
                "kit-venn",
                "ward-end",
                "ward-far",
                "ward-near",
                "empty-house",
                "search",
                "saved-two",
                "rescue-return",
                "meadow-sign",
                "high-stair",
                "high-cloud",
                "ward-sign",
                "ward-oblique",
                "ward-raised",
                "wood-map",
                "wood-guide",
                "wood-creature",
                "choice",
                "inside",
                "pond",
                "junk-list",
                "junk-all",
                "junk-low",
                "junk-high",
                "junk-paid",
                "shore",
                "plots",
                "plot-future",
                "plot-ready",
                "plot-built",
                "plot-works",
                "plot-copper",
                "plot-home",
                "plot-1",
                "plot-2",
                "plot-3",
                "plot-4",
                "plot-5",
                "plot-6",
                "plot-7",
                "plot-8",
                "plot-9",
                "city-portal",
                "city-plan",
                "city-work",
                "city-crew",
                "city-workshop",
                "city-wish",
                "city-paid",
                "city-funded",
                "city-walk",
                "city-copper",
                "city-tinker",
                "city-rescued",
                "skip",
                "splash",
                "coins",
                "wish",
                "craft",
                "gear",
                "projects",
                "tower",
                "tower-first",
                "tower-expanded",
                "wood-receipt",
                "receipt-map",
                "early-map",
                "route-live",
                "offer-held",
                "offer-late",
                "keeper",
                "people",
                "chart",
                "journal",
                "help",
                "family",
                "growth",
                "history",
                "stores",
                "bestiary",
                "build",
                "invite",
                "battle-log",
                "performance",
                "compared",
            ]);
            v
        } else {
            request.split(',').collect()
        };
        for key in labels {
            queue.push_back((key.to_owned(), state(&mut stops, key)?));
        }
        Ok(Self {
            queue,
            dir,
            frames: 48,
            waiting: false,
        })
    }
    pub fn select(&mut self, p: &mut Play) {
        let (name, game) = self.queue.front().unwrap();
        p.game = game.clone();
        select(p, name);
    }
}
pub type InFlight<'w, 's> = Query<'w, 's, (), Or<(With<Screenshot>, With<Capturing>)>>;
// GPU warm-up advances by a variable number of milliseconds. Pin only the
// named stills so a shut eye cannot silently become a reopening eye. Films
// and the interactive game always use their own running clocks.
fn portrait_instant(key: &str) -> Option<f32> {
    match key {
        "blink" => Some(1.55),
        "blink-nella" => Some(2.5),
        "sela-blink" => Some(3.7),
        "ask-nella" | "sela" => Some(0.),
        _ => None,
    }
}
pub fn capture(
    mut cmd: Commands,
    mut set: ResMut<Shots>,
    mut p: ResMut<Play>,
    saving: InFlight,
    offscreen: Option<Res<Offscreen>>,
) {
    if let Some(time) = set
        .queue
        .front()
        .and_then(|(name, _)| portrait_instant(name))
    {
        p.real_time = time;
    }
    if set.frames > 0 {
        set.frames -= 1;
        return;
    }
    if !saving.is_empty() {
        return;
    }
    if set.waiting {
        set.queue.pop_front();
        if set.queue.is_empty() {
            p.quit = true;
            return;
        }
        set.select(&mut p);
        set.frames = 12;
        set.waiting = false;
    } else {
        let path = set.dir.join(format!("{}.png", set.queue[0].0));
        let shot = match offscreen {
            Some(target) => Screenshot::image(target.0.clone()),
            None => Screenshot::primary_window(),
        };
        cmd.spawn(shot).observe(save_to_disk(path));
        set.waiting = true;
        set.frames = 4;
    }
}
