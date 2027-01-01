//! The same fork and combat clocks are still live behind a field decision.
use super::*;

fn before_proof(c: &Data, who: Person) -> Game {
    let mut w = Walk::start(c, 43);
    w.act(Cmd::Delve(false)).unwrap();
    for _ in 0..180 {
        if w.game.expedition.is_none() {
            break;
        }
        w.ticks(HZ).unwrap();
    }
    w.series([Cmd::Dismiss, Cmd::Build(Project::Home)]).unwrap();
    w.rescue().unwrap();
    w.talk(who, c.rules.threshold).unwrap();
    w.series([Cmd::Recruit(who), Cmd::Delve(false)]).unwrap();
    assert!(!w.game.proof_of_path);
    assert!(w.game.expedition.as_ref().unwrap().path().is_some());
    w.game
}

#[test]
fn returning_from_bag_keeps_the_retreat_question_clear() {
    let mut b = Bench::new();
    b.p.go(Panel::Tower);
    b.key("E");
    b.key("Space");
    let paused = b.p.game.clone();
    for size in [[1280., 720.], [1440., 900.]] {
        b.size = size;
        tap_pad(&mut b, "Esc");
        pad_click(&mut b, Action::Inventory);
        assert_eq!(b.p.panel, Panel::Stores);
        tap_pad(&mut b, "Esc");
        assert_eq!(b.p.panel, Panel::Leave);
        assert_eq!(focused(&mut b), Some(Action::Inventory));

        b.ctx.begin_pass(RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size.into())),
            focused: true,
            ..Default::default()
        });
        let mut u = Pad::new(&b.p, &b.ctx, &b.resources);
        scene(&mut u, &b.p);
        let _ = b.ctx.end_pass();
        let bag = u
            .targets
            .iter()
            .position(|(_, key, a)| key == "I" && *a == Action::Inventory)
            .unwrap();
        assert!(!u.tips.contains_key(&bag), "Bag help covers Retreat now?");
        tap_pad(&mut b, "Esc");
        assert_eq!(b.p.panel, Panel::World);
        assert_eq!(b.p.game, paused);
    }
}

#[test]
fn battle_report_keeps_bag_and_retreat_independently_reachable() {
    let mut b = Bench::new();
    for who in [Person::Nella, Person::Venn] {
        let mut g = before_proof(&b.p.data, who);
        for _ in 0..5000 {
            if matches!(g.expedition.as_ref().unwrap().phase, Phase::Crossing { .. }) {
                break;
            }
            g.advance(&b.p.data, 1).unwrap();
        }
        assert!(matches!(
            g.expedition.as_ref().unwrap().phase,
            Phase::Crossing { .. }
        ));
        for held in [false, true] {
            if held {
                g.apply(&b.p.data, Cmd::Pause).unwrap();
            }
            for size in [
                [640., 360.],
                [1024., 640.],
                [1280., 720.],
                [1440., 900.],
                [1600., 1200.],
                [3440., 1440.],
            ] {
                b.size = size;
                for pad in [false, true] {
                    b.p.controls = Default::default();
                    b.load(g.clone());
                    b.p.controls.pad = pad;
                    let targets = b.paint(vec![]);
                    let area = |a: Action| targets.iter().find(|v| v.2 == a).unwrap().0;
                    let bag = area(Action::Inventory);
                    let review = area(Action::Go(Panel::Leave));
                    assert!(
                        bag.bottom() + 6. <= review.top(),
                        "{who:?} {size:?} {bag:?} {review:?}"
                    );
                    assert!(
                        targets.iter().all(
                            |(r, _, a)| *a == Action::Go(Panel::Leave) || !r.intersects(review)
                        )
                    );
                    if pad {
                        pad_click(&mut b, Action::Inventory);
                        assert_eq!(b.p.panel, Panel::Stores);
                        tap_pad(&mut b, "Esc");
                        assert_eq!(b.p.panel, Panel::World);
                        pad_click(&mut b, Action::Go(Panel::Leave));
                        assert_eq!(b.p.panel, Panel::Leave);
                        tap_pad(&mut b, "Esc");
                    } else {
                        b.click(bag.center().x, bag.center().y);
                        assert_eq!(b.p.panel, Panel::Stores);
                        b.key("Esc");
                        assert_eq!(b.p.panel, Panel::World);
                        b.click(review.center().x, review.center().y);
                        assert_eq!(b.p.panel, Panel::Leave);
                        b.key("Esc");
                    }
                    assert_eq!(b.p.panel, Panel::World);
                    assert_eq!(b.p.game, g);
                }
            }
        }
    }
}

