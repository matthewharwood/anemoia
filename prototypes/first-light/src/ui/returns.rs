//! The ledger is read from the immutable receipt. A reveal, an inspection,
//! or an old party report can never deposit items into the live bag.
use super::*;
use Action::{Do, Go};
use Panel::*;
use egui::{Rect, pos2, vec2};

#[derive(Clone, Copy)]
pub(super) struct Deal {
    pub age: f32,
    entry: f32,
    lost: bool,
}
impl Deal {
    pub fn new(seconds: f32, order: usize) -> Self {
        let age = (seconds - order.min(7) as f32 * 0.064).max(0.);
        let t = (age / 0.36).min(1.);
        Self {
            age,
            lost: false,
            entry: 1. - (1. - t).powi(3),
        }
    }
    // The card arrives in stages. The receipt is already settled, so
    // the first legible amount must be the same as the inspection.
    fn change(self, n: u32) -> String {
        format!("{}{n}", if self.lost { "−" } else { "+" })
    }
    // Count whole items along the rule. The badge is the signed receipt
    // from the first frame, even while the last stack is still arriving.
    fn count(self, n: u32) -> u32 {
        let f = (self.age as f64 / 1.53).clamp(0., 1.);
        if f >= 1. {
            return n;
        }
        (((n as f64 + 0.28) * (1. - (1. - f).powf(1.22))).floor() as u32).min(n)
    }
    fn offset(self, r: Rect) -> Rect {
        let t = self.entry;
        r.shrink2(vec2(4.5 * (1. - t), 2. * (1. - t)))
            .translate(vec2(
                0.,
                (1. - t) * 9. - (t * std::f32::consts::PI).sin() * 2.,
            ))
    }
    fn light(self, u: &Pad, r: Rect, tone: Ink) {
        let f = ((self.age - 0.09) / 0.56).clamp(0., 1.);
        if f > 0. && f < 1. {
            let x = r.left() + f * (r.width() - 11.);
            let a = (f * std::f32::consts::PI).sin();
            u.grad(
                rect(x, r.top(), 11., r.height()),
                [alpha(WHITE, (a * 80.) as u8); 4],
                8.,
            );
            for j in 0..4 {
                let x = r.left() + (j as f32 + 0.5) * r.width() * 0.25;
                let y = r.top() + 18. - (12. + (j % 3) as f32 * 7.) * f;
                u.gem(x, y, a * 3.5, alpha(tone, (a * 248.) as u8));
            }
        }
    }
}

// The amount can follow the card's entrance, but the controller
// target is fixed. Preserve a clear lane under the amount at every tick.
fn amount_socket(slot: Rect, card: Rect) -> egui::Pos2 {
    let y = card.top() + 17.;
    let y = if slot.height() >= 100. {
        y.min(slot.center().y - 33.)
    } else {
        y
    };
    pos2(card.right() - 17., y)
}
pub(super) fn gain_card(
    u: &mut Pad,
    c: &Data,
    key: &str,
    n: u32,
    slot: Rect,
    deal: Deal,
    active: bool,
) {
    let info = &c.rules.items[key];
    let tint = bag::tint(info.kind);
    let base = u.painter.opacity();
    let large = slot.height() > 90.;
    let r = deal.offset(slot);
    u.flat(slot, alpha(NIGHT, 165));
    if deal.entry <= 0. {
        return;
    }
    u.painter.set_opacity(base * deal.entry);
    let tone = if n == 0 || deal.lost { ROSE } else { tint };
    let border = if active { GOLD } else { alpha(tone, 155) };
    let (x, y, w, h) = (r.left(), r.top(), r.width(), r.height());
    u.flat(r, NAVY);
    let art = rect(x + 2., y + 2., w - 4., h - if large { 32. } else { 20. });
    if matches!(key, "brass" | "wax") {
        u.vertical(art, Ink::from_rgb(70, 57, 49), NAVY);
        u.seal(
            &info.icon,
            art.center().x,
            art.center().y - 4.,
            art.height() * 0.77,
        );
    } else {
        u.art(item_art(key), art);
    }
    if n == 0 {
        u.flat(art, alpha(NIGHT, 139));
    }
    u.vertical(rect(x, y + h - 62., w, 41.), CLEAR, NIGHT);
    if active {
        u.vertical(rect(x, y + h - 41., w, 41.), CLEAR, alpha(GOLD, 58));
        u.edge(slot.expand(2.6), alpha(GOLD, 107), 0.89);
        u.gem(x, y + h * 0.5, 4., GOLD);
    }
    u.edge(r, border, if active { 1.6 } else { 0.82 });
    let mut rule = rect(r.left() + 3., r.bottom() - 3., r.width() - 6., 1.6);
    let counted = deal.count(n);
    if counted < n {
        u.flat(rule, alpha(tone, 54));
        rule.set_width(rule.width() * counted as f32 / n as f32);
    }
    if counted > 0 || n == 0 {
        u.flat(rule, alpha(tone, 173));
    }
    let elevation = if large { 32. } else { 22. };
    u.text(
        r.center().x,
        r.bottom() - elevation,
        w - 9.,
        &info.name,
        BODY,
        if large { 18.4 } else { 16.7 },
        WHITE,
        MID,
    );
    if large {
        u.text(
            r.center().x,
            r.bottom() - 13.,
            w - 9.,
            &info.kind.label().to_uppercase(),
            LABEL,
            13.5,
            tint,
            MID,
        );
    }
    // The glint can cross the sign on a later card. Keep it below the badge.
    deal.light(u, r, tone);
    if n > 0 {
        let p = amount_socket(slot, r);
        u.dot(p.x, p.y, 15.6, NIGHT);
        u.ring(p.x, p.y, 14.2, 1.22, tone);
        u.text(p.x, p.y, 24., &deal.change(n), LABEL, 16.3, tone, MID);
    } else {
        u.flat(rect(r.right() - 51., y + 4., 47., 23.), NIGHT);
        u.right(r.right() - 8., y + 15., 40., "LOST", ROSE);
    }
    u.painter.set_opacity(base);
}
mod document;
pub(super) use document::preview;

