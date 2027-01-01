//! Route choices are the physical junction. The archive can be read from
//! the guide on either side of a climb without awarding the effect again.
use super::*;
use egui::pos2;
use first_light::wood::StreetStory;

fn caption(s: &Play, book: &StreetStory, stop: Stop) -> String {
    format!(
        "Window roads    /    {} · {}    /    {} of {}",
        s.data.wood.rank(stop),
        book.title,
        stop.step + 1,
        book.forks.len()
    )
}
/// The pause snapshot and the running fork use the same real-time scale.
/// A final live tick must never read as an elapsed timer.
pub(super) fn turn_clock(s: &Play, left: u32) -> String {
    let secs = f64::from(left) / (s.field_rate() * f64::from(HZ));
    if secs < 0.1 {
        "<0.1 s".to_owned()
    } else {
        format!("{secs:.1} s")
    }
}

/// Show available paths only while the choice is live. A saved crossing
/// remembers the rule and outcome, not its former exits or default path.
fn optional_light(
    t: &Expedition,
    story: TrailStory,
    s: &Play,
    line: &first_light::wood::Fork,
) -> String {
    if let Some(prior) = story.prior
        && matches!(story.call, Signal::Change | Signal::Repeat)
    {
        let paused = s.game.paused;
        let repeat = story.call == Signal::Repeat;
        let auto = t.forest[t.step].branch();
        let mut ways = Vec::new();
        let mut route_heals = false;
        for way in Turn::ALL {
            if story.call.accepts_turn(story.prior, way) && t.possible(way) {
                // A route perk can heal before the optional reward is applied.
                route_heals |= matches!(line.effect(way, story.offers), Boon::Spring | Boon::Tonic);
                let again = if repeat { " again" } else { "" };
                let tag = if paused && way == auto { " (Auto)" } else { "" };
                ways.push(format!("{}{again}{tag}", way.label()));
            }
        }
        if !ways.is_empty() {
            let history = if paused && !repeat {
                format!("Last turn {} · ", prior.label())
            } else {
                String::new()
            };
            let benefit = match story.reward {
                Boon::Tonic => match t.tonic_preview() {
                    Some((_, 0)) if t.party.iter().all(|f| f.hp > 0) => {
                        "0 HP now (party full)".to_owned()
                    }
                    Some((_, 0)) | None => "No survivor needs healing".to_owned(),
                    Some((who, hp)) if !route_heals => format!("{} +{hp} HP now", s.data.name(who)),
                    _ => "Heal up to 18 HP now".to_owned(),
                },
                other => other.short().to_owned(),
            };
            return format!("Optional · {history}Go {} · {benefit}", ways.join(" or "));
        }
    }
    format!(
        "Optional    /    {} for {}",
        story.call.with_history(story.prior),
        story.reward.short()
    )
}

