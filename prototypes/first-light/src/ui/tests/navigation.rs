//! Follow the first actionable target across a return, layout change or move.
use super::*;
use Panel::*;
use Person::*;
use bevy::prelude::GamepadButton::{self, *};
use device::PadInput;

const SIZES: [[f32; 2]; 4] = [[1440., 900.], [1280., 720.], [2560., 1020.], [3440., 1440.]];

fn traveller(b: &Bench) -> Person {
    b.p.roster()[b.p.page * 3 + b.p.selected]
}

fn press(b: &mut Bench, pad: &mut PadInput, input: GamepadButton) {
    for value in [1., 0.] {
        pad.button(input, value);
        pad.paint(b);
        b.p.progress(0., b.p.game.time).unwrap();
    }
}

fn center(b: &mut Bench, key: &str) -> Pos2 {
    b.paint(vec![])
        .into_iter()
        .find(|t| t.1 == key)
        .unwrap()
        .0
        .center()
}

fn pixel(size: [f32; 2], p: Pos2) -> Pos2 {
    let scale = (size[0] / 1024.).min(size[1] / 640.);
    pos2(size[0] / 2., size[1] / 2.) + (p - pos2(512., 320.)) * scale
}

fn touch(b: &mut Bench, pos: Pos2, pressed: bool) {
    b.paint(vec![
        Event::PointerMoved(pos),
        Event::PointerButton {
            pos,
            button: PointerButton::Primary,
            pressed,
            modifiers: Default::default(),
        },
    ]);
}

fn labels(b: &mut Bench) -> Vec<(String, Pos2)> {
    b.ctx.begin_pass(RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, b.size.into())),
        focused: true,
        ..Default::default()
    });
    let mut ui = Pad::new(&b.p, &b.ctx, &b.resources);
    scene(&mut ui, &b.p);
    b.ctx
        .end_pass()
        .shapes
        .into_iter()
        .filter_map(|item| {
            let egui::Shape::Text(t) = item.shape else {
                return None;
            };
            let at = (t.pos + t.galley.size() * 0.5 - ui.origin) / ui.scale;
            Some((t.galley.text().to_owned(), at.to_pos2()))
        })
        .collect()
}

#[test]
fn party_selection_keeps_enter_on_the_traveller_and_respects_tab() {
    let mut b = Bench::new();
    let mut w = Walk::start(&b.p.data, 7);
    w.opening().unwrap();
    let party = w.stops["party"].clone();
    drop(w);
    for size in SIZES {
        b.size = size;
        for tab in [false, true] {
            b.load(party.clone());
            b.p.go(Crew);
            // Swap Venn with You. Choosing Nella shows both F and B again.
            for key in ["1", "G", "3", "1", "2"] {
                b.key(key);
            }
            assert_eq!(traveller(&b), Nella);
            let before = b.p.game.clone();
            let expected = if tab {
                b.paint(
                    [true, false]
                        .map(|pressed| Event::Key {
                            key: Key::Tab,
                            physical_key: Some(Key::Tab),
                            pressed,
                            repeat: false,
                            modifiers: Default::default(),
                        })
                        .into(),
                );
                assert!(b.p.pending.is_none());
                Venn
            } else {
                Nella
            };
            b.key("Enter");
            assert_eq!(b.p.game, before, "Enter must not place Nella in space 6");
            assert_eq!(b.p.panel, Crew);
            assert_eq!(traveller(&b), expected);
            assert_eq!(focused(&mut b), Some(Action::Ally(expected)));
        }
    }
}

#[test]
fn party_returns_follow_the_traveller_into_reserve_and_across_pages() {
    let mut b = Bench::new();
    let mut w = Walk::start(&b.p.data, 7);
    w.opening().unwrap();
    let state = w.stops["party"].clone();
    drop(w);
    for size in SIZES {
        b.size = size;
        for caller in ["1", "2", "3", "4"] {
            for edit in [
                &[][..],
                &["F"],
                &["1", "B"],
                &["4", "G", "2"],
                &["4", "G", "6"],
            ] {
                b.load(state.clone());
                b.p.go(Crew);
                b.key(caller);
                let original = traveller(&b);
                b.key("T");
                b.key("P");
                for k in edit {
                    b.key(k);
                }
                let committed = b.p.game.clone();
                b.key("Esc");
                assert_eq!(b.p.panel, Tower);
                b.key("Esc");
                assert_eq!(b.p.panel, Crew);
                assert_eq!(traveller(&b), original);
                assert_eq!(focused(&mut b), Some(Action::Go(Tower)));
                b.key("E");
                assert_eq!(b.p.panel, Gear(original));
                assert_eq!(b.p.game, committed);
            }
        }
    }
    b.load(state);
    b.p.go(Crew);
    b.key("4");
    b.key("G");
    b.key("T");
    // Simulate a removed roster entry while away, without changing a save.
    b.p.game = Game::new(&b.p.data, 7, 100);
    b.key("Esc");
    assert_eq!(traveller(&b), Hero);
    assert_eq!(b.p.moving, None);
}

#[test]
fn party_keeps_only_an_unfinished_move_on_return() {
    let mut b = Bench::new();
    let mut w = Walk::start(&b.p.data, 7);
    w.opening().unwrap();
    let state = w.stops["party"].clone();
    drop(w);
    for person in ["2", "3", "4"] {
        for interrupt in ["F1", "I", "O", "T", "E"] {
            b.load(state.clone());
            b.p.go(Crew);
            b.key(person);
            let who = traveller(&b);
            b.key("G");
            b.key(interrupt);
            assert_ne!(b.p.panel, Crew);
            assert_eq!(b.p.moving, None);
            b.key("Esc");
            assert_eq!(b.p.moving, Some(who));
            assert!(b.p.controls.drag.is_none());
            b.key("4");
            assert_eq!(b.p.game.position(who), Some(3));
            assert_eq!(b.p.moving, None);
            let committed = b.p.game.clone();
            b.key("G");
            b.key("Esc");
            b.key("F1");
            b.key("Esc");
            assert_eq!(b.p.moving, None);
            assert_eq!(b.p.game, committed);
        }
    }
    b.load(state);
    b.p.go(Crew);
    for key in ["G", "T", "P", "G", "4", "Esc", "Esc"] {
        b.key(key);
    }
    assert_eq!(b.p.game.position(Hero), Some(3));
    assert_eq!(
        b.p.moving, None,
        "the inner move superseded the outer choice"
    );
}

