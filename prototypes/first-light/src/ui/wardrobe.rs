//! A single wearer, six real sockets, a category strip and a shared
//! free-stock grid. Hover previews. A selection stays pinned while the
//! hand travels to the explicit equip button or drops on a body slot.
use super::loadout::{numbers, weapon};
use super::*;
use Action::{Do, Go};
use Panel::*;
use egui::{Rect, pos2};

pub(super) fn fit(person: Person, id: String, slot: Slot) -> Action {
    Do(if slot == Slot::Band {
        Cmd::EquipAt(person, id, slot)
    } else {
        Cmd::Equip(person, id)
    })
}
fn preferred(s: &Play, p: Person, key: &str) -> Option<Slot> {
    let slot = s.data.rules.items[key].slot?;
    if slot != Slot::Ring {
        return Some(slot);
    }
    let kit = &s.game.members[&p].kit;
    // Worn-only rows still resolve to their exact finger after a sort.
    if s.game.amount(key) == 0 {
        return kit.iter().find_map(|(hand, k)| (k == key).then_some(*hand));
    }
    s.ring_hand
        .or_else(|| {
            [Slot::Ring, Slot::Band]
                .into_iter()
                .find(|h| !kit.contains_key(h))
        })
        .or_else(|| {
            Some(if kit.get(&Slot::Ring).is_some_and(|n| n == key) {
                Slot::Band
            } else {
                Slot::Ring
            })
        })
}

// Name the part that changes here. The weapon belongs to the wearer's class.
fn slot_name(slot: Slot) -> &'static str {
    if slot == Slot::Tool {
        "Tool"
    } else {
        slot.label()
    }
}

fn body(u: &mut Pad, s: &Play, p: Person, r: Rect, focus: Option<Slot>) -> Option<Slot> {
    let c = &s.data;
    let g = &s.game;
    let mid = r.center();
    let cx = mid.x;
    let y = mid.y;
    for n in [95., 100., 119.] {
        u.ring(cx, y, n, 0.86, alpha(GOLD, 79));
    }
    for k in 0..24 {
        let (sy, dx) = (std::f32::consts::TAU * k as f32 / 24.).sin_cos();
        u.gem(
            cx + 100. * dx,
            y + 100. * sy,
            if k % 6 == 0 { 3.3 } else { 1.5 },
            alpha(GOLD, 175),
        );
    }
    let token = crate::presentation::plate::image(u.ctx, s, p.key(), Some(p));
    let figure = rect(cx - 120., y - 129., 240., 240.);
    u.painter
        .image(token.id(), u.area(figure), rect(0., 0., 1., 1.), Ink::WHITE);
    let mut peek = None;
    let width = (r.width() * 0.255).clamp(88., 119.);
    let slots = [
        (Slot::Head, -1., 0, "H", "hood"),
        (Slot::Coat, -1., 1, "C", "cloak"),
        (Slot::Boots, -1., 2, "B", "boot"),
        (Slot::Tool, 1., 0, "T", "cog"),
        (Slot::Ring, 1., 1, "L", "signet"),
        (Slot::Band, 1., 2, "R", "signet"),
    ];
    let held = s
        .controls
        .gear_drag
        .as_ref()
        .and_then(|(id, _)| c.rules.items[id].slot);
    for (slot, sign, row, k, empty) in slots {
        let x = cx + sign * (r.width() - width) * 0.5;
        let cy = r.top() + 36. + row as f32 * 75.;
        let area = rect(x - width * 0.5, cy - 34., width, 68.);
        let over = u.hit(area, k, Action::GearSlot(p, slot));
        if over {
            peek = Some(slot);
        }
        let equipped = g.members[&p].kit.get(&slot);
        let item = equipped.map(|key| &c.rules.items[key]);
        let mark = item.map_or(empty, |i| i.icon.as_str());
        let name = item.map_or("Empty", |i| i.name.as_str());
        let lit = over || focus == Some(slot) || slot.accepts(held);
        let tone = if slot.accepts(held) {
            MINT
        } else if held.is_some() && over {
            ROSE
        } else if lit {
            GOLD
        } else if item.is_some() {
            MINT
        } else {
            PALE
        };
        let ax = cx + sign * if row == 1 { 55. } else { 32. };
        let ay = y + [-74., -4., 71.][row];
        u.line(ax, ay, x, cy, alpha(tone, 137), 1.);
        u.gem(ax, ay, 3., tone);
        u.vertical(
            area,
            alpha(if lit { Ink::from_rgb(72, 52, 41) } else { NAVY }, 244),
            NIGHT,
        );
        u.edge(
            area,
            alpha(tone, if lit { 245 } else { 100 }),
            if lit { 1.45 } else { 0.85 },
        );
        u.text(
            x,
            cy - 23.,
            width - 6.,
            slot_name(slot),
            LABEL,
            13.4,
            tone,
            MID,
        );
        let symbol = body_mark(area);
        if let Some(key) = equipped {
            u.item_mark(key, mark, symbol.x, symbol.y, 26.);
        } else {
            u.mark(mark, symbol.x, symbol.y, 26., alpha(tone, 164));
        }
        u.text(
            x,
            cy + 22.,
            width - 7.,
            name,
            SANS,
            13.4,
            if item.is_some() { WHITE } else { PALE },
            MID,
        );
        if !u.controller {
            let key = system::socket(area);
            u.text(key.x, key.y, 15., k, LABEL, 12.6, GOLD, MID);
        }
        u.tip(
            slot_name(slot),
            item.map_or(
                if slot == Slot::Tool {
                    "A tool adds a bonus. Your class weapon stays equipped."
                } else {
                    "Drop compatible equipment here or select the slot to find a match."
                },
                |it| it.use_text.as_str(),
            ),
        );
    }
    if s.field_case_open() {
        let (tag, action) = if let Some(v) = g.captures.values().find(|v| v.fitted == Some(p)) {
            (
                format!("Fitted / {}", v.talent.key()),
                Action::InspectFit(p, v.id),
            )
        } else {
            (
                if g.refined { "Creatures" } else { "Catches" }.into(),
                Go(Case),
            )
        };
        u.link(cx - 72., r.bottom() - 14., 162., "K", &tag, action);
    }
    peek
}