/// The reserved panel never covers either row, even when the last cell
/// is hovered. Before is unknown on receipts from before the bag ledger.
fn inspection(
    u: &Pad,
    s: &Play,
    r: &Receipt,
    item: Option<&str>,
    catch: Option<&CatchRoll>,
    area: Rect,
) {
    let c = &s.data;
    let (x, y, w, h) = (area.left(), area.top(), area.width(), area.height());
    u.across(area, alpha(NAVY, 252), alpha(NIGHT, 223));
    let tone = if let Some(k) = item {
        bag::tint(c.rules.items[k].kind)
    } else {
        GOLD
    };
    u.flat(rect(x, y, 2., h), tone);
    u.edge(area, alpha(tone, 100), 0.86);
    let top = y + 21.;
    let text_x = x + 49.;
    let height = h - 91.;
    if let Some(k) = item {
        let info = &c.rules.items[k];
        let (old, found, kept) = bag::counts(r, k);
        let source = if r.choice.as_deref() == Some(k) {
            if r.automatic {
                "Auto chose"
            } else {
                "Your choice"
            }
        } else {
            info.kind.label()
        };
        if matches!(k, "brass" | "wax") {
            u.seal(&info.icon, x + 24., top + 1., 34.);
        } else {
            u.art(item_art(k), rect(x + 7., y + 4., 35., 35.));
            u.edge(rect(x + 7., y + 4., 35., 35.), tone, 1.);
        }
        u.body(text_x, top, w - 194., &info.name, 23., WHITE);
        u.right(area.right() - 14., top, 127., source, tone);
        u.prose(
            rect(x + 16., y + 42., w - 32., height),
            &info.use_text,
            17.6,
            PALE,
        );
        let end = old.map(|a| a.saturating_add(kept));
        let count = |n: Option<u32>| n.map_or_else(|| "Unknown".into(), |n| n.to_string());
        let delta = |sign: &str, n| {
            if n == 0 {
                "0".to_string()
            } else {
                format!("{sign}{n}")
            }
        };
        let loss = found.saturating_sub(kept);
        let labels = [
            ("gate", "At home", count(old), PALE),
            ("ray", "Found", found.to_string(), WHITE),
            (
                "cross",
                "Lost",
                delta("−", loss),
                if loss > 0 { ROSE } else { PALE },
            ),
            (
                "shield",
                "Kept",
                delta("+", kept),
                if kept > 0 { MINT } else { PALE },
            ),
            (
                "bag",
                if matches!(s.panel, Archive(_)) {
                    "After"
                } else {
                    "Bag now"
                },
                count(end),
                GOLD,
            ),
        ];
        let pitch = (w - 24.) / 5.;
        for (j, (icon, name, value, col)) in labels.iter().enumerate() {
            let a = x + 12. + j as f32 * pitch;
            u.flat(rect(a, y + h - 51., pitch - 3., 44.), alpha(*col, 16));
            u.mark(icon, a + pitch * 0.5 - 32., y + h - 40., 14., GOLD);
            u.text(
                a + pitch * 0.5 + 6.,
                y + h - 40.,
                pitch - 24.,
                name,
                LABEL,
                14.,
                *col,
                MID,
            );
            u.text(
                a + pitch * 0.5 - 1.,
                y + h - 19.,
                pitch - 7.,
                value,
                SANS,
                17.,
                *col,
                MID,
            );
        }
    } else if let Some(catch) = catch {
        let d = &c.road.species[&catch.specimen.species];
        u.mark("net", x + 25., y + 22., 23., tone);
        u.body(
            text_x,
            top,
            w - 172.,
            &format!(
                "{}  №{}    /    {}",
                d.name,
                catch.specimen.id,
                catch.specimen.talent.key()
            ),
            22.,
            WHITE,
        );
        u.right(
            area.right() - 14.,
            top,
            106.,
            if catch.lost { "Escaped" } else { "Kept" },
            if catch.lost { ROSE } else { MINT },
        );
        u.prose(
            rect(x + 14., y + 40., w - 28., 49.),
            &loadout::talent(catch.specimen.talent, u.controller),
            17.6,
            WHITE,
        );
        u.rule(x + 15., y + 88., w - 38.);
        let outcome = catch.roll.map_or_else(
            || "Safe return. This creature came home without an escape roll.".into(),
            |score| format!("Roll {score} / 100. On defeat, each creature rolls separately. Rolls of 1–50 escape. Rolls of 51–100 stay."),
        );
        u.prose(
            rect(x + 14., y + 96., w - 29., h - 101.),
            &outcome,
            17.,
            GOLD,
        );
    }
    let spark = (s.real_time * 1.18).fract();
    u.gem(x, y + h * (1. - spark), 3., tone);
}

