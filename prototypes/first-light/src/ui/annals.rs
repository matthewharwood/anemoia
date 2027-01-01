use super::*;
use Action::Go;
use Panel::*;

fn haul_counts(stacks: &Stacks) -> (u64, u64) {
    let brass = u64::from(stacks.get("brass").copied().unwrap_or(0));
    let units: u64 = stacks.values().map(|&n| u64::from(n)).sum();
    (units - brass, brass)
}

pub fn chronicles(u: &mut Pad, s: &Play) {
    let (g, c) = (&s.game, &s.data);
    guide::tabs(u, s, "Expedition archive", "bag");
    if g.receipts.is_empty() {
        u.hint(
            172.,
            "feather",
            "No returns yet",
            "Return from a climb to see your finds, captures and battle log here.",
        );
        guide::close_line(u, s);
        return;
    }
    let page = s.page.min((g.receipts.len() - 1) / 6);
    let count_on_page = (g.receipts.len() - page * 6).min(6);
    let pick = s.selected.min(count_on_page - 1);
    let start = u.left();
    let end = u.right_edge();
    let width = 352. + u.extra() * 0.63;
    let x = start + width + 22.;
    let span = end - x;
    u.flat(rect(start, 158., width, 394.), alpha(NIGHT, 247));
    u.label(
        start + 12.,
        177.,
        width - 25.,
        "Last 64 returns    /    Newest first",
        GOLD,
    );
    for (i, r) in g.receipts.iter().skip(page * 6).take(6).enumerate() {
        let desc = format!(
            "{}    /    {}",
            ascent::result_name(r.reason),
            clears(r.wins)
        );
        u.row(
            rect(start + 4., 195. + i as f32 * 59., width - 8., 55.),
            "gate",
            &format!("{}    №{}", c.road.routes[&r.route].title, r.id),
            &desc,
            &count(r.ticks / HZ),
            i,
            i == pick,
        );
    }
    let r = &g.receipts[page * 6 + pick];
    let sheet = rect(x, 158., span, 394.);
    u.flat(sheet, NIGHT);
    u.flat(rect(x, 158., span, 3.), GOLD);
    let side = x + 16.;
    let inner = span - 32.;
    u.label(
        side,
        185.,
        inner - 136.,
        &format!(
            "Expedition {}    /    {}",
            r.id,
            ascent::result_name(r.reason)
        ),
        GOLD,
    );
    u.right(end - 16., 185., 129., &count(r.ticks / HZ), PALE);
    u.title(
        side,
        218.,
        inner - 129.,
        &c.road.routes[&r.route].title,
        29.,
    );
    u.right(end - 16., 218., 124., &clears(r.wins), MINT);
    u.paragraph(rect(side, 239., inner, 52.), &r.summary, 17.2, WHITE, true);
    let (items, brass) = haul_counts(&r.earned);
    let (kept, coins) = haul_counts(&r.kept);
    let caught = r.catches.len() as u64;
    let escaped = r.catches.iter().filter(|a| a.lost).count() as u64;
    let ledger = rect(side, 293., inner, 90.);
    let rows = [324., 347., 370.];
    u.flat(ledger, NAVY);
    for (i, (heading, values, tone)) in [
        ("Found", [items, brass, caught], WHITE),
        ("Kept", [kept, coins, caught - escaped], MINT),
        (
            "Lost / escaped",
            [
                items.saturating_sub(kept),
                brass.saturating_sub(coins),
                escaped,
            ],
            ROSE,
        ),
    ]
    .into_iter()
    .enumerate()
    {
        let col = system::cell(ledger, 4, i + 1);
        let end = col.right() - 12.;
        let w = col.width() - 12.;
        u.text(
            end,
            303.,
            w,
            &heading.to_uppercase(),
            LABEL,
            13.,
            PALE,
            RIGHT,
        );
        for (y, amount) in rows.into_iter().zip(values) {
            u.text(
                end,
                y,
                w,
                &amount.to_string(),
                SANS,
                16.,
                if amount == 0 { PALE } else { tone },
                RIGHT,
            );
        }
    }
    for (y, name) in rows.into_iter().zip(["Items", "Brass", "Catches"]) {
        u.label(side + 11., y, inner * 0.25 - 17., name, WHITE);
    }
    u.label(side, 395., inner * 0.47, "Added on this trip", GOLD);
    u.right(
        end - 16.,
        395.,
        inner * 0.52,
        if r.before.is_some() {
            "Balances in report"
        } else {
            "No balances recorded"
        },
        PALE,
    );
    returns::preview(u, s, r, rect(side, 409., inner, 66.));
    let actions = rect(side, 480., inner, 54.);
    let buttons = if r.report.is_some() { 3 } else { 2 };
    let logs = system::cell(actions, buttons, 0);
    u.link(
        logs.left(),
        logs.center().y,
        logs.width(),
        "E",
        "Battle log",
        Go(Trace(r.id, false)),
    );
    if r.report.is_some() {
        let party = system::cell(actions, buttons, 1);
        u.link(
            party.left(),
            party.center().y,
            party.width(),
            "P",
            "Performance",
            Go(Results(r.id, false)),
        );
    }
    let report = system::cell(actions, buttons, buttons - 1);
    u.cmd(
        report.left(),
        report.top() + 8.,
        report.width() - 3.,
        "R",
        "Open report",
        true,
        Go(Archive(r.id)),
    );
    u.page_keys(page, g.receipts.len().div_ceil(6), start, 585.);
    guide::close_line(u, s);
}
/// The clock is measured on the stair. Switching tabs or changing speed cannot
/// alter stored times or reroll a return.
pub fn trace(u: &mut Pad, s: &Play, id: u64, _from_return: bool) {
    let g = &s.game;
    let c = &s.data;
    u.cover();
    u.heading(
        "sword",
        &format!("Field guide    /    Expedition {id}"),
        "Battle log",
    );
    u.close();
    let (route, state, rows) = if let Some(t) = g.expedition.as_ref().filter(|t| t.id == id) {
        (t.route, "In progress", &t.log)
    } else if let Some(r) = g.receipts.iter().find(|r| r.id == id) {
        (r.route, ascent::result_name(r.reason), &r.log)
    } else {
        u.hint(
            178.,
            "time",
            "This expedition has left the archive.",
            "Only the last 64 returns are kept.",
        );
        return;
    };
    let x = u.left();
    let end = u.right_edge();
    let span = end - x;
    u.flat(rect(x, 107., span, 423.), alpha(NIGHT, 250));
    let pages = rows.len().div_ceil(8).max(1);
    let page = s.page.min(pages - 1);
    u.label(
        x + 15.,
        130.,
        span - 315.,
        &format!("{}   /   {state}", c.road.routes[&route].title),
        GOLD,
    );
    u.right(
        end - 15.,
        130.,
        277.,
        &format!("{} entries    /    Newest first", rows.len()),
        MINT,
    );
    if rows.is_empty() {
        u.body(
            x + 15.,
            211.,
            span - 30.,
            "The first exchange will appear here.",
            19.,
            PALE,
        );
    }
    for (i, entry) in rows.iter().skip(page * 8).take(8).enumerate() {
        let (clock, line) = exchange(entry);
        let y = 156. + i as f32 * 46.;
        let accent = if line.contains("MP") || line.contains("guard") || line.contains("Flash") {
            MINT
        } else if line.contains("down") || line.contains("Surge") {
            ROSE
        } else {
            GOLD
        };
        u.flat(rect(x + 9., y, span - 18., 42.), NAVY);
        u.line(x + 10., y + 3., x + 10., y + 39., accent, 1.4);
        u.text(x + 23., y + 21., 90., clock, SANS, 15.5, accent, LEFT);
        u.paragraph(
            rect(x + 128., y + 1., span - 156., 40.),
            line,
            17.6,
            WHITE,
            true,
        );
    }
    u.page_keys(page, pages, x, 566.);
    u.small(
        x,
        605.,
        513.,
        "Up to 16 events per expedition, timed from departure.",
        PALE,
    );
    u.cmd(end - 295., 552., 285., "Q", "Back", false, Action::Back);
}
pub fn growth(u: &mut Pad, s: &Play, id: u64) {
    let g = &s.game;
    let c = &s.data;
    u.cover();
    u.head(
        "bell",
        "Family book    /    At birth",
        "Five independent rolls",
    );
    u.back();
    let Some(kid) = g.children.iter().find(|a| a.id == id) else {
        return;
    };
    let bands = ["01–50", "51–75", "76–90", "91–98", "99–100"];
    let chances = [50, 25, 15, 8, 2];
    for (i, tier) in Tier::ALL.iter().enumerate() {
        let extra = c.rules.growth_bonus[i] as f32 * 0.01;
        let detail = format!("{}    /    +{extra:.2} per level", bands[i]);
        u.entry(
            rect(47., 146. + i as f32 * 65., 437., 60.),
            "feather",
            tier.key(),
            &detail,
            &format!("{}%", chances[i]),
            false,
            false,
        );
    }
    u.frame("bell", rect(520., 145., 444., 220.));
    u.title(
        522.,
        399.,
        442.,
        &format!("{}  /  {}", kid.name, c.role_name(kid.class)),
        30.,
    );
    u.prose(rect(523.,434.,429.,78.),"Each attribute has a permanent bonus on top of its class growth. Even Common adds something. Changing the hero’s class leaves these rolls alone.",17.7,WHITE);
    u.hint(
        506.,
        "time",
        "Rolled once",
        "A new arrival rolls all five attributes when they are born. These numbers stay with them.",
    );
    u.primary(
        553.,
        "E",
        "View the five rolls",
        s.back_or_open(Arrival(id)),
    );
}

