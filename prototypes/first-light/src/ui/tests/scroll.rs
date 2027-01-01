//! Exercise the native gamepad input bridge, page targets and city walker.
use super::device::PadInput;
use super::*;
use GamepadAxis::{LeftStickX, LeftStickY, RightStickX, RightStickY};
use GamepadButton::{LeftTrigger, RightTrigger, RightTrigger2};
use Panel::*;
use bevy::prelude::{GamepadAxis, GamepadButton};
use egui::MouseWheelUnit::{self, Line, Page, Point};

/// Inspect the rings actually sent to egui, including transient hover. A stored
/// topic alone would not catch a legend that draws but filters only one stop.
fn map_rings(b: &mut Bench, pointer: Pos2, tone: egui::Color32) -> Vec<Pos2> {
    b.ctx.begin_pass(RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, b.size.into())),
        events: vec![Event::PointerMoved(pointer)],
        focused: true,
        ..Default::default()
    });
    let mut frame = Pad::new(&b.p, &b.ctx, &b.resources);
    let width = 1.8 * frame.scale;
    scene(&mut frame, &b.p);
    dispatch(&mut b.p, frame);
    b.ctx
        .end_pass()
        .shapes
        .into_iter()
        .filter_map(|shape| match shape.shape {
            egui::Shape::Circle(c)
                if c.stroke.color == tone && (c.stroke.width - width).abs() < 0.001 =>
            {
                Some(c.center)
            }
            _ => None,
        })
        .collect()
}

#[test]
fn map_hover_click_and_pad_glow_on_every_matching_node_and_leave_the_record_alone() {
    let mut b = Bench::new();
    crate::proof::select(&mut b.p, "floor-51");
    let before = b.p.game.clone();
    for (size, scale) in [([1280., 720.], 1.125), ([3440., 1440.], 2.25)] {
        b.size = size;
        for (index, expected, tone) in [(1, 3, MINT), (2, 2, survey::SKY)] {
            let action = Action::Highlight(index);
            b.p.controls.mouse_mode();
            let centre = b
                .paint(vec![])
                .into_iter()
                .find(|(_, _, a)| *a == action)
                .unwrap()
                .0
                .center();
            let target = pos2(size[0] * 0.5, size[1] * 0.5) + (centre - pos2(512., 320.)) * scale;
            let off = pos2(1., 1.);
            let empty = map_rings(&mut b, off, tone);
            let hover = map_rings(&mut b, target, tone);
            assert_eq!(
                hover.len(),
                empty.len() + expected,
                "{size:?} category {index}"
            );
            assert_eq!(map_rings(&mut b, off, tone), empty);
            b.click(centre.x, centre.y);
            assert_eq!(b.p.topic, index + 10);
            assert_eq!(map_rings(&mut b, off, tone), hover);
            pad_click(&mut b, action.clone());
            assert_eq!(b.p.topic, 2);
            pad_click(&mut b, action.clone());
            assert_eq!(map_rings(&mut b, off, tone), hover);
            pad_click(&mut b, action);
            assert_eq!(b.p.page, 49);
            assert_eq!(b.p.game, before);
        }
    }
}

fn wheel(unit: MouseWheelUnit, y: f32) -> Event {
    Event::MouseWheel {
        unit,
        delta: egui::vec2(0., y),
        modifiers: Default::default(),
        phase: egui::TouchPhase::Move,
    }
}
fn commit(b: &mut Bench, dir: i32) {
    let a = b.p.pending.take();
    assert_eq!(
        a,
        Some(Action::Flip(dir)),
        "{:?} page {}",
        b.p.panel,
        b.p.page
    );
    let page = b.p.page.saturating_add_signed(dir as isize);
    b.p.perform(a.unwrap()).unwrap();
    assert_eq!(b.p.page, page);
    b.p.real_time += 0.25;
}

fn check_pages(b: &mut Bench, pad: &mut PadInput, g: &Game, panel: Panel) {
    b.load(g.clone());
    b.p.controls.mouse_mode();
    b.p.go(panel.clone());
    b.p.page = 0;
    b.p.selected = 0;
    let targets = b.paint(vec![]);
    assert!(
        targets.iter().any(|v| v.2 == Action::Flip(1)),
        "Need a second page in {panel:?}"
    );
    assert!(b.p.controls.scrollable);
    b.paint(vec![wheel(Line, 1.)]);
    assert_eq!(b.p.pending, None, "{panel:?} above the first page");
    b.paint(vec![wheel(Line, -1.)]);
    commit(b, 1);
    b.paint(vec![wheel(Page, 1.)]);
    commit(b, -1);

    pad.axis(RightStickY, -1.);
    pad.paint(b);
    commit(b, 1);
    pad.axis(RightStickY, 1.);
    pad.paint(b);
    commit(b, -1);
    pad.axis(RightStickY, 0.);
    for (key, dir) in [(RightTrigger, 1), (LeftTrigger, -1)] {
        pad.button(key, 1.);
        pad.paint(b);
        commit(b, dir);
        pad.button(key, 0.);
        pad.paint(b);
        assert_eq!(b.p.pending, None, "release paged {panel:?}");
    }
    assert_eq!(b.p.panel, panel);
    assert_eq!(b.p.page, 0);
    assert_eq!(&b.p.game, g);
    println!(
        "{panel:?} passed wheel, right stick and shoulders at {:?}",
        b.size
    );
}

