//! The button reached must still describe the item that led to it.
use super::*;
use Person::Hero;
use bevy::prelude::GamepadButton::{DPadLeft, South};
use device::PadInput;

fn stroke(b: &mut Bench, key: Key) {
    b.paint(
        [true, false]
            .map(|pressed| Event::Key {
                key,
                physical_key: Some(key),
                pressed,
                repeat: false,
                modifiers: Default::default(),
            })
            .into(),
    );
}
fn stocked() -> Bench {
    let mut b = Bench::new();
    let mut w = Walk::start(&b.p.data, 7);
    w.opening().unwrap();
    let g = crate::proof::state(&mut w.stops, "gear-set").unwrap();
    drop(w);
    b.load(g);
    crate::proof::select(&mut b.p, "gear-set");
    b.p.proof = false;
    b.p.controls = Default::default();
    b.size = [1440., 900.];
    b
}
fn e(b: &mut Bench) -> Action {
    b.paint(vec![]).into_iter().find(|t| t.1 == "E").unwrap().2
}
fn preview_tile(b: &mut Bench, pad: bool) -> usize {
    b.p.controls.pad = pad;
    let tiles = b.paint(vec![]);
    let i = tiles.iter().position(|t| t.1 == "6").unwrap();
    let Action::Select(id) = tiles[i].2 else {
        panic!()
    };
    if pad {
        b.p.controls.cursor = Some(tiles[i].0.center())
    } else {
        b.p.hotkey = Some(i)
    }
    assert_eq!(e(b), Action::Select(id));
    id
}
fn point_left(b: &mut Bench, pad: &mut PadInput) {
    for value in [1., 0.] {
        pad.button(DPadLeft, value);
        pad.paint(b);
        assert!(b.p.pending.is_none());
    }
}
#[test]
fn gear_inspect_is_still_the_preview_after_a_keyboard_move() {
    let mut b = stocked();
    let before = b.p.game.clone();
    let choice = preview_tile(&mut b, false);
    stroke(&mut b, Key::ArrowLeft);
    let targets = b.paint(vec![]);
    let (_, key, cmd) = &targets[b.p.hotkey.unwrap()];
    assert_eq!(key, "E");
    assert_eq!(*cmd, Action::Select(choice));
    assert!(b.p.pending.is_none());
    stroke(&mut b, Key::Enter);
    assert_eq!(b.p.pending, Some(Action::Select(choice)));
    b.p.progress(0., b.p.game.time).unwrap();
    assert_eq!(b.p.selected, choice);
    assert_eq!(b.p.game, before);
}
#[test]
fn gear_holding_inspect_needs_a_fresh_press_before_equipping() {
    let mut b = stocked();
    let mut pad = PadInput::new();
    let before = b.p.game.clone();
    let choice = preview_tile(&mut b, true);
    let id = b.p.gear_rows(Hero)[choice].0.clone();
    point_left(&mut b, &mut pad);
    let targets = b.paint(vec![]);
    let (button, _, action) = targets.iter().find(|t| t.1 == "E").unwrap();
    assert!(button.contains(b.p.controls.cursor.unwrap()));
    assert_eq!(*action, Action::Select(choice));
    pad.button(South, 1.);
    for _ in 0..12 {
        pad.paint(&mut b);
        assert!(b.p.pending.is_none());
        assert_eq!(b.p.game, before);
    }
    pad.button(South, 0.);
    pad.paint(&mut b);
    assert_eq!(b.p.pending, Some(Action::Select(choice)));
    b.p.progress(0., b.p.game.time).unwrap();
    assert_eq!(b.p.selected, choice);
    assert_eq!(b.p.game, before);
    let equip = Action::Do(Cmd::Equip(Hero, id));
    assert_eq!(e(&mut b), equip);
    pad.button(South, 1.);
    pad.paint(&mut b);
    assert!(b.p.pending.is_none());
    pad.button(South, 0.);
    pad.paint(&mut b);
    assert_eq!(b.p.pending, Some(equip));
}
#[test]
fn gear_keyboard_shortcut_agrees_with_the_last_visible_controller_offer() {
    let mut b = stocked();
    let mut pad = PadInput::new();
    let id = preview_tile(&mut b, true);
    point_left(&mut b, &mut pad);
    assert_eq!(e(&mut b), Action::Select(id));
    b.p.controls.mouse_mode();
    stroke(&mut b, Key::E);
    assert_eq!(b.p.pending, Some(Action::Select(id)));
}
#[test]
fn gear_mouse_shortcut_agrees_with_the_hover_preview() {
    let mut b = stocked();
    let tiles = b.paint(vec![]);
    let (tile, _, action) = tiles.iter().find(|t| t.1 == "6").unwrap();
    let point = (tile.center().to_vec2() * (1440. / 1024.)).to_pos2();
    b.paint(vec![Event::PointerMoved(point)]);
    assert_eq!(e(&mut b), *action);
    b.p.controls.mouse_mode();
    stroke(&mut b, Key::E);
    assert_eq!(b.p.pending, Some(action.clone()));
}