pub(super) fn junction(u: &mut Pad, s: &Play, t: &Expedition, left: u32, span: u32) -> bool {
    let Some(p) = t.path() else { return false };
    let Some((book, line)) = s.data.wood.read(p.stop) else {
        return false;
    };
    let x = 512.;
    let auto = t.forest[t.step].branch();
    let time = turn_clock(s, left);
    let w = (u.right_edge() - u.left() - 30.).min(816.);
    let a = x - w * 0.5;
    let header = rect(a, 153., w, 78.);
    u.grad(header, [alpha(NIGHT, 225); 4], 9.);
    // Before proof is banked the companion reminder takes the first row
    // and Bag moves down. Leave its whole width free on the caption line.
    let mut start = a + 15.;
    if super::exchange::field_bag_y(&s.game, t) + 14. > 160. {
        start = start.max(u.left() + 180. + 12.);
    }
    u.label(
        start,
        171.,
        header.right() - 210. - start,
        &caption(s, book, p.stop),
        GOLD,
    );
    // Dwell must not hide the choosing clock, even when Auto is paused.
    u.help_band = Some(rect(u.right_edge() - 466., 120., 466., 30.));
    let timer = if s.game.paused {
        format!("Paused  ·  Auto {}   {time}", auto.label())
    } else {
        format!("Auto  ·  {}   {time}", auto.label())
    };
    u.text(a + w - 16., 171., 189., &timer, LABEL, 16., MINT, RIGHT);
    u.text(x, 202., w - 26., &line.0, BODY, 22., WHITE, MID);
    u.bar(rect(a + 10., 226., w - 20., 2.), ratio(left, span), MINT);
    let w = (w - 24.) / 3.;
    for (i, way) in Turn::ALL.into_iter().enumerate() {
        let x = a + i as f32 * (w + 12.);
        let top = if i == 1 { 242. } else { 258. };
        let area = rect(x, top, w, 125.);
        let opt = line.by_turn(way);
        let open = t.possible(way);
        let selected = auto == way;
        let hot = u.turn_hit(area, i, open);
        let text = if !open {
            PALE
        } else if hot {
            MINT
        } else if selected {
            GOLD
        } else {
            WHITE
        };
        u.grad(area, [alpha(if hot { NAVY } else { NIGHT }, 234); 4], 7.);
        u.edge(
            area.shrink(2.),
            alpha(text, if selected || hot { 231 } else { 92 }),
            1.1,
        );
        u.turn_key(x + 26., top + 23., i, open, hot);
        if u.controller && open {
            u.pin(Some(pos2(x + w - 23., top + 22.)));
        }
        let direction = if !open {
            "Cliff".into()
        } else if selected {
            format!("{}  /  Auto", way.label())
        } else {
            way.label().to_owned()
        };
        u.label(x + 49., top + 23., w - 90., &direction, text);
        u.rule(x + 13., top + 42., w - 26.);
        if !open {
            u.body(x + 14., top + 74., w - 28., "Path blocked", 18., PALE);
            continue;
        }
        let benefit = line.effect(way, p.offers);
        let (headline, condition) = match benefit {
            Boon::Pursuit => (
                "Pursuit · Party Auto +6 this fight",
                Some("Below half combined enemy HP"),
            ),
            Boon::Opening => (
                "First Auto hit +12 damage",
                Some("Once for the whole party"),
            ),
            Boon::Mercy => (
                "+6 damage per Auto hit",
                Some("Below half the fighter’s own HP"),
            ),
            Boon::Volley => (
                "+5 damage per Auto hit",
                Some("Last living fighter in line"),
            ),
            Boon::Might => (
                "+4 damage per Auto hit",
                Some("First living fighter in line"),
            ),
            _ => (benefit.short(), None),
        };
        let name = if condition.is_some() { 56. } else { 62. };
        let effect = if condition.is_some() { 76. } else { 88. };
        u.body(x + 14., top + name, w - 27., &opt.0, 21., WHITE);
        u.mark(benefit.icon(), x + 23., top + effect, 18., MINT);
        u.body(x + 40., top + effect, w - 52., headline, 17., MINT);
        if let Some(rule) = condition {
            u.small(x + 14., top + 94., w - 28., rule, WHITE);
        }
        let loot = top + if condition.is_some() { 112. } else { 109. };
        if t.has_stop() {
            u.harvest_icons(way, x + 23., loot);
            let inset = if way == Turn::Straight { 56. } else { 40. };
            u.small(x + inset, loot, w - inset - 46., way.harvest(), PALE);
        } else {
            u.small(x + 14., loot, w - 60., "Direct trail", PALE);
        }
    }
    u.grad(rect(a, 393., w * 3. + 24., 42.), [alpha(NIGHT, 214); 4], 6.);
    u.mark(p.reward.icon(), a + 21., 414., 20., GOLD);
    u.body(
        a + 40.,
        414.,
        w * 3. - 220.,
        &optional_light(t, p, s, line),
        17.,
        GOLD,
    );
    u.link(
        a + w * 3. - 152.,
        414.,
        171.,
        "H",
        if s.game.paused {
            "Resume timer"
        } else {
            "Pause to read"
        },
        Action::Do(Cmd::Pause),
    );
    true
}