fn attributes(u: &Pad, s: &Play, p: Person, x: f32, w: f32) {
    let c = &s.data;
    let f = s.game.fighter(c, p);
    let class = &c.rules.classes[&f.class];
    u.title(x, 114., w, c.name(p), 28.);
    u.mark(&class.icon, x + 8., 139., 16., GOLD);
    u.label(
        x + 24.,
        139.,
        w - 29.,
        &format!(
            "{}   /   Lv {}",
            if p == Person::Copper {
                "Companion"
            } else {
                &class.title
            },
            s.game.level(c, p)
        ),
        GOLD,
    );
    u.text(
        x,
        159.,
        w,
        &format!("Weapon · {}", weapon(s, p)),
        LABEL,
        13.4,
        WHITE,
        LEFT,
    );
    u.stats(c, rect(x - 2., 171., w, 184.), 1, &numbers(s, p));
}

fn switcher(u: &mut Pad, s: &Play, p: Person, x: f32, w: f32) {
    let roster = s.roster();
    let count = roster.len();
    let cycle = u.controller && count > 1;
    if cycle {
        super::pointer::badge(u, pos2(x + 14., 74.), "LB", false);
        super::pointer::badge(u, pos2(x + w - 14., 74.), "RB", false);
    }
    let step = ((w - if cycle { 70. } else { 0. }) / count as f32).min(124.);
    let start = x + (w - count as f32 * step) / 2.;
    for (i, &v) in roster.iter().enumerate() {
        let r = rect(start + i as f32 * step, 53., step - 3., 40.);
        let over = u.tab_hit(r, "", Action::Wearer(v));
        let tone = if p == v {
            MINT
        } else if over {
            GOLD
        } else {
            PALE
        };
        u.flat(r, alpha(tone, if p == v { 41 } else { 12 }));
        u.line(
            r.left(),
            r.bottom(),
            r.right(),
            r.bottom(),
            tone,
            if p == v { 2.4 } else { 0.7 },
        );
        let left = r.left();
        let reserve = u.reserve(r);
        let tight = step - reserve < 80.;
        if !tight {
            u.portrait(avatar(v), left + 19., 73., 39.);
        }
        let pad = if tight { 3. } else { 39. };
        u.text(
            left + pad + (r.width() - pad - reserve) * 0.5,
            73.,
            r.width() - pad - reserve - 3.,
            s.data.name(v),
            LABEL,
            14.,
            tone,
            MID,
        );
        u.tip(
            s.data.name(v),
            "View this member’s loadout. A change affects only the selected wearer.",
        );
    }
}

// Each spare has its own illustration, quantity and action lane. A narrow
// window gets fewer columns. No cell is reflowed when the input device changes.
const DEFAULT_ROWS: usize = 3;
const STOCK_TOP: f32 = 406.;
const STOCK_H: f32 = 162.;
const QUANTITY_RADIUS: f32 = 11.;
fn columns(width: f32) -> usize {
    (width / 104.).floor().max(1.) as usize
}
fn body_mark(area: Rect) -> egui::Pos2 {
    pos2(area.center().x - 6., area.center().y)
}
fn item_parts(slot: Rect) -> (Rect, egui::Pos2) {
    let count = pos2(
        slot.right() - system::GLYPH_SPACE - 13.,
        (slot.top() + 14.).min(slot.center().y),
    );
    let side = (count.x - QUANTITY_RADIUS - 4. - slot.left() - 3.).min(slot.height() - 6.);
    let art = rect(slot.left() + 3., slot.center().y - side * 0.5, side, side);
    (art, count)
}