fn measure(u: &Pad, icon: &str, label: &str, value: &str, r: Rect, col: Ink) {
    let (x, y, w) = (r.left(), r.top(), r.width());
    u.across(r, alpha(NAVY, 176), alpha(NAVY, 93));
    u.mark(icon, x + 13., y + 13., 16.5, col);
    u.label(x + 27., y + 13., w - 31., label, PALE);
    u.body(x + 9., y + r.height() - 17., w - 16., value, 24., col);
}

pub fn returning(u: &mut Pad, s: &Play, r: &Receipt) {
    report(u, s, r, false);
}

pub fn archive(u: &mut Pad, s: &Play, id: u64) {
    if let Some(r) = s.game.receipts.iter().find(|r| r.id == id) {
        report(u, s, r, true);
    } else {
        u.cover();
        u.heading("book", "Field guide    /    Archive", "Expedition report");
        u.close();
        u.hint(
            180.,
            "book",
            "No longer available",
            "The archive keeps the latest 64 returns.",
        );
    }
}

const REPORT_ACTIONS: f32 = 331.;

/// An archived receipt is a snapshot even if a different expedition is
/// currently on hold. The only exit here is Back to its caller.
fn report(u: &mut Pad, s: &Play, r: &Receipt, archived: bool) {
    let left = u.left();
    let end = u.right_edge();
    let split = left + 352. + u.extra() * 0.72;
    let rail = rect(left, 105., split - left - 14., 444.);
    let sheet = rect(split, rail.top(), end - split, rail.height());
    let failed = r.reason == Reason::Defeat;
    u.cover();
    if failed {
        u.vertical(
            u.viewport,
            alpha(Ink::from_rgb(123, 12, 39), 149),
            alpha(Ink::from_rgb(73, 3, 21), 177),
        );
    }
    let status = if failed {
        "Death"
    } else {
        ascent::result_name(r.reason)
    };
    u.heading_before(
        "book",
        &format!("{status}    /    Expedition {}", r.id),
        if archived {
            "Archived report"
        } else {
            "Expedition report"
        },
        left + REPORT_ACTIONS,
    );
    navigation(u, s, r, archived);
    summary(u, s, r, rail, archived);
    document::draw(u, s, r, sheet);
    if archived {
        u.mark("book", left + 12., 591., 20., GOLD);
        u.small(
            left + 33.,
            591.,
            end - left - 376.,
            "From the archive. Quantities show the moment of return.",
            PALE,
        );
        u.cmd(
            end - 291.,
            572.,
            283.,
            "E",
            "Back to field guide",
            true,
            Action::Back,
        );
    } else {
        decisions(u, s, rect(left, 565., end - left, 52.));
    }
}