#[test]
fn shared_destinations_return_to_the_exact_initiating_control() {
    let mut b = Bench::new();
    let mut w = Walk::start(&b.p.data, 7);
    w.full().unwrap();
    w.alternate_return().unwrap();
    let samples = [
        "iris",
        "family",
        "waiting",
        "city-first",
        "city-nella",
        "board",
    ]
    .map(|name| (name, crate::proof::state(&mut w.stops, name).unwrap()));
    let later = w.stops["left-behind"].clone();
    drop(w);
    let mut pad = PadInput::new();
    for (name, game) in samples {
        let keys = match name {
            "city-first" => ["3", "E"],
            "city-nella" | "board" => ["1", "E"],
            _ => ["S", "Q"],
        };
        for size in SIZES {
            b.size = size;
            for key in keys {
                for controller in [false, true] {
                    b.p.controls = Default::default();
                    b.load(game.clone());
                    crate::proof::select(&mut b.p, name);
                    b.p.controls.pad = controller;
                    let original = b.p.panel.clone();
                    let before = b.p.game.clone();
                    let at = center(&mut b, key);
                    if controller {
                        b.p.controls.cursor = Some(at);
                        press(&mut b, &mut pad, South);
                    } else {
                        b.key(key);
                    }
                    let detail = b.p.panel.clone();
                    assert_ne!(original, detail);
                    if controller {
                        press(&mut b, &mut pad, East);
                        pad.paint(&mut b);
                        assert_eq!(b.p.controls.cursor, Some(at), "{name} {key}");
                        press(&mut b, &mut pad, South);
                    } else {
                        b.key("Esc");
                        let rows = b.paint(vec![]);
                        assert_eq!(rows[b.p.hotkey.unwrap()].1, key, "{name}");
                        b.key("Enter");
                    }
                    assert_eq!(b.p.panel, detail);
                    assert_eq!(b.p.game, before);
                }
            }
        }
        if name == "city-first" {
            // The People destination still exists on 3, but E now offers
            // Expedition. Neither can inherit the vanished E → People link.
            b.p.controls = Default::default();
            b.load(game);
            crate::proof::select(&mut b.p, name);
            b.key("E");
            assert_eq!(b.p.panel, Companions);
            b.p.game = later.clone();
            b.key("Esc");
            assert_eq!(b.p.panel, Board);
            assert_eq!(focused(&mut b), None);
        }
    }
}

#[test]
fn returning_to_a_shared_action_keeps_the_initiating_key_when_the_window_changes() {
    let mut b = Bench::new();
    let mut w = Walk::start(&b.p.data, 7);
    w.full().unwrap();
    w.alternate_return().unwrap();
    let samples = [("city-first", "E"), ("city-nella", "E"), ("waiting", "Q")]
        .map(|(name, key)| (name, key, crate::proof::state(&mut w.stops, name).unwrap()));
    drop(w);
    let mut pad = PadInput::new();
    for (name, key, game) in samples {
        b.size = SIZES[0];
        b.p.controls = Default::default();
        b.load(game);
        crate::proof::select(&mut b.p, name);
        let before = b.p.game.clone();
        b.p.controls.pad = true;
        let origin = center(&mut b, key);
        b.p.controls.cursor = Some(origin);
        press(&mut b, &mut pad, South);
        let detail = b.p.panel.clone();
        press(&mut b, &mut pad, East);
        pad.paint(&mut b);
        assert_eq!(b.p.controls.cursor, Some(origin));
        for size in [[1600., 828.], SIZES[3], SIZES[1]] {
            b.size = size;
            let target = center(&mut b, key);
            assert_eq!(b.p.controls.cursor, Some(target), "{name} {size:?} {key}");
        }
        press(&mut b, &mut pad, South);
        assert_eq!(b.p.panel, detail);
        assert_eq!(b.p.game, before);
    }
}

#[test]
fn ward_menu_shortcut_restores_tab_when_the_nearby_action_also_opens_the_board() {
    let mut b = Bench::new();
    let mut w = Walk::start(&b.p.data, 7);
    w.opening().unwrap();
    w.game = w.stops["lantern"].clone();
    let threshold = b.p.data.rules.threshold;
    w.talk(Nella, threshold).unwrap();
    w.act(Cmd::Recruit(Nella)).unwrap();
    w.talk(Venn, 1).unwrap();
    w.act(Cmd::Listen(Venn)).unwrap();
    w.talk(Venn, threshold).unwrap();
    let before = w.game;
    let mut pad = PadInput::new();
    for size in [[640., 420.], [1440., 900.]] {
        b.size = size;
        b.p.controls = Default::default();
        b.load(before.clone());
        let menu = center(&mut b, "Tab");
        let nearby = center(&mut b, "E");
        assert_ne!(menu, nearby);
        for key in ["Tab", "E"] {
            let target = b.paint(vec![]).into_iter().find(|v| v.1 == key).unwrap();
            assert_eq!(target.2, Action::Go(Board));
        }
        press(&mut b, &mut pad, North);
        assert_eq!(b.p.panel, Board);
        press(&mut b, &mut pad, East);
        assert_eq!(b.p.panel, World);
        assert_eq!(b.p.controls.restore, Some(Action::Go(Board)));
        assert_eq!(b.p.controls.restore_key.as_deref(), Some("Tab"));
        press(&mut b, &mut pad, RightThumb);
        assert_eq!(b.p.controls.cursor, Some(menu));
        assert_eq!(focused(&mut b), Some(Action::Go(Board)));
        press(&mut b, &mut pad, South);
        assert_eq!(b.p.panel, Board);
        assert_eq!(b.p.game, before);
    }
}

#[test]
fn the_fitted_talent_opens_the_exact_specimen_and_restores_the_wearer() {
    let mut b = Bench::new();
    let mut w = Walk::start(&b.p.data, 7);
    w.full().unwrap();
    let state = w.stops["case"].clone();
    drop(w);
    for id in [3, 9] {
        let mut game = state.clone();
        if id != 3 {
            game.apply(&b.p.data, Cmd::Fit(id, Some(Nella))).unwrap();
        }
        for mode in ["keys", "pad", "pointer"] {
            b.p.controls = Default::default();
            b.load(game.clone());
            b.p.target = Hero;
            b.p.go(Gear(Nella));
            let at = center(&mut b, "K");
            match mode {
                "pad" => {
                    let target = b.paint(vec![]).into_iter().find(|t| t.1 == "K").unwrap();
                    pad_click(&mut b, target.2);
                }
                "pointer" => b.click(at.x, at.y),
                _ => b.key("K"),
            }
            assert_eq!(b.p.panel, Case);
            assert_eq!(b.p.target, Nella);
            assert_eq!(
                game.captures.keys().nth(b.p.page * 6 + b.p.selected),
                Some(&id)
            );
            assert!(
                b.paint(vec![])
                    .iter()
                    .any(|(_, key, a)| key == "E" && a == &Action::Do(Cmd::Fit(id, None)))
            );
            b.key("T");
            assert_ne!(b.p.target, Nella);
            b.key("Esc");
            assert_eq!(b.p.panel, Gear(Nella));
            assert_eq!(b.p.target, Hero);
            assert_eq!(b.p.game, game);
        }
    }
    b.p.controls = Default::default();
    b.load(state);
    b.p.game.apply(&b.p.data, Cmd::Fit(3, None)).unwrap();
    b.p.target = Hero;
    b.p.go(Gear(Nella));
    b.key("K");
    assert_eq!(
        (b.p.panel, b.p.target, b.p.page, b.p.selected),
        (Case, Hero, 0, 0)
    );
}