/// Keep the exact hit point visible. Inside a stack badge its own rim
/// supplies the contrast so that the number remains easy to read.
pub(super) fn stock_tip(u: &Pad, slot: Rect, at: egui::Pos2, held: bool) {
    let (_, count) = item_parts(slot);
    let tone = if held { MINT } else { GOLD };
    if at.distance(count) <= QUANTITY_RADIUS {
        // Frame the exact x and y of the tip without painting over the count.
        let edge = QUANTITY_RADIUS + 1.2;
        u.ring(count.x, count.y, edge, 1., alpha(tone, 145));
        for sign in [-1., 1.] {
            let x = count.x + sign * edge;
            let y = count.y + sign * edge;
            u.line(at.x - 1.8, y, at.x + 1.8, y, tone, 1.9);
            u.line(x, at.y - 1.8, x, at.y + 1.8, tone, 1.9);
        }
    } else {
        u.dot(at.x, at.y, 2.6, NIGHT);
        u.dot(at.x, at.y, 1.6, tone);
    }
}

fn tabs(u: &mut Pad, s: &Play, x: f32, width: f32) {
    let tabs = s.clothing_tabs();
    let d = if u.controller {
        super::pointer::badge(u, pos2(x + 14., 381.), "LT", false);
        super::pointer::badge(u, pos2(x + width - 14., 381.), "RT", false);
        33.
    } else {
        0.
    };
    let bar = rect(x + d, 363., width - 2. * d, 35.);
    for (i, kind) in tabs.iter().enumerate() {
        u.category(system::cell(bar, tabs.len(), i), *kind, s.filter, true);
    }
}

/// The unoccupied space between wax and Sort bag belongs to the current
/// category. Nothing in this hint registers another target.
pub(super) fn tab_prompt(u: &Pad, icon: &str, tone: Ink, held: bool) {
    let left = u.right_edge() - 411.;
    let y = 602.;
    u.mark(icon, left + 12., y, 18., tone);
    let at = pos2(left + 41., y);
    if held {
        u.ring(at.x, at.y, 13.5, 1.4, GOLD);
    }
    super::pointer::badge(u, at, "A", true);
    u.text(left + 60., y, 87., "Select tab", SANS, 14., WHITE, LEFT);
    u.text(
        left + 74.,
        626.,
        144.,
        "Focus stays on tabs",
        SANS,
        14.,
        PALE,
        MID,
    );
}

// A ring preview can stay pinned while focus moves. Describe the physical
// target receiving the press, never the command in the comparison pane.
pub(super) fn focus_prompt(u: &Pad, s: &Play, who: Person, i: usize) {
    let x = u.right_edge() - 349.;
    let (title, name) = match u.targets[i].2 {
        Action::Select(row) => {
            let Some((id, item)) = s.gear_rows(who).get(row).copied() else {
                return;
            };
            if u.controller && s.filter.is_none() {
                u.text(x, 588., 168., "PREVIEW ONLY", LABEL, 13., GOLD, MID);
                u.text(x, 607., 168., &item.name, SANS, 15., WHITE, MID);
                u.text(
                    x,
                    627.,
                    168.,
                    if item.slot == Some(Slot::Tool)
                        && s.controls
                            .gear_drag
                            .as_ref()
                            .is_some_and(|(held, _)| held == id)
                        && s.game.members[&who].kit.get(&Slot::Tool) != Some(id)
                    {
                        "Release A on Tool to equip"
                    } else {
                        "Tap to view, hold A to move"
                    },
                    LABEL,
                    14.,
                    PALE,
                    MID,
                );
            } else {
                u.text(x + 12., 594., 144., "PREVIEW ONLY", LABEL, 13., GOLD, MID);
                u.text(x + 12., 615., 144., &item.name, SANS, 15., WHITE, MID);
            }
            return;
        }
        // On release the drag has already been cleared. A pending drop
        // equips the item, so the usual tap hint would be misleading.
        Action::GearSlot(_, Slot::Tool)
            if u.controller && !matches!(u.next, Some(Action::Do(Cmd::Equip(..)))) =>
        {
            let Some(id) = s.game.members[&who].kit.get(&Slot::Tool) else {
                return;
            };
            let tile = u.targets[i].0;
            u.text(
                tile.left() + 18.,
                tile.top() + 11.,
                28.,
                "View",
                LABEL,
                13.4,
                GOLD,
                MID,
            );
            ("INSPECT ONLY", s.data.rules.items[id].name.as_str())
        }
        Action::InspectFit(_, id) if u.controller => {
            let Some(v) = s.game.captures.get(&id) else {
                return;
            };
            (
                "INSPECT CREATURE",
                s.data.road.species[&v.species].name.as_str(),
            )
        }
        _ => return,
    };
    u.text(x, 594., 168., title, LABEL, 13., GOLD, MID);
    u.text(x, 615., 168., name, SANS, 15., WHITE, MID);
}

