use super::*;
use bevy::prelude::GamepadButton::{LeftTrigger2, RightTrigger2, South};
use device::PadInput;
use first_light::content::LootKind;

fn button(pos: Pos2, button: PointerButton, pressed: bool) -> Event {
    Event::PointerButton {
        pos,
        button,
        pressed,
        modifiers: Default::default(),
    }
}
fn words(b: &mut Bench, mouse: Option<Pos2>) -> String {
    b.ctx.begin_pass(RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, b.size.into())),
        events: mouse.map(Event::PointerMoved).into_iter().collect(),
        focused: true,
        ..Default::default()
    });
    let mut u = Pad::new(&b.p, &b.ctx, &b.resources);
    scene(&mut u, &b.p);
    let mut labels = Vec::new();
    for item in b.ctx.end_pass().shapes {
        if let egui::Shape::Text(t) = item.shape
            && t.override_text_color.is_none()
        {
            labels.push(
                t.galley
                    .text()
                    .split_whitespace()
                    .collect::<Vec<_>>()
                    .join(" "),
            );
        }
    }
    labels.join(" | ")
}

#[test]
fn interrupted_pond_hand_needs_a_new_press_and_keeps_the_last_fresh_aim() {
    let mut b = Bench::new();
    let mut w = Walk::start(&b.p.data, 7);
    w.opening().unwrap();
    let fresh = w.stops["empty-house"].clone();
    drop(w);
    b.size = [1440., 900.];
    let hand = pos2(322. * 1.40625, 441. * 1.40625);
    let middle = pos2(341. * 1.40625, 349. * 1.40625);
    let rim = pos2(721., 665.);
    for interrupt in [
        "Bag",
        "I",
        "Help",
        "release away",
        "focus",
        "pad",
        "resize",
        "blank",
    ] {
        b.p.controls = Default::default();
        b.load(fresh.clone());
        b.p.go(Panel::Pond);
        let start = if interrupt == "blank" {
            pos2(5., 5.)
        } else {
            hand
        };
        let primary = |at, pressed| {
            vec![
                Event::PointerMoved(at),
                button(at, PointerButton::Primary, pressed),
            ]
        };
        b.paint(primary(start, true));
        match interrupt {
            "focus" => {
                b.ctx.begin_pass(RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, b.size.into())),
                    focused: false,
                    ..Default::default()
                });
                let mut u = Pad::new(&b.p, &b.ctx, &b.resources);
                scene(&mut u, &b.p);
                dispatch(&mut b.p, u);
                let _ = b.ctx.end_pass();
            }
            "pad" => {
                let mut p = PadInput::new();
                p.button(bevy::prelude::GamepadButton::DPadRight, 1.);
                p.paint(&mut b);
                b.p.controls.mouse_mode();
            }
            "resize" => {
                b.size = [960., 540.];
                b.paint(vec![]);
                b.size = [1440., 900.];
            }
            "blank" => {}
            _ => {
                b.key(if interrupt == "Help" { "F1" } else { "I" });
                assert_ne!(b.p.panel, Panel::Pond);
                if interrupt == "release away" {
                    b.paint(primary(hand, false));
                }
                b.key(if interrupt == "I" { "I" } else { "Esc" });
            }
        }
        assert_eq!(b.p.panel, Panel::Pond);
        b.paint(vec![Event::PointerMoved(middle)]);
        if interrupt != "release away" {
            b.paint(primary(middle, false));
        }
        assert!(b.p.pending.is_none(), "{interrupt}: {:?}", b.p.pending);
        assert_eq!(b.p.game, fresh);
        b.paint(primary(hand, true));
        b.paint(vec![Event::PointerMoved(middle)]);
        b.paint(primary(rim, false));
        let Some(Action::Do(Cmd::Launch(cast))) = b.p.pending.take() else {
            panic!("{interrupt} blocked a fresh drag")
        };
        assert_eq!(
            (cast.aim, cast.landing(), cast.drop),
            ([132, 247], [164, 222], false)
        );
    }
}

#[test]
fn a_parked_right_click_is_fresh_but_mouse_takeover_cancels_a_pad_release() {
    let mut b = Bench::new();
    let mut w = Walk::start(&b.p.data, 7);
    w.opening().unwrap();
    let fresh = w.stops["empty-house"].clone();
    drop(w);
    b.load(fresh.clone());
    b.p.go(Panel::Pond);
    let at = pos2(341., 349.);
    let mouse = pos2(at.x * 1.25, at.y * 1.25);
    b.paint(vec![Event::PointerMoved(mouse)]);
    b.key("I");
    b.key("Esc");
    assert_eq!(b.p.controls.parked_at, Some(mouse));
    for pressed in [true, false] {
        b.paint(vec![button(mouse, PointerButton::Secondary, pressed)]);
    }
    assert!(
        matches!(b.p.pending.take(),Some(Action::Do(Cmd::Launch(c))) if c.drop && c.accepted())
    );
    let mut pad = PadInput::new();
    b.p.controls.pad = true;
    b.p.controls.snap = false;
    b.p.controls.cursor = Some(at);
    pad.button(South, 1.);
    pad.paint(&mut b);
    pad.button(South, 0.);
    pad.sample(&mut b);
    b.paint(vec![Event::PointerMoved(mouse + egui::vec2(12., 0.))]);
    assert!(!b.p.controls.pad);
    assert!(b.p.pending.is_none());
    assert_eq!(b.p.game, fresh);
}