fn navigation(u: &mut Pad, s: &Play, r: &Receipt, archived: bool) {
    let end = u.right_edge();
    let strip = rect(
        u.left() + REPORT_ACTIONS,
        35.,
        end - u.left() - REPORT_ACTIONS,
        39.,
    );
    let compact = strip.width() < 850.;
    let controls = [
        (
            "bag",
            "Kept",
            "K",
            Action::Haul(false),
            !s.lost,
            "What came home, including creatures that stayed.",
        ),
        (
            "cross",
            "Lost",
            "D",
            Action::Haul(true),
            s.lost,
            "Items lost on this trip and creatures that escaped.",
        ),
        (
            "map",
            if compact { "Route" } else { "Route map" },
            "M",
            Go(Survey(r.route, Some(r.id))),
            false,
            "Review the path and last encounter.",
        ),
        (
            "sword",
            if compact { "Log" } else { "Battle log" },
            "L",
            Go(Trace(r.id, true)),
            false,
            "Read the last exchanges on this expedition.",
        ),
        (
            "crest",
            if compact { "Party" } else { "Performance" },
            "P",
            Go(Results(r.id, true)),
            false,
            "Compare damage, healing and survivors.",
        ),
        (
            "book",
            if compact { "Guide" } else { "Field guide" },
            "J",
            Go(Journal),
            false,
            "See your journey and earlier expedition reports.",
        ),
    ];
    let n = controls.len() - usize::from(archived);
    for (i, (icon, label, key, action, selected, help)) in controls.into_iter().take(n).enumerate()
    {
        let tile = system::cell(strip, n, i);
        if i == 4 && r.report.is_none() {
            u.small(tile.left(), tile.center().y, tile.width(), "No stats", PALE);
            continue;
        }
        u.tab(
            tile,
            key,
            action,
            system::Tab {
                icon,
                label,
                selected,
                help,
                tone: if i == 1 { ROSE } else { GOLD },
            },
        );
        if u.controller && i < 2 {
            // Both triggers cycle the same two peers. K and D are direct.
            if i == 1 {
                let pair = tile.union(system::cell(strip, n, 0));
                let hint = if s.lost {
                    "LT or RT    ·    Show kept"
                } else {
                    "LT or RT    ·    Show lost"
                };
                u.text(
                    pair.center().x,
                    85.,
                    pair.width() - 6.,
                    hint,
                    LABEL,
                    14.5,
                    WHITE,
                    MID,
                );
            }
            continue;
        }
        let cap = match (u.controller, key) {
            (false, _) => key,
            (true, "J") => "View",
            (true, "P") if !archived => "Y",
            _ => "",
        };
        u.text(
            tile.center().x,
            85.,
            tile.width(),
            cap,
            LABEL,
            13.,
            PALE,
            MID,
        );
    }
}