fn choosing_ring(s: &Play, rows: &[(&String, &first_light::content::Item)]) -> bool {
    s.socket.is_none()
        && rows
            .get(s.selected)
            .is_some_and(|(id, item)| item.slot == Some(Slot::Ring) && s.game.amount(id) > 0)
}

fn grid(u: &mut Pad, s: &Play, p: Person, x: f32, width: f32) -> Option<usize> {
    let g = &s.game;
    let all = s.gear_rows(p);
    let stock = all
        .iter()
        .enumerate()
        .filter(|(_, (id, _))| g.amount(id) > 0)
        .collect::<Vec<_>>();
    let cols = columns(width);
    let rows = stock.len().div_ceil(cols).max(DEFAULT_ROWS);
    let pitch = STOCK_H / rows as f32;
    if stock.len() <= (rows - 1) * cols {
        u.help_band = Some(rect(x, STOCK_TOP + STOCK_H - pitch, width - 3., pitch - 3.));
    }
    let cell = width / cols as f32;
    let mut focus = None;
    for j in 0..cols * rows {
        let r = rect(
            x + (j % cols) as f32 * cell,
            STOCK_TOP + (j / cols) as f32 * pitch,
            cell - 3.,
            pitch - 3.,
        );
        u.flat(r, alpha(NIGHT, 234));
        let Some(&(idx, (key, item))) = stock.get(j) else {
            u.edge(r, alpha(PALE, 45), 0.67);
            continue;
        };
        let hover = u.hit(r, digit(j), Action::Select(idx));
        if hover {
            focus = Some(idx);
            if idx != s.selected && choosing_ring(s, &all) {
                u.tip(&item.name, "Choose this piece to replace the ring preview, or drag it onto a matching slot.");
            }
        }
        let chosen = idx == s.selected && s.socket.is_none();
        let tint = bag::tint(item.kind);
        let (art, count) = item_parts(r);
        u.across(
            r,
            alpha(tint, if chosen || hover { 55 } else { 24 }),
            alpha(NAVY, 176),
        );
        u.art(item_art(key), art);
        u.edge(
            r,
            if hover || chosen {
                GOLD
            } else {
                alpha(tint, 169)
            },
            if hover || chosen { 1.8 } else { 0.8 },
        );
        if chosen {
            u.line(
                r.left() + 3.,
                r.bottom() - 4.,
                r.right() - 3.,
                r.bottom() - 4.,
                GOLD,
                2.,
            );
        }
        if !u.controller && !digit(j).is_empty() {
            let key = system::socket(r);
            u.text(key.x, key.y, 16., digit(j), LABEL, 13., PALE, MID);
        }
        u.dot(count.x, count.y, QUANTITY_RADIUS, NIGHT);
        u.ring(count.x, count.y, 10.5, 0.85, tint);
        u.text(
            count.x,
            count.y,
            18.,
            &g.amount(key).to_string(),
            LABEL,
            12.6,
            WHITE,
            MID,
        );
    }
    if stock.is_empty() {
        u.flat(
            rect(x + cell, 464., width - cell * 2., 43.),
            alpha(NIGHT, 228),
        );
        u.text(
            x + width / 2.,
            485.,
            width - 2. * cell - 10.,
            "No spare equipment   /   Check a worn slot above",
            SANS,
            15.6,
            PALE,
            MID,
        );
    }
    focus
}
fn changes(u: &Pad, s: &Play, p: Person, preview: [String; 8], area: Rect) {
    let now = numbers(s, p);
    let x = area.left();
    let w = area.width();
    let cols = [x + w * 0.53, x + w * 0.765, x + w * 0.98];
    for (col, name) in cols.into_iter().zip(["Now", "After", "Change"]) {
        u.text(col, area.top(), w * 0.21, name, LABEL, 14., GOLD, RIGHT);
    }
    let row = (area.height() - 13.) / 8.;
    for (i, label) in system::LABELS.into_iter().enumerate() {
        let r = rect(x, area.top() + 13. + row * i as f32, w, row - 1.);
        let y = r.center().y;
        let (delta, tone) = super::roster::change(&now[i], &preview[i], i == 7);
        let changed = now[i] != preview[i];
        u.flat(
            r,
            if changed {
                alpha(tone, 25)
            } else {
                alpha(NAVY, if i % 2 == 0 { 163 } else { 91 })
            },
        );
        u.mark(
            &s.data.rules.stat_icons[i],
            x + 12.,
            y,
            15.8,
            system::TONES[i],
        );
        u.text(
            x + 27.,
            y,
            w * 0.36 - 28.,
            label,
            SANS,
            14.5,
            if changed { WHITE } else { PALE },
            LEFT,
        );
        for (idx, txt) in [
            now[i].as_str(),
            preview[i].as_str(),
            if changed { delta.as_str() } else { "—" },
        ]
        .into_iter()
        .enumerate()
        {
            u.text(
                cols[idx],
                y,
                w * 0.195,
                txt,
                u.lib.face(VALUE, SANS),
                15.,
                if idx == 0 {
                    PALE
                } else if changed {
                    tone
                } else if idx == 1 {
                    WHITE
                } else {
                    alpha(PALE, 130)
                },
                RIGHT,
            );
        }
    }
}

