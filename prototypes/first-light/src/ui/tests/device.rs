//! Native input fixture shared by expedition, menu and travel checks.
use super::*;
use bevy::{
    input::{
        InputPlugin,
        gamepad::{RawGamepadAxisChangedEvent, RawGamepadButtonChangedEvent, RawGamepadEvent},
    },
    prelude::{Entity, Gamepad, GamepadAxis, GamepadButton, Real, Time, Update, Window},
};
use std::{mem::swap, time::Duration};

/// Send the same raw events as the controller exercise, through Bevy's
/// thresholds and the production sample system. No access to a real device.
pub(super) struct PadInput(App, Entity);
impl PadInput {
    pub(super) fn new() -> Self {
        let mut app = App::new();
        let data = Data::bundled().unwrap();
        let game = Game::new(&data, 7, 100);
        app.add_plugins(InputPlugin)
            .init_resource::<Time<Real>>()
            .insert_resource(Play::new(data, game, PathBuf::new(), None))
            .add_systems(Update, crate::controls::sample);
        let device = app.world_mut().spawn(Gamepad::default()).id();
        Self(app, device)
    }
    pub(super) fn axis(&mut self, axis: GamepadAxis, value: f32) {
        self.0
            .world_mut()
            .write_message(RawGamepadEvent::Axis(RawGamepadAxisChangedEvent::new(
                self.1, axis, value,
            )));
    }
    pub(super) fn button(&mut self, key: GamepadButton, value: f32) {
        self.button_on(self.1, key, value);
    }
    fn button_on(&mut self, entity: Entity, key: GamepadButton, value: f32) {
        self.0.world_mut().write_message(RawGamepadEvent::Button(
            RawGamepadButtonChangedEvent::new(entity, key, value),
        ));
    }
    pub(super) fn sample(&mut self, b: &mut Bench) {
        let app = &mut self.0;
        app.world_mut()
            .resource_mut::<Time<Real>>()
            .advance_by(Duration::from_millis(50));
        swap(&mut b.p, &mut app.world_mut().resource_mut::<Play>());
        app.update();
        swap(&mut b.p, &mut app.world_mut().resource_mut::<Play>());
    }
    pub(super) fn paint(&mut self, b: &mut Bench) {
        self.sample(b);
        b.paint(vec![]);
    }
}

#[test]
fn only_the_controller_that_confirmed_the_pair_can_spend_it() {
    use GamepadButton::{DPadDown, DPadUp, South};
    let mut b = Bench::new();
    let mut w = Walk::start(&b.p.data, 7);
    w.full().unwrap();
    let before = w.stops["case"].clone();
    drop(w);
    for reverse in [false, true] {
        for interruption in ["foreign", "disconnect", "blur", "move", "keyboard", "back"] {
            let mut pad = PadInput::new();
            let window = pad.0.world_mut().spawn(Window::default()).id();
            let other = pad.0.world_mut().spawn(Gamepad::default()).id();
            let (old, owner) = if reverse {
                (other, pad.1)
            } else {
                (pad.1, other)
            };
            b.p.controls = Default::default();
            b.load(before.clone());
            b.p.go(Panel::Keeper);
            b.p.marks = vec![6, 1];
            b.p.controls.pad = true;
            pad.paint(&mut b);
            let review = Action::Go(Panel::ConfirmBreed(6, 1));
            let row = b.paint(vec![]).into_iter().find(|v| v.2 == review).unwrap();
            b.p.controls.cursor = Some(row.0.center());
            for (id, value) in [(old, 1.), (owner, 1.), (owner, 0.)] {
                pad.button_on(id, South, value);
                pad.paint(&mut b);
            }
            assert_eq!(b.p.pending, Some(review));
            b.p.progress(0., before.time).unwrap();
            pad.paint(&mut b);
            let pair = Action::Do(Cmd::Breed(6, 1));
            assert_eq!(focused(&mut b), Some(pair.clone()));
            pad.button_on(owner, South, 1.);
            pad.paint(&mut b);
            assert_eq!(b.p.controls.pressed_target.as_ref(), Some(&pair));
            match interruption {
                "disconnect" => {
                    pad.0.world_mut().entity_mut(owner).remove::<Gamepad>();
                    pad.paint(&mut b);
                    pad.0
                        .world_mut()
                        .entity_mut(owner)
                        .insert(Gamepad::default());
                }
                "blur" => {
                    for focused in [false, true] {
                        pad.0.world_mut().get_mut::<Window>(window).unwrap().focused = focused;
                        pad.paint(&mut b);
                    }
                }
                "move" => {
                    for key in [DPadDown, DPadUp] {
                        for value in [1., 0.] {
                            pad.button_on(owner, key, value);
                            pad.paint(&mut b);
                        }
                    }
                }
                "keyboard" => b.p.controls.mouse_mode(),
                "back" => {
                    b.p.perform(Action::Back).unwrap();
                    b.p.go(Panel::ConfirmBreed(6, 1));
                    pad.paint(&mut b);
                }
                _ => {}
            }
            pad.button_on(old, South, 0.);
            pad.paint(&mut b);
            assert_eq!(b.p.pending, None, "{interruption}, reverse={reverse}");
            assert_eq!(b.p.game, before);
            pad.button_on(owner, South, 0.);
            pad.paint(&mut b);
            if interruption != "foreign" {
                assert_eq!(b.p.pending, None, "{interruption}");
                assert_eq!(b.p.game, before);
                assert_eq!(focused(&mut b), Some(pair.clone()));
                for value in [1., 0.] {
                    pad.button_on(owner, South, value);
                    pad.paint(&mut b);
                }
            }
            assert_eq!(b.p.pending, Some(pair));
            b.p.progress(0., before.time).unwrap();
            pad.paint(&mut b);
            assert!(b.p.pending.is_none());
            assert_eq!(b.p.game.book.len(), before.book.len() + 1);
            assert!(!b.p.game.captures.contains_key(&6) && !b.p.game.captures.contains_key(&1));
            b.p.game.validate(&b.p.data).unwrap();
        }
    }
}