fn target(b: &mut Bench, k: &str) -> egui::Pos2 {
    b.paint(vec![])
        .iter()
        .find(|t| t.1 == k)
        .unwrap()
        .0
        .center()
}

#[test]
fn a_click_across_the_gap_inspects_before_equipping() {
    let mut b = stocked();
    let before = b.p.game.clone();
    let tile = target(&mut b, "6");
    let move_to = |p: egui::Pos2| Event::PointerMoved((p.to_vec2() * (1440. / 1024.)).to_pos2());
    b.paint(vec![move_to(tile)]);
    let a = e(&mut b);
    let Action::Select(choice) = a else {
        panic!("{a:?}")
    };
    let to = target(&mut b, "E");
    for i in 1..=40 {
        b.paint(vec![move_to(tile.lerp(to, i as f32 / 40.))]);
        assert_eq!(e(&mut b), a, "step {i}");
        assert!(b.p.pending.is_none());
    }
    b.click(to.x, to.y);
    assert_eq!(b.p.selected, choice);
    assert_eq!(b.p.game, before);
    assert_eq!(e(&mut b), Action::Do(Cmd::Equip(Hero, "bellcap".into())));
    b.click(to.x, to.y);
    assert_eq!(b.p.game.members[&Hero].kit[&Slot::Head], "bellcap");
    assert_eq!(
        b.p.game.members[&Hero].kit[&Slot::Boots],
        before.members[&Hero].kit[&Slot::Boots]
    );
}

fn steer(b: &mut Bench, pad: &mut PadInput, to: egui::Pos2) {
    let previous = e(b);
    use bevy::prelude::GamepadAxis::{LeftStickX, LeftStickY};
    for _ in 0..120 {
        let delta = to - b.p.controls.cursor.unwrap();
        let stop = delta.length() < 8.;
        let stick = if stop {
            egui::Vec2::ZERO
        } else {
            delta.normalized() * (0.29 + (delta.length() / 230.).min(0.68))
        };
        pad.axis(LeftStickX, stick.x);
        pad.axis(LeftStickY, -stick.y);
        pad.sample(b);
        let drawn = b.paint(vec![]);
        assert!(b.p.pending.is_none());
        if !stop {
            let command = drawn.iter().find(|t| t.1 == "E").unwrap();
            assert_eq!(
                command.2, previous,
                "moving to {to:?} at {:?}",
                b.p.controls.cursor
            );
        }
        if stop {
            return;
        }
    }
    panic!("No arrival at {to:?} from {:?}", b.p.controls.cursor);
}