fn summary(u: &mut Pad, s: &Play, r: &Receipt, rail: Rect, archived: bool) {
    let (c, g) = (&s.data, &s.game);
    let left = rail.left() + 12.;
    let span = rail.width() - 24.;
    let end = left + span;
    let failed = r.reason == Reason::Defeat;
    let tone = if failed { ROSE } else { MINT };
    u.flat(rail, NIGHT);
    u.flat(rect(rail.left(), rail.top(), rail.width(), 3.), tone);
    u.mark("map", left + 10., 129., 18., tone);
    u.text(
        left + 26.,
        129.,
        span - 110.,
        &c.road.routes[&r.route].title,
        SANS,
        18.,
        WHITE,
        LEFT,
    );
    if r.depth > 0 {
        u.right(end, 129., 77., &format!("Floor {}", r.depth), tone);
    }
    u.mark("sword", left + 10., 155., 16., PALE);
    u.small(left + 26., 155., span * 0.60, &fights_won(r.wins), PALE);
    u.mark("tempo", end - 83., 155., 16., PALE);
    u.text(end, 155., 65., &count(r.ticks / HZ), SANS, 14., PALE, RIGHT);
    let outcome = match r.reason {
        Reason::Defeat => "Your party revived at home. Half of each stack returned, rounded down.",
        Reason::Retreat => "Safe retreat. Every find and every creature made it home.",
        Reason::Passage => "Auto finished the route. Half of each stack returned, rounded down.",
    };
    u.paragraph(rect(left, 168., span, 50.), outcome, 17.5, WHITE, true);
    if let Some(stats) = &r.report {
        let heal = stats.party.values().map(|v| v.healed).sum::<u32>();
        for (i, (label, v, icon, color)) in [
            ("Damage", stats.damage(), "sword", GOLD),
            ("Best hit", stats.best, "cleave", WHITE),
            ("Healing", heal, "mend", MINT),
        ]
        .into_iter()
        .enumerate()
        {
            let cell = system::cell(rect(left, 221., span, 50.), 3, i);
            measure(u, icon, label, &v.to_string(), cell, color);
        }
    } else {
        u.prose(
            rect(left, 222., span, 47.),
            "This older trip has no individual battle record.",
            17.,
            PALE,
        );
    }
    let total = r.catches.len();
    let escaped = r.catches.iter().filter(|a| a.lost).count();
    for (i, (label, value, icon, col)) in [
        ("Caught", total, "net", WHITE),
        ("Kept", total - escaped, "shield", MINT),
        ("Escaped", escaped, "cross", ROSE),
    ]
    .into_iter()
    .enumerate()
    {
        let cell = system::cell(rect(left, 277., span, 51.), 3, i);
        let ink = if value == 0 { PALE } else { col };
        measure(u, icon, label, &value.to_string(), cell, ink);
        u.flat(
            rect(cell.left(), cell.bottom() - 2., cell.width(), 2.),
            alpha(ink, if value > 0 { 195 } else { 50 }),
        );
    }
    roster::progress(u, s, r, left, span);
    u.help_band = Some(rect(rail.left(), 472., rail.width(), 77.));
    u.mark("ray", left + 9., 484., 17., GOLD);
    let story = archived || r.rescued || g.rescue_due || g.sela_due;
    if !story && g.foundation_ready(c) {
        // Price and haul are separate quantities, even if the trip brought
        // back exactly enough. Read the same costs as the plan and payment.
        u.label(
            left + 25.,
            484.,
            span - 30.,
            "Next step    /    House cost",
            GOLD,
        );
        let cost = &c.rules.costs[&Project::Home].cost;
        for (i, k) in ["wood", "rock"].into_iter().enumerate() {
            let x = left + i as f32 * span * 0.5;
            u.art(item_art(k), rect(x, 495., 25., 25.));
            let price = format!("{} {}", cost[k], c.rules.items[k].name.to_lowercase());
            u.text(
                x + 31.,
                507.,
                span * 0.5 - 35.,
                &price,
                SANS,
                21.,
                WHITE,
                LEFT,
            );
        }
        u.text(
            left,
            532.,
            span,
            "Find the plans in the gold light by the pond.",
            BODY,
            16.3,
            WHITE,
            LEFT,
        );
        return;
    }
    u.label(
        left + 25.,
        484.,
        span - 30.,
        if archived { "Return note" } else { "Next step" },
        GOLD,
    );
    let hint = if story {
        &r.summary
    } else if g.proof_of_path && g.other_traveller().is_some_and(|p| !g.joined(p)) {
        g.path_story(true)
    } else if failed {
        "Retreat before the last hit to keep everything. Old stock at home stays safe."
    } else {
        &r.summary
    };
    u.prose(rect(left, 497., span, 48.), hint, 17.3, WHITE);
}
/// Review opens the existing Back confirmation. The two commitments
/// share a baseline and size, with distinct destinations and no replay.
fn decisions(u: &mut Pad, s: &Play, strip: Rect) {
    let first = !s.game.built(Project::Home);
    let repeat = s.game.again.is_some();
    let n = if first && !repeat { 2 } else { 3 };
    let home = if first {
        "Return to the meadow"
    } else if repeat {
        "Stop and return to Lantern Ward"
    } else {
        "Return to Lantern Ward"
    };
    let again = if let Some((_, remaining)) = s.game.again {
        format!("Stop repeat    /    {} s", s.climb_seconds(remaining))
    } else {
        "Repeat expedition".into()
    };
    for (i, (label, key, icon, action, tone)) in [
        ("Review return home", "Esc", "book", Action::Back, PALE),
        (home, "E", "gate", Do(Cmd::Dismiss), GOLD),
        (&again, "B", "repeat", Do(Cmd::Repeat(!repeat)), MINT),
    ]
    .into_iter()
    .take(n)
    .enumerate()
    {
        let area = system::cell(strip, n, i);
        let active = u.hit(area, key, action);
        let inset = u.reserve(area);
        let y = area.center().y;
        u.flat(
            area,
            if active {
                RED
            } else if i == 0 {
                NIGHT
            } else {
                NAVY
            },
        );
        let ink = if active { WHITE } else { tone };
        u.edge(area, alpha(ink, if i == 0 { 87 } else { 163 }), 1.);
        if i != 0 {
            u.flat(rect(area.left(), area.bottom() - 3., area.width(), 3.), ink);
        }
        let mut x = area.left() + 13.;
        if !u.controller {
            x += u.keycap(key, x, y, active) + 11.;
        } else if i == 0 {
            super::pointer::badge(u, pos2(x + 12., y), "B", false);
            x += 35.;
        }
        u.mark(icon, x + 10., y, 19., ink);
        x += 29.;
        u.text(
            x,
            y,
            area.right() - x - inset - 9.,
            label,
            SANS,
            if i == 0 { 15. } else { 16.2 },
            ink,
            LEFT,
        );
    }
}

