//! Two kinds of sheet share the same window. The illustrated inventory
//! follows Kept / Lost. The audit at the end accounts for the whole haul.
//! All amounts come from one immutable receipt, even during another trip.
use super::*;

const PER_PAGE: usize = 8;
const PAPER: Ink = Ink::from_rgb(236, 232, 220);
const PRINT: Ink = Ink::from_rgb(20, 31, 42);
const GREEN: Ink = Ink::from_rgb(9, 94, 83);
const RUST: Ink = Ink::from_rgb(146, 44, 33);

#[derive(Clone, Copy)]
enum Entry<'a> {
    Item(&'a str, u32),
    Creature(&'a CatchRoll),
}

struct Inventory<'a> {
    entries: Vec<Entry<'a>>,
    accounts: Vec<&'a str>,
}
impl<'a> Inventory<'a> {
    fn new(c: &Data, r: &'a Receipt, lost: bool) -> Self {
        let mut accounts = r.earned.keys().map(String::as_str).collect::<Vec<_>>();
        accounts.sort_by_key(|k| c.rules.items[*k].kind);
        let entries = accounts
            .iter()
            .filter_map(|&key| {
                let (_, found, kept) = bag::counts(r, key);
                let amount = if lost {
                    found.saturating_sub(kept)
                } else {
                    kept
                };
                (amount > 0).then_some(Entry::Item(key, amount))
            })
            .chain(
                r.catches
                    .iter()
                    .filter(|a| a.lost == lost)
                    .map(Entry::Creature),
            )
            .collect();
        Self { entries, accounts }
    }
    fn grids(&self) -> usize {
        self.entries.len().div_ceil(PER_PAGE).max(1)
    }
    fn pages(&self) -> usize {
        self.grids() + self.accounts.len().div_ceil(PER_PAGE)
    }
}

/// A thumbnail of each retained stack, followed by individual creatures.
/// This has no button targets. Open report leads to every stack and roll.
pub(in crate::ui) fn preview(u: &Pad, s: &Play, r: &Receipt, strip: Rect) {
    let list = Inventory::new(&s.data, r, false);
    if list.entries.is_empty() {
        u.body(
            strip.left(),
            strip.center().y,
            strip.width(),
            "Nothing added on this trip.",
            18.,
            PALE,
        );
        return;
    }
    let columns = (strip.width() / 65.).floor() as usize;
    for (i, &entry) in list.entries.iter().take(columns).enumerate() {
        let cell = system::cell(strip, columns, i);
        let center = cell.center();
        u.flat(cell, NAVY);
        u.edge(cell, alpha(PALE, 85), 0.8);
        if i + 1 == columns && list.entries.len() > columns {
            u.text(
                center.x,
                center.y - 8.,
                cell.width() - 8.,
                &format!("{} more", list.entries.len() - i),
                SANS,
                17.,
                GOLD,
                MID,
            );
            u.text(
                center.x,
                center.y + 10.,
                cell.width() - 8.,
                "entries",
                SANS,
                14.,
                PALE,
                MID,
            );
            break;
        }
        match entry {
            Entry::Item(key, n) => {
                let info = &s.data.rules.items[key];
                if matches!(key, "brass" | "wax") {
                    u.seal(&info.icon, center.x, center.y - 8., 38.);
                } else {
                    u.art(
                        item_art(key),
                        rect(center.x - 22., cell.top() + 2., 44., 44.),
                    );
                }
                u.text(
                    center.x,
                    cell.bottom() - 11.,
                    cell.width() - 6.,
                    &format!("+{n}"),
                    SANS,
                    14.,
                    bag::tint(info.kind),
                    MID,
                );
            }
            Entry::Creature(catch) => {
                creature(u, s, catch, rect(center.x - 28., cell.top() - 8., 56., 56.));
                u.text(
                    center.x,
                    cell.bottom() - 11.,
                    cell.width() - 6.,
                    "Kept",
                    SANS,
                    14.,
                    MINT,
                    MID,
                );
            }
        }
    }
}

/// Each static plate is shared by its species. The single-selection cache
/// used by the bestiary would otherwise rasterize the entire grid per frame.
fn creature(u: &Pad, s: &Play, catch: &CatchRoll, area: Rect) {
    let key = &catch.specimen.species;
    let id = egui::Id::new(("haul-creature", key));
    let texture = u
        .ctx
        .data(|d| d.get_temp::<(u32, egui::TextureHandle)>(id))
        .filter(|(revision, _)| *revision == s.revision)
        .map(|(_, texture)| texture)
        .unwrap_or_else(|| {
            let pixels = crate::presentation::plate::illustration(s, key, None);
            let texture =
                u.ctx
                    .load_texture("Captured creature", pixels, egui::TextureOptions::LINEAR);
            u.ctx
                .data_mut(|d| d.insert_temp(id, (s.revision, texture.clone())));
            texture
        });
    u.painter
        .image(texture.id(), u.area(area), rect(0., 0., 1., 1.), Ink::WHITE);
}

