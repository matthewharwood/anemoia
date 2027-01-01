//! Does leaving the Guide do what the action promised?
use super::*;
use Panel::{Bestiary, Chart, Chronicles, Journal, World};
fn guide_text(b: &mut Bench) -> (Vec<String>, bool) {
    b.ctx.begin_pass(RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, b.size.into())),
        focused: true,
        ..Default::default()
    });
    let mut u = Pad::new(&b.p, &b.ctx, &b.resources);
    scene(&mut u, &b.p);
    let q = u
        .targets
        .iter()
        .any(|(_, k, a)| k == "Q" && *a == Action::Back);
    let labels = b
        .ctx
        .end_pass()
        .shapes
        .into_iter()
        .filter_map(|s| match s.shape {
            egui::Shape::Text(t) if t.override_text_color.is_none() => {
                Some(t.galley.text().to_owned())
            }
            _ => None,
        })
        .collect();
    (labels, q)
}
#[test]
fn return_from_the_guide_respects_who_paused_what() {
    use bevy::prelude::GamepadButton::{East, South};
    for exit in ["Q", "Esc", "Click", "A", "B"] {
        let mut pad = device::PadInput::new();
        let mut count = 0;
        let mut b = Bench::new();
        b.p.perform(Action::Do(Cmd::Delve(false))).unwrap();
        b.finish_passage();
        let mut w = Walk::start(&b.p.data, 7);
        w.full().unwrap();
        let offer = w.stops["loot"].clone();
        drop(w);
        let mut seen = std::collections::BTreeSet::new();
        let mut failures = vec![];
        // Play through contact and the first return. Read the guide at
        // each milestone, once while time is running and once on pause.
        for _ in 0..3500 {
            b.p.progress(0.09, 100).unwrap();
            let Some(t) = b.p.game.expedition.as_ref() else {
                break;
            };
            let mark = if t.fork_left().is_some() {
                "fork"
            } else {
                match t.phase {
                    Phase::Fight => "fight",
                    Phase::Offer { .. } => "reward",
                    Phase::Crossing { .. } => "clear",
                    Phase::Trail { .. } => "trail",
                    Phase::Forage { .. } => "forage",
                    _ => continue,
                }
            };
            if !seen.insert(mark) {
                continue;
            }
            for held in [false, true] {
                if held && mark == "reward" {
                    // Only the outgoing battlefield has a Guide link. Pausing
                    // a reward gives the screen to the cards immediately.
                    b.key("Space");
                    let paused = b.p.game.expedition.clone();
                    assert!(b.p.game.paused);
                    let cards = b.paint(vec![]);
                    assert!(!cards.iter().any(|(_, k, _)| k == "J" || k == "Q"));
                    assert!(
                        cards
                            .iter()
                            .any(|(_, k, a)| k == "Space" && *a == Action::Do(Cmd::Pause))
                    );
                    b.p.progress(0.25, b.p.game.time).unwrap();
                    assert_eq!(b.p.game.expedition, paused);
                    b.key("Space");
                    break;
                }
                if held {
                    b.key("Space");
                }
                let before = b.p.game.expedition.clone();
                assert_eq!(b.p.game.paused, held);
                let expected = if !held {
                    "Resume expedition"
                } else if mark == "fight" {
                    "Back to paused battle"
                } else if mark == "clear" {
                    "Back to held report"
                } else {
                    "Back to paused expedition"
                };

                for (key, pane) in [
                    ("J", Journal),
                    ("M", Chart),
                    ("B", Bestiary),
                    ("H", Chronicles),
                ] {
                    b.p.controls.mouse_mode();
                    b.key("J");
                    if key != "J" {
                        b.key(key);
                    }
                    assert_eq!(b.p.panel, pane);
                    let (text, q) = guide_text(&mut b);
                    let label = text
                        .iter()
                        .find(|s| s.starts_with("Resume ") || s.starts_with("Back to "))
                        .map_or("absent", String::as_str);
                    let promised = text
                        .iter()
                        .any(|s| s.contains("automatically when you leave"));
                    println!("GUIDE\t{exit}\t{mark}\t{held}\t{pane:?}\t{label}\t{q}\t{promised}");
                    if label != expected || !q || held && promised {
                        failures.push((mark, held, pane, label.to_owned(), q, promised));
                    }
                    match exit {
                        "Q" | "Esc" => b.key(exit),
                        "Click" => {
                            let p = b
                                .paint(vec![])
                                .into_iter()
                                .find(|o| o.1 == "Q" && o.2 == Action::Back)
                                .unwrap()
                                .0
                                .center();
                            b.click(p.x, p.y);
                        }
                        "A" | "B" => {
                            b.p.controls.pad = true;
                            let targets = b.paint(vec![]);
                            let pos = targets
                                .iter()
                                .find(|o| o.1 == "Q" && o.2 == Action::Back)
                                .unwrap()
                                .0
                                .center();
                            if exit == "A" {
                                b.p.controls.cursor = Some(pos);
                            }
                            b.paint(vec![]);
                            for value in [1., 0.] {
                                pad.button(if exit == "A" { South } else { East }, value);
                                pad.paint(&mut b);
                                b.p.progress(0., b.p.game.time).unwrap();
                            }
                            // The next poll clears this frame’s button edges.
                            // A later Space must not reuse the South release.
                            pad.sample(&mut b);
                            assert!(!b.p.controls.release && !b.p.controls.confirm);
                            assert!(b.p.pending.is_none());
                        }
                        _ => unreachable!(),
                    }
                    assert_eq!(b.p.panel, World, "{exit} returning from {key} at {mark}");
                    assert_eq!(b.p.game.paused, held);
                    assert_eq!(b.p.game.expedition, before);
                    count += 1;
                }
                if held {
                    b.key("Space");
                }
            }
            if mark == "reward" && seen.contains("clear") {
                break;
            }
            if mark == "clear" {
                // This completed battle offers an unclaimed choice. Reading must neither
                // choose it nor advance its countdown on any of the return paths.
                b.load(offer.clone());
            }
        }
        assert!(
            seen == ["fight", "clear", "fork", "forage", "trail", "reward"]
                .into_iter()
                .collect(),
            "milestones: {seen:?}"
        );
        assert!(failures.is_empty(), "{failures:?}");
        assert_eq!(count, 44, "{exit}");
    }
}

