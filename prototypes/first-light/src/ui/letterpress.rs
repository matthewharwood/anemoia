//! Letterpress commands. The red ribbon marks the main offer. The paper
//! face marks the player's choice. Both stay inside the same printed edge.
use super::*;
use egui::{Rect, Shape, Stroke, pos2};

const PAPER: Ink = Ink::from_rgb(247, 232, 195);
const TYPE: Ink = Ink::from_rgb(20, 30, 40);
const BRASS: Ink = Ink::from_rgb(147, 119, 75);
const WINE: Ink = Ink::from_rgb(145, 34, 43);

fn polygon(u: &Pad, points: &[(f32, f32)], ink: Ink) {
    u.painter.add(Shape::convex_polygon(
        points.iter().map(|&(x, y)| u.p(x, y)).collect(),
        ink,
        Stroke::NONE,
    ));
}

pub(super) fn sheet(u: &Pad, r: Rect, ink: Ink) {
    let (l, t, b, e) = (r.left(), r.top(), r.bottom(), r.right());
    let cut = 6_f32.min(r.height() * 0.22);
    polygon(
        u,
        &[
            (l, t + cut),
            (l + cut, t),
            (e, t),
            (e, b - cut),
            (e - cut, b),
            (l, b),
        ],
        ink,
    );
}

fn face(u: &Pad, r: Rect, primary: bool, focused: bool, hover: bool) {
    let (x, y, end, base) = (r.left(), r.top(), r.right(), r.bottom());
    let edge = if focused {
        Ink::from_rgb(255, 247, 216)
    } else if hover {
        GOLD
    } else if primary {
        BRASS
    } else {
        Ink::from_rgb(92, 105, 116)
    };
    let wash = Ink::from_rgb(36, 50, 62);
    let fill = if focused {
        PAPER
    } else if hover {
        wash
    } else if primary {
        Ink::from_rgb(64, 31, 37)
    } else {
        Ink::from_rgb(14, 23, 34)
    };
    sheet(u, r, edge);
    sheet(u, r.shrink(1.), fill);
    if !focused {
        u.across(
            r.shrink2(egui::vec2(7., 1.)),
            if primary {
                Ink::from_rgb(104, 35, 41)
            } else {
                alpha(wash, 90)
            },
            CLEAR,
        );
    }
    if primary {
        polygon(
            u,
            &[
                (x + 1., y + 6.5),
                (x + 6.5, y + 1.),
                (x + 9., y + 1.),
                (x + 9., base - 1.),
                (x + 1., base - 1.),
            ],
            Ink::from_rgb(182, 46, 48),
        );
        u.gem(x + 5., r.center().y, 2.45, GOLD);
    }
    if focused {
        u.line(x + 8., y + 3., end - 4., y + 3., BRASS, 0.65);
        u.line(x + 3., base - 3., end - 8., base - 3., BRASS, 0.65);
        if !u.controller && !u.reply {
            diamond(u, r);
        }
    }
}

fn diamond(u: &Pad, r: Rect) {
    for (radius, color) in [(6., WINE), (3.9, PAPER), (2.15, WINE)] {
        u.gem(r.right() - 18., r.center().y, radius, color);
    }
}

