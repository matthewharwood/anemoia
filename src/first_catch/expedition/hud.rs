use super::*;
use crate::map::{GOLD, PAPER, PINK, SKY};
use anemoia::expedition::{ABSORBED, HEALTH, SWEPT};
use bevy_egui::{
    EguiContexts,
    egui::{self, Align2, Color32 as Ink, FontId, Pos2, Rect, Stroke, Ui, pos2, vec2},
};
const NIGHT: Ink = Ink::from_rgba_premultiplied(12, 31, 29, 237);
const TEAL: Ink = Ink::from_rgb(25, 64, 55);
const RETURNS: [&str; 5] = [
    "Return",
    "Run complete",
    "Bag full",
    "Escaped · all finds kept",
    "Party exhausted",
];
const ROUTES: [&str; 3] = ["Auto", "Spring", "Lantern"];
const ENCOUNTERS: [&str; 3] = ["Scout", "Sentry", "Guardian"];

fn counted(n: u32, name: &str) -> String {
    format!("{n} {name}{}", if n == 1 { "" } else { "s" })
}

fn recent([kind, actor, amount, _]: [u32; 4]) -> String {
    let i = actor as usize;
    match kind {
        1 => format!("{} struck for {amount}", PARTY[i]),
        2 if amount == 0 => format!("{} blocked the blow", PARTY[i]),
        2 => format!("{} lost {amount} HP", PARTY[i]),
        3 => format!("{} cleared · +{amount} brass", ENCOUNTERS[i]),
        4 => format!("Ripple {amount} of 3"),
        5 => format!("Lifted cup · +{amount} guard"),
        6 => format!("Spring · {} +{amount} HP", PARTY[i]),
        7 => format!("Lantern · +{amount} guard"),
        8 => RETURNS[i].into(),
        9 => format!("Claimed {amount} brass"),
        10 => "Gift left in the clearing".into(),
        11 => format!("{} approached", ENCOUNTERS[i]),
        12 => format!("{} route selected", ROUTES[i]),
        13 => match amount {
            1 => "Bestiary · Scout target revealed",
            3 => "Bestiary · Guardian tactic revealed",
            _ => "Bestiary · +2 damage unlocked",
        }
        .into(),
        ABSORBED | SWEPT => {
            let effect = if kind == ABSORBED {
                "Guard"
            } else {
                "Surge · guard"
            };
            let hp = amount & 255;
            let guard = amount >> 8;
            let loss = if hp == 0 {
                "safe".into()
            } else {
                format!("−{hp} HP")
            };
            format!("{effect} −{guard} · {} {loss}", PARTY[i])
        }
        _ => String::new(),
    }
}

fn rect(x: f32, y: f32, w: f32, h: f32) -> Rect {
    Rect::from_min_size(pos2(x, y), vec2(w, h))
}
fn text(ui: &Ui, p: Pos2, body: impl ToString, c: Ink, size: f32) {
    ui.painter().text(
        p,
        Align2::LEFT_CENTER,
        body.to_string(),
        FontId::proportional(size),
        c,
    );
}
fn bar(ui: &Ui, r: Rect, ratio: f32, ink: Ink) {
    ui.painter().rect_filled(r, 2., TEAL);
    let length = r.width() * ratio.clamp(0., 1.);
    if length > 0. {
        ui.painter().rect_filled(
            Rect::from_min_size(r.min, vec2(length, r.height())),
            2.,
            ink,
        );
    }
}