#[test]
fn pond_bounce_reads_both_landings_and_routes_keys_to_the_moving_mark() {
    let mut b = Bench::new();
    let mut w = Walk::start(&b.p.data, 7);
    w.opening().unwrap();
    let fresh = w.stops["empty-house"].clone();
    drop(w);
    let mut pad = PadInput::new();
    for size in [[1440., 900.], [960., 540.]] {
        b.size = size;
        let at = pos2(721. / 1.40625, 665. / 1.40625);
        let scale = (size[0] / 1024.).min(size[1] / 640.);
        let pos = pos2(size[0] / 2., size[1] / 2.) + (at - pos2(512., 320.)) * scale;
        for arc in [ThrowArc::Low, ThrowArc::Skip, ThrowArc::Loft] {
            for input in ["left", "right", "D", "E", "A", "LT", "RT"] {
                b.load(fresh.clone());
                b.p.controls = Default::default();
                b.p.go(Panel::Pond);
                b.p.panel_age = 1.1;
                b.p.arc = arc;
                b.p.controls.pad = matches!(input, "A" | "LT" | "RT");
                b.p.controls.snap = false;
                b.p.controls.cursor = b.p.controls.pad.then_some(at);
                let labels = words(&mut b, Some(pos));
                assert!(labels.contains("Toss uses the moving diamond."));
                assert!(
                    labels.contains("Bounces in · 3+ brass")
                        && labels.contains("Grass · recover · 0 brass"),
                    "{labels}"
                );
                match input {
                    "left" | "right" => {
                        let which = if input == "left" {
                            PointerButton::Primary
                        } else {
                            PointerButton::Secondary
                        };
                        for pressed in [true, false] {
                            b.paint(vec![Event::PointerMoved(pos), button(pos, which, pressed)]);
                        }
                    }
                    "D" | "E" => {
                        assert!(labels.contains("E throw or D drop at the moving diamond"));
                        b.key(input);
                    }
                    _ => {
                        let edge = match input {
                            "LT" => LeftTrigger2,
                            "RT" => RightTrigger2,
                            _ => South,
                        };
                        pad.button(edge, 1.);
                        pad.paint(&mut b);
                        let first = b.p.pending.take();
                        pad.button(edge, 0.);
                        pad.paint(&mut b);
                        assert!(first.is_none() || b.p.pending.is_none());
                        b.p.pending = first.or(b.p.pending.take());
                    }
                }
                b.p.progress(0., fresh.time).unwrap();
                let cast = b.p.game.pond.shore.as_ref().unwrap();
                assert_eq!(cast.arc, arc);
                assert_eq!(cast.drop, matches!(input, "right" | "D" | "LT"));
                if matches!(input, "D" | "E") {
                    assert_eq!(cast.aim, [174, 0]);
                } else {
                    assert_eq!(cast.aim, [132, 247]);
                }
                let paid = !matches!(input, "right" | "LT");
                assert_eq!(cast.accepted(), paid);
                assert_eq!(b.p.game.amount("brass"), fresh.amount("brass"));
                let mut resumed = b.p.game.clone();
                resumed.apply(&b.p.data, Cmd::CollectShore).unwrap();
                assert_eq!(
                    resumed.amount("brass") - fresh.amount("brass"),
                    if paid { 5 } else { 0 }
                );
                assert_eq!(resumed.amount("pebble"), u32::from(!paid));
                assert!(resumed.apply(&b.p.data, Cmd::CollectShore).is_err());
            }
        }
    }
}