/// The item named by the currently drawn Inspect button. Carry only that
/// offer across a direct move or a switch to E. Selection needs a fresh press.
pub(crate) struct GearPreview {
    wearer: Person,
    filter: Option<first_light::content::LootKind>,
    slot: Option<Slot>,
    item: Option<String>,
    index: usize,
    pad_focus: bool,
}
impl GearPreview {
    fn remember(u: &mut Pad, s: &Play, wearer: Person, slot: Option<Slot>, item: Option<&String>) {
        let index = u.targets.len() - 1;
        u.gear_preview = Some(Self {
            wearer,
            filter: s.filter,
            slot,
            item: item.cloned(),
            index,
            pad_focus: false,
        });
    }

    pub(super) fn settle(&mut self, u: &Pad, at: Option<egui::Pos2>) {
        self.pad_focus = u.controller && at.is_some_and(|p| u.targets[self.index].0.contains(p));
    }
    fn transfer(&self, u: &Pad) -> bool {
        self.pad_focus && !u.controller && u.pointer.is_none() && u.focus.is_none()
    }
    fn requested(&self, u: &Pad, sheet: Rect) -> bool {
        // A stick or mouse passes through empty space before reaching the
        // command. The comparison runs up to the left edge of the grid.
        let mut crossing = sheet;
        crossing.max.x = u.right_edge() - width(u);
        u.down("E")
            || self.transfer(u)
            || u.focus == Some(self.index)
            || u.pointer.is_some_and(|at| crossing.contains(at))
    }
}