#[test]
fn wheel_right_stick_and_shoulders_share_page_targets() {
    let mut b = Bench::new();
    let mut pad = PadInput::new();
    let mut w = Walk::start(&b.p.data, 7);
    w.full().unwrap();
    let mut states = w.stops;
    let mut town = states.remove("mastery").unwrap();
    // Exercise the second page of even the smallest collections. The
    // duplicated entries exist only in this read-only, in-memory fixture.
    while town.children.len() < 7 {
        let mut child = town.children[0].clone();
        child.id = 100 + town.children.len() as u64;
        town.children.push(child);
    }
    town.book.resize(7, town.book[0].clone());
    for id in 101..108 {
        let mut item = town.captures.values().next().unwrap().clone();
        item.id = id;
        item.fitted = None;
        town.captures.insert(id, item);
    }
    for k in b.p.data.rules.items.keys() {
        town.store.entry(k.clone()).or_insert(1);
    }
    let manual = &states["manual"];
    let id = manual.receipts[0].id;
    for size in [[1280., 720.], [2560., 1020.]] {
        b.size = size;
        for pane in [
            Journal, Chronicles, Bestiary, Stores, Craft, Classes, Case, Keeper, Book, Family,
        ] {
            check_pages(&mut b, &mut pad, &town, pane);
        }
        for pane in [World, Archive(id), Trace(id, false)] {
            check_pages(&mut b, &mut pad, manual, pane);
        }
    }
}

#[test]
fn wheel_packets_stop_at_edges_and_respect_a_held_mouse_press() {
    let mut b = Bench::new();
    b.p.go(Bestiary);
    let button = |pressed| Event::PointerButton {
        pos: pos2(1., 1.),
        button: PointerButton::Primary,
        pressed,
        modifiers: Default::default(),
    };
    b.paint(vec![button(true)]);
    b.paint(vec![wheel(Line, -1.)]);
    assert_eq!(b.p.pending, None);
    b.paint(vec![button(false)]);
    assert_eq!(b.p.pending, None);

    // Short trackpad packets accumulate. Opposite motion and a pause
    // discard the previous partial step. A burst can turn only one page.
    for (wait, y) in [(0., -9.), (0., 8.), (0., -9.), (0.3, -9.)] {
        b.p.real_time += wait;
        b.paint(vec![wheel(Point, y)]);
        assert_eq!(b.p.pending, None);
    }
    b.paint(vec![wheel(Point, -9.)]);
    commit(&mut b, 1);
    b.paint(vec![wheel(Line, -20.), wheel(Line, -10.)]);
    commit(&mut b, 1);
    b.p.page = b.p.data.road.species.len().div_ceil(6) - 1;
    b.paint(vec![wheel(Page, -1.)]);
    assert_eq!(b.p.pending, None);
}

#[test]
fn right_stick_repeats_without_steering_or_stealing_the_left_stick() {
    let mut b = Bench::new();
    b.p.go(Bestiary);
    b.paint(vec![]);
    let mut pad = PadInput::new();
    pad.axis(RightStickX, 0.86);
    pad.axis(RightStickY, -0.25);
    pad.paint(&mut b);
    assert_eq!(b.p.pending, None);
    let initial = b.p.controls.cursor.unwrap();
    pad.axis(RightStickY, -0.75);
    pad.paint(&mut b);
    commit(&mut b, 1);
    for _ in 0..9 {
        pad.paint(&mut b);
        assert_eq!(b.p.pending, None);
        assert_eq!(b.p.controls.cursor, Some(initial));
    }
    pad.paint(&mut b);
    commit(&mut b, 1);
    for _ in 0..4 {
        pad.paint(&mut b);
        assert_eq!(b.p.pending, None);
    }
    pad.paint(&mut b);
    commit(&mut b, 1);
    pad.axis(LeftStickX, 0.90);
    pad.axis(RightStickY, 0.75);
    pad.paint(&mut b);
    commit(&mut b, -1);
    assert!(b.p.controls.cursor.unwrap().x > initial.x);
    pad.axis(LeftStickX, 0.);
    pad.axis(RightStickX, 0.);
    pad.axis(RightStickY, 0.);
    pad.paint(&mut b);
    assert_eq!(b.p.pending, None);

    pad.button(GamepadButton::South, 1.);
    pad.axis(RightStickY, -1.);
    pad.paint(&mut b);
    assert_eq!(b.p.pending, None);
}