pub fn help(u: &mut Pad, s: &Play) {
    u.cover();
    u.heading("cog", "First Light    /    Controls", "How to play");
    u.close();
    let pad = u.controller;
    let left = u.left();
    let w = (u.right_edge() - left - 32.) / 2.;
    let home = [
        ("WASD", "Left stick", "Walk. Hold Shift or RT to run."),
        (
            "Right-drag",
            "Right stick",
            "Look around. The arrow keys work too.",
        ),
        ("E", "A", "Talk, interact or walk to the highlighted goal."),
        (
            "E / LMB / RMB",
            "A / RT / LT",
            "At the pond, pick up, throw or put down junk.",
        ),
        (
            "Mouse",
            "R3",
            "Click the right stick for a free hand in town.",
        ),
        (
            "Arrows",
            "D-pad",
            "Move between choices. Left stick moves the hand.",
        ),
        (
            "Click",
            "A",
            "Choose or hold to drag. Press L3 to move the hand slowly.",
        ),
        (
            "Enter",
            "A",
            "Finish a line, then advance or choose a reply.",
        ),
        (
            "Tab",
            "Y",
            "City menu in town. Tab cycles controls in menus.",
        ),
        (
            "Click tabs",
            "LT / RT",
            "Switch sections. Scroll with the wheel or right stick.",
        ),
        (
            "I / L / H",
            "Hand",
            "Bag and money, city plots or the last battle log.",
        ),
        ("Esc", "B", "Back, cancel a walk or put away the hand."),
    ];
    let battle = [
        (
            "1 / 2 / 3",
            "D-pad",
            "Left, up or right. Auto picks a path after 4½ s.",
        ),
        (
            "E",
            "LT",
            "Gather on each gold beat. Follow light for Guard or lift wax.",
        ),
        ("E", "A", "Jump the fallen branch when the prompt appears."),
        (
            "E",
            "RB",
            "Strike once. Gold adds up to 25%. Continue after a win.",
        ),
        ("D", "RT", "Parry when the gold rings meet to halve a blow."),
        ("C", "X", "Catch when open. Gold gives the best odds."),
        (
            "F",
            "LB",
            "Prime Flash. Start with it fitted to a living party member’s tool.",
        ),
        (
            "Space",
            "Menu",
            "Pause or resume. Read Controls while paused.",
        ),
        ("V", "Y", "Change the speed of the expedition."),
        (
            "R",
            "B",
            "Review retreat. Confirm to leave with the full pack.",
        ),
        ("J", "View", "Read the field guide. Your expedition waits."),
        (
            "L / Esc",
            "Hand / B",
            "On a report, read the battle log or review going home.",
        ),
    ];
    for (i, items) in [home, battle].iter().enumerate() {
        let x = left + i as f32 * (w + 32.);
        u.label(
            x,
            120.,
            w,
            if i == 0 {
                "At home    /    City & menus"
            } else {
                "On the stair    /    Auto by default"
            },
            GOLD,
        );
        for (j, (kb, button, text)) in items.iter().enumerate() {
            let y = 133. + j as f32 * 31.;
            u.across(rect(x, y, w, 30.), alpha(NAVY, 248), alpha(NIGHT, 231));
            let (active, other) = if pad { (*button, *kb) } else { (*kb, *button) };
            u.text(x + 11., y + 9., 80., active, LABEL, 14.6, GOLD, LEFT);
            u.text(x + 11., y + 23., 80., other, LABEL, 13., PALE, LEFT);
            u.prose(rect(x + 96., y, w - 105., 30.), text, 16., WHITE);
        }
    }
    let device = if s.controls.connected {
        "Controller connected   /   Xbox button names"
    } else {
        "Keyboard & mouse   /   Xbox button names"
    };
    u.label(left, 528., 504., device, GOLD);
    u.small(
        left,
        551.,
        494.,
        "Z and X or LB and RB turn pages in lists and reports.",
        WHITE,
    );
    let note = if s.file.is_some() {
        "Your visit autosaves. Family and building timers continue while away."
    } else {
        "Rehearsal only. No changes to your save."
    };
    u.prose(rect(left, 564., 484., 49.), note, 17.6, PALE);
    u.cmd(
        u.right_edge() - 331.,
        516.,
        321.,
        "E",
        "Back",
        true,
        Action::Back,
    );
    u.cmd(
        u.right_edge() - 331.,
        568.,
        321.,
        "Q",
        if s.file.is_some() {
            "Save and close"
        } else {
            "Close preview"
        },
        false,
        Action::Quit,
    );
}
