//! The wallet and a debit use one visual source. A brief trail connects
//! the free stock to the recipient. Numbers here never mutate inventory.
use super::*;
use crate::desktop::payment::{Debit, Payment, VISIBLE};
use egui::{Pos2, pos2};

/// One route to the same bag in the world, conversation, field and reports.
/// The purse counts banked brass. Only old instant replays need to
/// subtract their already banked result while the picture catches up.
fn wallet(u: &mut Pad, s: &Play, at: Pos2) {
    let g = &s.game;
    let delayed = s
        .cast_age
        .zip(g.pond.last.as_ref())
        .filter(|(age, _)| g.pond.shore.is_none() && *age < crate::presentation::pond::BANK);
    let free = delayed.is_none()
        && (s.panel != Panel::Pond
            || g.pond.shore.is_none()
            || s.cast_age
                .is_some_and(|t| t > crate::presentation::pond::BANK));
    let bank = g
        .amount("brass")
        .saturating_sub(delayed.map_or(0, |(_, v)| v.brass));
    let area = rect(at.x - 90., at.y - 14., 180., 28.);
    let open = s.panel == Panel::Stores;
    let over = free && u.hit(area, "I", Action::Inventory);
    let color = if over || open { MINT } else { GOLD };
    let x = area.left();
    let y = at.y;
    u.grad(area, [alpha(if over { NAVY } else { NIGHT }, 239); 4], 6.);
    u.line(x + 6., y + 14., x + 174., y + 14., alpha(color, 187), 1.15);
    u.mark("bag", x + 17., y, 21., color);
    u.text(
        x + 33.,
        y,
        39.,
        if open { "Close" } else { "Bag" },
        SANS,
        14.5,
        WHITE,
        LEFT,
    );
    u.icon("coin", x + 82., y, 18.);
    u.text(x + 96., y, 48., &bank.to_string(), LABEL, 15., GOLD, LEFT);
    if free {
        if u.controller {
            u.reserve(area);
        } else {
            u.keycap("I", x + 149., y, over);
        }
        // Back restores Bag focus directly above the retreat question.
        // The live review already explains how to inspect the pack.
        if s.panel == Panel::Leave && g.expedition.is_some() {
            return;
        }
        // During travel the wallet sits directly above the mission and timed
        // prompts. Keep the button available, with extra help only at rest.
        if s.panel == Panel::World
            && let Some(t) = &g.expedition
        {
            if !g.paused
                || t.fork_left().is_some()
                || matches!(t.phase, Phase::Offer { .. } | Phase::Crossing { .. })
            {
                return;
            }
            // On the regular pause screen, mirror the supply strip under
            // the map and help links. A tooltip below Bag hides the title.
            u.help_band = Some(rect(u.right_edge() - 448., 313., 438., 86.));
        }
        u.tip(
            if open { "Return" } else { "Your bag" },
            if open {
                "Close inventory and return where you left off."
            } else if g.expedition.is_some() {
                "Travel pauses while the Bag is open. Compare home stock with unsaved finds."
            } else {
                "Your brass balance and shared inventory. Worn items stay with their owner."
            },
        );
    }
}

fn detail(u: &Pad, s: &Play, debit: &Debit, crafts: u32, x: f32, y: f32, balance: &str) {
    let (label, unit) = if let Some(id) = debit.specimen {
        let kind = &s.data.road.species[&debit.key];
        u.portrait(&kind.avatar, x + 15., y, 29.);
        (format!("{} №{id}", kind.name), "free")
    } else {
        let item = &s.data.rules.items[&debit.key];
        u.item_mark(&debit.key, &item.icon, x + 15., y, 22.);
        let total = debit.amount.saturating_mul(crafts.max(1));
        (format!("−{total} {}", item.name), balance)
    };
    u.text(x + 33., y, 132., &label, SANS, 15.4, GOLD, LEFT);
    u.right(x + 237., y, 64., &format!("{} {unit}", debit.left), WHITE);
}

