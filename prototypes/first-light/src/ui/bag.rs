//! The same tile tells the story from a clearing to the return to the bag.
//! Totals only advance when a receipt settles. Spendable kit is always separate.
use super::*;
use first_light::content::LootKind;

#[derive(Clone, Copy)]
pub struct Badge {
    total: u32,
    last: Option<(u32, u32)>,
    pack: Option<u32>,
}

pub fn counts(r: &Receipt, key: &str) -> (Option<u32>, u32, u32) {
    let before = r.before.as_ref().map(|v| v.get(key).copied().unwrap_or(0));
    (
        before,
        r.earned.get(key).copied().unwrap_or(0),
        r.kept.get(key).copied().unwrap_or(0),
    )
}
pub fn tint(kind: LootKind) -> Ink {
    match kind {
        LootKind::Junk => PALE,
        LootKind::Ore => Ink::from_rgb(170, 207, 249),
        LootKind::Building => GOLD,
        LootKind::Equipment => MINT,
        LootKind::Gift => ROSE,
        LootKind::Money => GOLD,
        LootKind::Material => Ink::from_rgb(224, 189, 234),
    }
}
pub fn tile(u: &Pad, c: &Data, key: &str, r: egui::Rect, badge: Badge, chosen: bool, over: bool) {
    let item = &c.rules.items[key];
    let tone = tint(item.kind);
    let (x, y, w, h) = (r.left(), r.top(), r.width(), r.height());
    let Badge { total, last, pack } = badge;
    let meta = if let Some(n) = pack {
        format!("+{n} on trail")
    } else {
        last.map_or_else(
            || item.kind.label().to_string(),
            |(a, n)| format!("{a} before  ·  +{n}"),
        )
    };
    let trim = if chosen {
        GOLD
    } else if over {
        WHITE
    } else {
        alpha(tone, 135)
    };
    u.flat(r.translate(egui::vec2(2., 4.)), alpha(NIGHT, 190));
    u.flat(
        r,
        if chosen {
            Ink::from_rgb(74, 53, 44)
        } else {
            alpha(NAVY, 227)
        },
    );
    let art = rect(x + 3., y + 3., w - 6., h - 37.);
    if matches!(key, "brass" | "wax") {
        u.vertical(art, Ink::from_rgb(65, 63, 64), NAVY);
        u.seal(
            &item.icon,
            art.center().x,
            art.center().y,
            art.height() * 0.87,
        );
    } else {
        u.art(item_art(key), art);
    }
    u.vertical(rect(x, y + h - 58., w, 36.), CLEAR, NIGHT);
    {
        let mid = egui::pos2(r.right() - 14., y + 14.);
        u.dot(mid.x, mid.y, 14.2, NIGHT);
        u.ring(mid.x, mid.y, 13., 1., trim);
        u.text(
            mid.x,
            mid.y,
            21.,
            &total.to_string(),
            LABEL,
            14.3,
            WHITE,
            MID,
        );
    }
    u.edge(r, trim, if chosen { 1.5 } else { 0.78 });
    if chosen {
        u.edge(r.expand(2.4), alpha(GOLD, 122), 0.85);
        u.gem(x, y + 0.5 * h, 4., GOLD);
    }
    u.icon(&item.icon, x + 14., y + h - 29., 15.);
    u.text(
        x + 25.,
        y + h - 28.,
        w - 30.,
        &item.name,
        BODY,
        16.5,
        WHITE,
        LEFT,
    );
    u.text(
        r.center().x,
        y + h - 11.,
        w - 8.,
        &meta,
        LABEL,
        13.7,
        tone,
        MID,
    );
}

// Leave a fixed lane between the Bag title and the pond or category hint.
// A returning payment can use it without moving the player's next target.
pub(super) fn utility_x(u: &Pad) -> f32 {
    u.right_edge() - 390.
}