#[test]
fn leaving_the_guide_does_not_give_the_same_q_to_auto_pick() {
    let mut b = Bench::new();
    let mut w = Walk::start(&b.p.data, 7);
    w.full().unwrap();
    let g = w.stops["loot"].clone();
    drop(w);
    b.load(g);
    let has_guide = |targets: &[(Rect, String, Action)]| {
        targets
            .iter()
            .any(|(_, k, a)| k == "J" && *a == Action::Go(Journal))
    };
    assert!(has_guide(&b.paint(vec![])));
    b.key("J");
    assert_eq!(b.p.panel, Journal);
    let press = |pressed, repeat| Event::Key {
        key: Key::Q,
        physical_key: Some(Key::Q),
        pressed,
        repeat,
        modifiers: Default::default(),
    };
    let before = b.p.game.expedition.clone();
    b.paint(vec![press(true, false)]);
    assert_eq!(b.p.pending, Some(Action::Back));
    b.p.progress(0.5, b.p.game.time).unwrap();
    assert_eq!(b.p.panel, World);
    assert_eq!(b.p.game.expedition, before);
    b.p.progress(0.8, b.p.game.time).unwrap();
    let cards = b.paint(vec![press(true, true)]);
    assert!(!has_guide(&cards));
    assert!(
        cards
            .iter()
            .any(|(_, k, a)| k == "Q" && *a == Action::Do(Cmd::LetAuto))
    );
    assert_eq!(b.p.pending, None);
    b.paint(vec![press(false, false)]);
    assert_eq!(b.p.pending, None);
    assert!(matches!(
        b.p.game.expedition.as_ref().unwrap().phase,
        Phase::Offer { .. }
    ));
    b.paint(vec![press(true, false)]);
    assert_eq!(b.p.pending, Some(Action::Do(Cmd::LetAuto)));
}