// The wearer controls end at 93 and the comparison starts at 103.
// Follow the receipt's item column, carry a spark below the tabs, then
// open the full seal over the character. The landing keeps its old timing.
fn gear_path(mark: Pos2, body: Pos2, t: f32) -> Pos2 {
    let ease = |v: f32| {
        let u = v.clamp(0., 1.);
        u * u * (3. - 2. * u)
    };
    let cross = ease((t - 0.08) / 0.50);
    let fall = ease((t - 0.55) / 0.45);
    pos2(
        mark.x + (body.x - mark.x) * cross + 26. * (fall * std::f32::consts::PI).sin(),
        mark.y + (99. - mark.y) * ease(t / 0.10) + (body.y - 99.) * fall,
    )
}

fn gear_size(point: Pos2, size: f32) -> f32 {
    size.min((point.y - 99.).max(0.) * 1.45)
}

// Leave the purse on its right edge. Drop through the gap between
// the workbench title and wax, then turn below the three-material receipt.
fn craft_path(wallet: Pos2, art: Pos2, t: f32) -> Pos2 {
    let ease = |x: f32| {
        let x = x.clamp(0., 1.);
        x * x * (3. - 2. * x)
    };
    let start = pos2(wallet.x + 114., wallet.y + 34.);
    pos2(
        start.x + (art.x - start.x) * ease((t - 0.35) / 0.65),
        start.y + (art.y - start.y) * ease(t / 0.72),
    )
}

// The receipt carries the exact quantity. Send one seal per ingredient
// so fast purchases do not cover the new total or the recipe underneath.
fn craft_flight(u: &Pad, s: &Play, payment: &Payment, wallet: Pos2, age: f32) {
    let art = pos2(u.left() + (u.right_edge() - u.left()) * 0.74 + 18., 196.);
    for (i, debit) in payment.debits.iter().enumerate() {
        let elapsed = age - 0.14 * i as f32;
        if !(0.0..0.92).contains(&elapsed) {
            continue;
        }
        let t = (elapsed / 0.66).min(1.);
        let pos = craft_path(wallet, art, t);
        if t < 1. {
            let size = 20. + 10. * (t * std::f32::consts::PI).sin();
            for k in 1..=4 {
                let tail = craft_path(wallet, art, t - 0.02 * k as f32);
                u.gem(tail.x, tail.y, (5. - k as f32) * 0.65, alpha(GOLD, 155));
            }
            u.dot(pos.x, pos.y, size * 0.61, alpha(GOLD, 46));
            if let Some(item) = s.data.rules.items.get(&debit.key) {
                u.item_seal(&debit.key, &item.icon, pos.x, pos.y, size);
            } else if debit.specimen.is_some() {
                u.portrait(&s.data.road.species[&debit.key].avatar, pos.x, pos.y, size);
            }
        } else {
            let f = ((elapsed - 0.66) / 0.26).clamp(0., 1.);
            u.ring(
                art.x,
                art.y,
                10. + 17. * f,
                1.5,
                alpha(GOLD, ((1. - f) * 205.) as u8),
            );
        }
    }
}

// Gear and fitted tools can also name a person as their recipient.
fn gift_or_tip(v: &Payment) -> bool {
    v.recipient.is_some()
        && v.gear.is_none()
        && matches!(&v.debits[..], [d] if d.specimen.is_none())
}