fn key_event(key: Key, pressed: bool) -> Event {
    Event::Key {
        key,
        physical_key: Some(key),
        pressed,
        repeat: false,
        modifiers: Default::default(),
    }
}

#[test]
fn only_a_fresh_press_can_answer_after_auto() {
    use GamepadButton::{DPadUp, LeftTrigger2, South};
    use Person::Nella;
    let mut b = Bench::new();
    b.size = [1024., 640.];
    let mut w = Walk::start(&b.p.data, 7);
    w.opening().unwrap();
    let start = w.stops["nella"].clone();
    drop(w);
    let reply = Action::Reply(Nella, 0);
    for device in ["pad", "mouse", "digit"] {
        let mut pad = PadInput::new();
        b.p.controls = Default::default();
        b.load(start.clone());
        b.p.go(Panel::Talk(Nella));
        b.key("A");
        let interval = b.p.game.talk_in as f32 / HZ as f32;
        b.p.progress(interval - 0.125, start.time).unwrap();
        if device == "pad" {
            // Switching from keyboard can leave the hand on Stop Auto.
            for button in [LeftTrigger2, DPadUp, DPadUp, DPadUp] {
                for value in [1., 0.] {
                    pad.button(button, value);
                    pad.paint(&mut b);
                }
                if focused(&mut b).as_ref() == Some(&reply) {
                    break;
                }
            }
            assert_eq!(focused(&mut b).as_ref(), Some(&reply));
        }
        let rows = b.paint(vec![]);
        let pos = rows.iter().find(|r| r.2 == reply).unwrap().0.center();
        let edge = |b: &mut Bench, pad: &mut PadInput, pressed| match device {
            "pad" => {
                pad.button(South, if pressed { 1. } else { 0. });
                pad.paint(b);
            }
            "mouse" => {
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
            _ => {
                b.paint(vec![key_event(Key::Num1, pressed)]);
            }
        };
        if device != "digit" {
            edge(&mut b, &mut pad, true);
            assert_eq!(b.p.controls.pressed_target.as_ref(), Some(&reply));
        }
        b.p.progress(0.125, start.time).unwrap();
        assert_eq!(b.p.game.people[&Nella].talks, 1);
        // A digit arriving on the swap still belongs to the last painted question.
        if device == "digit" {
            edge(&mut b, &mut pad, true);
        } else {
            pad.paint(&mut b);
        }
        assert_eq!(b.p.pending, None, "{device}");
        edge(&mut b, &mut pad, false);
        assert_eq!(b.p.pending, None, "{device}");
        edge(&mut b, &mut pad, true);
        edge(&mut b, &mut pad, false);
        assert_eq!(b.p.pending.as_ref(), Some(&reply));
        b.p.progress(0., start.time).unwrap();
        assert_eq!(b.p.game.people[&Nella].talks, 2);
        assert!(!b.p.game.auto_talk);
    }
}

#[test]
fn changing_devices_confirms_the_visible_choice_in_either_direction() {
    use GamepadButton::{DPadDown, South};
    use bevy::input::{
        ButtonState,
        keyboard::{Key as Logical, KeyboardInput},
    };
    let mut b = Bench::new();
    let mut w = Walk::start(&b.p.data, 7);
    w.full().unwrap();
    let stops = w.stops;
    let mut pad = PadInput::new();
    let window = pad.0.world_mut().spawn(Window::default()).id();
    let key = |pad: &mut PadInput, b: &mut Bench, k| {
        let (key_code, logical_key) = match k {
            Key::Tab => (KeyCode::Tab, Logical::Tab),
            Key::Enter => (KeyCode::Enter, Logical::Enter),
            _ => unreachable!(),
        };
        for pressed in [true, false] {
            pad.0.world_mut().write_message(KeyboardInput {
                key_code,
                logical_key: logical_key.clone(),
                state: if pressed {
                    ButtonState::Pressed
                } else {
                    ButtonState::Released
                },
                text: None,
                repeat: false,
                window,
            });
            pad.sample(b);
            b.paint(vec![key_event(k, pressed)]);
        }
    };
    for (stop, panel) in [
        ("foundation", Panel::ConfirmBuild(Project::Home)),
        ("case", Panel::ConfirmBreed(6, 1)),
        ("venn", Panel::ConfirmInvite(Person::Venn)),
    ] {
        for mode in [
            "tab-down-enter",
            "pad-enter",
            "tab-a",
            "tab-enter",
            "tab-down-a",
        ] {
            for delay in [0, 16] {
                b.p.controls = Default::default();
                b.load(stops[stop].clone());
                b.p.go(panel.clone());
                if stop == "case" {
                    b.p.marks = vec![6, 1];
                }
                let rows = b.paint(vec![]);
                let target = if mode == "tab-a" { "Q" } else { "E" };
                if mode != "pad-enter" {
                    for _ in 0..=rows.iter().position(|v| v.1 == target).unwrap() {
                        key(&mut pad, &mut b, Key::Tab);
                    }
                }
                if mode.contains("down") || mode == "pad-enter" {
                    for value in [1., 0.] {
                        pad.button(DPadDown, value);
                        pad.paint(&mut b);
                    }
                }
                for _ in 0..delay {
                    pad.paint(&mut b);
                }
                let expected = if mode == "tab-enter" {
                    rows.iter().find(|v| v.1 == "E").unwrap().2.clone()
                } else {
                    Action::Back
                };
                assert_eq!(focused(&mut b), Some(expected.clone()), "{mode}");
                if mode.ends_with("-a") {
                    for value in [1., 0.] {
                        pad.button(South, value);
                        pad.paint(&mut b);
                    }
                } else {
                    key(&mut pad, &mut b, Key::Enter);
                }
                assert_eq!(b.p.pending, Some(expected), "{stop} {mode}");
                b.p.progress(0., b.p.game.time).unwrap();
                pad.paint(&mut b);
                assert!(b.p.pending.is_none());
                assert_eq!(b.p.game == stops[stop], mode != "tab-enter");
            }
        }
    }
}

#[test]
fn a_missing_build_button_cannot_reassign_enter_to_the_next_row() {
    let mut b = Bench::new();
    let mut w = Walk::start(&b.p.data, 7);
    w.full().unwrap();
    let g = w.stops["foundation"].clone();
    drop(w);
    for key in ["E", "Q"] {
        b.p.controls = Default::default();
        b.load(g.clone());
        b.p.go(Panel::ConfirmBuild(Project::Home));
        b.p.controls.pad = true;
        let rows = b.paint(vec![]);
        b.p.controls.cursor = Some(rows.iter().find(|v| v.1 == key).unwrap().0.center());
        b.paint(vec![]);
        b.p.game.store.remove("wood");
        b.size = [3440., 1440.];
        b.p.controls.mouse_mode();
        let rows = b.paint([true, false].map(|down| key_event(Key::Enter, down)).into());
        assert!(!rows.iter().any(|r| r.1 == "E"));
        assert_eq!(b.p.pending.take(), (key == "Q").then_some(Action::Back));
        b.size = [1280., 800.];
    }
}

#[test]
fn a_mouse_release_cannot_consume_a_fresh_party_shortcut() {
    let mut b = Bench::new();
    let mut w = Walk::start(&b.p.data, 7);
    w.opening().unwrap();
    let party = w.stops["party"].clone();
    drop(w);
    for k in ["O", "I", "Q", "E", "H", "1", "Esc", "Tab"] {
        let key = Key::from_name(k).unwrap();
        let keys = || [true, false].map(|pressed| key_event(key, pressed));
        b.load(party.clone());
        b.p.go(Panel::Crew);
        let rows = b.paint(keys().into());
        let expected = (b.p.pending.take(), b.p.hotkey);
        assert!(expected.0.is_some() || k == "Tab" && expected.1.is_some());
        let control = rows.iter().find(|t| t.1 == "O").unwrap().0.center() * 1.25;
        for point in [pos2(4., 794.), control] {
            for release_first in [true, false] {
                b.load(party.clone());
                b.p.go(Panel::Crew);
                let mouse = |pressed| Event::PointerButton {
                    pos: point,
                    button: PointerButton::Primary,
                    pressed,
                    modifiers: Default::default(),
                };
                b.paint(vec![Event::PointerMoved(point), mouse(true)]);
                b.p.controls.mouse_mode();
                let mut events = keys().to_vec();
                events.insert(if release_first { 0 } else { events.len() }, mouse(false));
                b.paint(events);
                assert_eq!(
                    (b.p.pending.clone(), b.p.hotkey),
                    expected,
                    "{k}, {point:?}"
                );
                b.p.progress(0., b.p.game.time).unwrap();
                b.paint(vec![]);
                assert_eq!(b.p.pending, None);
            }
        }
    }
}

pub(super) fn held_across_page(b: &mut Bench, action: Action) {
    use GamepadButton::{LeftTrigger, RightTrigger, South};
    let mut pad = PadInput::new();
    let receipts = b.p.game.receipts.clone();
    for (start, back) in [(0, false), (1, false), (0, true)] {
        b.p.controls = Default::default();
        b.p.controls.pad = true;
        b.p.page = start;
        let point = b
            .paint(vec![])
            .into_iter()
            .find(|t| t.2 == action)
            .unwrap()
            .0
            .center();
        b.p.controls.cursor = Some(point);
        pad.button(South, 1.);
        pad.paint(b);
        assert_eq!(b.p.controls.pressed_target.as_ref(), Some(&action));
        let page = |pad: &mut PadInput, b: &mut Bench| {
            let next = b.p.page == 0;
            let button = if next { RightTrigger } else { LeftTrigger };
            for value in [1., 0.] {
                pad.button(button, value);
                pad.paint(b);
                b.p.progress(0., b.p.game.time).unwrap();
            }
            assert_eq!(b.p.page, usize::from(next));
        };
        page(&mut pad, b);
        if back {
            page(&mut pad, b);
        }
        pad.button(South, 0.);
        pad.paint(b);
        assert_eq!(b.p.pending, None, "{action:?} page {start}, back={back}");
        assert_eq!(b.p.selected, 0);
        for value in [1., 0.] {
            pad.button(South, value);
            pad.paint(b);
        }
        assert_eq!(b.p.pending.take().as_ref(), Some(&action));
        assert_eq!(b.p.game.receipts, receipts);
    }
    b.p.controls = Default::default();
    b.p.page = 0;
}

#[test]
fn an_archive_row_and_an_item_cannot_follow_a_page_turn() {
    let mut b = Bench::new();
    let mut w = Walk::start(&b.p.data, 7);
    w.full().unwrap();
    w.alternate_return().unwrap();
    let stops = w.stops;
    for (view, game) in [("history", "venn"), ("archive", "manual")] {
        b.load(stops[game].clone());
        crate::proof::select(&mut b.p, view);
        b.p.proof = false;
        b.p.lost = false;
        held_across_page(&mut b, Action::Select(1));
    }
}