/// Two earlier climbs with a deliberate, cleared Pursuit choice. A single
/// run, an Auto route or a memory without the original effect never counts.
fn used_pursuit_twice(g: &Game, trip: u64) -> bool {
    let mut prior = g
        .memories
        .iter()
        .filter(|m| m.trip > 0 && m.trip < trip && m.chosen && m.benefit == Some(Boon::Pursuit));
    prior
        .next()
        .is_some_and(|first| prior.any(|m| m.trip != first.trip))
}

fn pursuit_condition(t: &Expedition) -> String {
    format!(
        "Below half combined enemy HP   ·   {} / {}",
        t.foe_hp, t.foe_max
    )
}

// Pause must report the same eligibility as the live card. Auto attacks
// stop during the catch window, even when the HP condition is met.
fn pursuit_effect(t: &Expedition) -> (&'static str, bool) {
    if t.weak_for > 0 {
        ("On hold   ·   Party Auto hits +6", false)
    } else if t.foe_hp * 2 < t.foe_max {
        ("Active   ·   Party Auto hits +6", true)
    } else {
        ("Waiting   ·   Party Auto hits +6", false)
    }
}

pub(super) fn pursuit_details(u: &Pad, t: &Expedition) {
    let (effect, active) = pursuit_effect(t);
    let x = u.right_edge() - 355.;
    u.rule(x, 310., 345.);
    u.label(x, 329., 345., "Details   /   Pursuit", GOLD);
    u.body(x, 353., 345., effect, 18., if active { MINT } else { GOLD });
    u.small(x, 375., 345., &pursuit_condition(t), WHITE);
    u.small(x, 396., 345., "Strike gains no Pursuit bonus.", PALE);
}

/// The fork explains the line rule. After a choice, keep showing who
/// benefits now, including when a fighter at either end falls.
fn active_boon(c: &Data, t: &Expedition, boon: Boon) -> String {
    let mut living = t.party.iter().filter(|f| f.hp > 0);
    let (recipient, bonus) = match boon {
        Boon::Might => (living.next(), 4),
        Boon::Volley => (living.next_back(), 5),
        _ => return boon.short().to_owned(),
    };
    match recipient.map(|f| f.actor) {
        Some(Person::Hero) => format!("Your Auto hits +{bonus}"),
        Some(who) => format!("{}’s Auto hits +{bonus}", c.name(who)),
        None => boon.short().to_owned(),
    }
}

pub(super) fn status(u: &Pad, s: &Play, t: &Expedition) {
    let Some(p) = t.path() else { return };
    if t.fork_left().is_some() || !matches!(t.phase, Phase::Trail { .. } | Phase::Fight) {
        return;
    }
    let Some((_, line)) = s.data.wood.read(p.stop) else {
        return;
    };
    let Some(node) = t.trail.last() else { return };
    let path = line.by_turn(node.turn);
    let x = u.right_edge() - 349.;
    let y = if matches!(t.phase, Phase::Fight) {
        406.
    } else {
        385.
    };
    let benefit = p
        .benefit
        .unwrap_or_else(|| line.effect(node.turn, p.offers));
    let expired = t.light_expired();
    let hue = if p.lit {
        MINT
    } else if expired {
        PALE
    } else {
        GOLD
    };
    let note =
        if p.lit && p.reward == Boon::Tonic && matches!(p.call, Signal::Change | Signal::Repeat) {
            "Extra light earned · Up to 18 HP at the fork".to_owned()
        } else if p.lit {
            format!("Extra light  ·  {}", active_boon(&s.data, t, p.reward))
        } else if expired {
            "Extra light missed  ·  Path stays active".to_string()
        } else {
            format!(
                "{}   /   {}",
                p.call.with_history(p.prior),
                p.reward.short()
            )
        };
    if benefit == Boon::Pursuit && t.phase == Phase::Fight {
        let (effect, active) = pursuit_effect(t);
        let compact = active && used_pursuit_twice(&s.game, t.id);
        let height = if compact { 65. } else { 85. };
        let top = y + 31. - height;
        let tint = if active { MINT } else { GOLD };
        u.grad(rect(x, top, 349., height), [alpha(NIGHT, 220); 4], 6.);
        u.mark("sword", x + 17., top + 14., 17., tint);
        u.label(x + 32., top + 14., 218., &path.0, PALE);
        u.right(x + 338., top + 14., 88., "Pursuit", tint);
        u.body(x + 13., top + 34., 327., effect, 17., tint);
        if !compact {
            u.small(x + 13., top + 54., 327., &pursuit_condition(t), WHITE);
        }
        u.small(x + 13., y + 18., 327., &note, hue);
        return;
    }
    u.grad(rect(x, y - 18., 349., 49.), [alpha(NIGHT, 197); 4], 6.);
    u.mark(benefit.icon(), x + 16., y - 3., 17., PALE);
    u.body(
        x + 31.,
        y - 3.,
        309.,
        &format!("{} · {}", path.0, active_boon(&s.data, t, benefit)),
        16.,
        WHITE,
    );
    u.small(x + 13., y + 17., 327., &note, hue)
}

