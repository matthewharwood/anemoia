//! A completed input before the new surface is visible has no owner on it.
use super::*;
use bevy::prelude::GamepadButton::{RightTrigger2, South};
use device::PadInput;
use egui::{MouseWheelUnit, TouchPhase};

fn profile() -> Bench {
    let mut b = Bench::new();
    b.p.go(Panel::Profile(Person::Hero));
    b.p.report_fade = 0.;
    b.p.panel_age = 2.;
    b.size = [1440., 900.];
    b
}
fn gesture(b: &mut Bench, waiting: bool, events: Vec<Event>) -> Option<Action> {
    b.ctx.begin_pass(RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, b.size.into())),
        focused: true,
        events,
        ..Default::default()
    });
    let mut ui = if waiting {
        Pad::waiting(&mut b.p, &b.ctx, &b.resources, true)
    } else {
        Pad::new(&b.p, &b.ctx, &b.resources)
    };
    scene(&mut ui, &b.p);
    dispatch(&mut b.p, ui);
    let _ = b.ctx.end_pass();
    b.p.pending.take()
}
fn key(k: Key) -> Vec<Event> {
    [true, false]
        .map(|pressed| Event::Key {
            key: k,
            physical_key: Some(k),
            pressed,
            repeat: false,
            modifiers: Default::default(),
        })
        .to_vec()
}

#[test]
fn require_a_visible_choice_before_accepting_enter() {
    let mut b = Bench::new();
    let mut w = Walk::start(&b.p.data, 7);
    w.full().unwrap();
    let before = w.stops["case"].clone();
    drop(w);
    b.load(before.clone());
    b.p.go(Panel::Keeper);
    b.p.marks = vec![6, 1];
    b.p.go(Panel::ConfirmBreed(6, 1));
    let confirm = Action::Do(Cmd::Breed(6, 1));
    b.p.hotkey = b.paint(vec![]).iter().position(|(_, _, a)| a == &confirm);
    b.p.controls.decision_focus = None;
    assert!(b.p.hotkey.is_some());
    let hidden = gesture(&mut b, true, key(Key::Enter));
    let stable = gesture(&mut b, false, vec![]);
    let fresh = gesture(&mut b, false, key(Key::Enter));
    assert_eq!(fresh, Some(confirm));
    assert_eq!(stable, None);
    assert_eq!(hidden, None);
    assert_eq!(b.p.game, before);
}

#[test]
fn require_a_visible_profile_before_fresh_keys_or_trigger_shortcuts() {
    let mut b = profile();
    let mut pad = PadInput::new();
    let key_hidden = gesture(&mut b, true, key(Key::G));
    let key_fresh = gesture(&mut b, false, key(Key::G));
    pad.button(RightTrigger2, 1.);
    pad.sample(&mut b);
    let pad_hidden = gesture(&mut b, true, vec![]);
    pad.button(RightTrigger2, 0.);
    pad.sample(&mut b);
    let released = gesture(&mut b, false, vec![]);
    pad.button(RightTrigger2, 1.);
    pad.sample(&mut b);
    let pad_fresh = gesture(&mut b, false, vec![]);
    assert_eq!(
        (key_fresh, pad_fresh),
        (Some(Action::BuildTab(true)), Some(Action::BuildTab(true)))
    );
    assert_eq!((key_hidden, pad_hidden, released), (None, None, None));
}

#[test]
fn release_only_pointer_guard_does_not_delay_a_fresh_key_on_a_visible_image() {
    let mut b = profile();
    b.ctx.begin_pass(RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, b.size.into())),
        events: key(Key::G),
        focused: true,
        ..Default::default()
    });
    let mut ui = Pad::waiting(&mut b.p, &b.ctx, &b.resources, false);
    assert!(!ui.clicked && !ui.pressed && !ui.released);
    scene(&mut ui, &b.p);
    dispatch(&mut b.p, ui);
    let _ = b.ctx.end_pass();
    assert_eq!(b.p.pending, Some(Action::BuildTab(true)));
}