/// Keep margins stable on focus. Numeric replies use the story face. The
/// solid paper and ink need no second, offset copy of the letters.
pub(super) fn command(
    u: &Pad,
    index: usize,
    label: &str,
    primary: bool,
    mark: Option<&str>,
    focused: bool,
    hover: bool,
) {
    let r = u.slants[&index];
    let (_, key, action) = &u.targets[index];
    let y = r.center().y;
    // Keep a quiet line between spoken choices. A selected or hovered
    // row still uses the same full Letterpress face, as does recruitment.
    let answer = matches!(
        action,
        Action::Reply(..)
            | Action::Give(_)
            | Action::Tip(_)
            | Action::Ask
            | Action::Then(Cmd::Visit(..), _)
            | Action::Go(Panel::ConfirmInvite(_) | Panel::Family)
    );
    if u.reply && answer && !primary && !focused && !hover {
        // Opaque so this also clears the paper face after a pad step.
        sheet(u, r, Ink::from_rgb(15, 24, 34));
        u.across(
            rect(r.left() + 8., r.bottom() - 1., r.width() - 16., 1.),
            alpha(PALE, 86),
            CLEAR,
        );
    } else {
        face(u, r, primary, focused, hover);
    }
    let mut left = r.left() + 17.;
    if u.controller {
        if !focused && !key.is_empty() {
            let p = pos2(r.right() - 25., y);
            let shortcut = u.shortcut(key, Some(action));
            if !shortcut.is_empty() {
                pointer::badge(u, p, shortcut, false);
            } else {
                u.gem(p.x, p.y, 4., alpha(PALE, 161));
                u.gem(p.x, p.y, 2., NIGHT);
            }
        }
    } else if !key.is_empty() {
        let x = r.left() + 16.;
        left = x + u.keycap(key, x, y, focused || hover) + 10.;
    }
    if let Some(symbol) = mark {
        u.mark(
            symbol,
            left + 9.,
            y,
            18.,
            if focused {
                WINE
            } else if primary {
                WHITE
            } else {
                GOLD
            },
        );
        left += 26.;
    }
    let right = if u.controller { 44. } else { 27. };
    // A numbered reply belongs to the conversation. Keep the portable
    // typography and unrelated numbered menus on their original faces.
    let reply = matches!(action, Action::Reply(..)) && u.lib.studio_faces;
    let (font, size) = if !reply && key.parse::<u8>().is_ok() {
        (BODY, 18.)
    } else {
        (u.lib.face(COMMAND, SANS), 16.5)
    };
    let color = if focused { TYPE } else { WHITE };
    let confirm = u.reply && focused && !u.controller;
    if u.reply
        && matches!(
            action,
            Action::Reply(..) | Action::Ask | Action::AdvanceLine
        )
    {
        // Use two baselines before shrinking a long answer into fine print.
        // Fit the actual ink, which can differ from the font’s line height.
        let available = (r.right() - left - right) * u.scale;
        let family = egui::FontFamily::Name(font.into());
        for point in [14., 13.5, 13.] {
            let face = egui::FontId::new(point * u.scale, family.clone());
            let words = u.painter.layout(label.to_owned(), face, color, available);
            if words.rows.len() == 1 {
                break;
            }
            let ink = words.mesh_bounds;
            if words.rows.len() == 2
                && ink.height() <= (r.height() - 2.) * u.scale
                && ink.width() <= available
            {
                u.painter
                    .galley(u.p(left, y) - egui::vec2(0., ink.center().y), words, color);
                if confirm {
                    diamond(u, r);
                }
                return;
            }
        }
    }
    let end = inscription(
        u,
        pos2(left, y - 0.5),
        r.right() - left - right,
        label,
        font,
        size,
        color,
    );
    if confirm {
        // Fit the answer first. Use only spare room for Enter, keeping the shortcut and price intact.
        if key != "Enter" && end + 56. <= r.right() {
            inscription(
                u,
                pos2(r.right() - 49., y - 0.5),
                39.,
                "ENTER",
                u.lib.face(KEYS, LABEL),
                14.4,
                WINE,
            );
        } else {
            diamond(u, r);
        }
    }
}

fn inscription(
    u: &Pad,
    at: egui::Pos2,
    room: f32,
    label: &str,
    font: &str,
    size: f32,
    color: Ink,
) -> f32 {
    let width = room.max(1.) * u.scale;
    let layout = |n| {
        u.painter.layout_no_wrap(
            label.to_owned(),
            egui::FontId::new(n, egui::FontFamily::Name(font.into())),
            color,
        )
    };
    let mut galley = layout(size * u.scale);
    if galley.size().x > width {
        galley = layout(size * u.scale * width / galley.size().x * 0.98);
    }
    let p = u.p(at.x, at.y) - egui::vec2(0., galley.size().y * 0.5);
    let end = at.x + galley.mesh_bounds.right() / u.scale;
    u.painter.galley(p, galley, color);
    end
}

/// A directional step or return may change the recipient after registration.
/// Only repaint the faces whose state changed in this very pass.
pub(super) fn resolve(u: &Pad, active: Option<usize>) {
    for (&i, prompt) in &u.prompts {
        // The Ward's quick action can suggest Nella while A leads to Venn.
        // Paint each card once, after navigation, using the same paper as A.
        if let system::Prompt::Contact {
            portrait,
            name,
            verb,
            ready,
        } = prompt
        {
            let r = u.targets[i].0;
            let focused = active == Some(i);
            face(u, r, false, focused, false);
            u.portrait(portrait, r.left() + 22., r.top() + 25., 35.);
            let x = r.left() + 45.;
            inscription(
                u,
                pos2(x, r.top() + 13.5),
                114.,
                name,
                BODY,
                16.,
                if focused { TYPE } else { WHITE },
            );
            inscription(
                u,
                pos2(x, r.top() + 36.),
                r.width() - 45. - system::GLYPH_SPACE,
                verb,
                LABEL,
                14.,
                if focused {
                    WINE
                } else if *ready {
                    MINT
                } else {
                    GOLD
                },
            );
            continue;
        }
        let system::Prompt::Command {
            primary,
            label,
            mark,
        } = prompt
        else {
            continue;
        };
        let was = u.pointer.is_some_and(|p| u.targets[i].0.contains(p));
        if was != (active == Some(i)) {
            command(u, i, label, *primary, mark.as_deref(), !was, false);
        }
    }
}
