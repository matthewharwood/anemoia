use super::*;
use Action::{Do, Go};
use Panel::*;

pub fn tower(u: &mut Pad, s: &Play) {
    let g = &s.game;
    let c = &s.data;
    u.shade(162);
    let end = u.right_edge();
    let count = if g.has("sun_seen") || g.built(Project::Stall) || g.has("sluice") {
        Route::ALL.len()
    } else if g.built(Project::Glassworks) {
        3
    } else if g.proof_of_path || s.selected == 1 {
        2
    } else {
        1
    };
    let choice = s.selected.min(count - 1);
    let id = Route::ALL[choice];
    let left = super::survey::arrival(u, s, id);
    let menu = 260. + u.extra() * 0.46;
    let chart = left + menu + 19.;
    u.label(left, 30., end - left - 341., "Lantern stair", GOLD);
    u.title(left, 62., end - left - 341., "Choose an expedition", 35.);
    u.rule(left, 96., end - left);
    u.close();
    for (i, &id) in Route::ALL.iter().take(count).enumerate() {
        let route = &c.road.routes[&id];
        let (status, status_tone) = if g.route_open(c, id).is_err() {
            ("CLOSED", ROSE)
        } else if g.has(&route.clear) {
            ("VISITED", GOLD)
        } else {
            ("OPEN", MINT)
        };
        let detail = format!(
            "{} / {} {}",
            if id == Route::FirstLight {
                "Endless wood"
            } else {
                &route.waves.last().unwrap().name
            },
            route.waves.len(),
            if id == Route::FirstLight {
                "fights per floor"
            } else if route.waves.len() == 1 {
                "stop"
            } else {
                "stops"
            }
        );
        // A route's condition and illustration share its title line.
        // Give the entire second line to the destination and count.
        let r = rect(left, 134. + i as f32 * 60., menu, 55.);
        let hot = u.hit(r, digit(i), Action::Select(i));
        let chosen = i == choice;
        u.row_back(r, chosen, hot);
        let end = r.right() - u.reserve(r) - 7.;
        u.preview_cue(r);
        let top = r.top() + 15.;
        u.mark(
            ["gate", "time", "moth", "feather", "bell"][i],
            left + 18.,
            top,
            18.,
            GOLD,
        );
        u.body(
            left + 34.,
            top,
            end - left - 90.,
            &route.title,
            19.,
            if hot || chosen { GOLD } else { WHITE },
        );
        u.right(end, top, 50., status, status_tone);
        u.small(left + 10., r.top() + 39., end - left - 10., &detail, PALE);
    }

    let trail = &c.road.routes[&id];
    let open = g.route_open(c, id);
    u.preview_heading(left, 114., menu, "routes", (count > 1).then_some(""));
    u.link(end - 217., 47., 120., "M", "Entry", Go(Survey(id, None)));
    u.tip(
        "Entry",
        "See the starting lantern. All forest climbs begin on floor 1.",
    );
    if let Some(prev) = g
        .receipts
        .iter()
        .find(|r| r.route == id && !r.trail.is_empty())
    {
        u.link(
            end - 382.,
            47.,
            162.,
            "L",
            "Last journey",
            Go(Survey(id, Some(prev.id))),
        );
    }
    let auto = id == Route::FirstLight;
    u.label(chart, 114., end - chart, &trail.title, GOLD);
    if let Err(reason) = &open {
        u.flat(rect(chart, 134., end - chart, 304.), alpha(NAVY, 188));
        u.seal("locked", chart + 54., 219., 54.);
        u.title(chart + 94., 220., end - chart - 113., &trail.title, 35.);
        u.prose(
            rect(chart + 32., 275., end - chart - 66., 124.),
            reason,
            22.,
            GOLD,
        );
    } else {
        super::survey::first_step(u, s, id, rect(chart, 134., end - chart, 306.));
    }
    if count < 4 {
        let top = 149. + 60. * count as f32;
        u.rule(left, top, menu);
        u.label(left, top + 23., menu, "Aim of this climb", GOLD);
        let objective = if auto && g.rescue_due {
            "Two travellers are trapped. Win the first fight to free them. They’ll meet you at the house when you return."
        } else if auto && !g.built(Project::Home) {
            "Bring back wood and stone. They’ll give the house by the pond real walls."
        } else if auto && g.first_companion.is_some() && !g.proof_of_path {
            "Reach The last lantern, fight 3 on floor 1, with your first companion."
        } else {
            &trail.detail
        };
        u.prose(
            rect(left, top + 41., menu, 433. - top - 41.),
            objective,
            18.8,
            WHITE,
        );
    }
    u.rule(left, 453., end - left);
    let x = end - 326.;
    let width = x - left - 36.;
    let names = g
        .group
        .iter()
        .map(|p| c.name(*p))
        .collect::<Vec<_>>()
        .join("   ·   ");
    u.mark("crest", left + 10., 481., 18., GOLD);
    u.body(left + 29., 481., width - 7., &names, 20.5, WHITE);
    let stakes = if auto {
        "Auto gathers and fights. Retreat keeps every find and catch. On a fall, keep half of each stack, rounded down. Each catch has a 50% chance to escape."
    } else {
        "Auto fights and picks a reward. Retreat keeps everything. At the end, keep half of each stack, rounded down. Only a fall risks catches, each with a 50% chance to escape."
    };
    u.prose(rect(left, 500., width + 9., 73.), stakes, 17.8, PALE);
    if g.people.values().any(|r| r.joined) || g.built(Project::Glassworks) {
        u.link(left, 602., 116., "P", "Party", Go(Crew));
    }
    u.link(left + 122., 602., 119., "J", "Guide", Go(Journal));
    u.link(
        left + 247.,
        602.,
        129.,
        "V",
        &format!("Speed   ×{}", s.rate),
        Action::Faster,
    );
    if open.is_ok() {
        u.cmd(
            x,
            493.,
            313.,
            "E",
            &format!(
                "Enter {}{}",
                trail.title,
                if s.repeat { "  ·  Repeat" } else { "" }
            ),
            true,
            Do(if id == Route::FirstLight {
                Cmd::Delve(s.repeat)
            } else {
                Cmd::Depart(id, s.repeat)
            }),
        );
        u.cmd(
            x,
            548.,
            313.,
            "B",
            &format!("Repeat after return   /   {}", tick(s.repeat)),
            false,
            Action::ToggleRepeat,
        );
    } else {
        let (label, panel) = if g.here() != c.home() {
            ("Find the stair", Chart)
        } else {
            match id {
                Route::Orrery => ("Build the glassworks", Projects),
                Route::Gutter if g.has("sun_seen") => ("Build the stall", Projects),
                _ => ("Review the city map", Chart),
            }
        };
        if panel == Projects {
            let needed = if id == Route::Gutter {
                Project::Stall
            } else {
                Project::Glassworks
            };
            let i = s.sites().iter().position(|&p| p == needed).unwrap_or(0);
            u.primary(554., "E", label, Action::OpenAt(panel, i));
        } else {
            u.primary(554., "E", label, Go(panel));
        }
    }
}