fn trail(u: &Pad, s: &Play, payment: &Payment, at: Pos2) {
    let age = s.real_time - payment.at;
    if s.panel == Panel::Craft {
        craft_flight(u, s, payment, at, age);
        return;
    }
    let visit = payment.recipient.is_some() && s.panel.conversation() == payment.recipient;
    let gift = gift_or_tip(payment);
    if gift
        && s.game.expedition.is_none()
        && (matches!(s.panel, Panel::World | Panel::Board | Panel::Companions)
            || !visit && matches!(s.panel, Panel::Talk(_) | Panel::Answer(..)))
    {
        // Don't retarget an old gift to a menu or to someone else.
        return;
    }
    let shoulder = gift && visit && matches!(s.panel, Panel::Answer(..) | Panel::Talk(_));
    let destination = if shoulder {
        // Keep the moving seals in the gap between the portrait and text.
        // The cutouts sit lower as the sides of the frame open up.
        let room = u.extra();
        match payment.recipient {
            Some(Person::Kiva) => pos2(380. - room * 0.66, 257. + room * 0.102),
            Some(Person::Sela) => pos2(366. - room * 0.61, 218. + room * 0.102),
            Some(Person::Venn) => pos2(264. - room * 0.56, 235.),
            _ => pos2(322. - room * 0.50, 245.),
        }
    } else if visit {
        pos2(u.left() + 166., 224.)
    } else if matches!(s.panel, Panel::Gear(_)) {
        wardrobe::center(u)
    } else if s.panel == Panel::Pond {
        pos2(309., 354.)
    } else {
        pos2(512., 249.)
    };
    let at = if shoulder {
        pos2(destination.x, at.y + 76.)
    } else {
        at
    };
    for (j, d) in payment.debits.iter().enumerate() {
        for i in 0..d.amount.min(5) {
            let n = age - 0.086 * i as f32 - 0.096 * j as f32;
            if !(0.0..1.19).contains(&n) {
                continue;
            }
            let t = (n / 0.78).min(1.);
            let arc = (t * std::f32::consts::PI).sin();
            let mut pt = at.lerp(destination, t * t * (3. - 2. * t));
            if !shoulder {
                pt.x += arc * (44. + j as f32 * 32.);
                pt.y += arc * 57. + (i as f32 - 1.) * arc * 9.;
            }
            if t < 1. {
                let mut size = 33. + arc * 27.;
                if shoulder {
                    size *= 0.42;
                }
                let gear = payment.gear.is_some() && matches!(s.panel, Panel::Gear(_));
                if gear {
                    pt = gear_path(at, destination, t);
                    size = gear_size(pt, size);
                }
                for k in 1..=6 {
                    let w = k as f32 * 0.019;
                    let (tail, radius) = if gear {
                        (gear_path(at, destination, (t - w).max(0.)), 0.32)
                    } else {
                        (at.lerp(pt, 1. - w), 0.86)
                    };
                    u.gem(tail.x, tail.y, (7. - k as f32) * radius, alpha(GOLD, 133));
                }
                if gear && size < 8. {
                    u.gem(pt.x, pt.y, 2.4, GOLD);
                    continue;
                }
                u.dot(pt.x, pt.y, size * 0.62, alpha(GOLD, 46));
                if d.specimen.is_some() {
                    u.portrait(&s.data.road.species[&d.key].avatar, pt.x, pt.y, size);
                } else {
                    u.item_seal(&d.key, &s.data.rules.items[&d.key].icon, pt.x, pt.y, size);
                }
            } else {
                let f = ((n - 0.78) / 0.41).clamp(0., 1.);
                let reach = if shoulder { 0.18 } else { 1. };
                u.ring(
                    pt.x,
                    pt.y,
                    (20. + f * 54.) * reach,
                    1.6,
                    alpha(GOLD, ((1. - f) * 243.) as u8),
                );
                for k in 0..12 {
                    let a = k as f32 * 2.4;
                    let dist = (40. + (k % 4) as f32 * 15.) * f * reach;
                    u.gem(
                        pt.x + dist * a.cos(),
                        pt.y + dist * a.sin(),
                        5. * (1. - f),
                        GOLD,
                    );
                }
            }
        }
    }
}