#[test]
fn a_stationary_hand_does_not_draw_a_trail_across_a_resize() {
    let mut b = Bench::new();
    let mut w = Walk::start(&b.p.data, 7);
    w.opening().unwrap();
    let party = w.stops["party"].clone();
    drop(w);
    for (from, to) in [
        (SIZES[0], SIZES[1]),
        (SIZES[1], SIZES[0]),
        (SIZES[0], [1760., 900.]),
    ] {
        for held in [true, false] {
            b.p.controls = Default::default();
            b.load(party.clone());
            b.p.go(Crew);
            b.size = from;
            let at = pos2(890., 260.);
            if held {
                touch(&mut b, at, true);
                assert!(b.p.controls.drag.is_some());
            } else {
                b.paint(vec![Event::PointerMoved(at)]);
            }
            assert_eq!(b.p.controls.trail.len(), 1);
            b.size = to;
            b.paint(vec![]);
            assert!(b.p.controls.drag.is_none());
            assert_eq!(
                b.p.controls.trail.len(),
                1,
                "stale glove at {from:?} to {to:?}, held {held}"
            );
            let start = b.p.controls.trail[0].0;
            assert!(pixel(to, start).distance(at) < 0.01);
            if held {
                touch(&mut b, at, false);
                assert!(b.p.pending.is_none());
            }
            let next = at + egui::vec2(16., 8.);
            b.paint(vec![Event::PointerMoved(next)]);
            let trail = &b.p.controls.trail;
            assert_eq!(trail.len(), 2);
            assert_eq!(trail[0].0, start);
            assert!(pixel(to, trail[1].0).distance(next) < 0.01);
        }
    }
}

#[test]
fn a_resize_cancels_a_stationary_drag() {
    let mut b = Bench::new();
    let mut w = Walk::start(&b.p.data, 7);
    w.opening().unwrap();
    let state = w.stops["party"].clone();
    let gear = w.stops["lantern"].clone();
    drop(w);
    for (from, to, who) in [(0, 1, Venn), (1, 0, Nella)] {
        for resized in [false, true] {
            b.p.controls = Default::default();
            b.load(state.clone());
            b.p.go(Crew);
            b.size = SIZES[from];
            let at = pos2(890., 260.);
            touch(&mut b, at, true);
            assert_eq!(b.p.controls.pressed_target, Some(Action::Ally(who)));
            if resized {
                b.size = SIZES[to];
            }
            touch(&mut b, at, false);
            assert_eq!(b.p.pending, (!resized).then_some(Action::Ally(who)));
            b.p.progress(0., b.p.game.time).unwrap();
            assert_eq!(b.p.game, state);
            assert!(b.p.controls.drag.is_none());
        }
    }
    // A genuine equipment drop also needs a single coordinate system.
    for end in SIZES {
        b.size = SIZES[0];
        b.p.controls = Default::default();
        b.load(gear.clone());
        b.p.go(Gear(Hero));
        let at = center(&mut b, "1");
        touch(&mut b, pixel(SIZES[0], at), true);
        let id = b.p.controls.gear_drag.as_ref().unwrap().0.clone();
        let slot = b.p.data.rules.items[&id].slot.unwrap();
        b.size = end;
        let dest = b
            .paint(vec![])
            .into_iter()
            .find(|t| t.2 == Action::GearSlot(Hero, slot))
            .unwrap()
            .0
            .center();
        touch(&mut b, pixel(end, dest), false);
        assert_eq!(
            b.p.pending,
            (end == SIZES[0]).then_some(Action::Do(Cmd::Equip(Hero, id)))
        );
        assert!(b.p.controls.gear_drag.is_none());
    }
}

#[test]
fn a_resize_preserves_the_directional_destination_for_a_fresh_press() {
    let mut b = Bench::new();
    let mut w = Walk::start(&b.p.data, 7);
    w.opening().unwrap();
    let state = w.stops["party"].clone();
    drop(w);
    for end in SIZES {
        for mode in ["fresh", "held", "settled", "free"] {
            let held = mode == "held";
            let mut pad = PadInput::new();
            b.size = SIZES[0];
            b.p.controls = Default::default();
            b.p.controls.pad = true;
            b.load(state.clone());
            b.p.go(Crew);
            pad.paint(&mut b);
            for _ in 0..3 {
                press(&mut b, &mut pad, DPadRight);
            }
            let intent = Action::Do(Cmd::Place(Hero, 4));
            assert_eq!(focused(&mut b), Some(intent.clone()));
            if held {
                pad.button(South, 1.);
                pad.paint(&mut b);
            }
            b.size = end;
            if mode == "free" {
                pad.axis(bevy::prelude::GamepadAxis::LeftStickX, 0.5);
                pad.sample(&mut b);
                let at = b.p.controls.cursor.unwrap() + b.p.controls.drift;
                b.paint(vec![]);
                assert_eq!(b.p.controls.cursor, Some(at));
                assert!(b.p.pending.is_none());
                continue;
            }
            if mode == "settled" {
                for _ in 0..10 {
                    pad.paint(&mut b);
                }
            }
            if !held {
                pad.button(South, 1.);
                pad.paint(&mut b);
            }
            pad.button(South, 0.);
            pad.paint(&mut b);
            // At 1280 the same slot remains beneath the tip. Both wide
            // layouts put a different slot there and require a fresh A.
            let valid = !held || end[0] <= SIZES[0][0];
            assert_eq!(b.p.pending, valid.then_some(intent));
            b.p.progress(0., b.p.game.time).unwrap();
            assert_eq!(b.p.game.position(Hero), Some(if valid { 4 } else { 2 }));
        }
    }
}

#[test]
fn painted_party_names_match_fresh_clicks_throughout_a_swap() {
    let mut b = Bench::new();
    let mut w = Walk::start(&b.p.data, 7);
    w.opening().unwrap();
    let state = w.stops["party"].clone();
    drop(w);
    for size in SIZES {
        b.size = size;
        for to in 1..=5 {
            b.load(state.clone());
            b.p.go(Crew);
            let from = center(&mut b, "1");
            let target = b
                .paint(vec![])
                .into_iter()
                .find(|(_, _, a)| match a {
                    Action::Do(Cmd::Place(_, n)) => *n == to,
                    Action::Ally(who) => state.position(*who) == Some(to as usize),
                    _ => false,
                })
                .unwrap()
                .0
                .center();
            touch(&mut b, pixel(size, from), true);
            touch(&mut b, pixel(size, target), false);
            assert_eq!(b.p.pending, Some(Action::Do(Cmd::Place(Venn, to))));
            b.p.progress(0., b.p.game.time).unwrap();
            let committed = b.p.game.clone();
            // A 20 ms sweep includes both endpoints and the 100 ms failure.
            for step in 0..=23 {
                let age = step as f32 * 0.020;
                b.p.real_time = b.p.shift.unwrap().began + age;
                let words = labels(&mut b);
                for (r, _, a) in b.paint(vec![]) {
                    let Action::Ally(who) = a else { continue };
                    if !committed.group.contains(&who) {
                        continue;
                    }
                    assert!(
                        words
                            .iter()
                            .any(|(s, p)| s == b.p.data.name(who) && r.contains(*p)),
                        "{who:?} at {age}"
                    );
                    b.click(r.center().x, r.center().y);
                    assert_eq!(traveller(&b), who);
                    assert_eq!(b.p.game, committed);
                }
            }
        }
    }
}