#[test]
fn crossing_stock_by_stick_preserves_a_selected_finger_and_a_fresh_comparison() {
    let mut b = stocked();
    let mut pad = PadInput::new();
    let mut w = Walk::start(&b.p.data, 7);
    w.opening().unwrap();
    let mut g = first_light::scenario::at_water(&b.p.data, w.stops["party"].clone()).unwrap();
    drop(w);
    for change in [
        Cmd::Equip(Hero, "bellcap".into()),
        Cmd::Equip(Hero, "greaves".into()),
        Cmd::EquipAt(Hero, "brook".into(), Slot::Band),
        Cmd::Equip(Hero, "brook".into()),
    ] {
        g.apply(&b.p.data, change).unwrap();
    }
    assert_eq!(g.members[&Hero].kit[&Slot::Band], "brook");
    assert_eq!(g.members[&Hero].kit[&Slot::Ring], "brook");
    b.load(g);
    b.p.go(Panel::Gear(Hero));
    pad_click(&mut b, Action::GearSlot(Hero, Slot::Band));
    let expected = Action::Do(Cmd::Remove(Hero, Slot::Band));
    let original = b.p.game.clone();
    assert_eq!(e(&mut b), expected);
    let dest = target(&mut b, "E");
    steer(&mut b, &mut pad, dest);
    assert_eq!(focused(&mut b), Some(expected));
    let tile = target(&mut b, "1");
    steer(&mut b, &mut pad, tile);
    let preview = e(&mut b);
    assert!(matches!(preview, Action::Select(_)), "{preview:?}");
    steer(&mut b, &mut pad, dest);
    assert_eq!(focused(&mut b), Some(preview));
    assert_eq!(b.p.game, original);
}

#[test]
fn inspect_survives_a_column_change_without_moving_to_another_item() {
    let mut b = stocked();
    let original = b.p.game.clone();
    for (from, to) in [
        (1844., 1845.),
        (1845., 1844.),
        (1440., 2160.),
        (2160., 1440.),
    ] {
        for controller in [false, true] {
            b.p.controls = Default::default();
            b.p.hotkey = None;
            b.p.pending = None;
            b.size = [from, 900.];
            b.p.controls.pad = controller;
            let tiles = b.paint(vec![]);
            let start = tiles
                .iter()
                .position(|t| {
                    matches!(t.2,Action::Select(i) if i!=b.p.selected) && t.0.center().y > 460.
                })
                .unwrap();
            let action = tiles[start].2.clone();
            if controller {
                b.p.controls.snap_to(&tiles[start])
            } else {
                b.p.hotkey = Some(start)
            }
            assert_eq!(e(&mut b), action);
            if controller {
                let mut pad = PadInput::new();
                point_left(&mut b, &mut pad);
            } else {
                stroke(&mut b, Key::ArrowLeft)
            }
            assert_eq!(
                focused(&mut b),
                Some(action.clone()),
                "left {from:?} pad={controller}"
            );
            let from_button = target(&mut b, "E");
            if controller {
                assert!(from_button.distance(b.p.controls.cursor.unwrap()) < 8.);
            }
            b.size = [to, 900.];
            let visible = e(&mut b);
            let after = focused(&mut b);
            assert_eq!(
                (visible, after),
                (action.clone(), Some(action)),
                "from {from} to {to}, pad={controller}"
            );
            assert_eq!(b.p.game, original);
            assert!(b.p.pending.is_none());
        }
    }
}
#[test]
fn enter_after_the_pad_confirms_the_visible_inspect_offer() {
    let mut b = stocked();
    let mut pad = PadInput::new();
    let original = b.p.game.clone();
    let id = preview_tile(&mut b, true);
    point_left(&mut b, &mut pad);
    assert_eq!(focused(&mut b), Some(Action::Select(id)));
    b.p.controls.mouse_mode();
    stroke(&mut b, Key::Enter);
    assert_eq!(b.p.pending, Some(Action::Select(id)));
    b.p.progress(0., b.p.game.time).unwrap();
    assert_eq!(b.p.game, original);
    assert_eq!(b.p.selected, id);
}

#[test]
fn enter_never_spends_when_the_preview_has_been_replaced() {
    for replacement in ["selected", "other wearer", "section"] {
        let mut b = stocked();
        let mut pad = PadInput::new();
        let before = b.p.game.clone();
        let choice = preview_tile(&mut b, true);
        point_left(&mut b, &mut pad);
        assert_eq!(focused(&mut b), Some(Action::Select(choice)));
        match replacement {
            "selected" => {
                b.p.socket = None;
                b.p.selected = choice;
            }
            "other wearer" => b.p.go(Panel::Gear(Person::Nella)),
            _ => {
                b.p.filter = Some(first_light::content::LootKind::Material);
                b.p.selected = 0;
            }
        }
        b.p.controls.mouse_mode();
        stroke(&mut b, Key::Enter);
        assert_eq!(b.p.pending, None, "{replacement}");
        assert_eq!(b.p.game, before);
    }
}