fn inspect(
    u: &mut Pad,
    s: &Play,
    p: Person,
    peek: Option<usize>,
    socket: Option<Slot>,
    area: Rect,
) {
    let (g, c) = (&s.game, &s.data);
    let kit = &g.members[&p].kit;
    let rows = s.gear_rows(p);
    // While dragging, inspecting the destination used to hide what the
    // player was carrying. Preview the actual spare until the drop commits.
    let dragging = s
        .controls
        .gear_drag
        .as_ref()
        .filter(|(_, start)| u.pointer.is_some_and(|pt| pt.distance(*start) > 5.))
        .and_then(|(id, _)| rows.iter().position(|r| r.0 == id));
    // Clicking a loose ring opens two destination controls. Replacing
    // them with another tile's preview on the way across the grid made
    // them disappear under the moving hand. Only a fresh selection or
    // a drag should replace that choice. The tiles still accept both.
    let choosing_hand = dragging.is_none() && choosing_ring(s, &rows);
    // A straight path from a finger to Unequip crosses several spares.
    // A moving stick is not a new comparison. Stop over a tile, press,
    // or use a direction to inspect it. Drags still follow the hand.
    let travelling =
        u.controller && s.controls.drift != egui::Vec2::ZERO && !u.pressed && dragging.is_none();
    let (mut peek, mut socket) = if choosing_hand || travelling {
        (None, None)
    } else {
        (peek, socket)
    };
    let carrying = !choosing_hand && peek.is_none() && socket.is_none() && dragging.is_none();
    if carrying
        && let Some(prior) = &s.controls.gear_preview
        && prior.wearer == p
        && prior.filter == s.filter
        && (travelling
            || prior.requested(u, area)
            || (u.controller
                && s.controls.snap
                && u.pointer.is_none()
                && s.controls.confirm
                && s.controls.gear_command.is_some()))
    {
        match prior.slot {
            Some(k) if kit.get(&k) == prior.item.as_ref() => socket = Some(k),
            None => {
                peek = rows
                    .iter()
                    .position(|(id, _)| Some(*id) == prior.item.as_ref() && g.amount(id) > 0)
            }
            _ => {}
        }
        // Transfer only a validated Inspect offer. A spent or replaced item
        // must never pass Enter to Equip or Unequip at the same position.
        let spare = peek.is_some_and(|i| i != s.selected || s.socket.is_some());
        let slot = socket.is_some() && socket != s.socket;
        if prior.transfer(u) && (spare || slot) {
            u.focus = Some(u.targets.len());
        }
    }

    let idx = dragging.or(peek).unwrap_or(s.selected);
    let from_slot = socket.or_else(|| s.socket.filter(|_| peek.is_none()));
    let slot_item = from_slot.and_then(|n| kit.get(&n));
    let pick = if dragging.is_some() {
        rows.get(idx).copied()
    } else if let Some(k) = slot_item {
        Some((k, &c.rules.items[k]))
    } else if from_slot.is_some() {
        None
    } else {
        rows.get(idx).copied()
    };
    let x = area.left() + 12.;
    let w = area.width() - 24.;
    u.grad(
        area,
        [
            alpha(NIGHT, 228),
            alpha(NAVY, 243),
            alpha(NIGHT, 238),
            alpha(NIGHT, 245),
        ],
        9.,
    );
    let owner = c.name(p);
    let Some((key, item)) = pick else {
        let tool = from_slot == Some(Slot::Tool);
        let name = if tool {
            weapon(s, p)
        } else if from_slot.is_some() {
            from_slot.unwrap().label()
        } else {
            "No spare gear"
        };
        u.label(x, 158., w, &format!("{}   /   Equipment", c.name(p)), GOLD);
        u.title(x, 198., w, name, 30.);
        u.prose(rect(x,240.,w,100.),if tool{"Fit a tool to improve this weapon’s stats or add an effect. The weapon stays with the class."}else{"Select a spare in the grid to compare it. Find new headwear, rings and boots in the second clearing of each forest floor after building your house."},19.,PALE);
        if let Some(k) = socket
            && s.socket != Some(k)
        {
            u.cmd(
                x + 5.,
                427.,
                w - 10.,
                "E",
                "Inspect slot",
                true,
                Action::GearSlot(p, k),
            );
            GearPreview::remember(u, s, p, Some(k), None);
        } else if let Some(k) = from_slot
            && let Some(index) = rows
                .iter()
                .position(|(id, i)| k.accepts(i.slot) && g.amount(id) > 0)
        {
            u.cmd(
                x + 5.,
                427.,
                w - 10.,
                "E",
                "View matching gear",
                true,
                Action::Select(index),
            );
        } else {
            u.cmd(
                x + 5.,
                427.,
                w - 10.,
                "E",
                "View expeditions",
                true,
                if g.here() == c.home() {
                    Go(Tower)
                } else {
                    Go(Chart)
                },
            );
        }
        return;
    };
    let tone = bag::tint(item.kind);
    let preview = dragging.is_none()
        && match socket {
            Some(slot) => s.socket != Some(slot),
            None => peek.is_some() && (idx != s.selected || s.socket.is_some()),
        };
    let suggested = preferred(s, p, key);
    let target = if dragging.is_some() {
        socket.filter(|slot| slot.accepts(item.slot)).or(suggested)
    } else {
        from_slot.or(suggested)
    };
    let same = target.is_some_and(|slot| kit.get(&slot) == Some(key));
    let worn = dragging.is_none() && same && (from_slot.is_some() || g.amount(key) == 0);
    let image = rect(x, 114., 94., 78.);
    u.art(item_art(key), image);
    u.edge(image, alpha(tone, 139), 1.);
    u.icon(&item.icon, x + 19., 174., 22.);
    let side = x + 107.;
    let state = if dragging.is_some() {
        "In hand"
    } else if worn {
        "Equipped"
    } else if preview {
        "Preview"
    } else {
        "Bag"
    };
    u.label(
        side,
        126.,
        w - 110.,
        &format!("{owner}    /    {state}"),
        tone,
    );
    u.text(
        side,
        153.,
        w - 108.,
        &item.name,
        u.lib.face(SECTION, TITLE),
        25.,
        WHITE,
        LEFT,
    );
    let tag = target.map_or(item.kind.label(), slot_name);
    u.small(
        side,
        179.,
        w - 110.,
        &format!("{tag}   ·   {} free", g.amount(key)),
        GOLD,
    );
    u.prose(rect(x, 199., w, 56.), &item.use_text, 16.7, WHITE);
    let (title, action) = if let Some(slot) = target {
        let prior = kit.get(&slot).map_or(
            if slot == Slot::Tool {
                "Empty tool slot"
            } else {
                "Empty"
            },
            |k| c.rules.items[k].name.as_str(),
        );
        let for_finger = item.slot == Some(Slot::Ring) && !worn && dragging.is_none() && !preview;
        if for_finger {
            for (j, (hand, shortcut)) in [(Slot::Ring, "F"), (Slot::Band, "G")]
                .into_iter()
                .enumerate()
            {
                let r = system::cell(rect(x, 258., w, 37.), 2, j);
                let hot = u.hit(r, shortcut, Action::RingHand(hand));
                let gap = u.reserve(r);
                let col = if slot == hand { GOLD } else { PALE };
                u.flat(
                    r,
                    alpha(
                        col,
                        if hot {
                            68
                        } else if slot == hand {
                            43
                        } else {
                            12
                        },
                    ),
                );
                u.edge(r, alpha(col, if slot == hand { 229 } else { 97 }), 1.);
                let name = kit
                    .get(&hand)
                    .map_or("Empty", |k| c.rules.items[k].name.as_str());
                let pad = if u.controller {
                    5.
                } else {
                    u.keycap(shortcut, r.left() + 4., 276., hot) + 10.
                };
                let tx = r.left() + pad;
                u.text(
                    tx,
                    268.,
                    r.right() - tx - gap - 2.,
                    hand.label(),
                    LABEL,
                    13.,
                    col,
                    LEFT,
                );
                u.text(
                    tx,
                    285.,
                    r.right() - tx - gap - 2.,
                    name,
                    SANS,
                    14.,
                    WHITE,
                    LEFT,
                );
                u.tip(hand.label(), "Preview this finger before equipping.");
            }
        } else {
            let verb = if worn {
                "Remove"
            } else if same {
                "Already worn"
            } else if kit.contains_key(&slot) {
                "Replace"
            } else {
                "Current"
            };
            u.label(x + 2., 276., w - 4., &format!("{verb}   /   {prior}"), GOLD);
            u.rule(x, 292., w);
        }
        let after = g
            .preview_fit(c, p, key, slot, worn)
            .map_or_else(|| numbers(s, p), |(f, spd)| loadout::numbers_for(&f, spd));
        changes(u, s, p, after, rect(x, 309., w, 160.));
        // Dropping an identical spare only inspects it. Its creature stays fitted.
        let storage = if slot == Slot::Tool && (worn || !same) {
            g.captures.values().find(|v| v.fitted == Some(p)).map(|v| {
                let name = &c.road.species[&v.species].name;
                let talent = v.talent.key();
                let change = if worn {
                    "Unequipping stores"
                } else {
                    "Swapping stores"
                };
                format!("{change} {name} ({talent}).")
            })
        } else {
            None
        };
        if dragging.is_some() {
            let valid = socket == Some(slot);
            let color = if valid {
                MINT
            } else if socket.is_some() {
                ROSE
            } else {
                GOLD
            };
            let hint = if same && (valid || slot == Slot::Tool) {
                format!("Already worn by {owner}")
            } else if slot == Slot::Tool
                && socket.is_some()
                && !valid
                // A direction changes focus after this panel is drawn. On that
                // frame use the conditional instruction below for either landing.
                && s.controls.direction == egui::Vec2::ZERO
            {
                "Wrong slot · Move to Tool".into()
            } else if slot == Slot::Tool {
                let key = if u.controller { "Release A" } else { "Release" };
                format!("{key} on Tool to equip · {owner}")
            } else if valid {
                format!("Release   /   {}   ·   {owner}", slot_name(slot))
            } else if item.slot == Some(Slot::Ring) {
                "Move to either finger".into()
            } else {
                format!("Move to the {} slot", slot_name(slot))
            };
            let cancel = if slot == Slot::Tool {
                "Release away from Tool to cancel."
            } else {
                "Release away from a slot to cancel."
            };
            if let Some(note) = &storage {
                u.small(x, 480., w, note, PALE);
                u.small(x, 499., w, cancel, PALE);
            } else {
                u.small(x, 489., w, cancel, PALE);
            }
            let zone = rect(x + 7., 515., w - 14., 42.);
            u.flat(zone, alpha(color, 34));
            u.edge(zone, color, 1.3);
            u.text(
                zone.center().x,
                zone.center().y,
                w - 16.,
                &hint,
                SANS,
                18.,
                color,
                MID,
            );
            return;
        }
        let base = g.fighter(c, p);
        let text = if let Some(note) = storage.as_deref() {
            note
        } else if worn {
            "Removing this item returns it to the shared bag."
        } else if same {
            "You already have the same item in this slot."
        } else if base.drake_edge && slot == Slot::Tool {
            "You will lose this weapon’s Echo cut."
        } else if for_finger && kit.contains_key(&slot) {
            "Choose a finger. The old ring returns to your bag."
        } else if for_finger {
            "This finger is empty. Equip the ring here."
        } else if preview && carrying {
            "Inspect first. Your gear stays on."
        } else if u.controller {
            "Hold A to drag a spare onto its slot."
        } else {
            "Drag onto a slot or confirm below."
        };
        u.small(x, 490., w, text, PALE);
        if worn {
            (
                format!("Unequip {}   ·   {owner}", item.name),
                Do(Cmd::Remove(p, slot)),
            )
        } else if same {
            (
                format!("Inspect worn {}   ·   {owner}", item.name),
                Action::GearSlot(p, slot),
            )
        } else if for_finger {
            (
                format!(
                    "{} {}   ·   {owner}",
                    if kit.contains_key(&slot) {
                        "Replace"
                    } else {
                        "Equip"
                    },
                    slot.label().to_lowercase()
                ),
                fit(p, key.clone(), slot),
            )
        } else {
            (
                format!("Equip {}   ·   {owner}", item.name),
                fit(p, key.clone(), slot),
            )
        }
    } else {
        u.label(x, 327., w, "Bag   /   Shared by the party", GOLD);
        u.rule(x, 344., w);
        u.prose(rect(x,361.,w,99.),"These supplies stay in the shared bag. Choose Equipment above the grid to change what a traveller wears.",18.,PALE);
        ("Open your bag".to_owned(), Go(Stores))
    };
    if preview {
        let act = if let Some(slot) = socket {
            Action::GearSlot(p, slot)
        } else {
            Action::Select(idx)
        };
        u.cmd(
            x + 6.,
            513.,
            w - 12.,
            "E",
            &format!("Inspect {}", item.name),
            true,
            act,
        );
        GearPreview::remember(u, s, p, socket, Some(key));
    } else {
        u.cmd(x + 6., 513., w - 12., "E", &title, true, action);
    }
}