#[test]
fn road_triggers_and_shoulders_keep_the_hand_on_a_live_tile() {
    let mut b = Bench::new();
    let mut game = Game::new(&b.p.data, 7, 100);
    game.best_floor = 4;
    game.apply(&b.p.data, Cmd::Delve(false)).unwrap();
    let hero = &mut game.expedition.as_mut().unwrap().party[0];
    hero.max_hp = 50_000_000;
    hero.hp = hero.max_hp;
    hero.attack = 4_000_000;
    for _ in 0..90_000 {
        if game.memories.len() == 13 {
            break;
        }
        game.advance(&b.p.data, 1).unwrap();
    }
    assert_eq!(game.memories.len(), 13);
    game.apply(&b.p.data, Cmd::Retreat).unwrap();
    let mut pad = PadInput::new();
    for size in SIZES {
        b.size = size;
        for (button, page) in [
            (LeftTrigger2, 1),
            (RightTrigger2, 0),
            (LeftTrigger, 1),
            (RightTrigger, 0),
        ] {
            for tile in [0, 1, 5] {
                if page == 1 && tile > 1 {
                    continue;
                }
                b.p.controls = Default::default();
                b.p.controls.pad = true;
                b.load(game.clone());
                b.p.go(WindowRoads);
                b.p.page = page;
                let at = center(&mut b, digit(tile));
                b.p.controls.cursor = Some(at);
                press(&mut b, &mut pad, button);
                let destination = if tile > 1 { 0 } else { tile };
                assert_eq!(focused(&mut b), Some(Action::Select(destination)));
                pad.button(South, 1.);
                pad.paint(&mut b);
                pad.button(South, 0.);
                pad.paint(&mut b);
                assert_eq!(b.p.pending, Some(Action::Select(destination)));
                b.p.progress(0., b.p.game.time).unwrap();
                assert_eq!((b.p.page, b.p.selected), (1 - page, destination));
                assert_eq!(b.p.game, game);
            }
        }
    }
}

#[test]
fn compare_keeps_one_hint_when_the_mouse_takes_over_from_a_digit() {
    let mut b = Bench::new();
    let mut w = Walk::start(&b.p.data, 7);
    w.full().unwrap();
    let game = w.stops["party"].clone();
    drop(w);
    for size in SIZES {
        for shift in [
            None,
            Some(0.),
            Some(0.5),
            Some(1.),
            Some(1.5),
            Some(2.),
            Some(3.),
        ] {
            b.size = size;
            b.p.controls = Default::default();
            b.load(game.clone());
            b.p.go(Compare(Hero, Venn));
            let left = b
                .paint(vec![Event::PointerGone])
                .into_iter()
                .find(|t| t.2 == Action::CompareSide(true, Venn))
                .unwrap()
                .0;
            let at = pixel(size, left.center());
            if let Some(dx) = shift {
                b.paint(vec![Event::PointerMoved(at - egui::vec2(dx, 0.))]);
            }
            b.key("6");
            b.paint(vec![]);
            b.paint(vec![Event::PointerMoved(at)]);
            let parked = shift.is_some_and(|dx| dx < 1.);
            for _ in 0..2 {
                let hints = labels(&mut b);
                assert_eq!(
                    hints
                        .iter()
                        .any(|(s, _)| s.contains("Swap the two columns")),
                    !parked,
                    "{size:?} / {shift:?}"
                );
                assert_eq!(
                    hints.iter().any(|(s, _)| s.contains("Current selection")),
                    parked
                );
                assert_eq!(b.p.hotkey.is_some(), parked);
            }
            assert_eq!(b.p.pending, None);
            assert_eq!(b.p.panel, Compare(Hero, Venn));
            for pressed in [true, false] {
                touch(&mut b, at, pressed);
            }
            assert_eq!(b.p.pending, Some(Action::CompareSide(true, Venn)));
            b.p.progress(0., b.p.game.time).unwrap();
            assert_eq!(b.p.panel, Compare(Venn, Hero));
            assert_eq!(b.p.game, game);
        }
    }
}

#[test]
fn compare_ranges_match_the_shortcuts_on_each_side() {
    let mut b = Bench::new();
    let mut w = Walk::start(&b.p.data, 7);
    w.full().unwrap();
    let stops = w.stops;
    for size in SIZES.into_iter().chain([[640., 420.], [844., 390.]]) {
        b.size = size;
        for (stop, count, keys) in [
            ("lantern", 4, "1 – 4    Left column       6 – 9"),
            ("party", 5, "1 – 5    Left column       6 – 0"),
            ("stall", 6, "1 – 5, L    Left column       6 – 0, R"),
        ] {
            b.p.controls = Default::default();
            b.load(stops[stop].clone());
            b.p.go(Crew);
            b.key("X");
            let order = b.p.candidates();
            assert_eq!(order.len(), count);
            let rows = b.paint(vec![]);
            assert!(labels(&mut b).iter().any(|(s, _)| s.starts_with(keys)));
            for (left, keys) in [(true, "12345L"), (false, "67890R")] {
                for (i, key) in keys.chars().enumerate() {
                    let key = key.to_string();
                    let cmd = rows.iter().find(|t| t.1 == key).map(|t| t.2.clone());
                    assert_eq!(cmd, order.get(i).map(|p| Action::CompareSide(left, *p)));
                    if let Some(&p) = order.get(i) {
                        b.key(&key);
                        let Compare(a, z) = b.p.panel else { panic!() };
                        assert_eq!(if left { a } else { z }, p);
                        assert_ne!(a, z);
                    }
                }
            }
            b.p.controls.pad = true;
            assert!(
                labels(&mut b)
                    .iter()
                    .any(|(s, _)| s.contains("LB / RB") && s.contains("LT / RT"))
            );
            tap_pad(&mut b, "Esc");
            assert_eq!(b.p.panel, Crew);
            assert_eq!(b.p.game, stops[stop]);
        }
    }
}

#[test]
fn compare_sixth_portraits_can_swap_and_cycle_in_either_column() {
    let mut b = Bench::new();
    let mut w = Walk::start(&b.p.data, 7);
    w.full().unwrap();
    let saved = w.stops["stall"].clone();
    drop(w);
    for size in [[844., 390.], [1440., 900.], [3440., 1440.]] {
        b.size = size;
        b.p.controls = Default::default();
        b.load(saved.clone());
        b.p.go(Crew);
        b.key("X");
        let order = b.p.candidates();
        assert_eq!(order.len(), 6);
        // Use both sides of the old collision, including the actual pointer target.
        b.key("6");
        b.key("L");
        assert_eq!(b.p.panel, Compare(order[5], order[0]));
        let r = center(&mut b, "R");
        b.click(r.x, r.y);
        assert_eq!(b.p.panel, Compare(order[0], order[5]));
        pad_click(&mut b, Action::CompareSide(true, order[5]));
        assert_eq!(b.p.panel, Compare(order[5], order[0]));
        for (button, left, forward) in [
            ("RB", true, true),
            ("LB", true, false),
            ("RT", false, true),
            ("LT", false, false),
        ] {
            let Compare(a, z) = b.p.panel else { panic!() };
            let start = order
                .iter()
                .position(|p| *p == if left { a } else { z })
                .unwrap();
            for step in 1..=order.len() {
                tap_pad(&mut b, button);
                let Compare(a, z) = b.p.panel else { panic!() };
                let next = if forward {
                    start + step
                } else {
                    start + order.len() - step
                };
                assert_eq!(if left { a } else { z }, order[next % order.len()]);
                assert_ne!(a, z);
            }
        }
        tap_pad(&mut b, "Esc");
        assert_eq!(b.p.panel, Crew);
        assert_eq!(b.p.game, saved);
    }
}