// Keep the four most recent sockets together. Each gets its own row
// before we spend spare space on the items displaced by replacements.
fn equipment_receipt(u: &mut Pad, s: &Play, at: Pos2, stack: f32) -> f32 {
    let changes = s
        .payments
        .iter()
        .rev()
        .filter_map(|payment| {
            (s.real_time - payment.at < VISIBLE).then_some((payment, payment.gear.as_ref()?))
        })
        .take(4)
        .collect::<Vec<_>>();
    let mut spare = 4 - changes.len();
    let mut rows = Vec::with_capacity(4);
    let saved = u.painter.opacity();
    let fade = |v: &Payment| saved * ((VISIBLE - (s.real_time - v.at)) / 0.31).min(1.);
    for (v, change) in changes {
        if let Some(d) = v.debits.first() {
            rows.push((v, d.key.as_str(), d.amount, false));
        }
        if let Some(key) = change.returned.as_deref()
            && (v.debits.is_empty() || spare > 0)
        {
            spare -= usize::from(!v.debits.is_empty());
            rows.push((v, key, 1, true));
        }
    }
    let (x, y) = if matches!(s.panel, Panel::Gear(_)) {
        // Between the title and Bag, above the comparison at y=103.
        (u.left() + 128., u.viewport.top() + 5.)
    } else {
        (at.x - 125., at.y + 21. + stack)
    };
    let (head, h) = match rows.len() {
        1 => (28., 63.),
        2 => (28., 89.),
        3 => (23., 91.),
        _ => (18., 91.),
    };
    let Some(first) = rows.first() else {
        return 0.;
    };
    let pitch = (h - head) / rows.len() as f32;
    let compact = rows.len() == 4;
    let mark = |i: usize| pos2(x + 14., y + head + pitch * (i as f32 + 0.5));
    // Paint behind the receipt. A returned item has no debit to animate.
    for (i, &(v, _, _, returned)) in rows.iter().enumerate() {
        if !returned
            && s.panel != Panel::Stores
            && !matches!(s.panel, Panel::Gear(p) if Some(p) != v.recipient)
        {
            let start = if matches!(s.panel, Panel::Gear(_)) {
                mark(i)
            } else {
                at
            };
            u.painter.set_opacity(fade(v));
            trail(u, s, v, start);
        }
    }
    u.painter.set_opacity(fade(first.0));
    u.grad(rect(x, y, 250., h), [alpha(NIGHT, 246); 4], 8.);
    u.label(x + 9., y + head * 0.5, 112., "Bag changes", MINT);
    u.label(x + 138., y + head * 0.5, 52., "Wearer", MINT);
    u.label(x + 192., y + head * 0.5, 54., "Free now", MINT);
    u.rule(x + 8., y + head, 234.);
    for (i, &(v, key, amount, returned)) in rows.iter().enumerate() {
        u.painter.set_opacity(fade(v));
        let item = &s.data.rules.items[key];
        let icon = mark(i);
        let cy = icon.y;
        let (sign, color, dir) = if returned {
            ("+", MINT, -1.)
        } else {
            ("−", GOLD, 1.)
        };
        u.item_mark(key, &item.icon, icon.x, cy, pitch.min(21.) - 2.);
        u.text(
            x + 27.,
            cy,
            94.,
            &format!("{sign}{amount} {}", item.name),
            SANS,
            if compact { 13.0 } else { 14.3 },
            color,
            LEFT,
        );
        let arrow = x + 129.;
        u.line(arrow - 5., cy, arrow + 5., cy, color, 1.3);
        for dy in [-3.5, 3.5] {
            u.line(arrow + dir, cy + dy, arrow + 5. * dir, cy, color, 1.3);
        }
        u.label(x + 139., cy, 49., &v.place, WHITE);
        // The changes are historical. The single balance belongs to the
        // free stack now, even when two people just took identical rings.
        if !rows[..i].iter().any(|(_, other, ..)| *other == key) {
            u.text(
                x + 240.,
                cy,
                50.,
                &format!("{} left", s.game.amount(key)),
                LABEL,
                if compact { 13.0 } else { 15. },
                WHITE,
                RIGHT,
            );
        }
    }
    u.painter.set_opacity(saved);
    h
}

fn receipt(u: &Pad, s: &Play, payment: &Payment, at: Pos2, stack: f32) {
    let age = s.real_time - payment.at;
    let rows = payment.debits.len();
    // Three materials in a workshop or a pond payment need closer spacing.
    let (first, step, h) =
        if matches!(s.panel, Panel::Gear(_) | Panel::Stores | Panel::Craft) && rows > 2 {
            (37., 42. / (rows - 1) as f32, 91.)
        } else {
            (45., 26., 37. + rows as f32 * 26.)
        };
    // The right edge under the supply count clears the recipe header
    // and keeps even three debits above the item name.
    let y = if s.panel == Panel::Craft {
        66.
    } else if matches!(s.panel, Panel::Gear(_)) {
        u.viewport.top() + 5.
    } else {
        at.y + 21. + stack
            - if s.panel == Panel::Stores { 4. } else { 9. } * (1. - (age / 0.22).min(1.)).powi(2)
    };
    let x = if s.panel == Panel::Craft {
        u.right_edge() - 250.
    } else if matches!(s.panel, Panel::Gear(_)) {
        u.left() + 128.
    } else {
        at.x - 125.
    };
    u.grad(rect(x, y, 250., h), [alpha(NIGHT, 242); 4], 8.);
    receipt_header(u, x, y + 16., payment);
    u.rule(x + 8., y + 29., 230.);
    for (i, d) in payment.debits.iter().enumerate() {
        detail(
            u,
            s,
            d,
            payment.crafts,
            x,
            y + first + step * i as f32,
            "left",
        );
    }
}

