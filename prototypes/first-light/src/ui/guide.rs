//! The journal, route, creature records and expeditions are peers.
//! An address is descriptive. Travel always resolves a real exit on the card.
use super::*;
use Action::Go;
use Panel::*;
use first_light::content::Creature;

const MOVE_START: f32 = 374.;

/// Teach movement without replacing the page shortcut, section triggers or
/// return destination. This space stays clear of the map toggle and the clock.
pub(super) fn navigation(u: &Pad) {
    let y = 63.;
    if u.controller {
        u.text(471., y, 57., "D-pad", SANS, 14., GOLD, RIGHT);
        u.small(480., y, 43., "Move", WHITE);
        if u.pointer
            .is_some_and(|p| u.targets.iter().any(|(area, _, _)| area.contains(p)))
        {
            super::pointer::badge(u, egui::pos2(550., y), "A", false);
            u.small(569., y, 55., "Choose", WHITE);
        }
    } else {
        let cap = |key, x, text| {
            let w = u.keycap(key, x, y, false);
            u.small(x + w + 5., y, 84., text, WHITE);
        };
        cap("Arrows", MOVE_START, "Move");
        // Until focus has an owner, teach how to acquire it before choosing.
        cap(
            "Tab",
            471.,
            if u.focus.is_some() {
                "Next item"
            } else {
                "Start here"
            },
        );
        if u.focus.is_some_and(|i| i < u.targets.len()) {
            cap("Enter", 577., "Choose");
        }
    }
}

/// Start in this page's content. Keep the existing traversal order once
/// the player has chosen a focus and let an explicit return always win.
pub(super) fn entry(panel: &Panel, u: &Pad) -> Option<usize> {
    let keys: &[&str] = match panel {
        Journal => &["L", "P", "X", "Z", "M"],
        Chart => &["1", "T", "J"],
        Bestiary | Chronicles => &["1", "E", "J"],
        _ => return None,
    };
    if *panel == Journal
        && let Some(i) = u
            .targets
            .iter()
            .position(|(_, _, a)| matches!(a, Go(Trace(..))))
    {
        return Some(i);
    }
    keys.iter()
        .find_map(|k| u.targets.iter().position(|(_, key, _)| key == k))
}

pub(super) fn tabs(u: &mut Pad, s: &Play, title: &str, icon: &str) {
    u.cover();
    let g = &s.game;
    let a = u.left();
    let end = u.right_edge();
    let w = (end - a) / 4.;
    let tag = if g.expedition.is_some() || g.practice.is_some() {
        "Field guide    /    Expedition on hold"
    } else if g.again.is_some() {
        "Field guide    /    Repeat on hold"
    } else if g.reading {
        "Field guide    /    Expedition report"
    } else {
        "Field guide    /    Lantern Ward"
    };
    u.heading_before(icon, tag, title, MOVE_START);
    u.close();
    // Map and Expeditions own this space for their local controls. A hidden
    // tab must never win a click meant for Battle log or the tower toggle.
    if s.panel == Journal && (!g.memories.is_empty() || g.next_memory(&s.data).is_some()) {
        u.link(end - 302., 47., 198., "W", "Window roads", Go(WindowRoads));
    }
    for (i, (panel, cap, name, symbol)) in [
        (Journal, "J", "Journal", "book"),
        (
            Chart,
            "M",
            if g.expedition.is_some() {
                "Route map"
            } else {
                "City map"
            },
            "map",
        ),
        (Bestiary, "B", "Bestiary", "moth"),
        (Chronicles, "H", "Expeditions", "bag"),
    ]
    .into_iter()
    .enumerate()
    {
        let x = a + i as f32 * w;
        let current = s.panel == panel;
        let r = rect(x, 104., w - 4., 40.);
        let hot = !current && u.hit(r, cap, Go(panel));
        if !current && u.controller {
            u.pin(Some(egui::pos2(r.right() - 24., 124.)));
        }
        let tone = if current {
            GOLD
        } else if hot {
            MINT
        } else {
            WHITE
        };
        u.across(
            r,
            alpha(
                if current { GOLD } else { NAVY },
                if current { 56 } else { 210 },
            ),
            alpha(NAVY, 127),
        );
        u.mark(symbol, x + 22., 124., 20., tone);
        if current && u.controller {
            u.tabs_hint(r.right() - 77., 124., "");
        }
        u.text(
            x + 41.,
            124.,
            w - if current && u.controller { 130. } else { 94. },
            name,
            u.lib.face(COMMAND, BODY),
            if u.lib.studio_faces { 20. } else { 21. },
            tone,
            LEFT,
        );
        if !current && !u.controller {
            u.keycap(cap, x + w - 44., 124., hot);
        }
        if current || hot {
            u.flat(rect(x, 142., w - 4., 2.), tone);
            u.gem(r.center().x, 143., 3.6, tone);
        }
    }
}
pub(super) fn close_line(u: &mut Pad, s: &Play) {
    let label = if let Some(t) = &s.game.expedition {
        if !s.game.paused {
            "Resume expedition"
        } else if t.phase == first_light::Phase::Fight {
            "Back to paused battle"
        } else if matches!(t.phase, first_light::Phase::Crossing { .. }) {
            "Back to held report"
        } else {
            "Back to paused expedition"
        }
    } else if s.game.reading {
        "Back to report"
    } else {
        "Close field guide"
    };
    u.cmd(
        u.right_edge() - 295.,
        567.,
        285.,
        "Q",
        label,
        false,
        Action::Back,
    );
}
mod journal;
pub use journal::journal;