fn catch_card(u: &mut Pad, s: &Play, catch: &CatchRoll, slot: Rect, deal: Deal, active: bool) {
    let species = &s.data.road.species[&catch.specimen.species];
    let base = u.painter.opacity();
    let r = deal.offset(slot);
    let x = r.center().x;
    let tone = if catch.lost { ROSE } else { MINT };
    u.painter.set_opacity(base * deal.entry);
    u.vertical(r, NAVY, NIGHT);
    u.edge(
        r,
        if active { GOLD } else { tone },
        if active { 1.7 } else { 1. },
    );
    u.dot(x, r.top() + 39., 31., alpha(tone, 24));
    u.ring(x, r.top() + 39., 29., 0.8, alpha(tone, 120));
    // The top edge is behind the creature. The inset above the first row
    // and gutter between rows keep its silhouette inside the sheet.
    creature(u, s, catch, rect(x - 41., r.top() - 10., 82., 82.));
    u.text(
        x,
        r.bottom() - 28.,
        r.width() - 6.,
        &species.name,
        BODY,
        17.,
        WHITE,
        MID,
    );
    u.text(
        x,
        r.bottom() - 11.,
        r.width() - 7.,
        if catch.lost { "ESCAPED" } else { "CAPTURED" },
        LABEL,
        13.4,
        tone,
        MID,
    );
    let p = amount_socket(slot, r);
    u.dot(p.x, p.y, 12., NIGHT);
    u.mark("net", p.x, p.y, 17., tone);
    deal.light(u, r, tone);
    u.painter.set_opacity(base);
}

fn grid(u: &mut Pad, s: &Play, r: &Receipt, items: &[Entry], sheet: Rect, interactive: bool) {
    if items.is_empty() {
        let center = sheet.center();
        u.seal("bag", center.x, center.y - 37., 73.);
        u.text(
            center.x,
            center.y + 29.,
            sheet.width(),
            if s.lost {
                "Nothing lost"
            } else {
                "Nothing came home"
            },
            TITLE,
            29.,
            WHITE,
            MID,
        );
        return;
    }
    let mut selected = s.selected.min(items.len() - 1);
    let cell = |i: usize| {
        let strip = rect(
            sheet.left() + 11.,
            sheet.top() + 12. + (i / 4) as f32 * 121.,
            sheet.width() - 22.,
            108.,
        );
        system::cell(strip, 4, i % 4)
    };
    if interactive {
        for i in 0..items.len() {
            let slot = cell(i);
            if u.hit(slot, digit(i), Action::Select(i)) {
                selected = i;
            }
            u.reserve(slot);
        }
    }
    // Keep the grid readable when only the last catch occupies a page.
    // The remaining spaces have no key, badge, target or focus cue.
    for i in items.len()..PER_PAGE {
        let slot = cell(i);
        u.flat(slot, alpha(NIGHT, 64));
        u.edge(slot, alpha(PALE, 27), 0.8);
        let p = slot.center();
        u.line(p.x - 7., p.y, p.x + 7., p.y, alpha(PALE, 44), 1.);
    }
    for (i, &entry) in items.iter().enumerate() {
        let slot = cell(i);
        let active = i == selected;
        let deal = slot_deal(s, i);
        match entry {
            Entry::Item(k, n) => gain_card(u, &s.data, k, n, slot, deal, active),
            Entry::Creature(catch) => catch_card(u, s, catch, slot, deal, active),
        }
        if !u.controller && deal.entry > 0.75 {
            u.keycap(digit(i), slot.left() + 4., slot.top() + 17., active);
        }
    }
    let detail = rect(
        sheet.left() + 11.,
        sheet.top() + 251.,
        sheet.width() - 22.,
        sheet.height() - 260.,
    );
    let (item, catch) = match items[selected] {
        Entry::Item(key, _) => (Some(key), None),
        Entry::Creature(catch) => (None, Some(catch)),
    };
    inspection(u, s, r, item, catch, detail);
}