fn previous<'a>(g: &'a Game, r: &Receipt) -> Option<&'a Receipt> {
    g.receipts.iter().find(|p| {
        p.id < r.id
            && r.route == p.route
            && r.party
                .iter()
                .map(|m| m.actor)
                .eq(p.party.iter().map(|m| m.actor))
            && p.report.is_some()
    })
}
fn deltas(u: &Pad, x: f32, y: f32, then: u32, now: u32) {
    let diff = i64::from(now) - i64::from(then);
    let tint = if diff > 0 {
        MINT
    } else if diff < 0 {
        ROSE
    } else {
        PALE
    };
    let delta = if diff == 0 {
        "Same".to_owned()
    } else {
        format!("{diff:+}")
    };
    let span = u.text(x, y, 85., &delta, SANS, 15., tint, RIGHT);
    if diff != 0 {
        let a = x - span - 11.;
        let h = if diff > 0 { 1. } else { -1. };
        u.line(a, y + 6. * h, a, y - 5. * h, tint, 1.8);
        for side in [-1., 1.] {
            u.line(a, y - 5. * h, a + side * 4., y - h, tint, 1.7);
        }
    }
}

const SEATS: usize = 6;

/// Keep gaps in the recorded formation. Older records defaulted every
/// fighter's slot to zero, so use their saved order if slots collide.
fn recorded_slots(party: &[Fighter]) -> [Option<&Fighter>; SEATS] {
    let mut slots = [None; SEATS];
    for fighter in party {
        let index = usize::from(fighter.slot);
        if index >= SEATS || slots[index].is_some() {
            return std::array::from_fn(|i| party.get(i));
        }
        slots[index] = Some(fighter);
    }
    slots
}