#[test]
fn fresh_title_actions_still_create_and_resume_only_their_own_journey() {
    use crate::visits::Shelf;
    use std::time::{SystemTime, UNIX_EPOCH};
    let mut b = Bench::new();
    let scratch = b.p.content.parent().unwrap().join("scratch").join(format!(
        "surface-{}-{}",
        std::process::id(),
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    let title = |b: &mut Bench| {
        let data = Data::bundled().unwrap();
        let shelf = Shelf::read(&data, &scratch, "hold", Some(43)).unwrap();
        b.p = Play::title(data, b.p.content.clone(), shelf);
    };
    title(&mut b);
    assert_eq!(gesture(&mut b, true, key(Key::N)), None);
    assert!(!scratch.exists());
    let fresh = gesture(&mut b, false, key(Key::N)).unwrap();
    assert_eq!(fresh, Action::NewGame);
    b.p.perform(fresh).unwrap();
    let path = b.p.file.clone().unwrap();
    assert_eq!(path.parent(), Some(scratch.as_path()));
    b.p.game.time += 1;
    b.p.dirty = true;
    b.p.save();
    assert!(!b.p.dirty);
    let saved = b.p.game.clone();
    title(&mut b);
    assert_eq!(gesture(&mut b, true, key(Key::E)), None);
    let resume = gesture(&mut b, false, key(Key::E)).unwrap();
    assert_eq!(resume, Action::ContinueVisit);
    b.p.perform(resume).unwrap();
    assert_eq!(b.p.file, Some(path));
    assert_eq!(b.p.game, saved);
    assert_eq!(std::fs::read_dir(&scratch).unwrap().count(), 1);
}

#[test]
fn an_unseen_south_shortcut_cannot_skip_the_intro_on_release() {
    let mut b = Bench::new();
    let mut pad = PadInput::new();
    b.p.panel = Panel::World;
    b.p.intro = 0.;
    assert!(b.p.opening());
    pad.button(South, 1.);
    pad.sample(&mut b);
    assert_eq!(b.p.controls.shortcut, Some("E"));
    assert_eq!(gesture(&mut b, true, vec![]), None);
    pad.button(South, 0.);
    pad.sample(&mut b);
    assert_eq!(gesture(&mut b, false, vec![]), None);
    pad.button(South, 1.);
    pad.sample(&mut b);
    assert_eq!(gesture(&mut b, false, vec![]), Some(Action::SkipIntro));
}

#[test]
fn wheel_packets_do_not_turn_an_unseen_page_or_accumulate_into_the_next() {
    let mut b = Bench::new();
    let mut w = Walk::start(&b.p.data, 7);
    w.full().unwrap();
    let mut game = w.stops["mastery"].clone();
    drop(w);
    while game.children.len() < 7 {
        let mut child = game.children[0].clone();
        child.id = 100 + game.children.len() as u64;
        game.children.push(child);
    }
    b.load(game);
    b.p.go(Panel::Family);
    let wheel = |v| {
        vec![Event::MouseWheel {
            unit: MouseWheelUnit::Point,
            delta: egui::vec2(0., v),
            modifiers: Default::default(),
            phase: TouchPhase::Move,
        }]
    };
    assert_eq!(gesture(&mut b, false, wheel(-12.)), None);
    assert_eq!(gesture(&mut b, true, vec![]), None);
    assert_eq!(gesture(&mut b, false, wheel(-5.)), None);
    let large = gesture(&mut b, true, wheel(-35.));
    let hidden = gesture(&mut b, true, wheel(-12.));
    let visible = gesture(&mut b, false, wheel(-5.));
    let fresh = gesture(&mut b, false, wheel(-20.));
    assert_eq!(fresh, Some(Action::Flip(1)));
    assert_eq!((large, hidden, visible), (None, None, None));
}

#[test]
fn release_across_a_surface_change_cannot_recover_a_pointer_or_south_press() {
    let mut b = profile();
    let target = Action::BuildTab(true);
    let area = b
        .paint(vec![])
        .into_iter()
        .find(|(_, _, a)| a == &target)
        .unwrap()
        .0;
    let pos = area.center() * 1.40625;
    let click = |pressed| {
        vec![
            Event::PointerMoved(pos),
            Event::PointerButton {
                pos,
                button: PointerButton::Primary,
                pressed,
                modifiers: Default::default(),
            },
        ]
    };
    for started_hidden in [false, true] {
        assert_eq!(gesture(&mut b, started_hidden, click(true)), None);
        b.size = [1600., 828.];
        assert_eq!(gesture(&mut b, true, vec![]), None);
        b.size = [1440., 900.];
        assert_eq!(gesture(&mut b, false, click(false)), None);
    }
    assert_eq!(gesture(&mut b, false, click(true)), None);
    assert_eq!(gesture(&mut b, false, click(false)), Some(target.clone()));
    let mut pad = PadInput::new();
    b.p.controls.enter();
    b.p.controls.pad = true;
    b.p.controls.restore = Some(target.clone());
    pad.paint(&mut b);
    for started_hidden in [false, true] {
        pad.button(South, 1.);
        pad.sample(&mut b);
        assert_eq!(gesture(&mut b, started_hidden, vec![]), None);
        b.size = [1600., 828.];
        assert_eq!(gesture(&mut b, true, vec![]), None);
        b.size = [1440., 900.];
        pad.button(South, 0.);
        pad.sample(&mut b);
        assert_eq!(gesture(&mut b, false, vec![]), None);
    }
    b.p.controls.cursor = Some(area.center());
    pad.button(South, 1.);
    pad.sample(&mut b);
    assert_eq!(gesture(&mut b, false, vec![]), None);
    pad.button(South, 0.);
    pad.sample(&mut b);
    assert_eq!(gesture(&mut b, false, vec![]), Some(target));
}