pub(super) fn outcome(u: &Pad, s: &Play, t: &Expedition) {
    let Some(p) = t.path() else { return };
    let Some((book, fork)) = s.data.wood.read(p.stop) else {
        return;
    };
    let node = t.trail.last().unwrap();
    let x = u.left();
    let w = 425_f32.min(u.right_edge() - x - 456.);
    let y = 299.;
    let choice = fork.by_turn(node.turn);
    u.across(
        rect(x - 9., y, w + 18., 145.),
        alpha(NIGHT, 241),
        alpha(NAVY, 219),
    );
    u.label(x + 8., y + 18., w - 16., &caption(s, book, p.stop), GOLD);
    souvenir(u, p.stop, x + 4., y + 33., 86.);
    u.body(
        x + 101.,
        y + 43.,
        w - 110.,
        &format!(
            "{}    ·    {}",
            if node.chosen { "You" } else { "Auto" },
            choice.0
        ),
        20.,
        WHITE,
    );
    u.paragraph(
        rect(x + 101., y + 59., w - 110., 56.),
        &choice.2,
        17.,
        if book.last(p.stop) { MINT } else { WHITE },
        true,
    );
    let target = if s.game.rescue_due && t.wins == 1 {
        "Two lives saved   ·   Meet the travellers by the pond".to_string()
    } else if p.lit && p.reward == Boon::Tonic {
        "Extra light earned    /    Field guide → Window roads".to_owned()
    } else if p.lit {
        format!(
            "Earned {}    /    Field guide → Window roads",
            p.reward.short()
        )
    } else {
        "Saved in Field guide → Window roads".to_string()
    };
    u.small(
        x + 8.,
        y + 130.,
        w - 16.,
        &target,
        if p.lit { MINT } else { PALE },
    );
}

fn souvenir(u: &Pad, stop: Stop, x: f32, y: f32, size: f32) {
    let plate = crate::presentation::plate::keepsake(u.ctx, stop);
    u.painter.image(
        plate.id(),
        u.area(rect(x, y, size, size)),
        rect(0., 0., 1., 1.),
        Ink::WHITE,
    );
}

/// Only cleared crossings have a saved result. Use the same spark and
/// empty lamp in the grid and its key, independent of focus and selection.
fn light_mark(u: &Pad, x: f32, y: f32, earned: bool) {
    if earned {
        u.line(x, y - 9., x, y + 9., MINT, 1.8);
        u.line(x - 7.5, y, x + 7.5, y, MINT, 1.8);
        u.gem(x, y, 5.7, MINT);
    } else {
        u.ring(x, y, 6.5, 1.8, GOLD);
        u.line(x - 3., y, x + 3., y, GOLD, 1.8);
    }
}

