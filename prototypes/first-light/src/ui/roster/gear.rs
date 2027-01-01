//! A profile can open while reading a receipt or talking to an unrecruited
//! traveller. Inspect the actual kit here. Only the wardrobe changes it.
use super::*;

const SLOTS: [Slot; 6] = [
    Slot::Tool,
    Slot::Head,
    Slot::Coat,
    Slot::Boots,
    Slot::Ring,
    Slot::Band,
];

fn empty_icon(slot: Slot) -> &'static str {
    match slot {
        Slot::Head => "hood",
        Slot::Coat => "cloak",
        Slot::Boots => "boot",
        Slot::Ring | Slot::Band => "signet",
        Slot::Tool => "sword",
    }
}

pub(super) fn show(u: &mut Pad, s: &Play, p: Person, x: f32, w: f32) {
    let (g, c) = (&s.game, &s.data);
    let kit = &g.members[&p].kit;
    let weapon = loadout::weapon(s, p);
    let mut selection = s.selected.min(SLOTS.len() - 1);
    let cells = std::array::from_fn::<_, 6, _>(|i| {
        let row = rect(x, 231. + (i / 2) as f32 * 55., w, 50.);
        let cell = system::cell(row, 2, i % 2);
        if u.hit(cell, digit(i), Action::Select(i)) {
            selection = i;
        }
        u.reserve(cell);
        cell
    });
    for (i, (slot, area)) in SLOTS.into_iter().zip(cells).enumerate() {
        let item = kit.get(&slot);
        let hot = i == selection;
        let tone = if hot {
            GOLD
        } else if item.is_some() {
            MINT
        } else {
            PALE
        };
        u.flat(area, if hot { Ink::from_rgb(59, 48, 36) } else { NAVY });
        u.edge(area, alpha(tone, if hot { 245 } else { 72 }), 1.);
        let cx = area.left() + 26.;
        let cy = area.center().y;
        let label = if let Some(key) = item {
            u.art(item_art(key), rect(cx - 20., cy - 20., 40., 40.));
            c.rules.items[key].name.as_str()
        } else if slot == Slot::Tool {
            u.mark(loadout::weapon_icon(s, p), cx, cy, 26., tone);
            weapon
        } else {
            u.mark(empty_icon(slot), cx, cy, 23., alpha(tone, 140));
            "Empty"
        };
        let tx = area.left() + 56.;
        let width = area.width() - 96.;
        let title = if slot == Slot::Tool && item.is_some() {
            weapon
        } else {
            slot.label()
        };
        u.label(tx, cy - 10., width, title, tone);
        u.text(tx, cy + 10., width, label, SANS, 15.2, WHITE, LEFT);
        if !u.controller {
            u.keycap(digit(i), area.right() - 34., cy, hot);
        }
    }

    let slot = SLOTS[selection];
    let item = kit.get(&slot).map(|k| &c.rules.items[k]);
    let description = if let Some(info) = item {
        if slot == Slot::Tool {
            format!("{} is fitted to {weapon}. {}", info.name, info.use_text)
        } else {
            info.use_text.clone()
        }
    } else if slot == Slot::Tool {
        format!(
            "{weapon} is the class weapon. A fitting adds its bonuses without replacing the weapon."
        )
    } else {
        "This slot is empty. Choose Equipment in Party to fit a piece from the bag.".into()
    };
    u.paragraph(rect(x, 397., w, 55.), &description, 17.4, WHITE, true);
    u.rule(x, 460., w);
    if let Some(creature) = g.captures.values().find(|a| a.fitted == Some(p)) {
        let name = &c.road.species[&creature.species].name;
        let texture = crate::presentation::plate::image(u.ctx, s, &creature.species, None);
        u.painter.image(
            texture.id(),
            u.area(rect(x, 470., 63., 63.)),
            rect(0., 0., 1., 1.),
            Ink::WHITE,
        );
        u.label(
            x + 72.,
            480.,
            w - 78.,
            &format!("Fitted creature    /    {name}"),
            MINT,
        );
        u.prose(
            rect(x + 72., 493., w - 78., 45.),
            &loadout::talent(creature.talent, u.controller),
            17.3,
            WHITE,
        );
    } else {
        u.mark("net", x + 14., 491., 24., PALE);
        u.body(x + 38., 491., w - 42., "No creature fitted", 18., PALE);
    }
}