fn width(u: &Pad) -> f32 {
    542. + u.extra() * 0.57
}
fn stats_width(u: &Pad) -> f32 {
    154. + u.extra() * 0.12
}
pub(super) fn center(u: &Pad) -> egui::Pos2 {
    pos2(
        u.right_edge() - (width(u) - stats_width(u) - 5.) * 0.5,
        228.5,
    )
}
pub fn gear(u: &mut Pad, s: &Play, p: Person) {
    let g = &s.game;
    let right = u.right_edge();
    let width = width(u);
    let x = right - width;
    let stats = stats_width(u);
    let sheet = (x - u.left() - 27.).min(431.);
    let side = x - sheet - 25.;
    let v = u.viewport;
    u.across(v, alpha(NIGHT, 76), alpha(NIGHT, 188));
    u.flat(
        rect(x - 14., v.top(), v.right() - x + 14., v.height()),
        alpha(NIGHT, 232),
    );
    u.line(x - 14., v.top(), x - 14., v.bottom(), alpha(GOLD, 155), 1.);
    u.label(u.left(), 27., 235., "Party   /   Equipment", GOLD);
    u.link(right - 93., 27., 93., "Esc", "Back", Action::Back);
    switcher(u, s, p, x, width);
    attributes(u, s, p, x, stats - 6.);
    u.line(x + stats, 110., x + stats, 350., alpha(PALE, 69), 0.95);
    let focus = s.socket.or_else(|| {
        s.gear_rows(p)
            .get(s.selected)
            .and_then(|(k, _)| preferred(s, p, k))
    });
    let slot = body(
        u,
        s,
        p,
        rect(x + stats + 6., 103., width - stats - 7., 251.),
        focus,
    );
    tabs(u, s, x, width);
    let peek = grid(u, s, p, x, width);
    inspect(u, s, p, peek, slot, rect(side, 103., sheet, 468.));
    // An external change can invalidate an Inspect offer between drawing
    // it and receiving the press. Show the new command once before letting
    // the same button act. An explicit inspection clears the old offer.
    if s.controls.gear_preview.is_some()
        && u.gear_preview.is_none()
        && u.fired.is_some_and(|r| {
            u.targets
                .iter()
                .any(|(area, key, _)| *area == r && key == "E")
        })
    {
        u.next = None;
        u.fired = None;
    }
    u.rule(x, 577., width);
    u.supplies(g, x + 6., 602.);
    u.link(
        right - 255.,
        603.,
        244.,
        "O",
        if s.bag_sorted {
            "Sort bag   /   Normal"
        } else {
            "Sort bag   /   Stack size"
        },
        Action::SortBag,
    );
    if !u.controller {
        u.link(side + 9., 601., 119., "Q", "Back", Action::Back);
    }
    if g.here() == s.data.home() {
        u.link(
            side + sheet - 204.,
            601.,
            201.,
            "M",
            "Expedition routes",
            Go(Tower),
        );
    }
}