pub fn stores(u: &mut Pad, s: &Play) {
    let (g, c) = (&s.game, &s.data);
    u.cover();
    let (left, end) = (u.left(), u.right_edge());
    let inspect = s.inspecting_bag();
    let travelling = g.expedition.is_some();

    let pond = s.at_pond() && !inspect;
    u.heading(
        "bag",
        if travelling {
            "Expedition held    /    Inventory"
        } else {
            "Lantern Ward    /    Inventory"
        },
        "Your bag",
    );
    u.close();
    u.supplies(g, end - 195., 54.);
    if !pond {
        u.tabs_hint(utility_x(u), 54., "Categories");
    } else {
        u.link(
            utility_x(u),
            54.,
            168.,
            "P",
            "Wishing pond",
            Action::WalkPond,
        );
    }
    let bag = s.bag_rows();
    let all = &bag.items;
    if all.is_empty() {
        u.title(left, 186., 562., "No loose items", 33.);
        u.prose(rect(left,225.,530.,99.),"Worn equipment stays with its owner. Clear the first lantern to bring gear, ore and junk home.",21.,WHITE);
        u.primary(502., "E", "Back to where you were", Action::Back);
        return;
    }
    let active = bag.filter;
    let kinds = &bag.categories;
    for (i, kind) in kinds.iter().enumerate() {
        u.category(
            system::cell(rect(left, 132., end - left, 35.), kinds.len(), i),
            *kind,
            active,
            false,
        );
    }

    let page = s.page.min((all.len() - 1) / 10);
    let visible = all.chunks(10).nth(page).unwrap();
    let selected = s.selected.min(visible.len() - 1);
    let aside_w = 343. + u.extra() * 0.51;
    let x = end - aside_w - 12.;
    let width = x - left - 28.;
    let span = (width + 10.) / 5.;
    // Keep category descriptions clear of the selected item and its art.
    u.help_band = Some(rect(
        left,
        if visible.len() <= 5 { 342. } else { 505. },
        width,
        59.,
    ));
    for (i, (k, _)) in visible.iter().enumerate() {
        let slot = rect(
            left + (i % 5) as f32 * span,
            176. + (i / 5) as f32 * 144.,
            span - 11.,
            131.,
        );
        let over = u.hit(slot, digit(i), Action::Select(i));
        let total = g.amount(k);
        let last = g.receipts.front().and_then(|r| {
            let (old, _, n) = counts(r, k);
            old.filter(|&a| n > 0 && a.saturating_add(n) == total)
                .map(|a| (a, n))
        });
        tile(
            u,
            c,
            k,
            slot,
            Badge {
                total,
                last,
                pack: s.on_trail(k),
            },
            selected == i,
            over,
        );
        if !u.controller {
            u.keycap(digit(i), slot.left() + 4., slot.top() + 16., selected == i);
        }
    }
    let (k, item) = visible[selected];
    u.rule(left, 473., width);
    u.label(
        left,
        498.,
        width,
        if travelling {
            "Home stock in circles   /   Trail finds below"
        } else {
            "In the bag   /   Count in the circle"
        },
        GOLD,
    );
    let desc = if travelling {
        "Your expedition waits. Items in circles are safe at home. Bring the trail pack back to use the new finds.".into()
    } else if inspect {
        "Review only. Close the bag to pick up where you left off.".into()
    } else if pond
        && item.kind == LootKind::Junk
        && let Some(cast) = &g.pond.shore
    {
        if cast.accepted() {
            "Brass is waiting on the bank. Pick it up at the wishing pond before another wish."
                .into()
        } else {
            "Your last wish landed on grass. Pick up the same items at the pond. No brass this time.".into()
        }
    } else if pond && item.kind == LootKind::Junk && g.spare(c, k) > 0 {
        format!(
            "{} spare. In water, at least {} brass each. On grass, pick up your items instead.",
            g.spare(c, k),
            c.rules.pond.values[k]
        )
    } else if item.slot.is_some() {
        "Choose a traveller and drag the item to the matching slot.".into()
    } else if item.kind == LootKind::Building {
        "Construction uses these materials. They stay safe at the pond.".into()
    } else {
        "The lower numbers show the old count and last delivery until you use that stack. Equipped items stay with their owner.".into()
    };
    u.prose(rect(left, 518., width, 55.), &desc, 18., PALE);
    u.page_keys(page, all.len().div_ceil(10), left, 602.);
    let image = rect(x, 173., aside_w, 164.);
    u.art(item_art(k), image);
    u.vertical(rect(x, 220., aside_w, 118.), CLEAR, NIGHT);
    u.label(
        x + 13.,
        284.,
        aside_w - 30.,
        &format!("{}    /    {} in bag", item.kind.label(), g.amount(k)),
        tint(item.kind),
    );
    u.title(x + 11., 313., aside_w - 24., &item.name, 28.);
    let note;
    let description = if item.kind == LootKind::Junk
        && let Some(value) = c.rules.pond.values.get(k)
    {
        note = format!(
            "{} In water, at least {value} brass each. On grass, no brass.",
            item.use_text
        );
        &note
    } else {
        &item.use_text
    };
    u.prose(rect(x, 351., aside_w, 79.), description, 18.5, WHITE);
    if travelling {
        u.small(
            x,
            449.,
            aside_w,
            &format!(
                "{} safe at home   /   {} on the trail",
                g.amount(k),
                s.on_trail(k).unwrap_or(0)
            ),
            MINT,
        );
    } else if let Some(r) = g.receipts.front()
        && r.earned.contains_key(k)
    {
        let (old, found, kept) = counts(r, k);
        u.small(
            x,
            449.,
            aside_w,
            &format!(
                "Last return   /   {} before    {found} found    +{kept} kept",
                old.map_or_else(|| "—".to_owned(), |v| v.to_string())
            ),
            MINT,
        );
    }
    let (verb, next) = s.bag_command(k);
    let forward = next != Action::Back;
    u.cmd(x, 497., aside_w, "E", verb, true, next);
    if forward {
        u.cmd(
            x,
            551.,
            aside_w,
            "Q",
            "Close bag & return",
            false,
            Action::Back,
        );
    }
}