#[test]
fn equipment_only_advertises_shoulders_with_another_wearer() {
    let mut b = Bench::new();
    let mut w = Walk::start(&b.p.data, 7);
    w.full().unwrap();
    let stops = w.stops;
    for size in SIZES {
        b.size = size;
        for stop in ["lantern", "left-behind", "party", "stall"] {
            b.p.controls = Default::default();
            b.load(stops[stop].clone());
            b.p.controls.pad = true;
            b.p.go(Gear(Hero));
            let many = b.p.roster().len() > 1;
            for key in ["LB", "RB"] {
                assert_eq!(
                    labels(&mut b).iter().any(|(s, p)| s == key && p.y < 90.),
                    many
                );
            }
            let mut pad = PadInput::new();
            press(&mut b, &mut pad, RightTrigger);
            assert_eq!(b.p.panel != Gear(Hero), many);
            press(&mut b, &mut pad, LeftTrigger);
            assert_eq!(b.p.panel, Gear(Hero));
            assert_eq!(b.p.game, stops[stop]);
        }
    }
}

fn check_report_caption(b: &mut Bench, key: &str) {
    let at = center(b, key);
    if b.p.controls.pad {
        b.p.controls.cursor = Some(at);
    } else {
        b.key(key);
    }
    // Let the tooltip open without assuming it was present at activation.
    for _ in 0..7 {
        b.p.real_time += 0.10;
        b.paint(vec![]);
    }
    b.ctx.begin_pass(RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, b.size.into())),
        focused: true,
        ..Default::default()
    });
    let mut u = Pad::new(&b.p, &b.ctx, &b.resources);
    scene(&mut u, &b.p);
    let layer = u.painter.layer_id();
    let (before, ink) = b.ctx.graphics(|layers| {
        let list = layers.get(layer).unwrap();
        let hint = list
            .all_entries()
            .find_map(|entry| {
                let egui::Shape::Text(text) = &entry.shape else {
                    return None;
                };
                let s = text.galley.text();
                let wanted = if u.controller {
                    s.starts_with("LT or RT")
                } else {
                    s == key
                };
                wanted.then(|| text.visual_bounding_rect())
            })
            .expect("report binding");
        (list.next_idx().0, hint)
    });
    pointer::finish(&mut u, &mut b.p);
    b.ctx.graphics(|layers| {
        for entry in layers.get(layer).unwrap().all_entries().skip(before) {
            let rect = entry
                .shape
                .visual_bounding_rect()
                .intersect(entry.clip_rect);
            assert!(
                !ink.intersects(rect),
                "{key} at {:?} binding {ink:?}, overlay {rect:?}",
                b.size
            );
        }
    });
    let _ = b.ctx.end_pass();
}

#[test]
fn report_tabs_keep_their_names_under_controller_focus() {
    let mut b = Bench::new();
    let mut w = Walk::start(&b.p.data, 7);
    w.full().unwrap();
    w.alternate_return().unwrap();
    let stops = w.stops;
    for size in SIZES {
        b.size = size;
        for (stop, archived) in [("risk", false), ("manual", true)] {
            b.p.controls = Default::default();
            b.load(stops[stop].clone());
            if archived {
                b.p.go(Archive(b.p.game.receipts[0].id));
            }
            for (key, name) in [("K", "Kept"), ("D", "Lost")] {
                b.p.controls.pad = true;
                b.p.lost = key == "D";
                let at = center(&mut b, key);
                b.p.controls.cursor = Some(at);
                b.p.controls.glide = None;
                b.p.controls.snap = false;
                for dt in [0., 0.12, 0.18, 0.18, 0.18] {
                    b.p.real_time += dt;
                    b.ctx.begin_pass(RawInput {
                        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, b.size.into())),
                        focused: true,
                        ..Default::default()
                    });
                    let mut u = Pad::new(&b.p, &b.ctx, &b.resources);
                    scene(&mut u, &b.p);
                    let layer = u.painter.layer_id();
                    let (before, ink) = b.ctx.graphics(|layers| {
                        let list = layers.get(layer).unwrap();
                        let label = list
                            .all_entries()
                            .find_map(|entry| {
                                if let egui::Shape::Text(text) = &entry.shape
                                    && text.galley.text() == name
                                {
                                    return Some(text.visual_bounding_rect());
                                }
                                None
                            })
                            .unwrap();
                        (list.next_idx().0, label)
                    });
                    pointer::finish(&mut u, &mut b.p);
                    b.ctx.graphics(|layers| {
                        let mut confirms = 0;
                        for entry in layers.get(layer).unwrap().all_entries().skip(before) {
                            match &entry.shape {
                                egui::Shape::Rect(r) if r.fill == egui::Color32::TRANSPARENT => {
                                    continue;
                                }
                                egui::Shape::Text(t) if t.galley.text() == "A" => confirms += 1,
                                _ => {}
                            }
                            let r = entry
                                .shape
                                .visual_bounding_rect()
                                .intersect(entry.clip_rect);
                            assert!(
                                !r.intersects(ink),
                                "{key} {size:?} {ink:?} obscured by {r:?}"
                            );
                        }
                        assert!(confirms > 0, "{key}: lost confirm");
                    });
                    let _ = b.ctx.end_pass();
                }
            }
        }
    }
}

#[test]
fn the_shared_report_hint_predicts_either_trigger_on_both_receipts() {
    let mut b = Bench::new();
    let mut w = Walk::start(&b.p.data, 7);
    w.full().unwrap();
    w.alternate_return().unwrap();
    let stops = w.stops;
    let mut pad = PadInput::new();
    for size in SIZES {
        b.size = size;
        for (stop, archived) in [("risk", false), ("manual", true)] {
            b.p.controls = Default::default();
            b.load(stops[stop].clone());
            if archived {
                b.p.go(Archive(b.p.game.receipts[0].id));
            }
            b.p.controls.pad = true;
            for key in ["K", "D"] {
                check_report_caption(&mut b, key);
            }
            for trigger in [LeftTrigger2, RightTrigger2] {
                for target in [true, false] {
                    let ink = labels(&mut b);
                    let expected = if target { "Show lost" } else { "Show kept" };
                    assert!(
                        ink.iter()
                            .any(|(s, _)| s.starts_with("LT or RT") && s.ends_with(expected))
                    );
                    press(&mut b, &mut pad, trigger);
                    assert_eq!(b.p.lost, target);
                    assert_eq!(focused(&mut b), Some(Action::Haul(target)));
                }
            }
            b.p.controls.mouse_mode();
            for key in ["K", "D"] {
                check_report_caption(&mut b, key);
            }
            for key in ["D", "D", "K", "K"] {
                b.key(key);
                assert_eq!(b.p.lost, key == "D");
            }
            assert_eq!(b.p.game.receipts, stops[stop].receipts);
        }
    }
}