pub use super::battlefield::fight;
pub(super) fn offer(u: &mut Pad, s: &Play, remaining: u32) {
    let c = &s.data;
    u.cover();
    let held = s.game.paused;
    super::battlefield::retreat(u, 573., 38.);
    u.head(
        "bag",
        if held {
            "Field loot    /    Paused"
        } else {
            "Field loot    /    Choose one"
        },
        "Choose a find",
    );
    u.label(
        829.,
        42.,
        146.,
        &format!(
            "{}   /   {} s",
            if held { "Paused" } else { "Auto" },
            s.climb_seconds(remaining)
        ),
        MINT,
    );
    u.bar(
        rect(828., 60., 147., 3.),
        ratio(remaining, c.road.offer_time * HZ),
        MINT,
    );
    let tip = s.selected.min(2);
    for (i, key) in c.road.offers.iter().enumerate() {
        let item = &c.rules.items[key];
        let tag = match item.slot {
            Some(Slot::Coat) => "Coat    /    Blocks damage",
            Some(Slot::Tool) => "Tool    /    Adds attack",
            Some(slot) => slot.label(),
            None => "Material    /    For crafting",
        };
        u.card(
            rect(46. + i as f32 * 317., 151., 298., 313.),
            i,
            tag,
            item_art(key),
            &item.icon,
            &item.name,
            &item.use_text,
            &format!("×  {}", c.road.offer_count),
            i == tip,
            if held {
                Action::Read
            } else {
                Do(Cmd::Choose(i))
            },
        );
    }
    if held {
        u.hint(
            519.,
            "time",
            "Reading the rewards",
            "Your choice and timer will wait.",
        );
        u.primary(511., "Space", "Resume to choose", Do(Cmd::Pause));
        return;
    }
    u.hint(
        519.,
        "time",
        &format!("Auto picks at random in {} s", s.climb_seconds(remaining)),
        "Take one stack. The other two stay behind.",
    );
    u.link(47., 598., 153., "Space", "Pause", Do(Cmd::Pause));

    u.primary(
        505.,
        "E",
        &format!(
            "Take {}",
            c.rules.items[&c.road.offers[tip]].name.to_lowercase()
        ),
        Do(Cmd::Choose(tip)),
    );
    u.alt(555., "Q", "Let Auto pick", Do(Cmd::LetAuto));
}