fn receipt_header(u: &Pad, x: f32, y: f32, payment: &Payment) {
    u.label(x + 10., y, 33., "Bag", MINT);
    u.line(x + 47., y, x + 62., y, MINT, 1.4);
    for dy in [-5., 5.] {
        u.line(x + 57., y + dy, x + 62., y, MINT, 1.4);
    }
    let summary;
    let title = if payment.crafts > 1 {
        summary = format!("{} ×{}", payment.place, payment.crafts);
        &summary
    } else {
        &payment.place
    };
    u.label(x + 70., y, 168., title, MINT);
}

// The first companion's progress line reserves a row above the Bag.
// Pause uses the same anchor so its heading clears the control.
pub(super) fn field_bag_y(g: &Game, t: &Expedition) -> f32 {
    if matches!(t.phase, Phase::Offer { .. }) {
        133.
    } else if g.first_companion.is_some() && !g.proof_of_path {
        170.
    } else {
        142.
    }
}

pub(super) fn draw(u: &mut Pad, s: &Play) {
    if s.passage.is_some() || s.curtain.is_some() || s.panel == Panel::Title || s.opening() {
        return;
    }
    let center = if let Some(t) = s
        .game
        .expedition
        .as_ref()
        .filter(|_| s.panel == Panel::World)
    {
        pos2(u.left() + 90., field_bag_y(&s.game, t))
    } else {
        pos2(512., u.viewport.top() + 16.)
    };
    wallet(u, s, center);
    daylight::draw(u, s);
    let saved = u.painter.opacity();
    // Even one old receipt can cover the next speaker's name when all
    // six actions are available. Keep the conversation clear through Back.
    let talk = matches!(s.panel, Panel::Talk(_) | Panel::Answer(..));
    let pair = s.payments.len() == 2;
    if let Some(last) = s.payments.last()
        && s.payments.len() <= 2
        && s.game.expedition.is_none()
        && (talk || pair && matches!(s.panel, Panel::World | Panel::Board | Panel::Companions))
        && s.payments.iter().all(|v| {
            gift_or_tip(v) && v.recipient == last.recipient && s.real_time - v.at < VISIBLE
        })
    {
        let fade = |v: &Payment| saved * ((VISIBLE - (s.real_time - v.at)) / 0.31).min(1.);
        for v in &s.payments {
            u.painter.set_opacity(fade(v));
            trail(u, s, v, center);
        }
        let y = center.y + 21.;
        let (x, first) = if talk {
            let x = center.x - 176.;
            u.grad(rect(x, y, 352., 42.), [alpha(NIGHT, 242); 4], 8.);
            u.label(x + 13., y + 11., 80., "Bag", MINT);
            u.line(x + 12., y + 30., x + 26., y + 30., MINT, 1.4);
            for dy in [-4., 4.] {
                u.line(x + 21., y + 30. + dy, x + 26., y + 30., MINT, 1.4);
            }
            u.label(x + 33., y + 30., 64., &last.place, MINT);
            u.line(x + 99., y + 6., x + 99., y + 36., alpha(GOLD, 162), 1.);
            (x + 102., if pair { 10.5 } else { 21. })
        } else {
            let x = center.x - 125.;
            u.grad(rect(x, y, 250., 63.), [alpha(NIGHT, 242); 4], 8.);
            receipt_header(u, x, y + 10., last);
            u.rule(x + 8., y + 20., 230.);
            (x, 31.)
        };
        // Each row fades on its own clock. Only two debits of the same
        // item show a previous and a current balance.
        let same = pair && s.payments[0].debits[0].key == last.debits[0].key;
        for (i, v) in s.payments.iter().enumerate() {
            u.painter.set_opacity(fade(v));
            let unit = match (same, i) {
                (true, 0) => "then",
                (true, _) => "now",
                _ => "left",
            };
            detail(u, s, &v.debits[0], 0, x, y + first + 21. * i as f32, unit);
        }
        u.painter.set_opacity(saved);
        return;
    }
    let mut anchor = center;
    if s.panel == Panel::Stores {
        // Keep the 250-unit receipt in the space between the title and
        // the pond shortcut, including on the narrowest Bag.
        anchor.x = anchor.x.min(bag::utility_x(u) - 125. - 12.);
    }
    let mut stack = 0.;
    let mut gear_shown = false;
    for v in s.payments.iter().rev() {
        let age = s.real_time - v.at;
        if age >= VISIBLE || (v.crafts > 0 && stack > 0.) {
            continue;
        }
        if v.gear.is_some() {
            if gear_shown {
                continue;
            }
            u.painter.set_opacity(saved);
            stack += 5. + equipment_receipt(u, s, anchor, stack);
            gear_shown = true;
        } else {
            u.painter
                .set_opacity(saved * ((VISIBLE - age) / 0.31).min(1.));
            if s.panel != Panel::Stores {
                // Do not draw the flight across the Bag category tabs.
                trail(u, s, v, center);
            }
            receipt(u, s, v, anchor, stack);
            stack += 42. + v.debits.len() as f32 * 26.;
        }
        if v.crafts > 0 || matches!(s.panel, Panel::Stores | Panel::Gear(_) | Panel::Craft) {
            break;
        }
    }
    u.painter.set_opacity(saved);
}