#[test]
fn straight_to_the_drawn_inspect_command_keeps_the_shown_action() {
    for scene in ["gear-boots", "gear-hood", "gear-set", "gear-nella"] {
        let mut b = Bench::new();
        let mut w = Walk::start(&b.p.data, 7);
        w.full().unwrap();
        let g = crate::proof::state(&mut w.stops, scene).unwrap();
        drop(w);
        for dim in [[1440., 900.], [1280., 720.], [2560., 1020.], [3440., 1440.]] {
            b.size = dim;
            b.load(g.clone());
            crate::proof::select(&mut b.p, scene);
            b.p.proof = false;
            b.p.controls = Default::default();
            b.p.controls.pad = true;
            b.p.controls.snap = true;
            b.p.hotkey = None;
            b.paint(vec![]);
            let list = b.paint(vec![]);
            let cell = list.iter().find(|(_, k, _)| k == "E").unwrap();
            let offer = cell.2.clone();
            assert!(
                matches!(offer, Action::Select(_)),
                "{scene} {dim:?} {offer:?}"
            );
            // The proof dresses the wearer during setup. Compare with
            // the actual item state being shown immediately before input.
            let on_display = b.p.game.clone();
            // No reset between the painted comparison and this press.
            b.p.controls.cursor = Some(cell.0.center());
            let mut pad = PadInput::new();
            pad.button(South, 1.);
            pad.paint(&mut b);
            assert!(b.p.pending.is_none());
            pad.button(South, 0.);
            pad.paint(&mut b);
            assert_eq!(b.p.pending, Some(offer), "{scene} {dim:?}");
            assert_eq!(b.p.game, on_display);
        }
    }
}

#[test]
fn a_supplies_tab_keeps_its_own_inspect_button() {
    use first_light::content::LootKind::{Junk, Material};
    let mut b = stocked();
    for kind in [Junk, Material] {
        let ids: Vec<_> =
            b.p.data
                .rules
                .items
                .iter()
                .filter(|(_, item)| item.kind == kind)
                .map(|(id, _)| id.clone())
                .take(3)
                .collect();
        for k in ids {
            b.p.game.store.insert(k, 2);
        }
        pad_click(&mut b, Action::Filter(Some(kind)));
        assert_eq!(b.p.filter, Some(kind));
        assert_eq!(b.p.selected, 0);
        let before = b.p.game.clone();
        let cells = b.paint(vec![]);
        let tile = cells.iter().find(|(_, k, _)| k == "2").unwrap();
        b.p.controls.snap_to(tile);
        assert_eq!(e(&mut b), Action::Select(1));
        let cells = b.paint(vec![]);
        let go = cells.iter().find(|(_, k, _)| k == "E").unwrap();
        b.p.controls.snap_to(go);
        assert_eq!(e(&mut b), Action::Select(1), "moved to Inspect in {kind:?}");
        b.p.controls.mouse_mode();
        stroke(&mut b, Key::Enter);
        assert_eq!(b.p.pending, Some(Action::Select(1)));
        b.p.progress(0., b.p.game.time).unwrap();
        assert_eq!(b.p.selected, 1);
        assert_eq!(b.p.game, before);
    }
}

#[test]
fn pressing_e_never_equips_a_replacement_for_the_inspect_offer() {
    for change in ["selected", "spent", "other wearer", "section"] {
        let mut b = stocked();
        let mut pad = PadInput::new();
        let choice = preview_tile(&mut b, true);
        point_left(&mut b, &mut pad);
        assert_eq!(focused(&mut b), Some(Action::Select(choice)));
        match change {
            "selected" => {
                b.p.socket = None;
                b.p.selected = choice;
            }
            "spent" => {
                let id = b.p.gear_rows(Hero)[choice].0.clone();
                b.p.game.store.remove(&id);
            }
            "other wearer" => b.p.go(Panel::Gear(Person::Nella)),
            _ => {
                b.p.filter = Some(first_light::content::LootKind::Material);
                b.p.selected = 0;
            }
        }
        let after_change = b.p.game.clone();
        b.p.controls.mouse_mode();
        stroke(&mut b, Key::E);
        assert!(
            !matches!(b.p.pending, Some(Action::Do(_))),
            "{change} {:?}",
            b.p.pending
        );
        assert_eq!(b.p.game, after_change);
    }
}