pub(super) fn draw(mut ctx: EguiContexts, mut visit: ResMut<Visit>) -> Result {
    let ctx = ctx.ctx_mut()?;
    let s = &*visit;
    let t = &s.trip;
    let info = &PLACES[t.stage as usize];
    let mut clicked = 0;
    crate::map::root(ctx, "Expedition", |ui, bounds| {
        if !s.ready || s.warm_frames < SETTLED {
            ui.painter()
                .rect_filled(bounds, 0., Ink::from_rgb(12, 31, 29));
            let retry = !s.ready && s.loading_seconds >= RETRY_AFTER;
            let (message, detail) = if retry {
                (
                    "Still waiting for the guardian",
                    "Enter to retry    ·    Esc to leave",
                )
            } else {
                ("Entering the clearing", info.place.as_str())
            };
            for (dy, label, color, size) in [
                (-26., "A N E M O I A", GOLD, 14.),
                (6., message, PAPER, 25.),
                (42., detail, SKY, 15.),
            ] {
                ui.painter().text(
                    bounds.center() + vec2(0., dy),
                    Align2::CENTER_CENTER,
                    label,
                    FontId::proportional(size),
                    color,
                );
            }
            return;
        }
        let w = bounds.width();
        let h = bounds.height();
        let margin = (w * 0.024).clamp(10., 40.);
        let left = margin;
        let right = w - margin;
        let y = margin;
        let small = w < 920.;
        let width = if small { 234. } else { 292. };
        let pane = |ui: &Ui, r: Rect| {
            ui.painter().rect_filled(r, 8., NIGHT);
        };
        pane(ui, rect(left, y, width, 90.));
        text(
            ui,
            pos2(left + 15., y + 18.),
            format!(
                "ANEMOIA     /     {:02}     {}",
                t.stage + 1,
                info.place.to_uppercase()
            ),
            GOLD,
            11.,
        );
        text(ui, pos2(left + 15., y + 45.), &info.boss, PAPER, 23.);
        let title = if !s.ready {
            "Entering the clearing".to_string()
        } else {
            match t.phase {
                CAMP => format!("{} brass     ·     Lens {} / 8", t.book.brass, t.book.rank),
                CLAIM => RETURNS[t.reason as usize].into(),
                _ => format!(
                    "{}    ·    {} / {}",
                    ["Scout", "Sentry", "Guardian"][t.wave as usize],
                    t.foe,
                    t.max_foe()
                ),
            }
        };
        text(ui, pos2(left + 15., y + 70.), title, SKY, 14.);
        if t.phase == RUN || t.phase == HOLD {
            bar(
                ui,
                rect(left + 15., y + 81., width - 30., 3.),
                t.foe as f32 / t.max_foe() as f32,
                PINK,
            );
        }
        let roster = right - width;
        let seen = t.book.seen[t.stage as usize];
        let milestone = match seen {
            0 => "0 / 1   Scout".into(),
            1..=2 => format!("{seen} / 3   Tactic"),
            3..=5 => format!("{seen} / 6   +2 hit"),
            _ => "+2 active".into(),
        };
        let ey = y + 100.;
        pane(ui, rect(left, ey, width, 98.));
        text(ui, pos2(left + 14., ey + 15.), "RECENT", GOLD, 11.);
        text(ui, pos2(left + 88., ey + 15.), milestone, SKY, 12.);
        for i in 0..3 {
            let line = if i < t.events as usize {
                recent(t.trail[i])
            } else if t.events == 0 {
                [
                    "The party travels on its own.",
                    "B chooses a route in battle.",
                    "X escapes with all finds.",
                ][i]
                    .to_owned()
            } else {
                String::new()
            };
            text(
                ui,
                pos2(left + 14., ey + 38. + i as f32 * 22.),
                line,
                if i == 0 { PAPER } else { SKY },
                14.,
            );
        }
        pane(ui, rect(roster, y, width, 133.));
        text(
            ui,
            pos2(roster + 14., y + 16.),
            format!("PARTY     /     {} guard", t.shield),
            GOLD,
            12.,
        );
        for i in 0..3 {
            let k = (i + t.lead as usize) % 3;
            let top = y + 41. + i as f32 * 33.;
            let active = if t.hp[k] == 0 {
                PINK
            } else if i == 0 {
                GOLD
            } else {
                PAPER
            };
            text(ui, pos2(roster + 14., top), PARTY[k], active, 15.);
            text(
                ui,
                pos2(roster + 86., top),
                format!("{} / {}", t.hp[k], HEALTH[k]),
                PAPER,
                13.,
            );
            text(
                ui,
                pos2(right - 68., top),
                counted(if t.phase == CAMP { 0 } else { t.hits[k] }, "hit"),
                SKY,
                12.,
            );
            bar(
                ui,
                rect(roster + 14., top + 12., width - 28., 3.),
                t.hp[k] as f32 / HEALTH[k] as f32,
                SKY,
            );
        }
        let mut button = |ui: &mut Ui, r: Rect, label: &str, action: u32| {
            let response = ui.interact(
                r,
                egui::Id::new(("expedition", action)),
                egui::Sense::click(),
            );
            let main = action == 1;
            ui.painter().rect_filled(
                r,
                5.,
                if response.hovered() {
                    SKY
                } else if main {
                    GOLD
                } else {
                    TEAL
                },
            );
            let ink = if response.hovered() || main {
                NIGHT
            } else {
                PAPER
            };
            ui.painter().text(
                r.center(),
                Align2::CENTER_CENTER,
                label,
                FontId::proportional(if small { 12. } else { 14. }),
                ink,
            );
            if response.clicked() {
                clicked = action;
            }
        };
        let pos_y = h - margin - 120.;
        let breadth = (w - margin * 2.).min(960.);
        let x = (w - breadth) * 0.5;
        pane(ui, rect(x, pos_y, breadth, 120.));
        let limit = match t.limit {
            0 => "To capacity",
            1 => "One run",
            _ => "Three runs",
        };
        let description = match t.phase {
            CAMP => format!(
                "{} leads    /    {}    ·    {}    ·    Stops after {}",
                PARTY[t.lead as usize],
                ["Stronger guard", "Greater healing", "Faster turns"][t.lead as usize],
                limit,
                match t.limit {
                    0 => "9 finds",
                    1 => "1 guardian",
                    _ => "3 guardians",
                }
            ),
            CLAIM => format!(
                "{} cleared    ·    {}    ·    {} brass waiting    ·    {}",
                counted(t.wins, "guardian"),
                counted(t.bag, "find"),
                t.pending,
                if t.kept == 2 {
                    &info.memory
                } else if t.kept == 1 {
                    "Cup spent on guard."
                } else if t.book.gifts & (1 << t.stage) != 0 {
                    "Your earlier gift remains."
                } else if t.kept == 0 && t.ripples == 3 {
                    "A sealed cup awaits your choice."
                } else {
                    "Ready to return."
                }
            ),
            _ => {
                let event = if t.phase == HOLD {
                    "Wheel held".to_string()
                } else if t.foe == 0 {
                    "Crossing the clearing".into()
                } else if t.wave < 2 {
                    [
                        "Auto · optional fork",
                        "Spring · up to +18 HP",
                        "Lantern · +20 guard",
                    ][t.path as usize]
                        .into()
                } else {
                    format!("{} · Guardian", ROUTES[t.path as usize])
                };
                format!(
                    "{event}     /     {} of 9 finds    ·    {} brass pending    ·    {}",
                    t.bag,
                    t.pending,
                    if t.kept == 1 {
                        "Cup lifted".into()
                    } else {
                        format!("{} / 3 ripples", t.ripples)
                    }
                )
            }
        };
        text(
            ui,
            pos2(x + 14., pos_y + 18.),
            description,
            PAPER,
            if small { 12. } else { 15. },
        );
        if matches!(t.phase, RUN | HOLD) {
            let count = t.ripples as usize;
            for i in 0..3 {
                let progress = if i < count {
                    1.
                } else if i == count && t.kept == 0 {
                    t.wheel as f32 / t.delay() as f32
                } else {
                    0.
                };
                let color = if t.kept == 0 { GOLD } else { SKY };
                bar(
                    ui,
                    rect(
                        x + 13. + (breadth - 21.) * i as f32 / 3.,
                        pos_y + 29.,
                        (breadth - 36.) / 3.,
                        2.,
                    ),
                    progress,
                    color,
                );
            }
        }
        let speed = format!("T   ×{}", s.speed);
        let camera = format!("C   {}", ["Shoulder", "First person", "Top down"][s.camera]);
        let main = match t.phase {
            CAMP => "Space   Depart",
            RUN => "Space   Hold",
            HOLD => "Space   Resume",
            _ => "Space   Claim",
        };
        let actions = match t.phase {
            CAMP => vec![
                (1, main),
                (2, "L   Change lead"),
                (3, "R   Repeat"),
                (9, "A   Previous"),
                (4, "D   Next"),
                (5, "U   Polish lens"),
            ],
            CLAIM => vec![(1, main), (8, "G   Give sound")],
            _ => vec![
                (1, main),
                (14, "B   Route"),
                (7, "E   Lift cup"),
                (6, "X   Escape · keep all"),
            ],
        };
        let cell = (breadth - 18.) / actions.len() as f32;
        for (i, (a, l)) in actions.iter().enumerate() {
            let r = rect(x + 12. + i as f32 * cell, pos_y + 36., cell - 6., 34.);
            let inactive = match a {
                4 | 9 => t.book.opened == 0,
                5 => t.book.brass < t.price() || t.book.rank == 8,
                7 => t.ripples == 0 || t.kept != 0 || t.foe == 0 || t.shield >= 84,
                8 => t.ripples < 3 || t.kept != 0 || t.book.gifts & (1 << t.stage) != 0,
                14 => t.wave == 2,
                _ => false,
            };
            let label = match a {
                14 if inactive => format!("{} route", ROUTES[t.path as usize]),
                14 => format!("B   Route · {}", ROUTES[t.path as usize]),
                5 if t.book.rank == 8 => "Lens complete".into(),
                5 => format!("U   Polish · {}", t.price()),
                7 if t.kept == 1 => "Cup used".into(),
                7 if t.foe == 0 => "Lift in the next fight".into(),
                7 if t.shield == 84 => "Guard full".into(),
                7 => format!("E   Lift · +{} guard", (t.ripples * 12).min(84 - t.shield)),
                8 if t.kept == 2 => "Sound given".into(),
                8 if t.book.gifts & (1 << t.stage) != 0 => "Gift remembered".into(),
                8 if inactive => "No sealed cup".into(),
                _ => l.to_string(),
            };
            if inactive {
                ui.painter().text(
                    r.center(),
                    Align2::CENTER_CENTER,
                    label,
                    FontId::proportional(13.),
                    Ink::from_rgb(156, 178, 165),
                );
            } else {
                button(ui, r, &label, *a);
            }
        }
        for (i, (l, a)) in [
            (camera.as_str(), 10),
            (speed.as_str(), 12),
            (
                if s.journal {
                    "J   Close notes"
                } else {
                    "J   Field notes"
                },
                11,
            ),
        ]
        .iter()
        .enumerate()
        {
            let cell = (breadth - 18.) / 3.;
            button(
                ui,
                rect(x + 12. + i as f32 * cell, pos_y + 77., cell - 6., 31.),
                l,
                *a,
            );
        }
        if !s.warning.is_empty() {
            text(ui, pos2(left, y + 212.), &s.warning, PINK, 14.);
        }
        if s.journal {
            let last = t.receipt;
            let extra = if last.reason > 0 { 54. } else { 0. };
            let left = if w > 970. {
                (w - 411.) / 2.
            } else {
                right - 411.
            };
            let top = (pos_y - 310. - extra).max(8.);
            let r = rect(left, top, 411., 300. + extra);
            pane(ui, r);
            let note = |y: f32, txt: &str, c| text(ui, pos2(left + 16., top + y), txt, c, 14.);
            note(
                21.,
                &format!(
                    "BESTIARY     /     {}     ·     {}",
                    info.boss,
                    counted(seen, "win")
                ),
                GOLD,
            );
            note(
                48.,
                if seen >= 1 {
                    "1    Scouts favor the lead. Every third hit shifts."
                } else {
                    "1    Reveal scout targeting"
                },
                PAPER,
            );
            note(
                70.,
                if seen >= 3 {
                    &info.trick
                } else {
                    "3    Reveal this guardian’s tactic"
                },
                PAPER,
            );
            note(
                92.,
                if seen >= 6 {
                    "6    Active · +2 damage against this family"
                } else {
                    "6    Unlock +2 damage against this family"
                },
                SKY,
            );
            note(
                118.,
                "Venn guards. Nella heals. Copper speeds up turns.",
                PAPER,
            );
            note(
                140.,
                "Lift for guard or give three ripples before claiming.",
                PAPER,
            );
            note(
                162.,
                "Hold rewinds the partial ripple. Reading keeps time.",
                PAPER,
            );
            ui.painter().line_segment(
                [pos2(left + 15., top + 180.), pos2(left + 393., top + 180.)],
                Stroke::new(1., TEAL),
            );
            note(
                198.,
                "B   At the guardian, restore up to 18 HP or gain 20 guard.",
                SKY,
            );
            note(
                220.,
                &format!(
                    "{} completed   ·   X escapes with all finds",
                    counted(t.book.clears[t.stage as usize], "journey")
                ),
                SKY,
            );
            note(
                245.,
                if t.book.gifts & (1 << t.stage) != 0 {
                    &info.memory
                } else {
                    "The place is waiting for its sound."
                },
                GOLD,
            );
            if last.reason > 0 {
                note(
                    268.,
                    &format!(
                        "Last return   /   {}   ·   {}",
                        PLACES[last.stage as usize].boss, RETURNS[last.reason as usize]
                    ),
                    GOLD,
                );
                let cup = ["", "   ·   Guard", "   ·   Gift"][last.kept as usize];
                note(
                    289.,
                    &format!(
                        "{} cleared   ·   {}   ·   +{} brass{cup}",
                        counted(last.wins, "guardian"),
                        counted(last.bag, "find"),
                        last.brass
                    ),
                    SKY,
                );
            }
            note(
                277. + extra,
                "Esc   Close notes or leave the expedition",
                PAPER,
            );
        }
    });
    if clicked > 0 {
        visit.command = clicked;
    }
    Ok(())
}