// Inspect the last layer, after the controller pointer and its confirmation.
#[test]
fn controller_focus_keeps_the_actual_wearer_name_visible() {
    let mut b = Bench::new();
    let mut walk = Walk::start(&b.p.data, 7);
    walk.opening().unwrap();
    let state = crate::proof::state(&mut walk.stops, "gear-band").unwrap();
    for size in SIZES {
        b.size = size;
        b.load(state.clone());
        crate::proof::select(&mut b.p, "gear-band");
        b.p.proof = false;
        b.p.controls = Default::default();
        let mut pad = PadInput::new();
        for _ in 0..4 {
            press(&mut b, &mut pad, RightTrigger);
            let Gear(id) = b.p.panel else {
                panic!("No wearer")
            };
            let who = Action::Wearer(id);
            for dt in [0., 0.2, 0.4] {
                b.p.real_time += dt;
                b.ctx.begin_pass(RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, b.size.into())),
                    focused: true,
                    ..Default::default()
                });
                let mut u = Pad::new(&b.p, &b.ctx, &b.resources);
                scene(&mut u, &b.p);
                let button = u.area(u.targets.iter().find(|t| t.2 == who).unwrap().0);
                let layer = u.painter.layer_id();
                let (before, ink) = b.ctx.graphics(|layers| {
                    let list = layers.get(layer).unwrap();
                    let bounds = list
                        .all_entries()
                        .find_map(|entry| {
                            if let egui::Shape::Text(label) = &entry.shape {
                                let ink = label.visual_bounding_rect();
                                if button.contains(ink.center()) && label.galley.text() != "A" {
                                    return Some(ink);
                                }
                            }
                            None
                        })
                        .expect("wearer name");
                    (list.next_idx().0, bounds)
                });
                pointer::finish(&mut u, &mut b.p);
                assert!(button.contains(u.p(
                    b.p.controls.cursor.unwrap().x,
                    b.p.controls.cursor.unwrap().y
                )));
                b.ctx.graphics(|layers| {
                    let mut confirm = false;
                    for entry in layers.get(layer).unwrap().all_entries().skip(before) {
                        match &entry.shape {
                            egui::Shape::Rect(r) if r.fill == egui::Color32::TRANSPARENT => {
                                continue;
                            }
                            egui::Shape::Text(t) if t.galley.text() == "A" => confirm = true,
                            _ => {}
                        }
                        let r = entry
                            .shape
                            .visual_bounding_rect()
                            .intersect(entry.clip_rect);
                        assert!(
                            !r.intersects(ink),
                            "{id:?} {size:?} {ink:?} covered by {r:?}"
                        );
                    }
                    assert!(confirm);
                });
                let _ = b.ctx.end_pass();
            }
        }
    }
}

#[test]
fn report_sections_pages_and_detail_returns_are_independent() {
    let mut b = Bench::new();
    let mut w = Walk::start(&b.p.data, 7);
    w.full().unwrap();
    w.alternate_return().unwrap();
    let stops = w.stops;
    for size in SIZES {
        b.size = size;
        for (stop, archive) in [("risk", false), ("manual", true)] {
            b.p.controls = Default::default();
            b.load(stops[stop].clone());
            if archive {
                b.p.go(Archive(b.p.game.receipts[0].id));
            }
            let original = b.p.panel.clone();
            let mut pad = PadInput::new();
            for trigger in [LeftTrigger2, RightTrigger2] {
                for key in ["D", "K"] {
                    b.p.controls.mouse_mode();
                    let p = center(&mut b, key);
                    b.click(p.x, p.y);
                    let lost = key == "D";
                    assert_eq!(b.p.lost, lost);
                    for section in [!lost, lost] {
                        press(&mut b, &mut pad, trigger);
                        assert_eq!((b.p.lost, b.p.page), (section, 0));
                        assert_eq!(focused(&mut b), Some(Action::Haul(section)));
                    }
                    let second = if lost { "K" } else { "D" };
                    let point = center(&mut b, second);
                    b.p.controls.cursor = Some(point);
                    b.p.controls.snap = false;
                    press(&mut b, &mut pad, South);
                    assert_eq!(b.p.lost, !lost);
                    assert!(b.paint(vec![]).iter().any(|t| t.2 == Action::Flip(1)));
                    press(&mut b, &mut pad, RightTrigger);
                    assert_eq!((b.p.lost, b.p.page), (!lost, 1));
                    let action = Action::Go(Trace(b.p.game.receipts[0].id, true));
                    let log = center(&mut b, "L");
                    b.p.controls.cursor = Some(log);
                    b.p.controls.snap = false;
                    press(&mut b, &mut pad, South);
                    assert!(matches!(b.p.panel, Trace(_, true)));
                    press(&mut b, &mut pad, East);
                    assert_eq!(b.p.panel, original);
                    assert_eq!((b.p.lost, b.p.page), (!lost, 1));
                    assert_eq!(focused(&mut b), Some(action));
                    press(&mut b, &mut pad, LeftTrigger);
                    assert_eq!((b.p.lost, b.p.page), (!lost, 0));
                    assert_eq!(b.p.game.receipts, stops[stop].receipts);
                }
            }
        }
    }
}

#[test]
fn page_ends_recover_rows_or_an_explicit_way_back_without_replaying_a_hold() {
    let mut b = Bench::new();
    let mut w = Walk::start(&b.p.data, 7);
    w.full().unwrap();
    let stops = w.stops;
    let receipt = stops["manual"].receipts[0].id;
    let mut pad = PadInput::new();
    for size in SIZES {
        for (panel, state, key, expected) in [
            (Chronicles, "venn", "X", Action::Select(0)),
            (Case, "case", "6", Action::Select(0)),
            (Case, "case", "2", Action::Select(1)),
            (Archive(receipt), "manual", "6", Action::Select(0)),
            (Trace(receipt, false), "manual", "X", Action::Back),
        ] {
            b.size = size;
            b.p.controls = Default::default();
            b.load(stops[state].clone());
            b.p.go(panel.clone());
            b.p.controls.pad = true;
            b.p.controls.cursor = Some(center(&mut b, key));
            pad.button(South, 1.);
            pad.paint(&mut b);
            assert!(b.p.controls.pressed_target.is_some());
            press(&mut b, &mut pad, RightTrigger);
            assert!(b.p.controls.pressed_target.is_none());
            if size == SIZES[0] {
                b.size = SIZES[3];
            }
            pad.button(South, 0.);
            pad.paint(&mut b);
            assert_eq!(b.p.pending, None);
            assert_eq!((&b.p.panel, b.p.page, b.p.selected), (&panel, 1, 0));
            assert_eq!(focused(&mut b), Some(expected.clone()));
            pad.button(South, 1.);
            pad.paint(&mut b);
            pad.button(South, 0.);
            pad.paint(&mut b);
            assert_eq!(b.p.pending, Some(expected));
            b.p.progress(0., b.p.game.time).unwrap();
            assert_eq!(b.p.game, stops[state]);
        }
    }
}

#[test]
fn paging_an_empty_lost_report_never_offers_a_transaction() {
    let mut b = Bench::new();
    let mut w = Walk::start(&b.p.data, 7);
    w.full().unwrap();
    let game = w.stops["manual"].clone();
    drop(w);
    let mut pad = PadInput::new();
    for panel in [World, Archive(game.receipts[0].id)] {
        b.size = SIZES[0];
        b.p.controls = Default::default();
        b.load(game.clone());
        b.p.go(panel.clone());
        press(&mut b, &mut pad, RightTrigger2);
        assert!(b.p.lost);
        press(&mut b, &mut pad, RightTrigger);
        b.p.controls.cursor = Some(center(&mut b, "Z"));
        pad.button(South, 1.);
        pad.paint(&mut b);
        pad.button(South, 0.);
        pad.paint(&mut b);
        assert_eq!(b.p.pending, Some(Action::Flip(-1)));
        b.p.progress(0., b.p.game.time).unwrap();
        b.size = SIZES[3];
        pad.paint(&mut b);
        assert_eq!(focused(&mut b), Some(Action::Haul(false)));
        press(&mut b, &mut pad, South);
        assert!(!b.p.lost);
        assert_eq!((b.p.panel.clone(), b.p.page), (panel, 0));
        assert_eq!(b.p.game, game);
    }
}