#[test]
fn junk_prices_are_conditional_and_the_bag_honors_unsettled_wishes() {
    let mut b = Bench::new();
    let mut w = Walk::start(&b.p.data, 7);
    w.opening().unwrap();
    let stock = first_light::scenario::at_water(&b.p.data, w.stops["party"].clone()).unwrap();
    drop(w);
    for (size, pad) in [([960., 540.], true), ([1440., 900.], false)] {
        b.size = size;
        b.p.controls.pad = pad;
        for pending in [None, Some(true), Some(false)] {
            b.load(stock.clone());
            if let Some(wet) = pending {
                let cast = ShoreCast {
                    items: b.p.wish_items(),
                    aim: if wet { [0, 0] } else { [132, 247] },
                    drop: true,
                    arc: ThrowArc::Skip,
                };
                b.p.game.apply(&b.p.data, Cmd::Launch(cast)).unwrap();
            }
            b.p.go(Panel::Stores);
            b.p.filter = Some(LootKind::Junk);
            for key in ["chip", "pebble", "oldkey"] {
                b.p.selected =
                    b.p.bag_rows()
                        .items
                        .iter()
                        .position(|(name, _)| *name == key)
                        .unwrap();
                let labels = words(&mut b, None);
                let price = format!(
                    "In water, at least {} brass each.",
                    b.p.data.rules.pond.values[key]
                );
                assert!(
                    labels.contains("On grass, no brass.") && labels.contains(&price),
                    "{labels}"
                );
                match pending {
                    Some(true) => assert!(labels.contains("Brass is waiting on the bank.")),
                    Some(false) => assert!(labels.contains("Pick up the same items")),
                    None => assert!(
                        labels.matches(&price).count() == 2
                            && labels.contains("pick up your items")
                    ),
                }
            }
        }
    }
}

#[test]
fn gold_counts_pieces_and_only_promises_gifts_to_current_residents() {
    let mut b = Bench::new();
    let mut w = Walk::start(&b.p.data, 8);
    w.opening().unwrap();
    let [house, lantern] = ["empty-house", "lantern"].map(|name| w.stops[name].clone());
    drop(w);
    // Delay the road watch only in the first fixture so an empty shore stays covered.
    assert_eq!(b.p.data.people[&Person::Kiva].project, Project::Home);
    for (g, arrival, residents) in [
        (house.clone(), Project::Stall, 0),
        (house, Project::Home, 1),
        (lantern, Project::Home, 3),
    ] {
        b.p.data.people.get_mut(&Person::Kiva).unwrap().project = arrival;
        assert_eq!(
            b.p.data
                .people
                .keys()
                .filter(|&&p| g.present(&b.p.data, p))
                .count(),
            residents
        );
        let before = g.amount("brass");
        b.load(g);
        b.p.go(Panel::Pond);
        let labels = words(&mut b, None);
        assert_eq!(
            labels.contains("Gold pays brass only"),
            residents == 0,
            "{labels}"
        );
        assert_eq!(labels.contains("resident’s favorite"), residents > 0);
        assert!(
            labels.contains("Gold within 5 pieces")
                && labels.contains("Base odds Silver 30% +2 · Gold 10% +5")
        );
        let cast = ShoreCast {
            items: b.p.wish_items(),
            aim: [125, -40],
            drop: true,
            arc: ThrowArc::Low,
        };
        b.p.game.apply(&b.p.data, Cmd::Launch(cast)).unwrap();
        let receipt = b.p.game.pond.last.as_ref().unwrap();
        assert_eq!(
            (receipt.brass, receipt.gifts().count(), receipt.glint),
            (8, usize::from(residents > 0), Glint::Gold)
        );
        if residents == 1 {
            assert_eq!(receipt.gift.as_deref(), Some("brass"));
            assert_eq!(b.p.game.amount("brass"), before);
            b.p.game.apply(&b.p.data, Cmd::CollectShore).unwrap();
            assert_eq!(b.p.game.amount("brass"), before + 9);
        }
    }
    let mut w = Walk::start(&b.p.data, 2);
    w.opening().unwrap();
    let mut game = first_light::scenario::at_water(&b.p.data, w.stops["party"].clone()).unwrap();
    drop(w);
    for _ in 0..4 {
        let cast = ShoreCast {
            items: [("pebble".into(), 1)].into(),
            aim: [125, -40],
            drop: false,
            arc: ThrowArc::Skip,
        };
        game.apply(&b.p.data, Cmd::Launch(cast)).unwrap();
        game.apply(&b.p.data, Cmd::CollectShore).unwrap();
    }
    assert_eq!(game.pond.since_gold, 4);
    b.load(game);
    b.p.go(Panel::Pond);
    b.p.panel_age = 1.1;
    let labels = words(&mut b, None);
    assert!(
        labels.contains("Next piece is Gold") && labels.contains("Toss 1 · 8+ brass"),
        "{labels}"
    );
    b.key("F");
    let basket = b.p.wish_items();
    assert_eq!(basket.len(), 3);
    let n = basket.values().sum::<u32>();
    let forced = 1 + (n - 1) / 5;
    let min = basket
        .iter()
        .map(|(k, n)| n * b.p.data.rules.pond.values[k])
        .sum::<u32>()
        + 5 * forced;
    let labels = words(&mut b, None);
    assert!(
        labels.contains(&format!("{forced} guaranteed"))
            && labels.contains(&format!("Toss {n} · {min}+ brass")),
        "{labels}"
    );
    let before = b.p.game.pond.throws;
    b.key("E");
    let r = b.p.game.pond.last.as_ref().unwrap();
    assert_eq!(b.p.game.pond.throws - before, u64::from(n));
    assert!(r.brass >= min);
}