pub(super) fn guide(u: &mut Pad, s: &Play) {
    let g = &s.game;
    let c = &s.data;
    u.cover();
    u.heading("map", "Field guide    /    Lantern Wood", "Window roads");
    u.close();
    let right = u.right_edge();
    let x = u.left();
    let n = g.memories.len();
    let Some(latest) = g
        .next_memory(c)
        .or_else(|| g.memories.last().map(|m| m.stop))
    else {
        return;
    };
    let pages = c.wood.rank(latest);
    let page = s.page.min(pages - 1);
    let Some(b) = c.wood.0.get(page) else { return };
    let base: usize = c.wood.0[..page].iter().map(|v| v.forks.len()).sum();
    let count = b.forks.len();
    let seen = n.saturating_sub(base).min(count);
    let sel = s.selected.min(seen).min(count - 1);
    let w = 315. + u.extra() * 0.39;
    let split = x + w + 29.;
    souvenir(
        u,
        Stop {
            street: b.street,
            step: sel as u8,
        },
        x,
        108.,
        65.,
    );
    u.label(
        x + 74.,
        123.,
        w - 74.,
        &format!("Road {}    /    {} cleared", page + 1, seen),
        GOLD,
    );
    u.title(x + 74., 157., w - 74., &b.title, 28.);
    u.prose(rect(x, 181., w, 69.), &b.intro, 19., WHITE);
    // Twelve entries in the current collection, enough room to retain a
    // focus socket on each tile at 16:9 and at the compact safe width.
    let cell = (w - 12.) / 3.;
    for i in 0..count {
        let a = x + (i % 3) as f32 * (cell + 6.);
        let y = 255. + (i / 3) as f32 * 54.;
        let r = rect(a, y, cell, 48.);
        let visit = g.memories.get(base + i);
        let enabled = i <= seen;
        let hot = enabled && u.hit(r, digit(i), Action::Select(i));
        let fg = if hot {
            MINT
        } else if sel == i {
            GOLD
        } else {
            PALE
        };
        u.grad(
            r,
            [alpha(
                if sel == i { NAVY } else { NIGHT },
                if enabled { 221 } else { 93 },
            ); 4],
            6.,
        );
        u.edge(
            r.shrink(1.),
            alpha(fg, if hot || sel == i { 247 } else { 52 }),
            1.,
        );
        if enabled {
            u.prompt(system::Prompt::Caption);
            let room = u.reserve(r);
            u.body(
                a + 9.,
                y + 24.,
                cell - 29. - room,
                &format!("{:02}", i + 1),
                18.,
                fg,
            );
            if let Some(m) = visit {
                light_mark(u, a + cell - room - 17., y + 24., m.lit);
            }
        } else {
            u.body(a + 14., y + 24., cell - 19., "?", 18., alpha(PALE, 130));
        }
    }
    u.label(x, 489., 98., "Extra light", PALE);
    for (dx, earned, label) in [(117., true, "Earned"), (222., false, "Missed")] {
        light_mark(u, x + dx, 489., earned);
        u.body(x + dx + 16., 489., 74., label, 17., WHITE);
    }
    u.body(x, 521., w, &format!("{n} crossings remembered"), 19., GOLD);
    u.page_keys(page, pages, x, 583.);
    let width = right - split;
    let fork = &b.forks[sel];
    let m = g.memories.get(base + sel);
    let current = g
        .expedition
        .as_ref()
        .and_then(|t| t.trail.last())
        .filter(|n| {
            n.story
                .is_some_and(|p| p.stop.street == b.street && p.stop.step as usize == sel)
        });
    let heading = m.map_or_else(
        || {
            if let Some(v) = current.filter(|t| t.committed) {
                format!(
                    "{} chose {}",
                    if v.chosen { "You" } else { "Auto" },
                    v.turn.label()
                )
            } else {
                "Ahead    /    Pick a path or leave it to Auto".into()
            }
        },
        |v| {
            format!(
                "Climb {}    /    Floor {}    /    {} chose {}",
                v.trip,
                v.floor,
                if v.chosen { "You" } else { "Auto" },
                v.way.label()
            )
        },
    );
    // The controller may be on a different tile. Name the entry that
    // actually supplied the story and its earned or missed light.
    u.label(
        split,
        123.,
        width,
        &format!("Crossing {:02}    /    {heading}", sel + 1),
        MINT,
    );
    u.paragraph(rect(split, 140., width, 65.), &fork.0, 23., WHITE, true);
    for (i, way) in Turn::ALL.into_iter().enumerate() {
        let opt = fork.by_turn(way);
        let y = 215. + i as f32 * 68.;
        let selected = m.is_some_and(|v| v.way == way)
            || current.is_some_and(|t| t.committed && t.turn == way);
        let shown = fork.effect(
            way,
            m.and_then(|v| v.offers)
                .or_else(|| current.and_then(|v| v.story?.offers)),
        );
        let benefit = if selected {
            m.and_then(|v| v.benefit)
                .or_else(|| current.and_then(|v| v.story?.benefit))
                .unwrap_or(shown)
        } else {
            shown
        };
        let ink = if selected { MINT } else { GOLD };
        u.across(
            rect(split, y, width, 63.),
            alpha(NAVY, 231),
            alpha(NIGHT, 165),
        );
        if selected {
            u.flat(rect(split, y, 2.5, 63.), MINT);
        }
        u.mark(benefit.icon(), split + 22., y + 27., 22., ink);
        u.label(split + 46., y + 18., 90., way.label(), ink);
        u.body(split + 138., y + 18., width - 146., &opt.0, 19., WHITE);
        u.body(
            split + 46.,
            y + 43.,
            width - 53.,
            benefit.detail(),
            16.5,
            PALE,
        );
    }
    let (call, reward) = current
        .and_then(|t| t.story)
        .map(|a| (a.call, a.reward))
        .or_else(|| m.and_then(|v| v.rule))
        .unwrap_or_else(|| b.rule_at(sel));
    let prior = if let Some(story) = current.and_then(|node| node.story) {
        story.prior
    } else {
        (base + sel)
            .checked_sub(1)
            .and_then(|i| g.memories.get(i))
            .map(|m| m.way)
    };
    let lit = m.is_some_and(|v| v.lit) || current.and_then(|v| v.story).is_some_and(|v| v.lit);
    let missed = m.is_some()
        || (current.is_some() && g.expedition.as_ref().is_some_and(|t| t.light_expired()));
    let state = if lit {
        "Earned"
    } else if missed {
        "Missed"
    } else {
        "Optional"
    };
    let requirement = match (call, prior) {
        (Signal::Change, Some(last)) => format!(
            "Last cleared path {} · You or Auto must change direction",
            last.label()
        ),
        (Signal::Repeat, Some(last)) => format!(
            "Last cleared path {} · You or Auto must repeat it",
            last.label()
        ),
        _ => call.with_history(prior),
    };
    u.rule(split, 432., width);
    u.label(
        split,
        454.,
        width,
        &format!("Extra light    /    {state}    /    {requirement}"),
        GOLD,
    );
    u.body(
        split,
        479.,
        width,
        if reward == Boon::Tonic && matches!(call, Signal::Change | Signal::Repeat) {
            "At the fork, restore up to 18 HP to the survivor missing the most HP."
        } else {
            reward.detail()
        },
        17.,
        if !lit && missed { PALE } else { MINT },
    );
    if let Some(history) = m {
        u.prose(
            rect(split, 503., width, 56.),
            &fork.by_turn(history.way).2,
            18.,
            WHITE,
        );
    } else {
        u.prose(rect(split,507.,width,53.),"Each choice lasts for this fight. Clear it to keep your place. Falling before a clear lets you try that crossing again.",17.,PALE);
    }
    u.link(
        right - 223.,
        582.,
        220.,
        "Q",
        "Return to field guide",
        Action::Back,
    );
}