#[test]
fn a_discarded_page_request_cannot_take_the_next_press() {
    let mut b = Bench::new();
    let mut w = Walk::start(&b.p.data, 7);
    w.full().unwrap();
    let game = w.stops["manual"].clone();
    drop(w);
    let mut pad = PadInput::new();
    for size in SIZES {
        for apply in [false, true] {
            for mouse in [false, true] {
                b.size = size;
                b.p.controls = Default::default();
                b.load(game.clone());
                b.p.go(Archive(game.receipts[0].id));
                b.p.controls.pad = true;
                let second = center(&mut b, "2");
                b.p.controls.cursor = Some(center(&mut b, "X"));
                pad.button(South, 1.);
                pad.paint(&mut b);
                pad.button(South, 0.);
                pad.paint(&mut b);
                assert_eq!(b.p.pending, Some(Action::Flip(1)));
                if apply {
                    b.p.progress(0., b.p.game.time).unwrap();
                    pad.paint(&mut b);
                } else {
                    b.p.pending = None;
                }
                if mouse {
                    b.p.controls.mouse_mode();
                    for down in [true, false] {
                        touch(&mut b, pixel(size, second), down);
                    }
                } else {
                    b.p.controls.cursor = Some(second);
                    for value in [1., 0.] {
                        pad.button(South, value);
                        pad.paint(&mut b);
                    }
                }
                assert_eq!(b.p.pending, Some(Action::Select(1)));
                b.p.progress(0., b.p.game.time).unwrap();
                assert_eq!((b.p.page, b.p.selected), (usize::from(apply), 1));
                assert_eq!(b.p.game, game);
            }
        }
    }
}

#[test]
fn reversing_a_moving_report_after_a_resize_keeps_the_same_slot() {
    let mut b = Bench::new();
    let mut w = Walk::start(&b.p.data, 7);
    w.full().unwrap();
    let game = w.stops["manual"].clone();
    drop(w);
    let mut pad = PadInput::new();
    b.size = SIZES[0];
    b.load(game.clone());
    b.p.go(Archive(game.receipts[0].id));
    b.p.controls.pad = true;
    pad.paint(&mut b);
    for dir in [DPadDown, DPadDown, DPadLeft] {
        press(&mut b, &mut pad, dir);
    }
    assert_eq!(focused(&mut b), Some(Action::Select(1)));
    let axis = bevy::prelude::GamepadAxis::RightStickY;
    for dir in [1, -1] {
        pad.axis(axis, -(dir as f32));
        pad.paint(&mut b);
        assert_eq!(b.p.pending, Some(Action::Flip(dir)));
        b.p.progress(0., b.p.game.time).unwrap();
        pad.axis(axis, 0.);
        pad.paint(&mut b);
        b.size = SIZES[3];
        b.p.real_time += 0.08;
        pad.paint(&mut b);
    }
    b.p.real_time += 0.25;
    pad.paint(&mut b);
    assert_eq!(b.p.page, 0);
    assert_eq!(focused(&mut b), Some(Action::Select(1)));
    press(&mut b, &mut pad, South);
    assert_eq!(b.p.selected, 1);
    assert_eq!(b.p.game, game);
}

#[test]
fn neighboring_ward_and_party_actions_agree_before_any_confirmation() {
    let mut b = Bench::new();
    let mut walk = Walk::start(&b.p.data, 7);
    walk.opening().unwrap();
    let g = walk.stops["party"].clone();
    drop(walk);
    let mut pad = PadInput::new();
    for size in SIZES.into_iter().chain([[1366., 768.]]) {
        b.size = size;
        for (screen, key, dir, button, dst) in [
            (Board, "1", Key::ArrowRight, DPadRight, "2"),
            (Board, "1", Key::ArrowDown, DPadDown, "3"),
            (Board, "3", Key::ArrowUp, DPadUp, "1"),
            (Crew, "X", Key::ArrowRight, DPadRight, "O"),
            (Crew, "O", Key::ArrowLeft, DPadLeft, "X"),
        ] {
            for controller in [false, true] {
                b.load(g.clone());
                b.p.go(screen.clone());
                b.p.controls = Default::default();
                b.p.controls.pad = controller;
                let targets = b.paint(vec![]);
                let from = targets.iter().position(|t| t.1 == key).unwrap();
                let to = targets.iter().find(|t| t.1 == dst).unwrap().2.clone();
                if controller {
                    b.p.controls.cursor = Some(targets[from].0.center());
                    for value in [1., 0.] {
                        pad.button(button, value);
                        pad.paint(&mut b);
                        assert!(b.p.pending.is_none());
                    }
                } else {
                    b.p.hotkey = Some(from);
                    let presses = [true, false].map(|pressed| Event::Key {
                        key: dir,
                        physical_key: Some(dir),
                        pressed,
                        repeat: false,
                        modifiers: Default::default(),
                    });
                    b.paint(presses.into());
                }
                assert_eq!(
                    focused(&mut b),
                    Some(to),
                    "{screen:?} {key} {size:?} pad={controller}"
                );
                assert!(b.p.pending.is_none());
                assert_eq!(b.p.panel, screen);
                assert_eq!(b.p.game, g);
            }
        }
    }
}