#[test]
fn held_rt_runs_in_town_and_stays_a_tab_or_parry_elsewhere() {
    let mut b = Bench::new();
    let mut pad = PadInput::new();
    let mut w = Walk::start(&b.p.data, 7);
    w.opening().unwrap();
    let states = w.stops;
    b.load(states["party"].clone());
    pad.axis(LeftStickY, 1.);
    for (trigger, speed) in [
        (Some(0.), 4.5),
        (Some(0.48), 7.2),
        (Some(1.), 7.2),
        (None, 7.2),
        (Some(0.), 4.5),
    ] {
        if let Some(value) = trigger {
            pad.button(RightTrigger2, value);
        }
        pad.paint(&mut b);
        assert_eq!(b.p.pending, None);
        let from = b.p.walker.eye;
        walk_frame(
            &mut b.p,
            &Default::default(),
            &Default::default(),
            Vec2::ZERO,
            0.05,
        );
        let measured = from.distance(b.p.walker.eye) / 0.05;
        assert!(
            (measured - speed).abs() < 0.005,
            "{trigger:?} measured {measured}"
        );
        println!("City RT {trigger:?} speed {measured:.2}");
    }
    // The hand and the camera still have independent controls in town.
    pad.button(GamepadButton::RightThumb, 1.);
    pad.button(RightTrigger2, 1.);
    pad.sample(&mut b);
    assert!(b.p.controls.point_world);
    assert_eq!(b.p.controls.walk, Vec2::ZERO);
    assert!(!b.p.controls.run);
    pad.axis(LeftStickY, 0.);
    pad.button(GamepadButton::RightThumb, 0.);
    b.p.go(Bestiary);
    pad.paint(&mut b);
    assert_eq!(b.p.pending, None, "a held trigger changed tabs");
    pad.button(RightTrigger2, 0.);
    pad.paint(&mut b);
    pad.button(RightTrigger2, 1.);
    pad.paint(&mut b);
    assert_eq!(b.p.pending.take(), Some(Action::Go(Chronicles)));
    assert!(!b.p.controls.run);
    pad.button(RightTrigger2, 0.);
    pad.paint(&mut b);
    b.load(states["meadow"].clone());
    b.p.game.apply(&b.p.data, Cmd::Delve(false)).unwrap();
    for _ in 0..2000 {
        if b.p.game.expedition.as_ref().unwrap().parry_window() {
            break;
        }
        b.p.game.advance(&b.p.data, 1).unwrap();
    }
    pad.button(RightTrigger2, 1.);
    pad.paint(&mut b);
    assert_eq!(b.p.pending.take(), Some(Action::Do(Cmd::Parry)));
    assert!(!b.p.controls.run);
}

#[test]
fn live_and_archived_route_maps_keep_floor_and_road_paging() {
    let mut b = Bench::new();
    let mut pad = PadInput::new();
    let mut live = Game::new(&b.p.data, 7, 100);
    // Open Window Roads. Give this isolated walker the endurance needed
    // to produce a long continuous trail without altering production rules.
    live.best_floor = 4;
    live.apply(&b.p.data, Cmd::Delve(false)).unwrap();
    let hero = &mut live.expedition.as_mut().unwrap().party[0];
    hero.max_hp = 50_000_000;
    hero.hp = hero.max_hp;
    hero.attack = 4_000_000;
    for _ in 0..90_000 {
        if live.expedition.as_ref().unwrap().wins >= 45 {
            break;
        }
        live.advance(&b.p.data, 1).unwrap();
    }
    let t = live.expedition.as_ref().unwrap();
    assert!(t.depth() >= 10);
    let id = t.id;
    let mut returned = live.clone();
    returned.apply(&b.p.data, Cmd::Retreat).unwrap();
    for size in [[1280., 720.], [2560., 1020.]] {
        b.size = size;
        check_pages(&mut b, &mut pad, &live, Chart);
        check_pages(&mut b, &mut pad, &live, Trace(id, true));
        check_pages(
            &mut b,
            &mut pad,
            &returned,
            Survey(Route::FirstLight, Some(id)),
        );
        check_pages(&mut b, &mut pad, &returned, WindowRoads);
    }
}

#[test]
fn title_picker_scrolls_without_loading_a_visit() {
    use std::{
        fs,
        time::{SystemTime, UNIX_EPOCH},
    };
    let mut b = Bench::new();
    let mut pad = PadInput::new();
    // Only the title reads entries from disk. Use a new directory and two
    // empty placeholders, then remove them before any input is dispatched.
    let id = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let dir = std::env::temp_dir().join(format!("first-light-title-{}-{id}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let files = ["dawn-0001-scroll.ron", "dawn-0002-scroll.ron"].map(|name| dir.join(name));
    for file in &files {
        fs::write(file, "").unwrap();
    }
    let shelf = crate::visits::Shelf::read(&b.p.data, &dir, "scroll", None);
    for file in &files {
        fs::remove_file(file).unwrap();
    }
    fs::remove_dir(&dir).unwrap();
    b.p.shelf = Some(shelf.unwrap());
    let game = b.p.game.clone();
    for size in [[1280., 720.], [2560., 1020.]] {
        b.size = size;
        check_pages(&mut b, &mut pad, &game, Title);
    }
    assert!(!dir.exists());
}
