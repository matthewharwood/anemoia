//! The live battle and the saved journey run on different clocks. Only an
//! explicit receipt ID can make a history entry into a battle-log link.
use super::*;

const ROWS: usize = 6;

fn linked_receipt(g: &Game, expedition: Option<u64>) -> Option<&Receipt> {
    let id = expedition?;
    g.receipts.iter().find(|r| r.id == id)
}

pub fn journal(u: &mut Pad, s: &Play) {
    let (g, c) = (&s.game, &s.data);
    tabs(u, s, "Field journal", "book");
    let a = u.left();
    let width = 323. + u.extra() * 0.59;
    let x = a + width + 28.;
    let span = u.right_edge() - x;
    let trip = g.expedition.as_ref();
    let report = g.receipts.front().filter(|_| g.reading);
    let (goal, caption, art) = if let Some(t) = trip {
        (
            t.wave(c).name.as_str(),
            if g.paused {
                "The climb is paused. Resume it when you’re ready."
            } else {
                "The climb waits here. Retreat before you fall to keep the whole pack."
            },
            match t.phase {
                Phase::Trail { .. } | Phase::Forage { .. } => "ward",
                _ => t.enemy(c).avatar.as_str(),
            },
        )
    } else if let Some(r) = report {
        (
            c.road.routes[&r.route].title.as_str(),
            r.summary.as_str(),
            "ward",
        )
    } else if !g.built(Project::Home) {
        if g.has("first_light") {
            (
                "Raise a house",
                "Bring three wood and two stone to the meadow. Then clear the road for two travellers.",
                "home",
            )
        } else {
            (
                "Follow the glint",
                "The lanterns lead to the tower. The party can walk and fight on its own.",
                "ward",
            )
        }
    } else {
        let (title, detail, focus) = town::suggestion(s);
        (
            title,
            detail,
            match focus {
                Companions => town::next_face(g),
                Tower => "school",
                Projects => "home",
                Crew => "hero",
                _ => "ward",
            },
        )
    };
    let chapter = if let Some(t) = trip {
        format!("Expedition {}    /    In progress", t.id)
    } else if let Some(r) = report {
        format!(
            "Expedition {}    /    {}",
            r.id,
            ascent::result_name(r.reason)
        )
    } else {
        "Current goal".into()
    };
    u.flat(rect(a, 163., width, 383.), alpha(NIGHT, 243));
    u.frame(art, rect(a, 163., width, 142.));
    u.vertical(rect(a, 194., width, 111.), CLEAR, NIGHT);
    u.label(a + 14., 252., width - 28., &chapter, GOLD);
    u.text(
        a + 14.,
        281.,
        width - 28.,
        goal,
        u.lib.face(SECTION, TITLE),
        27.,
        WHITE,
        LEFT,
    );
    u.paragraph(
        rect(a + 13., 313., width - 26., 79.),
        caption,
        17.6,
        WHITE,
        true,
    );
    u.rule(a + 13., 403., width - 26.);
    if let Some((id, wins, caught, ticks)) = trip
        .map(|t| (t.id, t.wins, t.catches.len(), t.tick))
        .or_else(|| report.map(|r| (r.id, r.wins, r.catches.len(), r.ticks)))
    {
        let track = rect(a + 10., 417., width - 20., 54.);
        for (i, (title, value)) in [
            ("Cleared", wins.to_string()),
            ("Caught", caught.to_string()),
            ("Time", count(ticks / HZ)),
        ]
        .into_iter()
        .enumerate()
        {
            let area = system::cell(track, 3, i);
            u.flat(area, NAVY);
            u.label(
                area.left() + 8.,
                area.top() + 13.,
                area.width() - 16.,
                title,
                PALE,
            );
            u.text(
                area.left() + 8.,
                area.bottom() - 17.,
                area.width() - 16.,
                &value,
                SANS,
                19.,
                MINT,
                LEFT,
            );
        }
        let step = (width - 20.) / 2.;
        u.link(a + 10., 508., step, "L", "Battle log", Go(Trace(id, true)));
        if trip.is_some() {
            u.link(a + 12. + step, 508., step - 2., "P", "Pack", Go(Stores));
        } else if report.is_some_and(|r| r.report.is_some()) {
            u.link(
                a + 12. + step,
                508.,
                step - 2.,
                "P",
                "Party",
                Go(Results(id, false)),
            );
        }
    } else {
        let found = c.road.species.keys().filter(|k| known(g, k)).count();
        let mastered = g.seen.values().filter(|&&n| n >= 6).count();
        for (i, (label, value, icon)) in [
            ("Expeditions", g.trips.to_string(), "gate"),
            (
                "Creatures found",
                format!("{found} / {}", c.road.species.len()),
                "moth",
            ),
            ("Mastered", mastered.to_string(), "crest"),
        ]
        .into_iter()
        .enumerate()
        {
            let y = 432. + i as f32 * 41.;
            u.icon(icon, a + 22., y, 19.);
            u.body(a + 44., y, width - 134., label, 18., WHITE);
            u.text(
                a + width - 15.,
                y,
                78.,
                &value,
                u.lib.face(VALUE, LABEL),
                15.,
                MINT,
                RIGHT,
            );
        }
    }

    u.flat(rect(x, 163., span, 383.), alpha(NIGHT, 248));
    u.text(
        x + 15.,
        184.,
        span - 214.,
        "Journey history",
        SANS,
        19.,
        WHITE,
        LEFT,
    );
    u.right(x + span - 15., 184., 179., "NEWEST FIRST", GOLD);
    u.small(
        x + 15.,
        205.,
        span - 30.,
        "Town and expeditions together. Up to 120 recent entries.",
        PALE,
    );
    let pages = g.journal.len().div_ceil(ROWS).max(1);
    let page = s.page.min(pages - 1);
    if g.journal.is_empty() {
        u.body(
            x + 15.,
            276.,
            span - 30.,
            "Your first visit will leave a mark here.",
            18.,
            PALE,
        );
    }
    for (i, event) in g.journal.iter().skip(page * ROWS).take(ROWS).enumerate() {
        let y = 221. + i as f32 * 54.;
        let cx = x + 18.;
        let cy = y + 26.;
        let start = x + 38.;
        u.line(cx, y, cx, y + 54., alpha(GOLD, 87), 1.);
        u.line(start, y, x + span - 11., y, alpha(PALE, 29), 1.);
        if let Some(r) = linked_receipt(g, event.expedition) {
            let tone = if r.reason == Reason::Defeat {
                ROSE
            } else {
                MINT
            };
            let node = rect(start - 6., y + 2., span - 43., 50.);
            u.flat(node, alpha(tone, 14));
            u.dot(cx, cy, 8., NIGHT);
            u.mark("gate", cx, cy, 17., tone);
            let label = format!(
                "Expedition {}    /    {}",
                r.id, c.road.routes[&r.route].title
            );
            let detail = format!(
                "{}    /    {}    /    {}",
                ascent::result_name(r.reason),
                clears(r.wins),
                count(r.ticks / HZ)
            );
            u.text(
                start + 4.,
                cy - 10.,
                span - 244.,
                &label,
                SANS,
                15.,
                WHITE,
                LEFT,
            );
            u.small(start + 4., cy + 10., span - 244., &detail, tone);
            let branch = x + span - 177.;
            u.line(branch - 16., cy - 9., branch - 16., cy + 3., tone, 1.);
            u.line(branch - 16., cy + 3., branch - 4., cy + 3., tone, 1.);
            u.link(
                branch,
                cy + 3.,
                160.,
                digit(i),
                "Battle log",
                Go(Trace(r.id, false)),
            );
        } else {
            u.dot(cx, cy, 5., NIGHT);
            u.gem(cx, cy, 3.6, GOLD);
            u.paragraph(
                rect(start, y + 3., span - 51., 47.),
                &event.text,
                17.,
                WHITE,
                true,
            );
        }
    }
    u.page_keys(page, pages, x, 585.);
    if g.auto_talk {
        u.link(
            a + 8.,
            586.,
            width - 16.,
            "A",
            "Stop Auto replies",
            Action::Do(Cmd::AutoTalk(false)),
        );
    }
    close_line(u, s);
}