#[test]
fn the_field_guide_names_the_live_input_and_preserves_page_shortcuts() {
    let mut b = Bench::new();
    let mut walk = Walk::start(&b.p.data, 7);
    walk.full().unwrap();
    let g = crate::proof::state(&mut walk.stops, "journal").unwrap();
    drop(walk);
    for size in SIZES {
        b.size = size;
        for controller in [false, true] {
            b.p.controls = Default::default();
            b.load(g.clone());
            b.p.go(Board);
            if controller {
                pad_click(&mut b, Action::Go(Journal));
            } else {
                b.key("J");
            }
            b.paint(vec![]);
            if !controller {
                let fresh = labels(&mut b);
                assert!(fresh.iter().any(|(t, _)| t == "Start here"));
                assert!(!fresh.iter().any(|(t, _)| t == "ENTER" || t == "Choose"));
                assert!(focused(&mut b).is_none());
                step_key(&mut b, Key::Enter);
                assert_eq!(b.p.panel, Journal);
                let key = Key::Tab;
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
            let first = focused(&mut b).unwrap();
            assert!(
                matches!(first, Action::Go(Trace(..)) | Action::Flip(_)),
                "{first:?} {size:?} pad={controller}"
            );
            let words = labels(&mut b);
            let seen = |k: &str| words.iter().any(|(v, _)| v == k);
            assert!(seen("Move") && seen("Choose"));
            assert_eq!(seen("D-pad"), controller);
            assert_eq!(seen("ARROWS"), !controller);
            assert_eq!(seen("TAB"), !controller);
            assert_eq!(seen("Next item"), !controller);
            assert_eq!(seen("ENTER"), !controller);
            if controller {
                assert!(seen("RB"));
                let mut pad = PadInput::new();
                press(&mut b, &mut pad, RightTrigger);
                assert_eq!(b.p.page, 1);
                press(&mut b, &mut pad, LeftTrigger);
                assert_eq!(b.p.page, 0);
                press(&mut b, &mut pad, East);
            } else {
                b.key("X");
                assert_eq!(b.p.page, 1);
                b.key("Z");
                assert_eq!(b.p.page, 0);
                b.key("Esc");
            }
            assert_eq!(b.p.panel, Board);
            assert_eq!(
                focused(&mut b),
                Some(Action::Go(Journal)),
                "after Back {size:?} pad={controller}"
            );
        }
    }
}

fn step_key(b: &mut Bench, key: Key) {
    let pair = [true, false].map(|pressed| Event::Key {
        key,
        physical_key: Some(key),
        pressed,
        repeat: false,
        modifiers: Default::default(),
    });
    b.paint(pair.into());
    assert!(b.p.pending.is_none());
}

#[test]
fn help_keeps_the_guide_focus_separate_from_the_chosen_entry() {
    let mut b = Bench::new();
    let mut w = Walk::start(&b.p.data, 7);
    w.full().unwrap();
    let g = w.stops["manual"].clone();
    drop(w);
    let mut differences = vec![];
    for size in SIZES.into_iter().chain([[1366., 768.]]) {
        b.size = size;
        for controller in [false, true] {
            let mut pad = PadInput::new();
            b.p.controls = Default::default();
            b.load(g.clone());
            b.p.go(Board);
            if controller {
                pad_click(&mut b, Action::Go(Journal));
                press(&mut b, &mut pad, RightTrigger2);
                press(&mut b, &mut pad, RightTrigger2);
                assert_eq!(b.p.panel, Bestiary);
                pad_click(&mut b, Action::Select(1));
                press(&mut b, &mut pad, DPadDown);
            } else {
                b.key("J");
                b.key("B");
                b.key("2");
                step_key(&mut b, Key::ArrowDown);
            }
            assert_eq!(b.p.panel, Bestiary);
            let prior = focused(&mut b);
            assert_eq!(
                prior,
                Some(Action::Select(2)),
                "before Help {size:?} pad={controller}"
            );
            assert_eq!(b.p.selected, 1);
            if controller {
                press(&mut b, &mut pad, Start)
            } else {
                b.key("F1")
            }
            assert_eq!(b.p.panel, Help);
            if controller {
                press(&mut b, &mut pad, East)
            } else {
                b.key("Esc")
            }
            assert_eq!(b.p.panel, Bestiary);
            let after = focused(&mut b);
            assert_eq!(b.p.selected, 1);
            let legend = labels(&mut b);
            assert!(legend.iter().any(|(t, _)| t == "Choose"));
            assert!(!legend.iter().any(|(t, _)| t == "Start here"));
            assert_eq!(legend.iter().any(|(t, _)| t == "Next item"), !controller);
            if after != prior {
                differences.push((size, controller, prior, after));
            }
            if controller {
                press(&mut b, &mut pad, East)
            } else {
                b.key("Esc")
            }
            assert_eq!(b.p.panel, Board);
            assert_eq!(focused(&mut b), Some(Action::Go(Journal)));
            assert_eq!(b.p.game, g);
        }
    }
    assert!(differences.is_empty(), "{differences:?}");
}

#[test]
fn a_device_change_moves_from_the_visible_creature_and_confirms_that_one() {
    let mut b = Bench::new();
    let mut w = Walk::start(&b.p.data, 7);
    w.full().unwrap();
    let g = w.stops["manual"].clone();
    drop(w);
    let mut failures = vec![];
    for size in SIZES.into_iter().chain([[1366., 768.]]) {
        b.size = size;
        let mut pad = PadInput::new();
        b.p.controls = Default::default();
        b.load(g.clone());
        b.p.go(Board);
        b.key("J");
        b.key("B");
        b.key("2");
        step_key(&mut b, Key::ArrowDown);
        assert_eq!(focused(&mut b), Some(Action::Select(2)));
        press(&mut b, &mut pad, DPadDown);
        let under = focused(&mut b);
        let hidden = b.p.hotkey;
        b.p.controls.mouse_mode();
        let key = Key::Enter;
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
        let expected = Some(Action::Select(3));
        if under != expected || b.p.pending != expected {
            failures.push((size, under, hidden, b.p.pending.take()));
        }
        assert_eq!(b.p.game, g);
    }
    assert!(failures.is_empty(), "{failures:?}");
}

#[test]
fn a_tab_step_uses_the_tab_events_own_direction() {
    let mut b = Bench::new();
    let mut w = Walk::start(&b.p.data, 7);
    w.opening().unwrap();
    let g = w.stops["party"].clone();
    drop(w);
    let mut failures = vec![];
    for shift in [true, false] {
        for arrow in [None, Some(Key::ArrowRight), Some(Key::ArrowLeft)] {
            b.p.controls = Default::default();
            b.load(g.clone());
            b.p.go(Board);
            let t = b.paint(vec![]);
            let i = t.iter().position(|t| t.1 == "1").unwrap();
            b.p.hotkey = Some(i);
            let mut keys = vec![];
            for key in [Some(Key::Tab), arrow].into_iter().flatten() {
                let modifiers = egui::Modifiers {
                    shift: key == Key::Tab && shift,
                    ..Default::default()
                };
                keys.extend([true, false].map(|pressed| Event::Key {
                    key,
                    physical_key: Some(key),
                    pressed,
                    repeat: false,
                    modifiers,
                }));
            }
            b.paint(keys);
            let expected = Some(if shift { i - 1 } else { i + 1 });
            if b.p.hotkey != expected {
                failures.push((shift, arrow, expected, b.p.hotkey));
            }
            assert!(b.p.pending.is_none());
            assert_eq!(b.p.game, g);
        }
    }
    assert!(failures.is_empty(), "{failures:?}");
}

#[test]
fn reverse_tab_on_the_pairing_dialog_is_not_redirected_by_an_arrow() {
    let mut b = Bench::new();
    let mut w = Walk::start(&b.p.data, 7);
    w.full().unwrap();
    let g = w.stops["case"].clone();
    drop(w);
    for size in SIZES {
        for released in [false, true] {
            b.size = size;
            b.p.controls = Default::default();
            b.load(g.clone());
            b.p.go(ConfirmBreed(6, 1));
            b.p.marks = vec![6, 1];
            let rows = b.paint(vec![]);
            let bag = rows.iter().position(|v| v.1 == "I").unwrap();
            for _ in 0..=bag {
                step_key(&mut b, Key::Tab)
            }
            assert_eq!(b.p.hotkey, Some(bag));
            assert_eq!(rows[bag - 1].1, "Q");
            let shift = egui::Modifiers {
                shift: true,
                ..Default::default()
            };
            let mut events = vec![Event::ModifiersChanged(shift)];
            for key in [Key::Tab, Key::ArrowDown] {
                events.extend([true, false].map(|pressed| Event::Key {
                    key,
                    physical_key: Some(key),
                    pressed,
                    repeat: false,
                    modifiers: shift,
                }));
            }
            if released {
                events.push(Event::ModifiersChanged(Default::default()));
            }
            b.paint(events);
            assert!(b.p.pending.is_none());
            assert_eq!(b.p.game, g);
            assert_eq!(b.p.marks, [6, 1]);
            let outcome = b.paint(vec![]);
            assert_eq!(
                outcome[b.p.hotkey.unwrap()].1,
                "Q",
                "{size:?} released={released}"
            );
        }
    }
}