#[test]
fn first_companion_bag_and_review_help_clear_the_whole_junction() {
    let mut b = Bench::new();
    for who in [Person::Nella, Person::Venn] {
        let mut g = before_proof(&b.p.data, who);
        for paused in [false, true] {
            if paused {
                g.apply(&b.p.data, Cmd::Pause).unwrap();
            }
            for size in [
                [1024., 640.],
                [1280., 720.],
                [1440., 900.],
                [1600., 1200.],
                [1920., 1080.],
                [2560., 1020.],
                [3440., 1440.],
            ] {
                b.size = size;
                for pad in [false, true] {
                    b.load(g.clone());
                    b.p.controls.pad = pad;
                    b.ctx.begin_pass(RawInput {
                        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size.into())),
                        focused: true,
                        ..Default::default()
                    });
                    let mut u = Pad::new(&b.p, &b.ctx, &b.resources);
                    scene(&mut u, &b.p);
                    let bag = u.area(
                        u.targets
                            .iter()
                            .find(|v| v.2 == Action::Inventory)
                            .unwrap()
                            .0,
                    );
                    let review = u
                        .targets
                        .iter()
                        .position(|v| v.2 == Action::Go(Panel::Leave))
                        .unwrap();
                    let band = u.area(u.help_band.unwrap());
                    let (title, help) = &u.tips[&review];
                    for step in 0..=5 {
                        u.help_at(review, step as f32 * 0.11);
                    }
                    let mut seen = [false; 4];
                    let t = g.expedition.as_ref().unwrap();
                    let turn = t.forest[t.step].branch().label();
                    let expected_timer = if paused {
                        format!("Paused  ·  Auto {turn}   4.5 s")
                    } else {
                        format!("Auto  ·  {turn}   4.5 s")
                    };
                    for item in b.ctx.end_pass().shapes {
                        let egui::Shape::Text(t) = item.shape else {
                            continue;
                        };
                        let s = t.galley.text();
                        let bounds = Rect::from_min_size(t.pos, t.galley.size());
                        if s.starts_with("WINDOW ROADS ") {
                            assert!(!bounds.intersects(bag.expand(4. * u.scale)));
                            seen[0] = true;
                        }
                        seen[1] |= s == expected_timer;
                        seen[2] |= s == "Review retreat";
                        if s == help {
                            assert!(band.contains_rect(bounds));
                            seen[3] = true;
                        } else if !s.eq_ignore_ascii_case(title) {
                            assert!(!band.intersects(bounds), "{s} at {bounds:?} under {band:?}");
                        }
                    }
                    assert_eq!(seen, [true; 4]);
                }
            }
            b.p.controls = Default::default();
            b.key("R");
            assert_eq!(b.p.panel, Panel::Leave);
            b.key("I");
            b.p.progress(8., b.p.game.time).unwrap();
            b.key("Esc");
            assert_eq!(b.p.panel, Panel::Leave);
            b.key("Esc");
            assert_eq!(b.p.panel, Panel::World);
            assert_eq!(g, b.p.game);
        }
    }
}