#[test]
fn gear_art_and_stack_never_touch_the_focus_cue() {
    // Exercise both sides of every column break, including fractional scales.
    let mut tested = 0;
    for unit in 0..=1440 {
        let w = 542. + unit as f32 / 10.;
        let tile = rect(70., 406., w / columns(w) as f32 - 3., 51.);
        let (art, count) = item_parts(tile);
        let cue = system::socket(tile);
        let circle = |p, r| Rect::from_center_size(p, egui::Vec2::splat(r * 2.));
        let glyph = circle(cue, 13.);
        let quantity = circle(count, QUANTITY_RADIUS);
        assert!(tile.shrink(2.).contains_rect(art) && art.width() >= 35.);
        assert!(tile.shrink(2.).contains_rect(quantity));
        assert!(tile.shrink(4.).contains_rect(glyph));
        assert!(!art.expand(3.).intersects(quantity));
        assert!(!art.expand(4.).intersects(glyph));
        assert!(!quantity.expand(2.).intersects(glyph));
        let body = rect(92., 125., 88. + (w - 542.) * 0.21, 68.);
        assert!(
            !circle(body_mark(body), 13.)
                .expand(4.)
                .intersects(circle(system::socket(body), 13.))
        );
        tested += 1;
    }
    eprintln!(
        "{tested} grid widths kept image, count and padded action separate, plus all six body positions."
    );
}