/// Print dark text without the drop shadow used by labels over a scene.
fn print(u: &Pad, cell: Rect, msg: &str, size: f32, tone: Ink, align: egui::Align) {
    let layout = |pt: f32| {
        u.painter.layout_no_wrap(
            msg.to_owned(),
            egui::FontId::new(pt * u.scale, egui::FontFamily::Name(SANS.into())),
            tone,
        )
    };
    let mut text = layout(size);
    let area = u.area(cell);
    if text.size().x > area.width() {
        text = layout(size * area.width() / text.size().x * 0.98);
    }
    let pos = area.left_top() + (area.size() - text.size()) * vec2(align.to_factor(), 0.5);
    u.painter.galley(pos, text, tone);
}

fn accounts(u: &Pad, c: &Data, r: &Receipt, keys: &[&str], sheet: Rect) {
    let x = sheet.left() + 14.;
    let y = sheet.top() + 10.;
    let span = sheet.width() - 28.;
    let name_w = span * 0.335;
    let pitch = (span - name_w) / 5.;
    let colors = [PRINT, PRINT, RUST, GREEN, PRINT];
    u.flat(sheet, PAPER);
    print(
        u,
        rect(x, y, name_w, 28.),
        "All item stacks",
        16.,
        PRINT,
        LEFT,
    );
    let column = |j: usize, top, h| rect(x + name_w + j as f32 * pitch, top, pitch - 8., h);
    for (j, label) in ["Before", "Found", "Lost", "Kept", "After"]
        .into_iter()
        .enumerate()
    {
        print(u, column(j, y, 28.), label, 14.3, colors[j], RIGHT);
    }
    u.flat(rect(x, y + 29., span, 2.), PRINT);
    for (i, &key) in keys.iter().enumerate() {
        let row = y + 32. + 39. * i as f32;
        let info = &c.rules.items[key];
        if i % 2 == 0 {
            u.flat(rect(x, row, span, 39.), alpha(PRINT, 11));
        }
        if matches!(key, "brass" | "wax") {
            u.seal(&info.icon, x + 18., row + 19., 30.);
        } else {
            u.art(item_art(key), rect(x + 3., row + 3., 32., 32.));
        }
        print(
            u,
            rect(x + 44., row + 1., name_w - 50., 20.),
            &info.name,
            14.7,
            PRINT,
            LEFT,
        );
        print(
            u,
            rect(x + 44., row + 19., name_w - 50., 17.),
            info.kind.label(),
            12.8,
            GREEN,
            LEFT,
        );
        let (before, found, kept) = bag::counts(r, key);
        let after = before.map(|n| n.saturating_add(kept));
        for (j, n) in [
            before,
            Some(found),
            Some(found.saturating_sub(kept)),
            Some(kept),
            after,
        ]
        .into_iter()
        .enumerate()
        {
            let number = n.map_or_else(|| "—".into(), |n| n.to_string());
            print(u, column(j, row, 39.), &number, 16., colors[j], RIGHT);
        }
    }
    let hint = if r.before.is_none() {
        "This older report did not record starting or ending stock."
    } else {
        "Before and after show storage at the time of this return."
    };
    let rule = sheet.bottom() - 39.;
    u.flat(rect(x, rule, span, 1.), alpha(PRINT, 100));
    print(u, rect(x, rule + 4., span, 28.), hint, 13.3, PRINT, LEFT);
}

#[derive(Clone, Copy)]
struct Motion {
    receipt: u64,
    lost: bool,
    page: usize,
    origin: f32,
    start: f32,
}

impl Motion {
    fn at(self, time: f32) -> f32 {
        let elapsed = time - self.start;
        let target = self.page as f32;
        if !(0.0..0.20).contains(&elapsed) {
            return target;
        }
        let t = elapsed / 0.20;
        let amount = (t * t * (3. - 2. * t)).clamp(0., 1.);
        self.origin * (1. - amount) + target * amount
    }
}

/// Only the wheel and right stick move the sheet. Keyboard and shoulder
/// commands jump to the next spread, immediately exposing its shortcuts.
fn position(u: &mut Pad, s: &Play, r: &Receipt, page: usize, pages: usize) -> f32 {
    if !u.live {
        return page as f32;
    }
    let id = egui::Id::new(("paper", matches!(s.panel, Archive(_))));
    let pos = u
        .ctx
        .data(|mem| mem.get_temp::<Motion>(id))
        .filter(|m| (m.receipt, m.lost, m.page) == (r.id, s.lost, page))
        .map_or(page as f32, |m| m.at(s.real_time));
    let dir = u.scroll();
    let next = page.saturating_add_signed(dir as isize).min(pages - 1);
    if next != page && u.next.is_none() && !u.ctx.input(|i| i.pointer.primary_down()) {
        u.next = Some(Action::Flip(dir));
        // A rapid second turn, even in reverse, starts at the exact point
        // currently visible through the cutout.
        u.ctx.data_mut(|mem| {
            mem.insert_temp(
                id,
                Motion {
                    receipt: r.id,
                    lost: s.lost,
                    page: next,
                    origin: pos,
                    start: s.real_time,
                },
            )
        });
    }
    pos
}