#[test]
fn resuming_a_fork_restarts_the_timer_without_taking_the_default() {
    let mut b = Bench::new();
    let mut basic = Game::new(&b.p.data, 7, 100);
    basic.apply(&b.p.data, Cmd::Delve(false)).unwrap();
    for start in [basic, before_proof(&b.p.data, Person::Nella)] {
        let t = start.expedition.as_ref().unwrap();
        let (full, _) = t.fork_left().unwrap();
        let turn = t.forest[t.step].branch();
        for left in [full, 1] {
            let mut g = start.clone();
            g.advance(&b.p.data, full - left).unwrap();
            g.apply(&b.p.data, Cmd::Pause).unwrap();
            let frozen = g.expedition.as_ref().unwrap();
            let time = if left == full { "4.5 s" } else { "<0.1 s" };
            for mode in ["keys", "pointer", "controller"] {
                b.p.controls = Default::default();
                b.load(g.clone());
                b.p.controls.pad = mode == "controller";
                let targets = b.paint(vec![]);
                let resume = Action::Do(Cmd::Pause);
                let button = targets
                    .iter()
                    .find(|t| t.1 == "Space" && t.2 == resume)
                    .unwrap()
                    .0;
                b.ctx.begin_pass(RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, b.size.into())),
                    focused: true,
                    ..Default::default()
                });
                let mut u = Pad::new(&b.p, &b.ctx, &b.resources);
                scene(&mut u, &b.p);
                let mut clocks = 0;
                let mut labels = 0;
                for shape in b.ctx.end_pass().shapes {
                    let egui::Shape::Text(t) = shape.shape else {
                        continue;
                    };
                    // The shadow uses the same galley as the foreground.
                    if t.override_text_color.is_some() {
                        continue;
                    }
                    let s = t.galley.text();
                    if s.contains("Paused") && s.contains("Auto") {
                        assert!(s.to_lowercase().contains(&turn.label().to_lowercase()));
                        assert!(s.ends_with(time), "{s}");
                        clocks += 1;
                    }
                    labels += usize::from(s == "Resume timer");
                }
                assert_eq!(clocks, 1);
                assert_eq!(labels, if frozen.path().is_some() { 2 } else { 1 });
                match mode {
                    "keys" => b.key("Space"),
                    "pointer" => b.click(button.center().x, button.center().y),
                    _ => {
                        let mut pad = device::PadInput::new();
                        let menu = bevy::prelude::GamepadButton::Start;
                        pad.button(menu, 1.);
                        pad.paint(&mut b);
                        assert_eq!(b.p.pending, Some(resume));
                        b.p.progress(0., b.p.game.time).unwrap();
                        pad.button(menu, 0.);
                        pad.paint(&mut b);
                        assert!(b.p.pending.is_none());
                    }
                }
                assert!(!b.p.game.paused);
                assert_eq!(b.p.game.expedition.as_ref(), Some(frozen));
                b.p.game.advance(&b.p.data, left).unwrap();
                let node = b.p.game.expedition.as_ref().unwrap().trail.last().unwrap();
                assert!(node.committed && !node.chosen && node.turn == turn);
            }
        }
    }
}

#[test]
fn a_frozen_blow_or_heal_returns_only_when_combat_resumes() {
    let mut b = Bench::new();
    crate::proof::select(&mut b.p, "sweep-pause");
    let paused = b.p.game.clone();
    let t = paused.expedition.as_ref().unwrap();
    assert_eq!((t.foe_hp, t.foe_max), (41, 136));
    assert!(t.cues.iter().any(|v| v.effect == FieldEffect::Harm(11)));
    for (heal, label) in [(false, "−11"), (true, "+11")] {
        let mut g = paused.clone();
        if heal {
            let cues = &mut g.expedition.as_mut().unwrap().cues;
            let hit = cues
                .iter_mut()
                .find(|v| v.effect == FieldEffect::Harm(11))
                .unwrap();
            hit.effect = FieldEffect::Mend(11);
        }
        for size in [[1024., 640.], [1440., 900.], [3440., 1440.]] {
            for pad in [false, true] {
                b.size = size;
                b.load(g.clone());
                b.p.controls.pad = pad;
                for held in [false, true, false] {
                    b.p.game.apply(&b.p.data, Cmd::Pause).unwrap();
                    if held {
                        b.p.progress(2., b.p.game.time).unwrap();
                        assert_eq!(b.p.game, g);
                    }
                    b.ctx.begin_pass(RawInput {
                        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size.into())),
                        ..Default::default()
                    });
                    let mut u = Pad::new(&b.p, &b.ctx, &b.resources);
                    // Fix projection only. The seed-43 cue, clock and log are real.
                    u.anchors.insert(Some(Person::Hero), pos2(496., 364.));
                    scene(&mut u, &b.p);
                    let mut shown = false;
                    let mut catches = false;
                    for item in b.ctx.end_pass().shapes {
                        if let egui::Shape::Text(t) = item.shape {
                            shown |= t.galley.text().ends_with(label);
                            catches |= t.galley.text() == "CATCHES";
                        }
                    }
                    assert_eq!((shown, catches), (!held, held));
                    assert_eq!(
                        b.p.game.expedition.as_ref().unwrap(),
                        g.expedition.as_ref().unwrap()
                    );
                }
            }
        }
    }
}