fn known(g: &Game, key: &str) -> bool {
    g.seen.get(key).is_some_and(|&count| count > 0) || g.captures.values().any(|a| a.species == key)
}
fn stats(d: &Creature) -> [(&'static str, &'static str, String); 6] {
    [
        ("heart", "Base HP", d.hp.to_string()),
        ("sword", "Attack", d.attack.to_string()),
        (
            "time",
            "Time per strike",
            format!("{:.2} s", d.interval as f32 / HZ as f32),
        ),
        (
            "cross",
            "Pattern",
            if !d.beats.is_empty() {
                format!("{} beats", d.beats.len())
            } else if d.trick == Trick::RollCall {
                "Roll call".into()
            } else {
                d.trick.key().into()
            },
        ),
        (
            "net",
            "Possible powers",
            d.powers
                .iter()
                .map(|v| v.key())
                .collect::<Vec<_>>()
                .join(" / "),
        ),
        ("crest", "Party bonus", "+2 per strike".into()),
    ]
}
pub fn bestiary(u: &mut Pad, s: &Play) {
    let (c, g) = (&s.data, &s.game);
    tabs(u, s, "The bestiary", "moth");
    let mut list = c.road.species.iter().collect::<Vec<_>>();
    // A queued opponent is not a discovery. Only actual combat can
    // promote an unrecorded creature to the front of the guide.
    let current = g
        .expedition
        .as_ref()
        .filter(|t| t.phase == Phase::Fight)
        .map(|t| t.foe_key(c));
    list.sort_by_key(|(k, d)| (current != Some(k.as_str()), !known(g, k), d.name.as_str()));
    let page = s.page.min(list.len().saturating_sub(1) / 6);
    let shown = list.chunks(6).nth(page).unwrap();
    let pick = s.selected.min(shown.len() - 1);
    let a = u.left();
    let end = u.right_edge();
    let left = 284. + u.extra() * 0.60;
    let width = 294. + u.extra() * 0.55;
    let right = end - width;
    let mid = a + left + 24.;
    let span = right - 24. - mid;
    u.label(a, 172., left, "Creatures    /    Mastery", GOLD);
    for (i, (key, d)) in shown.iter().enumerate() {
        let n = g.seen.get(*key).copied().unwrap_or(0);
        let selected = i == pick;
        let found = known(g, key) || current == Some(key.as_str());
        let r = rect(a, 193. + i as f32 * 57., left, 53.);
        let over = u.hit(r, digit(i), Action::Select(i));
        let caption = if !found {
            "Undiscovered".into()
        } else if current == Some(key.as_str()) {
            "In this fight".into()
        } else {
            clears(n)
        };
        u.entry(
            r,
            if found { &d.avatar } else { "locked" },
            if found { &d.name } else { "????" },
            &caption,
            &format!("{} / 6", n.min(6)),
            selected,
            over,
        );
    }
    u.page_keys(page, list.len().div_ceil(6), a, 583.);
    let (k, d) = shown[pick];
    let n = g.seen.get(k).copied().unwrap_or(0).min(6);
    let found = known(g, k) || current == Some(k.as_str());
    let name = if found { &d.name } else { "Unknown creature" };
    let r = rect(mid, 164., span, 316.);
    u.flat(r, alpha(NAVY, 180));
    let x = r.center().x;
    let y = r.center().y - 15.;
    let size = span.min(308.);
    let time = if s.proof { 1. } else { s.real_time };
    let tone = if found {
        let [r, g, b] = c.look.forms[k].accent;
        Ink::from_rgb(r, g, b)
    } else {
        PALE
    };
    // One specimen, lit in the colours of this variant. Stacking its
    // painted relative underneath would make the anatomy hard to read.
    u.vertical(r, alpha(NAVY, 236), NIGHT);
    if found {
        for i in 0..20 {
            u.dot(x, y, size * (0.455 - i as f32 * 0.014), alpha(tone, 5));
        }
        for i in 0..31 {
            let a = i as f32 * 2.399 + time * 0.037;
            let dist = size * (0.20 + (i % 9) as f32 * 0.032);
            let v = (i as f32 * 21. + time).sin();
            u.gem(
                x + a.cos() * dist,
                y + a.sin() * dist,
                1.35 + 0.68 * v,
                alpha(tone, 128),
            );
        }
    }
    for radius in [size * 0.404, size * 0.421] {
        u.ring(x, y, radius, 0.83, alpha(tone, 134));
    }
    for i in 0..36 {
        let (dy, dx) = (std::f32::consts::TAU * i as f32 / 36. + time * 0.029).sin_cos();
        u.gem(
            x + dx * size * 0.423,
            y + dy * size * 0.423,
            if i % 3 == 0 { 2.7 } else { 1.2 },
            alpha(tone, 174),
        );
    }
    let plate = size * 0.765;
    if found {
        let tex = crate::presentation::plate::image(u.ctx, s, k, None);
        let y = y + 3. * (time * 1.56).sin();
        u.painter.image(
            tex.id(),
            u.area(rect(x - plate / 2., y - plate / 2., plate, plate)),
            rect(0., 0., 1., 1.),
            Ink::WHITE,
        );
    } else {
        u.text(x, y, span, "?", TITLE, 104., alpha(PALE, 115), MID);
    }
    u.vertical(rect(mid, 395., span, 85.), CLEAR, NIGHT);
    u.edge(r, alpha(GOLD, 137), 1.);
    u.text(x, 457., span - 20., name, TITLE, 26., WHITE, MID);
    u.text(
        x,
        505.,
        span,
        &format!("MASTERY   ·   {n} / 6"),
        LABEL,
        16.,
        if n == 6 { MINT } else { GOLD },
        MID,
    );
    for i in 0..6 {
        let px = mid + span * (i as f32 + 0.5) / 6.;
        let col = if n > i { MINT } else { alpha(PALE, 80) };
        u.line(
            px - span / 12. + 2.,
            531.,
            px + span / 12. - 2.,
            531.,
            col,
            2.,
        );
        u.gem(px, 531., 6.2, NIGHT);
        u.gem(px, 531., 4.7, col);
    }
    u.label(
        right,
        172.,
        width,
        "At base strength    /    Before floor scaling",
        GOLD,
    );
    let fields = stats(d);
    for (i, (icon, tag, value)) in fields.iter().enumerate() {
        let y = 193. + 41. * i as f32;
        let show = i < n as usize;
        u.across(
            rect(right, y, width, 38.),
            alpha(NAVY, 216),
            alpha(NAVY, 123),
        );
        u.mark(
            icon,
            right + 19.,
            y + 19.,
            17.,
            if show { GOLD } else { PALE },
        );
        u.text(
            right + 38.,
            y + 19.,
            width * 0.45 - 12.,
            tag,
            BODY,
            17.,
            WHITE,
            LEFT,
        );
        u.text(
            end - 10.,
            y + 19.,
            width * 0.49 - 21.,
            if show { value } else { "?" },
            LABEL,
            16.,
            if show { MINT } else { GOLD },
            RIGHT,
        );
    }
    let next = if n == 6 {
        "Mastered   /   Bonus active".into()
    } else {
        format!("Next clear reveals {}", fields[n as usize].1.to_lowercase())
    };
    u.label(right, 460., width, &next, if n == 6 { MINT } else { GOLD });
    let hint = if n >= 4 {
        &d.hint
    } else {
        "Catch or defeat a creature to reveal one entry. Learn its pattern on the fourth clear and earn a party bonus at six."
    };
    u.prose(rect(right, 479., width, 81.), hint, 17.1, PALE);
    close_line(u, s);
}
fn route_map(u: &mut Pad, s: &Play, t: &Expedition, x: f32, side: f32) {
    let c = &s.data;
    let w = side - x - 35.;
    let end = u.right_edge();
    let floor = if t.depth() > 0 {
        format!("Floor {}    /    ", t.depth())
    } else {
        String::new()
    };
    let seen = matches!(
        t.phase,
        Phase::Crossing { .. } | Phase::Wax { .. } | Phase::Offer { .. }
    );
    let completed = t.step + usize::from(seen);
    u.label(
        x,
        172.,
        w,
        &format!(
            "{}    /    {floor}{} clear",
            c.road.routes[&t.route].title, completed
        ),
        GOLD,
    );
    let full = rect(x, 191., w, 351.);
    u.flat(full, alpha(NAVY, 171));
    u.edge(full, alpha(GOLD, 100), 1.);
    let n = t.stages(c);
    let dy = 277. / n as f32;
    let mut tail = egui::pos2(x + w * 0.5, 219.);
    u.text(tail.x, 211., 189., "ENTRY", LABEL, 14., GOLD, MID);
    for j in 0..n {
        let leg = t.forest.get(j);
        let marker = if let Some(l) = leg {
            if l.left { -1. } else { 1. }
        } else {
            0.
        };
        let at = egui::pos2(x + w * (0.5 + marker * 0.165), 219. + dy * (j + 1) as f32);
        let col = if j == t.step {
            GOLD
        } else if j < completed {
            MINT
        } else {
            PALE
        };
        let h = (dy - 13.).min(60.);
        let r = rect(at.x - 136., at.y - h * 0.5, 272., h);
        let begin = egui::pos2(tail.x, if j == 0 { 221. } else { tail.y + h * 0.5 });
        let finish = egui::pos2(at.x, r.top());
        let bend = begin.lerp(finish, 0.5);
        u.line(begin.x, begin.y, begin.x, bend.y, col, 1.5);
        u.line(begin.x, bend.y, at.x, bend.y, col, 1.5);
        u.line(at.x, bend.y, at.x, finish.y, col, 1.5);
        let wave = &c.road.routes[&t.route].waves[j];
        let name = if j == t.step {
            &t.wave(c).name
        } else {
            &wave.name
        };
        let foe = leg.map(|l| &l.foe).unwrap_or(&wave.foe);
        let icon = if j <= t.step {
            c.road.species[foe].avatar.as_str()
        } else {
            "locked"
        };
        u.flat(
            r,
            if j == t.step {
                Ink::from_rgb(88, 59, 32)
            } else {
                NIGHT
            },
        );
        u.edge(r, col, 1.);
        u.seal(icon, r.left() + 25., at.y, 38.);
        u.body(r.left() + 52., at.y - 10., 156., name, 18.5, WHITE);
        let cap = if j == t.step {
            "HERE"
        } else if j < completed {
            "CLEAR"
        } else {
            "AHEAD"
        };
        u.right(r.right() - 8., at.y, 58., cap, col);
        let subtitle = if let Some(f) = &t.survey {
            let z = f.cells[j + 1];
            format!(
                "{}   ·   {}  {}  {}",
                if marker < 0. { "Left" } else { "Right" },
                z.x(),
                z.y(),
                z.z()
            )
        } else {
            format!("Encounter {}", j + 1)
        };
        u.small(r.left() + 52., at.y + 10., 145., &subtitle, col);
        tail = at;
    }
    u.label(
        side,
        171.,
        end - side,
        if seen {
            "Cleared"
        } else if matches!(t.phase, Phase::Trail { .. }) {
            "On the trail"
        } else {
            "In battle"
        },
        GOLD,
    );
    u.title(side, 207., end - side, &t.wave(c).name, 29.);
    let e = t.enemy(c);
    u.rule(side, 234., end - side);
    u.seal(&e.avatar, side + 28., 277., 53.);
    u.body(side + 72., 261., end - side - 78., &e.name, 21., WHITE);
    u.small(
        side + 72.,
        290.,
        end - side - 79.,
        &format!(
            "Lv {}   /   {} of {} HP",
            t.enemy_level(),
            t.foe_hp,
            t.foe_max
        ),
        PALE,
    );
    u.label(
        side,
        337.,
        end - side,
        &format!(
            "Expedition   /   {} wins   /   {} catches",
            t.wins,
            t.catches.len()
        ),
        MINT,
    );
    u.link(
        side,
        385.,
        end - side,
        "P",
        "Inspect the expedition pack",
        Go(Stores),
    );
    u.prose(
        rect(side, 465., end - side, 83.),
        if t.survey.is_some() {
            "Cross the final clearing to climb again."
        } else {
            "Follow the lit route from the top. An open gate leads to the next fight."
        },
        17.5,
        PALE,
    );
    u.small(
        x,
        581.,
        w,
        if s.game.paused {
            "Your expedition stays paused when you leave the guide."
        } else {
            "Your party walks and fights automatically when you leave the guide."
        },
        PALE,
    );
}
pub fn chart(u: &mut Pad, s: &Play) {
    let x = u.left();
    let end = u.right_edge();
    let side = x + (end - x) * 0.605;
    let active = s.game.expedition.as_ref();
    let route = active.is_some() && s.selected == 0;
    tabs(
        u,
        s,
        if route {
            "This expedition"
        } else {
            "City & tower"
        },
        "map",
    );
    if let Some(t) = active {
        u.link(
            end - 309.,
            47.,
            202.,
            "T",
            if route {
                "View city & tower"
            } else {
                "View this floor"
            },
            Action::Select(usize::from(route)),
        );
        if route {
            if t.survey.is_some() {
                super::survey::live(u, s, t);
            } else {
                route_map(u, s, t, x, side);
            }
        } else {
            super::district::chart(u, s, x, side);
        }
    } else {
        super::district::chart(u, s, x, side);
    }
    close_line(u, s);
}