pub fn result_name(r: Reason) -> &'static str {
    match r {
        Reason::Passage => "Ascent complete",
        Reason::Defeat => "Defeated",
        Reason::Retreat => "Manual retreat",
    }
}
pub fn practice(u: &mut Pad, s: &Play, p: &Practice) {
    let g = &s.game;
    let c = &s.data;
    let job = &c.rules.classes[&p.class];
    let can = p.next <= 2 * HZ;
    u.shade(20);
    if let Some(target) = u.anchors.get(&None) {
        let x = target.x;
        let y = target.y;
        let r = 59. + ratio(p.next, c.rules.beat_seconds * HZ) * 63.;
        let highlight = if can { GOLD } else { alpha(MINT, 185) };
        u.ring(x, y, 80., 0.8, alpha(GOLD, 172));
        u.ring(x, y, r, 2.1, highlight);
        for i in 0..8 {
            let (a, b) = (i as f32 * std::f32::consts::FRAC_PI_4).sin_cos();
            u.gem(x + a * r, y + b * r, 3.3, highlight);
        }
    }
    u.scene_title(&job.icon, "Hero   /   Practice", c.role_name(p.class));
    let n = g.proficiency[&p.class];
    let m = c.rules.study_beats;
    u.label(744., 41., 223., "Class proficiency", GOLD);
    u.right(964., 43., 63., &format!("{n} / {m}"), MINT);
    u.bar(rect(746., 62., 218., 6.4), ratio(n, m), MINT);
    u.label(
        46.,
        459.,
        418.,
        &format!("Auto    /    {}", job.opponent),
        GOLD,
    );
    u.title(
        45.,
        492.,
        473.,
        if can {
            "Counter now"
        } else {
            "Follow the bell"
        },
        35.,
    );
    u.rule(46., 520., 471.);
    u.prose(rect(46., 539., 469., 69.), &job.lesson, 18., WHITE);
    u.label(
        634.,
        451.,
        291.,
        &format!("Next exchange    /    {}", seconds(p.next)),
        GOLD,
    );
    u.bar(
        rect(633., 471., 325., 5.),
        1. - ratio(p.next, c.rules.beat_seconds * HZ),
        if can { GOLD } else { MINT },
    );
    if can {
        u.primary(504., "E", "Counter   /   +2", Do(Cmd::Counter));
    } else {
        u.body(
            642.,
            522.,
            323.,
            "Auto adds one. Counter for two.",
            18.,
            WHITE,
        );
    }
    u.alt(554., "Q", "Step out of practice", Do(Cmd::StopStudy));
}