#[test]
fn a_direction_with_confirm_never_turns_inspect_into_remove() {
    for size in [[1280., 720.], [1440., 900.], [3440., 1440.]] {
        let mut b = stocked();
        b.size = size;
        let before = b.p.game.clone();
        let mut pad = PadInput::new();
        b.p.controls.pad = true;
        let tiles = b.paint(vec![]);
        let (tile, _, action) = tiles.iter().find(|(_, k, _)| k == "1").unwrap();
        let Action::Select(id) = *action else {
            panic!("the first spare should be selectable")
        };
        b.p.controls.cursor = Some(tile.center());
        assert_eq!(e(&mut b), Action::Select(id));
        for value in [1., 0.] {
            pad.button(DPadLeft, value);
            pad.button(South, value);
            pad.paint(&mut b);
            assert!(b.p.pending.is_none());
        }
        assert_eq!(e(&mut b), Action::Select(id));
        assert!(b.p.controls.gear_drag.is_none());
        assert_eq!(b.p.game, before);
        pad.button(South, 1.);
        pad.paint(&mut b);
        assert!(b.p.pending.is_none());
        pad.button(South, 0.);
        pad.paint(&mut b);
        assert_eq!(b.p.pending, Some(Action::Select(id)));
        assert_eq!(b.p.game, before);
    }
}
#[test]
fn a_fresh_controller_can_recover_the_keyboard_inspect_button() {
    let mut b = stocked();
    let mut pad = PadInput::new();
    let before = b.p.game.clone();
    let id = preview_tile(&mut b, false);
    stroke(&mut b, Key::ArrowLeft);
    assert_eq!(e(&mut b), Action::Select(id));
    for value in [1., 0.] {
        pad.button(South, value);
        pad.paint(&mut b);
        assert!(b.p.pending.is_none());
    }
    let targets = b.paint(vec![]);
    let on_button = b.p.controls.cursor.unwrap();
    assert!(
        targets
            .iter()
            .any(|(r, k, a)| r.contains(on_button) && k == "E" && *a == Action::Select(id))
    );
    assert_eq!(b.p.game, before);
    for value in [1., 0.] {
        pad.button(South, value);
        pad.paint(&mut b);
    }
    assert_eq!(b.p.pending, Some(Action::Select(id)));
    assert_eq!(b.p.game, before);
}

#[test]
fn a_controller_press_cannot_inherit_a_replaced_keyboard_offer() {
    for change in ["selected", "spent", "other wearer", "section"] {
        for when in ["before press", "before release"] {
            let mut b = stocked();
            let mut pad = PadInput::new();
            let choice = preview_tile(&mut b, false);
            stroke(&mut b, Key::ArrowLeft);
            assert_eq!(e(&mut b), Action::Select(choice));
            if when == "before release" {
                pad.button(South, 1.);
                pad.paint(&mut b);
                assert!(b.p.pending.is_none());
            }
            match change {
                "selected" => {
                    b.p.socket = None;
                    b.p.selected = choice;
                }
                "spent" => {
                    let id = b.p.gear_rows(Hero)[choice].0.clone();
                    b.p.game.store.remove(&id);
                }
                "other wearer" => b.p.go(Panel::Gear(Person::Nella)),
                _ => {
                    b.p.filter = Some(first_light::content::LootKind::Material);
                    b.p.selected = 0;
                }
            }

            let snapshot = b.p.game.clone();
            if when == "before press" {
                pad.button(South, 1.);
                pad.paint(&mut b);
                assert!(b.p.pending.is_none(), "{change} {when}");
            }
            pad.button(South, 0.);
            pad.paint(&mut b);
            assert!(b.p.pending.is_none(), "{change} {when} {:?}", b.p.pending);
            assert_eq!(snapshot, b.p.game);
        }
    }
}