#[test]
fn workbench_materials_clear_the_wallet_wax_receipt_and_recipe() {
    for (extra, top) in [
        (0., -128.),
        (0., -64.),
        (0., 0.),
        (56.889, 0.),
        (180.513, 0.),
        (252.44, 0.),
    ] {
        let right = 984. + extra;
        let left = 40. - extra;
        let wallet = pos2(512., top + 16.);
        let art = pos2(left + (right - left) * 0.74 + 18., 196.);
        let protected = [
            rect(422., top + 2., 180., 28.),
            rect(right - 332., 36., 116., 26.),
            rect(right - 250., 66., 250., 91.),
            rect(left, 17., 557., 73.),
            rect(left, 103., (right - left) * 0.48, 455.),
            rect(left + (right - left) * 0.48 + 38., 232., right - left, 300.),
        ];
        for tick in 0..=920 {
            let t = (tick as f32 / 660.).min(1.);
            let center = craft_path(wallet, art, t);
            let r = if tick >= 660 { 29. } else { 20. };
            for blocked in protected {
                assert!(
                    !blocked.expand(r).contains(center),
                    "{tick} {extra} {top} {center:?} {blocked:?}"
                );
            }
        }
        assert!(craft_path(wallet, art, 1.).distance(art) < 0.001);
    }
}

#[test]
fn gear_flights_clear_the_wallet_and_keep_the_seal_over_the_wearer() {
    for extra in [0., 56.889, 180.513, 252.44] {
        let body = pos2(792.5 + 0.775 * extra, 228.5);
        for (head, h, rows) in [(28., 63., 1), (28., 89., 2), (23., 91., 3), (18., 91., 4)] {
            for i in 0..rows {
                let cy = 5. + head + (h - head) / rows as f32 * (i as f32 + 0.5);
                let from = pos2(182. - extra, cy);
                assert_eq!(gear_path(from, body, 0.), from);
                assert!(gear_path(from, body, 1.).distance(body) < 0.001);
                for ms in 0..780 {
                    let t = ms as f32 / 780.;
                    let pt = gear_path(from, body, t);
                    let size = gear_size(pt, 33. + (t * std::f32::consts::PI).sin() * 27.);
                    let r = (0.62 * size).max(2.4);
                    let under_mark = pt.x + r < 422. && pt.y + r < 103.;
                    let below_tabs = pt.y - r > 96. && pt.y + r < 103.;
                    let on_body = pt.y - r > 96. && (pt.x - body.x).abs() + r < 90.;
                    assert!(
                        under_mark || below_tabs || on_body,
                        "{from:?} {ms} {pt:?} {r}"
                    );
                    if size >= 8. {
                        assert!(on_body);
                    }
                }
            }
        }
    }
}