/// Always use the archived combatants, never the currently selected kit.
pub fn results(u: &mut Pad, s: &Play, id: u64, from_return: bool) {
    let c = &s.data;
    let a = u.left();
    let end = u.right_edge();
    let w = end - a;
    u.cover();
    u.heading(
        "crest",
        &format!("Expedition {id}    /    Battle report"),
        "Party performance",
    );
    u.close();
    let Some(r) = s.game.receipts.iter().find(|r| r.id == id) else {
        return;
    };
    let Some(v) = &r.report else {
        u.hint(
            202.,
            "book",
            "Earlier visit",
            "This visit predates detailed battle statistics.",
        );
        return;
    };
    u.link(
        end - 244.,
        47.,
        141.,
        "L",
        "Battle log",
        Go(Trace(id, from_return)),
    );
    u.link(
        end - 391.,
        47.,
        137.,
        "M",
        "Route map",
        Go(Survey(r.route, Some(id))),
    );
    let fade = (s.panel_age / 0.24).clamp(0.2, 1.);
    let base = u.painter.opacity();
    u.painter.set_opacity(base * fade);
    let who = 249. + u.extra() * 0.47;
    let pitch = (w - who - 9.) / 6.;
    u.flat(rect(a, 106., w, 315.), alpha(NIGHT, 243));
    u.label(
        a + 12.,
        124.,
        who - 17.,
        &c.road.routes[&r.route].title,
        GOLD,
    );
    u.small(
        a + 12.,
        142.,
        who - 17.,
        &format!("{} of {SEATS} positions filled", r.party.len()),
        PALE,
    );
    for (n, (title, icon)) in [
        ("Hits", "thrust"),
        ("Damage", "sword"),
        ("Taken", "fire"),
        ("Blocked", "shield"),
        ("Healing", "mend"),
        ("HP left", "heart"),
    ]
    .iter()
    .enumerate()
    {
        let x = a + who + pitch * n as f32;
        u.mark(icon, x + pitch * 0.5, 118., 18., GOLD);
        u.text(
            x + pitch * 0.5,
            139.,
            pitch - 8.,
            title,
            LABEL,
            16.6,
            PALE,
            MID,
        );
    }
    let zero = Contribution::default();
    const STEP: f32 = 44.;
    for (i, slot) in recorded_slots(&r.party).into_iter().enumerate() {
        let y = 156. + (i as f32 + 0.5) * STEP;
        let area = rect(a, y - 21., w, 42.);
        let active = slot.is_some();
        let muted = Ink::from_rgb(149, 161, 178);
        u.flat(
            area,
            if active {
                NAVY
            } else {
                Ink::from_rgb(12, 17, 26)
            },
        );
        u.text(
            a + 17.,
            y,
            24.,
            digit(i),
            SANS,
            14.,
            if active { GOLD } else { muted },
            MID,
        );
        for n in 0..6 {
            let x = a + who + pitch * n as f32;
            u.line(
                x,
                area.top() + 4.,
                x,
                area.bottom() - 4.,
                alpha(PALE, 40),
                0.8,
            );
            if !active {
                u.text(x + pitch * 0.5, y, pitch - 9., "—", SANS, 14., muted, MID);
            }
        }
        let Some(f) = slot else {
            u.ring(a + 54., y, 14.8, 1., alpha(muted, 111));
            u.small(a + 82., y, who - 92., "Open position", muted);
            continue;
        };
        let row = v.party.get(&f.actor).unwrap_or(&zero);
        let region = Rect::from_min_max(area.min, pos2(a + who - 5., area.bottom()));
        let target = u.hit(region, digit(i), Go(Profile(f.actor)));
        u.reserve(region);
        u.tip(
            c.name(f.actor),
            "Open the current profile. These numbers describe the recorded battle.",
        );
        if target {
            u.edge(region, GOLD, 1.);
        }
        u.portrait(avatar(f.actor), a + 54., y, 39.);
        u.body(a + 82., y - 9., who - 124., c.name(f.actor), 18.5, WHITE);
        u.label(
            a + 82.,
            y + 10.,
            who - 124.,
            if f.actor == Person::Copper {
                "Companion"
            } else {
                c.role_name(f.class)
            },
            GOLD,
        );
        for (n, num) in [
            row.hits,
            row.damage,
            row.taken,
            row.stopped,
            row.healed,
            f.hp,
        ]
        .into_iter()
        .enumerate()
        {
            let x = a + who + pitch * n as f32;
            u.text(
                x + pitch * 0.5,
                y,
                pitch - 9.,
                &num.to_string(),
                SANS,
                19.5,
                match n {
                    1 => GOLD,
                    4 => MINT,
                    5 if num == 0 => ROSE,
                    _ => WHITE,
                },
                MID,
            );
        }
    }
    let y = 425.;
    u.rule(a, y, w);
    let other = previous(&s.game, r);
    let vals = |row: &BattleReport, wins| [row.damage(), row.assist, row.best, wins];
    let old = other.and_then(|p| p.report.as_ref().map(|o| vals(o, p.wins)));
    let vals = vals(v, r.wins);
    for (i, (name, icon)) in [
        ("Total damage", "sword"),
        ("Assist damage", "flash"),
        ("Strongest hit", "cleave"),
        ("Fights won", "finish"),
    ]
    .into_iter()
    .enumerate()
    {
        let slot = rect(a + i as f32 * w / 4., y + 8., w / 4. - 7., 58.);
        measure(u, icon, name, &vals[i].to_string(), slot, GOLD);
        if let Some(o) = old {
            deltas(u, slot.right() - 12., slot.bottom() - 18., o[i], vals[i]);
        }
    }
    if let Some(p) = other {
        u.small(a,y+102.,w-13.,&format!("Change since expedition {} with the same party on this route. Runs can differ in length.",p.id),PALE);
    }
    u.help_band = Some(rect(a + 210., 536., w - 549., 82.));
    u.link(a, 577., 196., "T", "How to read this", Action::Explain);
    let note = "Damage includes assists once. Taken is HP lost. Blocked includes armour, guard and parries. A catch can end a fight early.";
    if s.topic == 1 {
        u.paragraph(rect(a + 210., 537., w - 549., 81.), note, 16., PALE, true);
    } else {
        u.tip("Party performance", note);
    }
    u.painter.set_opacity(base);
    u.cmd(
        end - 308.,
        560.,
        294.,
        "E",
        if from_return {
            "Close   /   Back to report"
        } else {
            "Close   /   Back to history"
        },
        !u.controller,
        Action::Back,
    );
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_six_formation_positions_keep_their_recorded_gap_or_legacy_order() {
        let c = Data::bundled().unwrap();
        let g = Game::new(&c, 7, 100);
        let seats: [Fighter; SEATS] = std::array::from_fn(|i| {
            let mut f = g.fighter(&c, Person::Hero);
            f.slot = i as u8;
            f.hp = 10 + i as u32;
            f
        });
        for len in 1..=SEATS {
            let slots = recorded_slots(&seats[..len]);
            for (i, &value) in slots.iter().enumerate() {
                assert_eq!(value, seats[..len].get(i));
            }
        }
        let mut sparse = [seats[5].clone(), seats[0].clone(), seats[2].clone()];
        assert_eq!(
            recorded_slots(&sparse).map(|f| f.map(|v| v.hp)),
            [Some(10), None, Some(12), None, None, Some(15)]
        );
        for f in &mut sparse {
            f.slot = 0;
        }
        assert_eq!(
            recorded_slots(&sparse).map(|f| f.map(|v| v.hp)),
            [Some(15), Some(10), Some(12), None, None, None]
        );
    }

    #[test]
    fn tally_steps_from_zero_to_the_receipt_in_under_two_seconds() {
        for slot in 0..8 {
            for n in [0, 1, 2, 14, 244, 25412, u32::MAX] {
                let mut previous = 0;
                for tick in 0..=120 {
                    let d = Deal::new(tick as f32 / 60., slot);
                    let counted = d.count(n);
                    assert!((previous..=n).contains(&counted));
                    if d.age == 0. {
                        assert_eq!(counted, 0);
                    }
                    if n <= 14 {
                        assert!(counted - previous <= 1);
                    }
                    assert_eq!(Deal { lost: true, ..d }.count(n), counted);
                    previous = counted;
                }
                assert_eq!(previous, n);
                assert_eq!(Deal::new(8., slot).count(n), n);
            }
        }
        assert_eq!(Deal::new(0.8, 0).count(2), 1);
        assert_eq!(Deal::new(0.8, 7).count(2), 0);
    }

    #[test]
    fn reward_reveal_is_bounded_and_the_button_never_meets_the_quantity() {
        for i in 0..8 {
            for n in [1, 2, 14, 244, 25412, u32::MAX] {
                let mut last = 0.;
                for tick in 0..=120 {
                    let d = Deal::new(tick as f32 / 60., i);
                    assert_eq!(d.change(n), format!("+{n}"));
                    assert_eq!(Deal { lost: true, ..d }.change(n), format!("−{n}"));
                    assert!((last..=1.).contains(&d.entry));
                    last = d.entry;
                    for w in [94., 135., 220.] {
                        let slot = rect(100., 20., w, 111.);
                        let badge = amount_socket(slot, d.offset(slot));
                        let focus = super::super::system::socket(slot);
                        assert_eq!(focus.y, slot.center().y);
                        assert_eq!(slot.right() - focus.x, super::super::system::INSET);
                        assert!(slot.shrink(12.).contains(focus));
                        assert!(focus.distance(badge) > 12. + 17.);
                    }
                }
                assert_eq!(last, 1.);
            }
        }
        assert!(Deal::new(0.35, 0).entry > 0.98);
        assert_eq!(Deal::new(0.35, 7).entry, 0.);
    }
}