#[test]
fn a_mid_scroll_reversal_keeps_the_visible_page_in_place() {
    let first = Motion {
        receipt: 8,
        lost: true,
        page: 1,
        origin: 0.,
        start: 0.,
    };
    assert_eq!(first.at(0.10), 0.5);
    for page in [0, 2] {
        let second = Motion {
            page,
            origin: first.at(0.07),
            start: 0.07,
            ..first
        };
        assert_eq!(second.at(0.07), first.at(0.07));
        let halfway = second.at(0.17);
        assert!((halfway - (second.origin + page as f32) * 0.5).abs() < 0.0001);
        assert_eq!(second.at(0.30), page as f32);
    }
}

fn slot_deal(s: &Play, i: usize) -> Deal {
    let seconds = if matches!(s.panel, Archive(_)) {
        8.
    } else {
        s.panel_age
    };
    Deal {
        lost: s.lost,
        ..Deal::new(seconds, i)
    }
}

pub(super) fn draw(u: &mut Pad, s: &Play, r: &Receipt, bounds: Rect) {
    let list = Inventory::new(&s.data, r, s.lost);
    let pages = list.pages();
    let page = s.page.min(pages - 1);
    let ledger = page >= list.grids();
    let counting = list
        .entries
        .chunks(PER_PAGE)
        .nth(page)
        .is_some_and(|items| {
            items.iter().enumerate().any(
                |(i, item)| matches!(item, Entry::Item(_, n) if slot_deal(s, i).count(*n) < *n),
            )
        });
    let title = if ledger {
        "Storage record"
    } else if counting {
        if s.lost {
            "Counting losses"
        } else {
            "Counting gains"
        }
    } else if s.lost {
        "Lost on the trail"
    } else {
        "Brought home"
    };
    let tone = if ledger {
        GOLD
    } else if s.lost {
        ROSE
    } else {
        MINT
    };
    let right = bounds.right();
    let x = bounds.left();
    let y = bounds.top();
    u.flat(bounds, NIGHT);
    u.flat(rect(x, y, bounds.width(), 3.), tone);
    u.text(
        x + 11.,
        y + 21.,
        bounds.width() - 436.,
        title,
        SANS,
        17.,
        tone,
        LEFT,
    );
    if !list.accounts.is_empty() {
        let (label, target) = if ledger {
            ("Inventory", 0)
        } else {
            ("All totals", list.grids())
        };
        u.link(
            right - 416.,
            y + 21.,
            129.,
            "F",
            label,
            Action::Offset(target),
        );
    }
    u.page_keys(page, pages, right - 280., y + 21.);
    let window = rect(x, y + 42., bounds.width() - 7., bounds.height() - 42.);
    let pos = position(u, s, r, page, pages);
    u.page_turning = pos != page as f32;
    let old = u.painter.clone();
    u.painter = old.with_clip_rect(u.area(window));
    for index in pos.floor() as usize..=pos.ceil() as usize {
        let sheet = window.translate(vec2(0., (index as f32 - pos) * window.height()));
        if index < list.grids() {
            let entries = list.entries.chunks(PER_PAGE).nth(index).unwrap_or_default();
            u.flat(sheet, Ink::from_rgb(28, 38, 51));
            // Moving rows are visible under the cutout but do not become
            // active before the correct targets are fully in view.
            grid(u, s, r, entries, sheet, pos == page as f32);
        } else if let Some(keys) = list.accounts.chunks(PER_PAGE).nth(index - list.grids()) {
            accounts(u, &s.data, r, keys, sheet);
        }
    }
    u.painter = old;
    if pages > 1 {
        let track = rect(right - 5., window.top(), 4., window.height());
        u.flat(track, NAVY);
        let height = (track.height() / pages as f32).max(14.);
        let top = track.top() + pos / (pages - 1) as f32 * (track.height() - height);
        u.flat(rect(track.left(), top, track.width(), height), tone);
    }
}