fn road_and_report(c: &Data) -> (Game, Game) {
    let road = before_proof(c, Person::Nella);
    let mut report = road.clone();
    for _ in 0..5000 {
        if matches!(report.expedition.as_ref().unwrap().phase, Phase::Crossing { remaining } if remaining < 3 * HZ)
        {
            return (road, report);
        }
        report.advance(c, 1).unwrap();
    }
    panic!("first battle report did not appear");
}

#[test]
fn keyboard_visits_both_pause_controls_on_roads_and_battle_reports() {
    let mut b = Bench::new();
    let (road, report) = road_and_report(&b.p.data);
    for (crossing, mut state) in [(false, road), (true, report)] {
        for held in [false, true] {
            if held {
                state.apply(&b.p.data, Cmd::Pause).unwrap();
            }
            for shift in [false, true] {
                b.p.controls = Default::default();
                b.load(state.clone());
                let targets = b.paint(vec![]);
                let n = targets.len();
                let pauses: Vec<_> = targets
                    .iter()
                    .filter(|t| t.2 == Action::Do(Cmd::Pause))
                    .map(|t| t.1.as_str())
                    .collect();
                assert_eq!(pauses, ["Space", "H"]);
                assert_eq!(
                    targets.iter().any(|t| t.2 == Action::Do(Cmd::Continue)),
                    crossing && !held
                );
                for step in 0..=n {
                    let i = if shift { n - 1 - step % n } else { step % n };
                    let events = [true, false].map(|pressed| Event::Key {
                        key: Key::Tab,
                        physical_key: Some(Key::Tab),
                        pressed,
                        repeat: false,
                        modifiers: egui::Modifiers {
                            shift,
                            ..Default::default()
                        },
                    });
                    b.paint(events.into());
                    assert!(b.p.pending.is_none());
                    // Both targets issue Pause. Verify the binding on the next paint.
                    b.paint(vec![]);
                    assert_eq!(
                        b.p.hotkey,
                        Some(i),
                        "{} crossing={crossing} held={held} shift={shift}",
                        targets[i].1
                    );
                }
                assert_eq!(b.p.game, state);
            }
        }
    }
}

#[test]
fn review_returns_to_the_same_pause_control_on_the_report() {
    let mut b = Bench::new();
    let (_, mut report) = road_and_report(&b.p.data);
    report.apply(&b.p.data, Cmd::Pause).unwrap();
    for key in ["Space", "H"] {
        b.p.controls = Default::default();
        b.load(report.clone());
        b.p.controls.pad = true;
        let r = b.paint(vec![]).into_iter().find(|t| t.1 == key).unwrap().0;
        b.p.controls.cursor = Some(r.center());
        tap_pad(&mut b, "Esc");
        assert_eq!(b.p.panel, Panel::Leave);
        tap_pad(&mut b, "Esc");
        assert_eq!(b.p.panel, Panel::World);
        assert_eq!(b.p.controls.cursor, Some(r.center()), "{key}");
        assert_eq!(b.p.game, report);
    }
}
