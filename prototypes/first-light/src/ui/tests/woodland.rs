//! Counterexamples from the first two Woodland floors.
use super::device::PadInput;
use super::*;
use bevy::prelude::GamepadButton;
mod combat;
mod encounters;

mod tempo;

#[test]
fn walking_narration_keeps_its_backing_and_type_size() {
    let mut b = Bench::new();
    b.key("E");
    assert!(b.p.walker.stair);
    for [w, h] in [[1280., 720.], [1440., 900.], [2560., 1020.], [3440., 1440.]] {
        let view = Rect::from_min_size(Pos2::ZERO, [w, h].into());
        b.ctx.begin_pass(RawInput {
            screen_rect: Some(view),
            ..Default::default()
        });
        let mut u = Pad::new(&b.p, &b.ctx, &b.resources);
        scene(&mut u, &b.p);
        let mut dark = Vec::new();
        let mut lines = Vec::new();
        for item in b.ctx.end_pass().shapes {
            match item.shape {
                egui::Shape::Mesh(m)
                    if m.vertices.iter().all(|v| {
                        v.color.a() >= 210 && v.color.r().max(v.color.g()).max(v.color.b()) < 40
                    }) =>
                {
                    dark.push(m.calc_bounds())
                }
                egui::Shape::Text(t)
                    if t.galley.text().contains("the way.")
                        || t.galley.text().contains("the wood.") =>
                {
                    let r = Rect::from_min_size(t.pos, t.galley.size());
                    assert!(view.contains_rect(r));
                    assert!(t.galley.job.sections[0].format.font_id.size >= 20. * u.scale);
                    assert!(dark.iter().any(|p| p.contains_rect(r.expand(3. * u.scale))));
                    if !lines.contains(&t.galley.text().to_owned()) {
                        lines.push(t.galley.text().to_owned());
                    }
                }
                _ => {}
            }
        }
        assert_eq!(
            lines,
            [
                "The lanterns remember the way.",
                "They’ll lead you through the wood."
            ]
        );
    }
}

fn visible_words(b: &mut Bench) -> Vec<(Pos2, String)> {
    b.ctx.begin_pass(RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, b.size.into())),
        focused: true,
        ..Default::default()
    });
    let mut u = Pad::new(&b.p, &b.ctx, &b.resources);
    scene(&mut u, &b.p);
    b.ctx
        .end_pass()
        .shapes
        .into_iter()
        .filter_map(|v| match v.shape {
            egui::Shape::Text(t) => {
                let center = t.pos + t.galley.size() * 0.5;
                let p = pos2(
                    512. + (center.x - b.size[0] / 2.) / u.scale,
                    320. + (center.y - b.size[1] / 2.) / u.scale,
                );
                Some((p, t.galley.text().to_owned()))
            }
            _ => None,
        })
        .collect()
}

fn at_fork(b: &Bench, first: Turn, step: usize) -> Game {
    let c = &b.p.data;
    let mut g = Game::new(c, 43, 100);
    g.apply(c, Cmd::Delve(false)).unwrap();
    g.apply(c, Cmd::Steer(first)).unwrap();
    for _ in 0..HZ * 90 {
        let t = g.expedition.as_ref().unwrap();
        if t.step == step && t.fork_left().is_some() {
            return g;
        }
        g.advance(c, 1).unwrap();
    }
    panic!("Missing Woodland fork {step}")
}

#[test]
fn direct_fork_discloses_the_bearing_that_each_input_will_commit() {
    use GamepadButton::{DPadLeft, DPadRight, DPadUp};
    for mode in ["keys", "pointer", "pad"] {
        let mut b = Bench::new();
        let mut pad = PadInput::new();
        b.size = [1280., 720.];
        for first in Turn::ALL {
            let fork = at_fork(&b, first, 1);
            for paused in [true, false] {
                for (i, way) in Turn::ALL.into_iter().enumerate() {
                    b.load(fork.clone());
                    if paused {
                        b.p.game.apply(&b.p.data, Cmd::Pause).unwrap();
                    }
                    if mode == "pad" {
                        pad.paint(&mut b);
                    }
                    let targets = b.paint(vec![]);
                    let action = Action::Do(Cmd::Steer(way));
                    let r = targets.iter().find(|a| a.2 == action).unwrap().0;
                    let words = visible_words(&mut b);
                    assert!(words.iter().any(|(_, s)| s.contains("Same fight")));
                    assert!(!words.iter().any(|(_, s)| s.contains("Direct trail")));
                    match mode {
                        "keys" => b.key(["ArrowLeft", "ArrowUp", "ArrowRight"][i]),
                        "pointer" => b.click(r.center().x, r.center().y),
                        _ => {
                            let key = [DPadLeft, DPadUp, DPadRight][i];
                            pad.button(key, 1.);
                            pad.paint(&mut b);
                            assert_eq!(b.p.pending, Some(action));
                            b.p.progress(0., b.p.game.time).unwrap();
                            pad.button(key, 0.);
                            pad.paint(&mut b);
                            assert!(b.p.pending.is_none());
                        }
                    }
                    let t = b.p.game.expedition.as_ref().unwrap();
                    assert!(!b.p.game.paused && t.trail[1].chosen);
                    assert_eq!(t.trail[1].turn, way);
                    let edge = t.survey.as_ref().unwrap().heading(1);
                    let bearing = ["North", "East", "South", "West"][usize::from(edge)];
                    assert!(words.iter().any(|(p, s)| r.contains(*p)
                        && s.ends_with(bearing)
                        && s.starts_with("Auto")
                            == (way == fork.expedition.as_ref().unwrap().forest[1].branch())));
                }
            }
        }
        let last = at_fork(&b, Turn::Left, 2);
        b.load(last);
        let words = visible_words(&mut b);
        for way in Turn::ALL {
            assert!(words.iter().any(|(_, s)| s == way.harvest()));
        }
        assert!(!words.iter().any(|(_, s)| s.contains("Same fight")));
    }
}

fn new_node(b: &Bench, way: Turn) -> Game {
    let c = &b.p.data;
    let mut g = Game::new(c, 43, 100);
    g.apply(c, Cmd::Delve(false)).unwrap();
    g.apply(c, Cmd::Steer(way)).unwrap();
    for _ in 0..HZ * 30 {
        if matches!(
            g.expedition.as_ref().unwrap().phase,
            first_light::Phase::Forage { .. }
        ) {
            return g;
        }
        g.advance(c, 1).unwrap();
    }
    panic!("Missing gathering node")
}

#[test]
fn every_swing_is_numbered_before_it_opens_and_through_its_last_tick() {
    let mut b = Bench::new();
    for way in Turn::ALL {
        b.load(new_node(&b, way));
        for tick in 0..2 * HZ {
            let words = visible_words(&mut b);
            let has = |needle: &str| words.iter().any(|(_, s)| s.contains(needle));
            let choices = b.paint(vec![]);
            let live = choices.iter().any(|v| v.2 == Action::Do(Cmd::Gather));
            assert_eq!(live, tick < 90 && tick % 30 >= 7);
            assert!(!has("Hit 3 / 3"));
            if tick < 90 {
                let n = 1 + tick / 30;
                assert!(has(&format!("Swing {n} of 3")));
                assert!(has(if live { "Now" } else { "Get ready" }));
            } else {
                assert!(!has("Swing "));
                assert!(has("3   Auto"));
                assert_eq!(b.p.game.expedition.as_ref().unwrap().trail[0].contacts(), 0);
            }
            b.p.game.advance(&b.p.data, 1).unwrap();
        }
    }
}

#[test]
fn a_focused_gather_release_belongs_to_the_same_stroke_even_after_a_skipped_frame() {
    let mut b = Bench::new();
    let mut pad = PadInput::new();
    for turn in Turn::ALL {
        let node = new_node(&b, turn);
        for (press, release, mask) in [
            (7, 7, 1),
            (7, 29, 1),
            (29, 30, 0),
            (29, 37, 0),
            (29, 67, 0),
            (37, 59, 2),
            (59, 67, 0),
            (67, 89, 4),
            (89, 89, 4),
            (89, 90, 0),
        ] {
            b.p.controls = Default::default();
            b.load(node.clone());
            b.p.controls.pad = true;
            b.p.game.advance(&b.p.data, press).unwrap();
            let swing = Action::Do(Cmd::Gather);
            let region = b
                .paint(vec![])
                .into_iter()
                .find(|v| v.2 == swing)
                .unwrap()
                .0;
            b.p.controls.cursor = Some(region.center());
            pad.button(GamepadButton::South, 1.);
            pad.paint(&mut b);
            assert_eq!(b.p.pending, None);
            b.p.game.advance(&b.p.data, release - press).unwrap();
            pad.button(GamepadButton::South, 0.);
            pad.paint(&mut b);
            assert_eq!(
                b.p.pending,
                (mask != 0).then_some(swing),
                "{turn:?} {press} → {release}"
            );
            b.p.progress(0., b.p.game.time).unwrap();
            pad.paint(&mut b);
            assert_eq!(b.p.pending, None);
            let t = b.p.game.expedition.as_ref().unwrap();
            assert_eq!(t.trail[0].verge.unwrap().taps, mask);
        }
    }
}

#[test]
fn timed_mouse_press_cannot_expire_or_migrate_to_another_swing() {
    let mut b = Bench::new();
    let source = new_node(&b, Turn::Left);
    for (press, release, mask) in [
        (7, 10, 1),
        (29, 30, 1),
        (29, 37, 1),
        (59, 67, 2),
        (89, 90, 4),
        (67, 89, 4),
        (6, 7, 0),
        (90, 91, 0),
    ] {
        b.load(source.clone());
        let mut point = pos2(277., 210.5) * 1.25;
        for tick in 0..=91 {
            if let Some((r, _, _)) = b
                .paint(vec![])
                .into_iter()
                .find(|(_, _, a)| *a == Action::Do(Cmd::Gather))
            {
                point = r.center() * 1.25;
            }
            if tick == press || tick == release {
                b.paint(vec![
                    Event::PointerMoved(point),
                    Event::PointerButton {
                        pos: point,
                        button: PointerButton::Primary,
                        pressed: tick == press,
                        modifiers: Default::default(),
                    },
                ]);
                assert_eq!(
                    b.p.pending.is_some(),
                    tick == press && mask != 0,
                    "{press}→{release} tick {tick}"
                );
                b.p.progress(0., b.p.game.time).unwrap();
            }
            b.p.game.advance(&b.p.data, 1).unwrap();
        }
        let t = b.p.game.expedition.as_ref().unwrap();
        assert_eq!(t.trail[0].verge.unwrap().taps, mask);
        assert!(t.trail[0].collected);
    }
}

#[test]
fn bag_focus_cannot_cover_a_live_gather_prompt() {
    let mut b = Bench::new();
    b.load(new_node(&b, Turn::Left));
    b.p.game.advance(&b.p.data, 67).unwrap();
    for paused in [false, true] {
        if paused {
            b.p.game.apply(&b.p.data, Cmd::Pause).unwrap();
        }
        b.ctx.begin_pass(RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, b.size.into())),
            ..Default::default()
        });
        let mut u = Pad::new(&b.p, &b.ctx, &b.resources);
        scene(&mut u, &b.p);
        let i = u
            .targets
            .iter()
            .position(|item| item.2 == Action::Inventory)
            .unwrap();
        assert_eq!(u.tips.contains_key(&i), paused);
        let _ = b.ctx.end_pass();
    }
}

/// Play the same opening with and without the roadside lantern. Use real
/// commands so a content or pacing change also exercises the forecast.
fn first_nets(c: &Data, seed: u64, light: bool) -> Vec<Game> {
    let mut g = Game::new(c, seed, 100);
    g.apply(c, Cmd::Delve(false)).unwrap();
    let mut nets = Vec::new();
    let mut last = None;
    for _ in 0..HZ * 180 {
        let Some(t) = g.expedition.as_ref() else {
            break;
        };
        if t.wins >= 3 {
            break;
        }
        let action = if t.can_catch() {
            if last != Some(t.step) {
                last = Some(t.step);
                nets.push(g.clone());
            }
            Cmd::Snare
        } else if light && t.lantern_window().is_some() {
            Cmd::Follow
        } else if t.seam_in() == Some(0) {
            Cmd::Assist
        } else if t.parry_window() {
            Cmd::Parry
        } else {
            g.advance(c, 1).unwrap();
            continue;
        };
        g.apply(c, action).unwrap();
    }
    nets
}

#[test]
fn catch_choices_match_the_cost_of_waiting_and_never_spend_the_roll() {
    let mut b = Bench::new();
    for lit in [false, true] {
        let nets = first_nets(&b.p.data, 43, lit);
        assert_eq!(nets.len(), 3);
        for g in nets {
            let current = g.expedition.as_ref().unwrap();
            let mut waited = g.clone();
            for _ in 0..b.p.data.road.catch_time * HZ {
                if waited.expedition.as_ref().unwrap().snare_peak(&b.p.data) {
                    break;
                }
                waited.advance(&b.p.data, 1).unwrap();
            }
            let peak = waited.expedition.as_ref().unwrap();
            assert!(peak.snare_peak(&b.p.data));
            let lost = current.party[0].hp - peak.party[0].hp;
            let guard = peak.party[0].guard;
            let hp = if lost == 0 {
                "No HP lost".to_owned()
            } else {
                format!("Lose {lost} HP")
            };
            let name = current.enemy_move(&b.p.data).0;
            let now = current.snare_chance(&b.p.data);
            let later = peak.snare_chance(&b.p.data);
            for rate in [1, 2, 4] {
                for paused in [false, true] {
                    for pad in [false, true] {
                        b.load(g.clone());
                        b.p.controls.pad = pad;
                        b.p.rate = rate;
                        if paused {
                            b.p.game.apply(&b.p.data, Cmd::Pause).unwrap();
                        }
                        b.size = if pad { [1280., 720.] } else { [1440., 900.] };
                        let before = b.p.game.clone();
                        let words = visible_words(&mut b);
                        assert_eq!(before, b.p.game);
                        assert!(
                            words
                                .iter()
                                .any(|(_, s)| s.contains(&format!("Catch now   {now}%"))
                                    && s.contains(&format!("Wait for peak   {later}%")))
                        );
                        assert!(words.iter().any(|(_, s)| s.contains(name)
                            && s.contains(&hp)
                            && s.contains(&format!("{guard} Guard at peak"))));
                    }
                }
            }
            let mut just_before = g;
            just_before
                .advance(&b.p.data, b.p.data.road.catch_time * HZ / 2 - 1)
                .unwrap();
            b.load(just_before);
            b.p.game.paused = false;
            let words = visible_words(&mut b);
            assert!(words.iter().any(|(_, s)| s.contains("Peak in 0.1s")));
            assert!(!words.iter().any(|(_, s)| s.contains("No HP lost")));
            b.load(waited);
            assert!(
                !visible_words(&mut b)
                    .iter()
                    .any(|(_, s)| s.contains("Wait for peak   "))
            );
        }
    }
}

#[test]
fn catch_preview_responds_to_parry_cooldown_and_a_lethal_wait() {
    let mut b = Bench::new();
    let g = first_nets(&b.p.data, 43, false).remove(0);
    b.load(g.clone());
    while !b.p.game.expedition.as_ref().unwrap().parry_window() {
        b.p.game.advance(&b.p.data, 1).unwrap();
    }
    b.p.game.apply(&b.p.data, Cmd::Parry).unwrap();
    assert!(
        visible_words(&mut b)
            .iter()
            .any(|(_, s)| s.contains("Parry set") && s.contains("No HP lost"))
    );
    let mut miss = first_nets(&b.p.data, 6, false).remove(0);
    miss.apply(&b.p.data, Cmd::Snare).unwrap();
    assert!(miss.expedition.as_ref().unwrap().cooldown > 0);
    b.load(miss);
    let words = visible_words(&mut b);
    assert!(words.iter().any(|(_, s)| s.contains("Snare resetting")));
    assert!(!words.iter().any(|(_, s)| s.contains("Wait for peak   ")));
    b.p.game.advance(&b.p.data, HZ / 2).unwrap();
    assert!(
        visible_words(&mut b)
            .iter()
            .any(|(_, s)| s.contains("Wait for peak   "))
    );
    b.load(g);
    b.p.game.expedition.as_mut().unwrap().party[0].hp = 1;
    let before = b.p.game.clone();
    let mut lost = before.clone();
    lost.advance(&b.p.data, 2 * HZ).unwrap();
    assert!(lost.expedition.is_none());
    assert!(
        visible_words(&mut b)
            .iter()
            .any(|(_, s)| s.contains("fall before"))
    );
    assert_eq!(before, b.p.game);
}

#[test]
fn meadow_help_keeps_its_label_and_binding_on_one_backing() {
    let mut b = Bench::new();
    for walking in [false, true] {
        if walking {
            b.key("E");
            assert!(b.p.walker.stair);
        }
        for [w, h] in [[1280., 720.], [1440., 900.], [2560., 1020.], [3440., 1440.]] {
            b.size = [w, h];
            for pad in [false, true] {
                b.p.controls.pad = pad;
                let view = Rect::from_min_size(Pos2::ZERO, b.size.into());
                b.ctx.begin_pass(RawInput {
                    screen_rect: Some(view),
                    focused: true,
                    ..Default::default()
                });
                let mut u = Pad::new(&b.p, &b.ctx, &b.resources);
                scene(&mut u, &b.p);
                let target = u
                    .targets
                    .iter()
                    .find(|(_, k, a)| k == "F1" && *a == Action::Go(Panel::Help))
                    .unwrap();
                let area = u.area(target.0);
                assert!(view.contains_rect(area));
                let mut backed = false;
                let mut visible = false;
                for it in b.ctx.end_pass().shapes {
                    match it.shape {
                        egui::Shape::Mesh(m)
                            if m.vertices.iter().all(|v| {
                                v.color.a() >= 210
                                    && v.color.r().max(v.color.g()).max(v.color.b()) < 40
                            }) && m.calc_bounds().contains_rect(area.shrink(0.5)) =>
                        {
                            backed = true
                        }
                        egui::Shape::Text(t) if t.galley.text() == "Controls" => {
                            assert!(backed);
                            assert!(
                                area.contains_rect(Rect::from_min_size(t.pos, t.galley.size()))
                            );
                            visible = true;
                        }
                        _ => {}
                    }
                }
                assert!(visible && backed);
            }
            b.p.controls.pad = false;
        }
        let at = b.p.walker.eye;
        b.key("F1");
        assert_eq!(b.p.panel, Panel::Help);
        b.key("Esc");
        assert_eq!(b.p.panel, Panel::World);
        assert_eq!(b.p.walker.eye, at);
        if walking {
            // Opening a menu cancels guided movement. E can resume it.
            b.key("E");
            assert!(b.p.walker.stair);
        }
    }
}

#[test]
fn live_combat_keeps_bag_access_without_its_floating_help() {
    let mut b = Bench::new();
    for g in first_nets(&b.p.data, 43, false) {
        for phase in 0..3 {
            let mut fight = g.clone();
            if phase > 0 {
                let ticks = fight.expedition.as_ref().unwrap().attack_in - 1;
                fight.advance(&b.p.data, ticks).unwrap();
            }
            if phase == 2 {
                fight.apply(&b.p.data, Cmd::Parry).unwrap();
            }
            for size in [[1280., 720.], [1440., 900.], [2560., 1020.], [3440., 1440.]] {
                for pad in [false, true] {
                    b.load(fight.clone());
                    b.p.controls.pad = pad;
                    for paused in [false, true] {
                        if paused {
                            b.p.game.apply(&b.p.data, Cmd::Pause).unwrap();
                        }
                        b.ctx.begin_pass(RawInput {
                            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size.into())),
                            focused: true,
                            ..Default::default()
                        });
                        let mut u = Pad::new(&b.p, &b.ctx, &b.resources);
                        scene(&mut u, &b.p);
                        let i = u
                            .targets
                            .iter()
                            .position(|(_, k, a)| k == "I" && *a == Action::Inventory)
                            .unwrap();
                        assert_eq!(u.tips.contains_key(&i), paused);
                        let _ = b.ctx.end_pass();
                    }
                }
            }
        }
        for click in [false, true] {
            b.load(g.clone());
            b.p.controls = Default::default();
            let before = b.p.game.expedition.clone();
            if click {
                let at = b
                    .paint(vec![])
                    .into_iter()
                    .find(|(_, _, a)| *a == Action::Inventory)
                    .unwrap()
                    .0
                    .center();
                b.click(at.x, at.y);
            } else {
                b.key("I");
            }
            assert_eq!(b.p.panel, Panel::Stores);
            b.key("Esc");
            assert_eq!(b.p.panel, Panel::World);
            assert_eq!(before, b.p.game.expedition);
        }
    }
}

#[test]
fn an_offscreen_glint_keeps_one_way_to_start_the_walk() {
    let mut b = Bench::new();
    for size in [[1280., 720.], [1440., 900.], [2560., 1020.], [3440., 1440.]] {
        for pond in [false, true] {
            for glint in [
                None,
                Some(pos2(-950., 200.)),
                Some(pos2(2200., 200.)),
                Some(pos2(512., -200.)),
                Some(pos2(512., 980.)),
                Some(pos2(690., 226.)),
            ] {
                for pad in [false, true] {
                    b.p.controls.pad = pad;
                    b.ctx.begin_pass(RawInput {
                        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size.into())),
                        focused: true,
                        ..Default::default()
                    });
                    let mut u = Pad::new(&b.p, &b.ctx, &b.resources);
                    u.waylight = glint;
                    if pond {
                        u.anchors.insert(None, pos2(580., 452.));
                    }
                    scene(&mut u, &b.p);
                    let mut keys = u.targets.iter().filter(|(_, k, _)| k == "E");
                    let (r, _, act) = keys
                        .next()
                        .expect("Walk command for both mouse and keyboard");
                    assert!(keys.next().is_none());
                    assert_eq!(*act, Action::WalkStair);
                    assert!(u.viewport.contains_rect(*r));
                    b.p.controls.shortcut = Some("E");
                    assert_eq!(
                        b.p.controls.direct(&Panel::World, false, false, &u.targets),
                        Some(Action::WalkStair)
                    );
                    b.p.controls.shortcut = None;
                    let fallback = glint.is_none_or(|p| !u.viewport.contains(p));
                    assert!(b.ctx.end_pass().shapes.iter().any(|s|matches!(&s.shape,egui::Shape::Text(t) if t.galley.text()==if fallback {"Find the glint"}else{"Follow the glint"})));
                }
            }
        }
    }
}

#[test]
fn escape_cancels_a_walk_without_opening_a_second_view() {
    let mut b = Bench::new();
    b.key("E");
    let mut keys = ButtonInput::default();
    keys.press(KeyCode::Escape);
    let at = b.p.walker.eye;
    walk_frame(&mut b.p, &Default::default(), &keys, Vec2::ZERO, 1. / 60.);
    b.paint(
        [true, false]
            .map(|pressed| Event::Key {
                key: Key::Escape,
                physical_key: Some(Key::Escape),
                pressed,
                repeat: false,
                modifiers: Default::default(),
            })
            .into(),
    );
    b.p.progress(0., b.p.game.time).unwrap();
    assert_eq!(b.p.panel, Panel::World);
    assert!(b.p.walker.path.is_empty() && !b.p.walker.stair);
    assert_eq!(b.p.walker.eye, at);
    b.key("Esc");
    assert_eq!(b.p.panel, Panel::Help);
    b.key("Esc");
    b.key("E");
    assert!(b.p.walker.stair);
    let mut pad = PadInput::new();
    pad.button(GamepadButton::East, 1.);
    pad.paint(&mut b);
    pad.button(GamepadButton::East, 0.);
    pad.paint(&mut b);
    b.p.progress(0., b.p.game.time).unwrap();
    assert_eq!(b.p.panel, Panel::World);
    assert!(b.p.walker.path.is_empty());
    b.key("E");
    keys.reset_all();
    keys.press(KeyCode::KeyW);
    walk_frame(&mut b.p, &Default::default(), &keys, Vec2::ZERO, 1. / 60.);
    assert!(b.p.walker.path.is_empty());
    b.load(at_fork(&b, Turn::Left, 1));
    b.key("Esc");
    assert!(b.p.game.paused);
}

#[test]
fn open_parries_describe_a_choice_and_update_on_commit() {
    let mut b = Bench::new();
    let nets = first_nets(&b.p.data, 43, false);
    assert_eq!(nets.len(), 3);
    for mut game in nets {
        let mut ticks = 0;
        for _ in 0..b.p.data.road.catch_time * HZ / 2 {
            let t = game.expedition.as_ref().unwrap();
            // A second parry can open before peak for a hit due after it.
            if t.parry_window()
                && t.can_catch()
                && t.attack_in <= t.weak_for - b.p.data.road.catch_time * HZ / 2
            {
                b.load(game.clone());
                let words = visible_words(&mut b);
                assert!(words.iter().any(|(_, s)| s.contains("Parry now")));
                assert!(words.iter().any(|(_, s)| s.contains("Odds per throw")));
                assert!(
                    words.iter().any(|(_, s)| s.contains("Without a parry")
                        && s.contains(t.enemy_move(&b.p.data).0))
                );
                assert!(!words.iter().any(|(_, s)| s.contains("No parry against")));
                b.p.game.apply(&b.p.data, Cmd::Parry).unwrap();
                let changed = visible_words(&mut b);
                assert!(
                    changed
                        .iter()
                        .any(|(_, s)| s.contains("Parry set")
                            && s.contains(t.enemy_move(&b.p.data).0))
                );
                assert!(!changed.iter().any(|(_, s)| s.contains("Without a parry")));
                ticks += 1;
            }
            game.advance(&b.p.data, 1).unwrap();
        }
        assert_eq!(ticks, PARRY_WINDOW);
    }
}

#[test]
fn active_parry_and_catch_clocks_never_show_zero_before_expiry() {
    let mut b = Bench::new();
    for g in first_nets(&b.p.data, 43, false) {
        for rate in [1, 2, 4] {
            let mut game = g.clone();
            let attack = game.expedition.as_ref().unwrap().attack_in;
            game.advance(&b.p.data, attack - PARRY_WINDOW).unwrap();
            for remaining in (1..=PARRY_WINDOW).rev() {
                let t = game.expedition.as_ref().unwrap();
                assert_eq!(t.attack_in, remaining);
                assert!(t.parry_window());
                b.load(game.clone());
                b.p.rate = rate;
                let words = visible_words(&mut b);
                let clock = words
                    .iter()
                    .find(|(_, s)| s.contains(" HP ") && s.contains(t.enemy_move(&b.p.data).0))
                    .unwrap();
                assert!(!clock.1.ends_with(" 0.0 s"), "{rate}×, {remaining} ticks");
                if remaining == 1 {
                    assert!(clock.1.ends_with(" 0.1 s"));
                    b.p.game.apply(&b.p.data, Cmd::Parry).unwrap();
                    assert!(
                        visible_words(&mut b)
                            .iter()
                            .any(|(_, s)| s.contains("Parry set"))
                    );
                    b.p.game.advance(&b.p.data, 1).unwrap();
                    let after = b.p.game.expedition.as_ref().unwrap();
                    assert!(!after.parried && after.turn == t.turn + 1);
                }
                game.advance(&b.p.data, 1).unwrap();
            }
            let closing = b.p.data.road.catch_time * HZ / 4 - 1;
            let ticks = game.expedition.as_ref().unwrap().weak_for - closing;
            game.advance(&b.p.data, ticks).unwrap();
            for left in (1..=closing).rev() {
                let t = game.expedition.as_ref().unwrap();
                assert!(t.can_catch());
                assert_eq!(t.weak_for, left);
                b.load(game.clone());
                b.p.rate = rate;
                let words = visible_words(&mut b);
                let clock = words
                    .iter()
                    .find(|(_, s)| s.contains("Last chance"))
                    .unwrap();
                assert!(!clock.1.ends_with(" 0.0s"));
                game.advance(&b.p.data, 1).unwrap();
            }
            assert!(!game.expedition.as_ref().unwrap().can_catch());
            b.load(game);
            assert!(
                !visible_words(&mut b)
                    .iter()
                    .any(|(_, s)| s.contains("Last chance"))
            );
        }
    }
}

/// Reach later openings by playing through real fights. Wait for peak, including
/// any incoming blows. Take fresh measurements one tick at a time, with no
/// knowledge of future capture rolls.
fn later_nets(c: &Data, mut g: Game, count: usize) -> Vec<Game> {
    g.apply(c, Cmd::Delve(false)).unwrap();
    let mut nets = Vec::new();
    for _ in 0..HZ * 600 {
        let Some(t) = &g.expedition else { break };
        if t.can_catch() && t.weak_for == c.road.catch_time * HZ {
            nets.push(g.clone());
            if nets.len() == count {
                break;
            }
        }
        if t.snare_peak(c) {
            g.apply(c, Cmd::Snare).unwrap();
        } else if t.weak_for == 0 && t.party.len() == 1 && t.seam_in() == Some(0) {
            g.apply(c, Cmd::Assist).unwrap();
        } else if t.weak_for == 0 && t.parry_window() {
            g.apply(c, Cmd::Parry).unwrap();
        } else {
            g.advance(c, 1).unwrap();
        }
    }
    nets
}

#[test]
fn floor_two_compares_live_and_paused_odds_with_real_peak_health() {
    let mut b = Bench::new();
    let nets = later_nets(&b.p.data, Game::new(&b.p.data, 43, 100), 5);
    assert_eq!(nets.len(), 5);
    for (g, key) in nets[3..].iter().zip(["thorn", "scoria"]) {
        let t = g.expedition.as_ref().unwrap();
        assert_eq!(t.depth(), 2);
        assert_eq!(t.foe_key(&b.p.data), key);
        let ticks = b.p.data.road.catch_time * HZ / 2;
        let mut waited = g.clone();
        for _ in 0..ticks {
            waited.advance(&b.p.data, 1).unwrap();
        }
        let peak = waited.expedition.as_ref().unwrap();
        assert!(peak.snare_peak(&b.p.data));
        for elapsed in [0, 12, ticks - 1] {
            let mut at = g.clone();
            at.advance(&b.p.data, elapsed).unwrap();
            let now = at.expedition.as_ref().unwrap();
            let lost = now.party[0].hp - peak.party[0].hp;
            if key == "thorn" && elapsed == 12 {
                assert_eq!((now.party[0].hp, now.party[0].guard, lost), (100, 0, 8));
            }
            for rate in [1, 2, 4] {
                for pad in [false, true] {
                    for paused in [false, true] {
                        b.load(at.clone());
                        b.p.rate = rate;
                        b.p.controls.pad = pad;
                        b.size = if pad { [1280., 720.] } else { [1440., 900.] };
                        if paused {
                            b.p.game.apply(&b.p.data, Cmd::Pause).unwrap();
                        }
                        let before = b.p.game.clone();
                        let words = visible_words(&mut b);
                        assert_eq!(before, b.p.game);
                        assert!(words.iter().any(|(_, s)| s.contains("Catch now   72%")
                            && s.contains("Wait for peak   90%")));
                        let line = words
                            .iter()
                            .find(|(_, s)| s.contains("Guard at peak"))
                            .unwrap();
                        assert!(
                            line.1
                                .contains(&format!("{} Guard at peak", peak.party[0].guard))
                        );
                        if lost > 0 {
                            assert!(line.1.contains(&format!("Lose {lost} HP")));
                        }
                        if now.turn == peak.turn {
                            let last_gold = now.weak_for - b.p.data.road.catch_time * HZ / 4;
                            if now.attack_in <= last_gold {
                                assert!(
                                    line.1.contains("during peak") || line.1.contains("into peak")
                                );
                                assert!(line.1.contains(now.enemy_move(&b.p.data).0));
                            } else {
                                assert!(line.1.contains("Peak ends before the next hit"));
                            }
                        }
                        if now.turn + 2 == peak.turn {
                            assert!(line.1.contains("First parry set"));
                        }
                    }
                }
            }
        }
        b.load(waited);
        for _ in 0..2 {
            assert!(
                !visible_words(&mut b)
                    .iter()
                    .any(|(_, s)| s.contains("Wait for peak"))
            );
            b.p.game.apply(&b.p.data, Cmd::Pause).unwrap();
        }
    }
}

#[test]
fn later_parties_keep_clocks_and_distinguish_support_sweeps_and_flash() {
    let mut b = Bench::new();
    let mut w = Walk::start(&b.p.data, 7);
    w.opening().unwrap();
    let nets = later_nets(&b.p.data, w.stops["party"].clone(), 8);
    assert_eq!(nets.len(), 8);
    for (index, expected) in [
        (5, "No net HP loss"),
        (6, "3 hurt   ·   81 HP lost in total"),
        (7, "You   −29 HP"),
    ] {
        let g = &nets[index];
        for size in [[1280., 720.], [1440., 900.], [2560., 1020.], [3440., 1440.]] {
            b.size = size;
            b.load(g.clone());
            let words = visible_words(&mut b);
            assert_eq!(*g, b.p.game);
            assert!(
                words
                    .iter()
                    .any(|(p, s)| (460.0..486.0).contains(&p.y) && s.contains(expected))
            );
            assert!(words.iter().any(|(p,s)| (460.0..486.0).contains(&p.y) && s.contains("Peak 90% per throw")));
            assert!(words.iter().any(|(_, s)| s.contains("Skip the throw")));
            for actor in &g.expedition.as_ref().unwrap().party {
                let name = b.p.data.name(actor.actor);
                assert!(words.iter().any(|(p, s)| p.y > 490. && s == name));
            }
        }
    }
    b.load(nets[6].clone());
    let party = &mut b.p.game.expedition.as_mut().unwrap().party;
    party[0].hp = 0;
    party[1].hp = 1;
    assert!(
        visible_words(&mut b)
            .iter()
            .any(|(_, s)| s.contains("1 newly down"))
    );
    b.load(nets[6].clone());
    // Exercise Flash at the sweep irrespective of the route's loadout.
    b.p.game.expedition.as_mut().unwrap().flash = true;
    assert!(
        b.paint(vec![])
            .iter()
            .any(|(_, _, a)| *a == Action::Do(Cmd::Flash))
    );
    b.p.game.apply(&b.p.data, Cmd::Flash).unwrap();
    let words = visible_words(&mut b);
    assert!(words.iter().any(|(_, s)| s.contains("Flash primed")));
    assert!(
        words
            .iter()
            .any(|(_, s)| s.contains("Flash stops") && s.contains("No net HP loss"))
    );
}

#[test]
fn a_returning_solo_catch_waits_for_a_fresh_throw_after_pause() {
    let mut b = Bench::new();
    let c = &b.p.data;
    let mut start = Game::new(c, 43, 100);
    for cmd in [Cmd::Delve(false), Cmd::Retreat, Cmd::Dismiss] {
        start.apply(c, cmd).unwrap();
    }
    let g = later_nets(c, start, 1).remove(0);
    assert_eq!(g.trips, 2);
    let mut caught = g.clone();
    caught.apply(c, Cmd::Snare).unwrap();
    b.load(g.clone());
    b.key("Space");
    let before = b.p.game.clone();
    let words = visible_words(&mut b);
    assert!(words.iter().any(|(_, s)| s.contains("Wait for peak")));
    assert!(!words.iter().any(|(p, s)| p.y < 126.0 && s == "C"));
    let targets = b.paint(
        [true, false]
            .map(|pressed| Event::Key {
                key: Key::C,
                physical_key: Some(Key::C),
                pressed,
                repeat: false,
                modifiers: Default::default(),
            })
            .into(),
    );
    assert!(!targets.iter().any(|(_, _, a)| *a == Action::Do(Cmd::Snare)));
    assert!(b.p.pending.is_none());
    assert_eq!(b.p.game, before);
    b.key("Space");
    assert_eq!(b.p.game, g);
    b.key("C");
    assert_eq!(b.p.game, caught);
    b.load(g);
    let mut pad = PadInput::new();
    b.p.game.apply(&b.p.data, Cmd::Pause).unwrap();
    pad.button(GamepadButton::West, 1.);
    pad.paint(&mut b);
    assert!(b.p.pending.is_none());
    b.p.game.apply(&b.p.data, Cmd::Pause).unwrap();
    pad.paint(&mut b);
    assert!(b.p.pending.is_none());
    pad.button(GamepadButton::West, 0.);
    pad.paint(&mut b);
    pad.button(GamepadButton::West, 1.);
    pad.paint(&mut b);
    assert_eq!(b.p.pending, Some(Action::Do(Cmd::Snare)));
    b.p.progress(0., b.p.game.time).unwrap();
    assert_eq!(b.p.game, caught);
}

#[test]
fn safe_return_keeps_both_lines_over_a_stable_field() {
    let mut b = Bench::new();
    b.p.game.apply(&b.p.data, Cmd::Delve(false)).unwrap();
    for _ in 0..HZ * 90 {
        if b.p.game.expedition.as_ref().unwrap().wins > 0 {
            break;
        }
        b.p.game.advance(&b.p.data, 1).unwrap();
    }
    b.p.game.apply(&b.p.data, Cmd::Retreat).unwrap();
    assert_eq!(b.p.game.receipts[0].wins, 1);
    let mut protected = 0;
    let mut lines = 0;
    for (reason, title) in [
        (Reason::Retreat, "Safe retreat"),
        (Reason::Passage, "Passage complete"),
    ] {
        b.p.game.receipts[0].reason = reason;
        for [w, h] in [[1280., 720.], [1440., 900.], [2560., 1020.], [3440., 1440.]] {
            let view = Rect::from_min_size(Pos2::ZERO, [w, h].into());
            for age in [0., 0.04, 0.08, 0.18, 0.75] {
                b.ctx.begin_pass(RawInput {
                    screen_rect: Some(view),
                    ..Default::default()
                });
                let mut u = Pad::new(&b.p, &b.ctx, &b.resources);
                let opacity = u.painter.opacity();
                ending::draw(&mut u, &b.p, age);
                assert_eq!(u.painter.opacity(), opacity);
                let mut dark = Vec::new();
                let mut seen = [false; 2];
                for item in b.ctx.end_pass().shapes {
                    match item.shape {
                        egui::Shape::Mesh(m)
                            if m.vertices.iter().all(|v| {
                                let c = v.color;
                                c.a() >= 210 && c.r().max(c.g()).max(c.b()) < 40
                            }) =>
                        {
                            dark.push(m.calc_bounds())
                        }
                        egui::Shape::Text(t) => {
                            let name = t.galley.text();
                            let i = if name.eq_ignore_ascii_case(title) {
                                0
                            } else if name.contains("Lantern Wood") && name.contains("1 fight won")
                            {
                                1
                            } else {
                                continue;
                            };
                            if seen[i] {
                                continue;
                            }
                            seen[i] = true;
                            let r = Rect::from_min_size(t.pos, t.galley.size());
                            assert!(view.contains_rect(r));
                            lines += 1;
                            if dark.iter().any(|p| p.contains_rect(r.expand(3. * u.scale))) {
                                protected += 1;
                            }
                        }
                        _ => {}
                    }
                }
            }
        }
    }
    assert_eq!((lines, protected), (80, 80));
}

fn fourth_trip(c: &Data, seed: u64) -> Game {
    use Cmd::*;
    use Person::{Nella, Venn};
    fn return_after(w: &mut Walk, wins: u32) {
        w.act(Cmd::Delve(false)).unwrap();
        for _ in 0..HZ * 180 {
            if w.game.expedition.as_ref().unwrap().wins == wins {
                w.act(Cmd::Retreat).unwrap();
                w.act(Cmd::Dismiss).unwrap();
                return;
            }
            w.ticks(1).unwrap();
        }
        panic!("No return after {wins} wins");
    }
    let mut w = Walk::start(c, seed);
    return_after(&mut w, 3);
    w.act(Build(Project::Home)).unwrap();
    return_after(&mut w, 1);
    w.talk(Nella, c.rules.threshold).unwrap();
    w.act(Recruit(Nella)).unwrap();
    w.talk(Venn, c.rules.threshold).unwrap();
    w.act(Listen(Venn)).unwrap();
    return_after(&mut w, 3);
    w.act(Focus(Venn)).unwrap();
    w.act(Recruit(Venn)).unwrap();
    w.game
}

#[test]
fn dew_skimmers_warn_only_when_every_attack_will_finish_them() {
    let mut b = Bench::new();
    b.size = [1440., 900.];
    let mut g = fourth_trip(&b.p.data, 43);
    g.apply(&b.p.data, Cmd::Delve(false)).unwrap();
    let mut checks = 0;
    let mut warned = 0;
    for _ in 0..HZ * 90 {
        let t = g.expedition.as_ref().unwrap();
        if t.wins >= 3 {
            break;
        }
        if t.phase == Phase::Fight && t.foe_key(&b.p.data) == "skimmer" {
            assert!(!t.can_catch());
            if checks == 0 {
                // A wounded foe can be spared while the others fall.
                let mut wounded = t.clone();
                let hp = wounded.opponents.last_mut().unwrap();
                wounded.foe_hp -= *hp - 1;
                *hp = 1;
                assert!(!wounded.too_frail_to_catch(&b.p.data));
            }
            for paused in [false, true] {
                b.load(g.clone());
                if paused {
                    b.p.game.apply(&b.p.data, Cmd::Pause).unwrap();
                }
                for pad in [false, true] {
                    b.p.controls.pad = pad;
                    let words = visible_words(&mut b);
                    checks += 1;
                    if words
                        .iter()
                        .any(|(_, w)| w.contains("No catch") && w.contains("lethal"))
                        && !words
                            .iter()
                            .any(|(_, w)| w.contains("Weaken the last") || w.contains("Catch at "))
                    {
                        warned += 1;
                    }
                }
            }
        }
        g.advance(&b.p.data, 1).unwrap();
    }
    assert_eq!((checks, warned), (868, 868));
}

#[test]
fn six_foes_and_assist_can_still_leave_a_catch() {
    use Person::{Hero, Nella, Venn};
    let mut b = Bench::new();
    for (seed, foe) in [(89, "rime"), (43, "crown"), (106, "skimmer")] {
        let c = &b.p.data;
        let mut g = fourth_trip(c, seed);
        if foe == "crown" {
            for (i, who) in [Venn, Nella, Hero].into_iter().enumerate() {
                g.apply(c, Cmd::Place(who, i as u8)).unwrap();
            }
        }
        g.apply(c, Cmd::Delve(false)).unwrap();
        let mut thrown = false;
        for _ in 0..HZ * 160 {
            let t = g.expedition.as_ref().unwrap();
            if t.phase == Phase::Fight && t.foe_key(&b.p.data) == foe {
                if foe == "crown" && t.tick == 6469 {
                    b.load(g.clone());
                    assert!(
                        !visible_words(&mut b)
                            .iter()
                            .any(|(_, w)| w.contains("No catch"))
                    );
                    g.apply(&b.p.data, Cmd::Assist).unwrap();
                } else if t.can_catch() {
                    assert_eq!(t.approach().bodies(), if seed == 106 { 1 } else { 6 });
                    b.load(g.clone());
                    assert!(
                        visible_words(&mut b)
                            .iter()
                            .any(|(_, w)| w.contains("Catch open"))
                    );
                    g.apply(&b.p.data, Cmd::Snare).unwrap();
                    thrown = true;
                    break;
                }
            }
            g.advance(&b.p.data, 1).unwrap();
        }
        assert!(thrown, "Expected an opening against {foe} on seed {seed}");
    }
}

/// A sweep four ticks after peak starts is still inside the 90% window.
/// Change only the attack clock, HP and defense in an existing Vesper opening.
#[test]
fn peak_overlap_warns_before_gold_through_the_hit_and_reacts_to_defense() {
    let mut b = Bench::new();
    let mut w = Walk::start(&b.p.data, 7);
    w.opening().unwrap();
    let mut g = later_nets(&b.p.data, w.stops["party"].clone(), 7)
        .pop()
        .unwrap();
    let t = g.expedition.as_mut().unwrap();
    assert_eq!(t.enemy_move(&b.p.data).0, "Guard sweep");
    let first = t.weak_for / 2;
    let last = t.weak_for - t.weak_for / 4;
    t.attack_in = first + 4;
    for f in &mut t.party {
        f.hp = if f.actor == Person::Nella { 21 } else { 36 };
        f.mp = 0;
        f.armor = 0;
    }
    for dt in [0, first - 1, first, first + 3, first + 4, last] {
        let mut at = g.clone();
        at.advance(&b.p.data, dt).unwrap();
        for rate in [1, 2, 4] {
            for pad in [false, true] {
                for paused in [false, true] {
                    b.load(at.clone());
                    b.size = if pad { [1280., 720.] } else { [1440., 900.] };
                    b.p.controls.pad = pad;
                    b.p.rate = rate;
                    if paused {
                        b.p.game.apply(&b.p.data, Cmd::Pause).unwrap();
                    }
                    let before = b.p.game.clone();
                    let words = visible_words(&mut b);
                    assert_eq!(before, b.p.game);
                    let risk = words
                        .iter()
                        .find(|(p, s)| (460.0..486.0).contains(&p.y) && s.contains("Guard sweep"));
                    if dt >= first + 4 {
                        assert!(risk.is_none());
                        continue;
                    }
                    let risk = &risk.unwrap().1;
                    assert!(
                        risk.contains("Without a parry") && risk.contains("Nella down"),
                        "{risk}"
                    );
                    if dt < first {
                        assert!(risk.contains("<0.1s into peak"));
                        assert!(words.iter().any(
                            |(_, s)| s.contains("Now 72%") && s.contains("Peak 90% per throw")
                        ));
                    } else {
                        assert!(risk.contains("during peak"));
                        assert!(
                            words
                                .iter()
                                .any(|(_, s)| s.contains("Peak now   90% per throw"))
                        );
                    }
                    assert!(words.iter().any(|(_, s)| s.contains("Skip the throw")));
                }
            }
        }
    }
    for cmd in [Cmd::Parry, Cmd::Flash] {
        let mut at = g.clone();
        at.advance(&b.p.data, first).unwrap();
        at.expedition.as_mut().unwrap().flash = true;
        at.apply(&b.p.data, cmd.clone()).unwrap();
        b.load(at.clone());
        let words = visible_words(&mut b);
        let risk = &words
            .iter()
            .find(|(p, s)| (460.0..486.0).contains(&p.y) && s.contains("Guard sweep"))
            .unwrap()
            .1;
        assert!(!risk.contains("Nella down"));
        at.advance(&b.p.data, 4).unwrap();
        let after = at.expedition.as_ref().unwrap();
        let hp = after
            .party
            .iter()
            .find(|f| f.actor == Person::Nella)
            .unwrap()
            .hp;
        if cmd == Cmd::Parry {
            assert!(risk.contains("Parry set") && risk.contains("42 HP lost in total"));
            assert_eq!(hp, 7);
        } else {
            assert!(risk.contains("Flash stops"));
            assert_eq!(hp, 21);
        }
    }
    for (tick, phrase) in [
        (first, "by peak start"),
        (last, "during peak"),
        (last + 1, "Peak ends before"),
    ] {
        let mut control = g.clone();
        control.expedition.as_mut().unwrap().attack_in = tick;
        b.load(control);
        let words = visible_words(&mut b);
        assert!(
            words.iter().any(|(_, s)| s.contains(phrase)),
            "{tick}: {words:?}"
        );
    }
}

#[test]
fn peak_start_balance_counts_mend_only_if_already_cast() {
    let mut b = Bench::new();
    let mut w = Walk::start(&b.p.data, 7);
    w.opening().unwrap();
    let mut g = later_nets(&b.p.data, w.stops["party"].clone(), 7)
        .pop()
        .unwrap();
    let t = g.expedition.as_mut().unwrap();
    let first = t.weak_for / 2;
    t.forest[t.step].foe = "marrow".into();
    t.turn = 0;
    t.attack_in = 40;
    t.party.sort_by_key(|f| f.actor == Person::Venn);
    for f in &mut t.party {
        f.hp = if f.actor == Person::Venn {
            88
        } else {
            f.max_hp
        };
        f.armor = 0;
        f.guard = 0;
        f.magic = 10;
        f.mp = if f.actor == Person::Nella { 3 } else { 0 };
    }
    assert_eq!(t.next_target(&b.p.data), Some(Person::Venn));
    for (heal, loss) in [(first - 1, 10), (first, 10), (first + 1, 19)] {
        let mut at = g.clone();
        at.expedition
            .as_mut()
            .unwrap()
            .party
            .iter_mut()
            .find(|f| f.actor == Person::Nella)
            .unwrap()
            .special_in = heal;
        b.load(at.clone());
        let words = visible_words(&mut b);
        assert!(
            words.iter().any(|(_, s)| s.contains("Rib hook")
                && s.contains(&format!("Venn   −{loss} HP"))
                && s.contains("0 Guard at peak start")),
            "{heal}: {words:?}"
        );
        for dt in 1..=first + 1 {
            at.advance(&b.p.data, 1).unwrap();
            let now = at.expedition.as_ref().unwrap();
            if dt == first || dt == first + 1 {
                assert!(now.snare_peak(&b.p.data));
                assert_eq!(
                    now.party.last().unwrap().hp,
                    if dt == first { 88 - loss } else { 78 }
                );
            }
        }
    }
}

#[test]
fn paused_approach_keeps_enemy_advice_for_contact_even_after_a_turn() {
    let mut b = Bench::new();
    let mut seen = 0;
    for seed in [7, 43, 91] {
        for turn in [
            None,
            Some(Turn::Left),
            Some(Turn::Straight),
            Some(Turn::Right),
        ] {
            let mut g = Game::new(&b.p.data, seed, 100);
            g.apply(&b.p.data, Cmd::Delve(false)).unwrap();
            if let Some(way) = turn {
                g.apply(&b.p.data, Cmd::Steer(way)).unwrap();
            }
            let mut samples = 0;
            let mut gathered = false;
            for _ in 0..HZ * 30 {
                let t = g.expedition.as_ref().unwrap();
                let combat = t.phase == Phase::Fight;
                let sample = match t.phase {
                    Phase::Trail { remaining: 1 } => true,
                    Phase::Trail { .. }
                        if t.fork_left().is_none() && samples < 12 && t.tick.is_multiple_of(12) =>
                    {
                        samples += 1;
                        true
                    }
                    Phase::Forage { .. } if !gathered => {
                        gathered = true;
                        true
                    }
                    _ => combat,
                };
                if sample {
                    let hint = t.enemy(&b.p.data).hint.clone();
                    assert!(!hint.is_empty());
                    for size in [[1280., 720.], [1440., 900.], [2560., 1020.], [3440., 1440.]] {
                        for pad in [false, true] {
                            b.load(g.clone());
                            b.size = size;
                            b.p.controls.pad = pad;
                            b.p.game.apply(&b.p.data, Cmd::Pause).unwrap();
                            let held = b.p.game.clone();
                            let words = visible_words(&mut b);
                            assert_eq!(b.p.game, held);
                            assert!(words.iter().any(|(_, s)| s == "Expedition paused"));
                            assert_eq!(words.iter().any(|(_, s)| s == &hint), combat);
                            if matches!(t.phase, Phase::Forage { .. }) {
                                assert!(words.iter().any(|(_, s)| s.contains("Gathering resumes")));
                            } else if !combat {
                                assert!(
                                    words.iter().any(|(_, s)| s.contains("keep walking")
                                        || s.contains("the branch"))
                                );
                                seen += 1;
                            }
                            b.p.game.apply(&b.p.data, Cmd::Pause).unwrap();
                            assert_eq!(b.p.game, g);
                        }
                    }
                }
                if combat {
                    break;
                }
                g.advance(&b.p.data, 1).unwrap();
            }
            assert_eq!(samples, 12);
            assert!(gathered);
            assert_eq!(g.expedition.as_ref().unwrap().phase, Phase::Fight);
        }
    }
    assert_eq!(seen, 1248);
}

#[test]
fn strike_advice_distinguishes_the_auto_opening_and_the_risk_of_a_skip() {
    let mut b = Bench::new();
    let mut seen = std::collections::BTreeSet::new();
    for seed in [43, 2] {
        let mut g = Game::new(&b.p.data, seed, 100);
        g.apply(&b.p.data, Cmd::Delve(false)).unwrap();
        let mut wins = 0;
        for _ in 0..180 * HZ {
            let t = g.expedition.as_ref().unwrap();
            if t.wins == 3 {
                break;
            }
            if t.phase == Phase::Fight && t.wins == wins {
                wins += 1;
                let foe = t.foe_key(&b.p.data).to_owned();
                let expected = match foe.as_str() {
                    "burr" => "Auto needs 3 hits. A Strike cuts that to 2.",
                    "snail" => "Auto needs 4 hits. A Strike cuts that to 3.",
                    "hopper" => "Auto needs 3 hits. A Strike can cut that to 2.",
                    "skimmer" => "A timed Strike could finish this foe first.",
                    _ => {
                        g.advance(&b.p.data, 1).unwrap();
                        continue;
                    }
                };
                seen.insert(foe.clone());
                for rate in [1, 2, 4] {
                    for pad in [false, true] {
                        for paused in [false, true] {
                            b.size = if pad { [1280., 720.] } else { [1440., 900.] };
                            b.load(g.clone());
                            b.p.controls.pad = pad;
                            b.p.rate = rate;
                            if paused {
                                b.p.game.apply(&b.p.data, Cmd::Pause).unwrap();
                            }
                            let before = b.p.game.clone();
                            let words = visible_words(&mut b);
                            assert_eq!(b.p.game, before);
                            assert!(
                                words.iter().any(|(_, s)| s.contains(expected)),
                                "{foe} {:?}",
                                g.strike_outlook(&b.p.data)
                            );
                            assert!(
                                words
                                    .iter()
                                    .any(|(_, s)| s.contains("Parry as the rings meet"))
                            );
                        }
                    }
                }
                let mut assisted = g.clone();
                let n = t.seam_in().unwrap();
                assisted.advance(&b.p.data, n).unwrap();
                assert_eq!(assisted.expedition.as_ref().unwrap().seam_in(), Some(0));
                assisted.apply(&b.p.data, Cmd::Assist).unwrap();
                assert!(assisted.strike_outlook(&b.p.data).is_none());
                let mut other = g.clone();
                other.expedition.as_mut().unwrap().party[0].drake_edge = true;
                assert!(other.strike_outlook(&b.p.data).is_none());
                let mut waited = g.clone();
                while !waited.expedition.as_ref().unwrap().can_catch() {
                    waited.advance(&b.p.data, 1).unwrap();
                    let same = waited.expedition.as_ref().unwrap();
                    assert_eq!(same.phase, Phase::Fight);
                    assert!(same.tick - t.tick < 20 * HZ);
                }
                assert!(waited.strike_outlook(&b.p.data).is_none());
                b.load(waited);
                assert!(
                    visible_words(&mut b)
                        .iter()
                        .any(|(_, s)| s.contains("Wait for peak"))
                );
            }
            g.advance(&b.p.data, 1).unwrap();
        }
        assert_eq!(g.expedition.as_ref().unwrap().wins, 3);
    }
    assert_eq!(seen.len(), 4);
}

#[test]
fn rescue_objective_yields_to_pause_and_returns_with_play() {
    let mut b = Bench::new();
    let c = Data::bundled().unwrap();
    let mut checks = 0;
    for seed in [7, 43, 91] {
        let mut w = Walk::start(&c, seed);
        w.opening().unwrap();
        for turn in Turn::ALL {
            let mut g = w.stops["empty-house"].clone();
            g.apply(&c, Cmd::Delve(false)).unwrap();
            g.apply(&c, Cmd::Steer(turn)).unwrap();
            let mut samples = 0;
            for _ in 0..30 * HZ {
                g.advance(&c, 1).unwrap();
                let t = g.expedition.as_ref().unwrap();
                let combat = t.phase == Phase::Fight;
                if !combat && !(t.tick.is_multiple_of(10) && samples < 14) {
                    continue;
                }
                samples += 1;
                let hint = &t.enemy(&c).hint;
                for size in [[1280., 720.], [1440., 900.], [2560., 1020.], [3440., 1440.]] {
                    for pad in [false, true] {
                        b.size = size;
                        b.load(g.clone());
                        b.p.controls.pad = pad;
                        let objective =
                            |s: &str| s.contains("Clear the path to get them home safely.");
                        assert!(visible_words(&mut b).iter().any(|(_, s)| objective(s)));
                        b.p.game.apply(&c, Cmd::Pause).unwrap();
                        let words = visible_words(&mut b);
                        assert!(words.iter().any(|(_, s)| s == "Expedition paused"));
                        assert_eq!(words.iter().any(|(_, s)| s == hint), combat);
                        assert!(
                            !words
                                .iter()
                                .any(|(_, s)| objective(s)
                                    || s.eq_ignore_ascii_case("Two travellers"))
                        );
                        if !pad && size[0] == 1440. && (combat || t.tick == HZ) {
                            for (key, panel) in [("M", Panel::Chart), ("F1", Panel::Help)] {
                                b.key(key);
                                assert_eq!(b.p.panel, panel);
                                b.key("Escape");
                                assert_eq!(b.p.panel, Panel::World);
                                assert!(b.p.game.paused);
                            }
                        }
                        b.p.game.apply(&c, Cmd::Pause).unwrap();
                        assert!(visible_words(&mut b).iter().any(|(_, s)| objective(s)));
                        assert_eq!(b.p.game, g);
                        checks += 1;
                    }
                }
                if combat {
                    break;
                }
            }
            assert_eq!(samples, 15);
        }
    }
    assert_eq!(checks, 1080);
}

#[test]
fn echo_appears_on_each_primed_weapon_clock_and_yields_to_the_hold() {
    let mut b = Bench::new();
    let c = Data::bundled().unwrap();
    let mut w = Walk::start(&c, 7);
    w.opening().unwrap();
    b.load(w.stops["party"].clone());
    crate::proof::select(&mut b.p, "echo-ready");
    let mut g = b.p.game.clone();
    assert!(g.expedition.as_ref().unwrap().pack.contains_key("coil"));
    let mut rows = 0;
    let mut primed = 0;
    let mut held = 0;
    let mut check = |g: &Game| {
        let t = g.expedition.as_ref().unwrap();
        for size in [[1280., 720.], [1440., 900.], [2560., 1020.], [3440., 1440.]] {
            for pad in [false, true] {
                b.size = size;
                b.load(g.clone());
                b.p.controls.pad = pad;
                let view = Rect::from_min_size(Pos2::ZERO, size.into());
                b.ctx.begin_pass(RawInput {
                    screen_rect: Some(view),
                    ..Default::default()
                });
                let mut u = Pad::new(&b.p, &b.ctx, &b.resources);
                scene(&mut u, &b.p);
                let shapes = b.ctx.end_pass().shapes;
                let mut count = 0;
                for (i, f) in t.party.iter().enumerate() {
                    let hits = t.skirmish.party.get(&f.actor).map_or(0, |r| r.hits);
                    let ready = (t.pack.contains_key("coil") || f.drake_edge)
                        && (hits + 1).is_multiple_of(3);
                    assert_eq!(t.echo_ready(f), ready);
                    let show = ready && t.phase == Phase::Fight && t.weak_for == 0 && f.hp > 0;
                    let attack = f.normal_name(&c);
                    let expected = if show {
                        format!("{attack} · Echo")
                    } else {
                        attack.to_owned()
                    };
                    let x = u.left() + 242. * i as f32;
                    let label = u.p(x + 25., 541.);
                    let mut have_label = false;
                    let mut have_timer = false;
                    for item in &shapes {
                        let egui::Shape::Text(text) = &item.shape else {
                            continue;
                        };
                        let r = Rect::from_min_size(text.pos, text.galley.size());
                        if (r.center().y - label.y).abs() > 2. * u.scale {
                            continue;
                        }
                        if (r.left() - label.x).abs() < u.scale {
                            assert_eq!(text.galley.text(), expected);
                            assert!(r.right() < u.p(x + 176., 541.).x && view.contains_rect(r));
                            assert!(
                                text.galley.job.sections[0].format.font_id.size >= 13. * u.scale
                            );
                            have_label = true;
                        }
                        if (r.right() - u.p(x + 225., 541.).x).abs() < u.scale {
                            assert!(r.left() >= u.p(x + 176., 541.).x);
                            have_timer = true;
                        }
                    }
                    assert!(have_label && have_timer, "missing clock for {expected}");
                    rows += 1;
                    primed += usize::from(show);
                    held += usize::from(ready && t.weak_for > 0);
                    count += usize::from(show);
                }
                let active=shapes.iter().filter(|item|matches!(&item.shape,egui::Shape::Text(v) if v.galley.text().ends_with(" · Echo"))).count();
                assert_eq!(active, 2 * count); // glyphs and shadows
            }
        }
    };
    // Isolate the trip bonus, personal equipment, downed allies and holds.
    let mut branch = g.clone();
    let t = branch.expedition.as_mut().unwrap();
    t.pack.remove("coil");
    for f in &mut t.party {
        t.skirmish.party.entry(f.actor).or_default().hits = 2;
    }
    for equipped in [None, Some(0), Some(1), Some(2)] {
        for (i, f) in branch
            .expedition
            .as_mut()
            .unwrap()
            .party
            .iter_mut()
            .enumerate()
        {
            f.drake_edge = equipped == Some(i);
        }
        check(&branch);
    }
    branch.expedition.as_mut().unwrap().party[2].hp = 0;
    check(&branch);
    branch = g.clone();
    branch.expedition.as_mut().unwrap().weak_for = HZ;
    check(&branch);
    // Compare the actual, untouched next clocks until this encounter settles.
    for _ in 0..HZ * 15 {
        let t = g.expedition.as_ref().unwrap();
        check(&g);
        if t.phase != Phase::Fight {
            break;
        }
        g.advance(&c, 2).unwrap();
    }
    assert!(rows > 1000 && primed > 100 && held > 0);
    assert_ne!(g.expedition.as_ref().unwrap().phase, Phase::Fight);
}

#[test]
fn first_companion_bag_clears_the_pause_title_and_keeps_its_return() {
    let mut b = Bench::new();
    let c = Data::bundled().unwrap();
    let mut w = Walk::start(&c, 43);
    w.opening().unwrap();
    let mut samples = Vec::new();
    for key in ["left-behind", "heard-venn", "party"] {
        let mut g = w.stops[key].clone();
        g.apply(&c, Cmd::Delve(false)).unwrap();
        g.apply(&c, Cmd::Steer(Turn::Straight)).unwrap();
        for _ in 0..18 * HZ {
            g.advance(&c, 1).unwrap();
            let t = g.expedition.as_ref().unwrap();
            if t.tick.is_multiple_of(30)
                && matches!(t.phase, Phase::Trail { .. } | Phase::Fight)
                && t.fork_left().is_none()
            {
                let mut paused = g.clone();
                paused.apply(&c, Cmd::Pause).unwrap();
                samples.push(paused);
            }
            if t.wins >= 1 {
                break;
            }
        }
    }
    // Same walk with Venn first, reached without editing progress or party.
    let mut venn = Walk::start(&c, 43);
    venn.game = w.stops["lantern"].clone();
    venn.talk(Person::Venn, c.rules.threshold).unwrap();
    venn.series([
        Cmd::Recruit(Person::Venn),
        Cmd::Delve(false),
        Cmd::Steer(Turn::Right),
    ])
    .unwrap();
    for _ in 0..32 {
        venn.ticks(24).unwrap();
        let t = venn.game.expedition.as_ref().unwrap();
        if matches!(t.phase, Phase::Trail { .. } | Phase::Fight) && t.fork_left().is_none() {
            let mut paused = venn.game.clone();
            paused.apply(&c, Cmd::Pause).unwrap();
            samples.push(paused);
        }
    }
    b.load(w.stops["meadow"].clone());
    crate::proof::select(&mut b.p, "sweep-pause");
    let sweep = b.p.game.clone();
    samples.push(sweep.clone());
    let mut cases = 0;
    for g in &samples {
        for size in [
            [1024., 640.],
            [1280., 720.],
            [1440., 900.],
            [1600., 1200.],
            [2560., 1020.],
            [3440., 1440.],
        ] {
            for pad in [false, true] {
                b.load(g.clone());
                b.size = size;
                b.p.controls.pad = pad;
                b.ctx.begin_pass(RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size.into())),
                    ..Default::default()
                });
                let mut u = Pad::new(&b.p, &b.ctx, &b.resources);
                scene(&mut u, &b.p);
                let bag = u
                    .targets
                    .iter()
                    .find(|(_, _, a)| *a == Action::Inventory)
                    .unwrap()
                    .0;
                let mut title = false;
                for item in b.ctx.end_pass().shapes {
                    if let egui::Shape::Text(txt) = item.shape
                        && txt.galley.text() == "Expedition paused"
                    {
                        assert!(txt.pos.y >= u.area(bag).bottom() + 3. * u.scale);
                        assert!(txt.galley.job.sections[0].format.font_id.size >= 34. * u.scale);
                        title = true;
                    }
                }
                assert!(title);
                cases += 1;
            }
        }
    }
    assert!(cases > 1000, "{cases} pause checks");
    for pad in [false, true] {
        b.load(sweep.clone());
        b.p.controls.pad = pad;
        let warning = "42 HP lost in total";
        assert!(
            visible_words(&mut b)
                .iter()
                .any(|(_, w)| w.contains(warning))
        );
        if pad {
            pad_click(&mut b, Action::Inventory)
        } else {
            b.key("I")
        }
        assert_eq!(b.p.panel, Panel::Stores);
        if pad {
            tap_pad(&mut b, "Esc")
        } else {
            b.key("Esc")
        }
        assert_eq!(b.p.panel, Panel::World);
        assert_eq!(b.p.game, sweep);
        b.p.game.apply(&c, Cmd::Pause).unwrap();
        b.p.game.advance(&c, 108).unwrap();
        let t = b.p.game.expedition.as_ref().unwrap();
        assert!(t.snare_peak(&c));
        assert_eq!((t.party[0].hp, t.party[1].hp), (33, 8));
    }
}

fn rescue_route(c: &Data) -> Game {
    let mut w = Walk::start(c, 43);
    w.opening().unwrap();
    let mut g = w.stops["empty-house"].clone();
    g.apply(c, Cmd::Delve(false)).unwrap();
    assert!(g.rescue_due);
    g
}

#[test]
fn travel_focus_keeps_the_bag_explicit_and_the_route_clear() {
    let mut b = Bench::new();
    b.size = [1440., 900.];
    let base = rescue_route(&b.p.data);
    b.load(base.clone());
    b.key("1");
    // The first disappearing choice and the next Bag have the same ordinal.
    let enter = || {
        [true, false]
            .map(|pressed| Event::Key {
                key: Key::Enter,
                physical_key: Some(Key::Enter),
                pressed,
                repeat: false,
                modifiers: Default::default(),
            })
            .into()
    };
    b.paint(enter());
    assert_ne!(b.p.pending, Some(Action::Inventory));
    assert_eq!(focused(&mut b), None);
    b.load(base.clone());
    b.key("2");
    b.p.game.advance(&b.p.data, 249).unwrap();
    b.key("E");
    b.paint(enter());
    assert!(b.p.pending.is_none());
    assert_eq!(focused(&mut b), None);
    let tab = || {
        [true, false]
            .map(|pressed| Event::Key {
                key: Key::Tab,
                physical_key: Some(Key::Tab),
                pressed,
                repeat: false,
                modifiers: Default::default(),
            })
            .into()
    };
    for _ in 0..16 {
        b.paint(tab());
        if focused(&mut b) == Some(Action::Inventory) {
            break;
        }
    }
    assert_eq!(focused(&mut b), Some(Action::Inventory));
    let old = b.p.hotkey;
    b.p.game.advance(&b.p.data, 30).unwrap();
    assert_eq!(focused(&mut b), Some(Action::Inventory));
    assert_ne!(old, b.p.hotkey);
    b.key("Enter");
    assert_eq!(b.p.panel, Panel::Stores);
    b.key("Esc");
    assert_eq!(focused(&mut b), Some(Action::Inventory));
    b.p.controls.pad = true;
    b.paint(vec![]);
    b.p.controls.mouse_mode();
    assert_eq!(focused(&mut b), None);
    for tick in [40, 190, 249, 279, 309, 428, 500] {
        let mut g = base.clone();
        g.apply(&b.p.data, Cmd::Steer(Turn::Straight)).unwrap();
        g.advance(&b.p.data, tick).unwrap();
        for mode in 0..3 {
            b.p.controls = Default::default();
            b.load(g.clone());
            b.p.controls.pad = mode == 2;
            for paused in [false, true] {
                if paused {
                    b.p.game.apply(&b.p.data, Cmd::Pause).unwrap();
                }
                b.ctx.begin_pass(RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, b.size.into())),
                    focused: true,
                    ..Default::default()
                });
                let mut u = Pad::new(&b.p, &b.ctx, &b.resources);
                scene(&mut u, &b.p);
                let i = u
                    .targets
                    .iter()
                    .position(|(_, k, a)| k == "I" && *a == Action::Inventory)
                    .unwrap();
                assert_eq!(u.tips.contains_key(&i), paused);
                if paused {
                    assert!(u.tips[&i].1.contains("while the Bag is open"));
                    let band = u.help_band.unwrap();
                    assert!(u.viewport.contains_rect(band));
                    assert!(u.targets.iter().all(|(r, _, _)| !band.intersects(*r)));
                    assert!(band.left() > u.left() + 445.);
                    assert!(band.bottom() < 435.);
                }
                let at = u.targets[i].0.center();
                let _ = b.ctx.end_pass();
                let snapshot = b.p.game.expedition.clone();
                match mode {
                    0 => b.key("I"),
                    1 => b.click(at.x, at.y),
                    _ => pad_click(&mut b, Action::Inventory),
                }
                assert_eq!(b.p.panel, Panel::Stores);
                for _ in 0..45 {
                    b.p.progress(1. / 60., b.p.game.time).unwrap();
                }
                if mode == 2 {
                    tap_pad(&mut b, "Esc")
                } else {
                    b.key("Esc")
                }
                assert_eq!(b.p.panel, Panel::World);
                assert_eq!(b.p.game.expedition, snapshot);
                assert_eq!(b.p.game.paused, paused);
                if !paused {
                    b.p.progress(0.1, b.p.game.time).unwrap();
                    assert_ne!(b.p.game.expedition, snapshot);
                }
            }
        }
    }
}

#[test]
fn a_parked_pointer_leaves_both_the_swing_key_and_the_caption_clear() {
    let mut b = Bench::new();
    b.size = [1024., 640.];
    let mut w = Walk::start(&b.p.data, 43);
    w.full().unwrap();
    let mut stops = w.stops;
    for state in ["rescue-ore", "rescue-mint", "rescue-last", "sweep-start"] {
        b.load(crate::proof::state(&mut stops, state).unwrap());
        crate::proof::select(&mut b.p, state);
        b.p.proof = false;
        let saved = b.p.game.clone();
        let cells = b.paint(vec![Event::PointerGone]);
        let samples = if state == "sweep-start" {
            // The upper countdown, catch percentage and binding share a strip.
            vec![pos2(512., 85.), pos2(508., 110.), pos2(625., 110.)]
        } else {
            let key = cells
                .into_iter()
                .find(|x| x.2 == Action::Do(Cmd::Gather))
                .unwrap()
                .0
                .center();
            vec![key, key + egui::vec2(0., 29.)]
        };
        for at in samples {
            b.ctx.begin_pass(RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, b.size.into())),
                focused: true,
                events: vec![Event::PointerMoved(at)],
                ..Default::default()
            });
            let mut ui = Pad::new(&b.p, &b.ctx, &b.resources);
            scene(&mut ui, &b.p);
            assert_eq!(ui.pointer, Some(at));
            let layer = ui.painter.layer_id();
            let start = b
                .ctx
                .graphics(|layers| layers.get(layer).unwrap().next_idx().0);
            let ink = ui.timing_ink.clone();
            assert!(ink.len() >= 2);
            assert!(ink.iter().any(|r| r.contains(at)));
            dispatch(&mut b.p, ui);
            let shapes = b.ctx.end_pass().shapes;
            let mut ticks = 0;
            for s in &shapes[start..] {
                if matches!(&s.shape, egui::Shape::LineSegment { .. }) {
                    ticks += 1;
                }
                if matches!(
                    &s.shape,
                    egui::Shape::Circle(_) | egui::Shape::LineSegment { .. } | egui::Shape::Path(_)
                ) {
                    assert!(
                        ink.iter()
                            .all(|r| !r.shrink(3.).intersects(s.shape.visual_bounding_rect())),
                        "{state} {at:?} {:?}",
                        s.shape
                    );
                }
            }
            assert!(ticks >= 4);
            assert_eq!(b.p.game, saved);
            assert_eq!(b.p.pending, None);
        }
    }
}

#[test]
fn each_rescue_swing_keeps_the_objective_clear_of_the_action() {
    let mut b = Bench::new();
    let base = rescue_route(&b.p.data);
    for way in Turn::ALL {
        let mut g = base.clone();
        g.apply(&b.p.data, Cmd::Steer(way)).unwrap();
        for _ in 0..10 * HZ {
            if matches!(g.expedition.as_ref().unwrap().phase, Phase::Forage { .. }) {
                break;
            }
            g.advance(&b.p.data, 1).unwrap();
        }
        assert!(matches!(
            g.expedition.as_ref().unwrap().phase,
            Phase::Forage { .. }
        ));
        for tick in 0..2 * HZ + 1 {
            let current = g.expedition.as_ref().unwrap();
            let active = current.harvest_window();
            for size in [
                [1024., 640.],
                [1280., 720.],
                [1440., 900.],
                [2560., 1020.],
                [3440., 1440.],
            ] {
                for pad in [false, true] {
                    b.load(g.clone());
                    b.p.controls.pad = pad;
                    let screen = Rect::from_min_size(Pos2::ZERO, size.into());
                    b.ctx.begin_pass(RawInput {
                        screen_rect: Some(screen),
                        focused: true,
                        ..Default::default()
                    });
                    let mut u = Pad::new(&b.p, &b.ctx, &b.resources);
                    scene(&mut u, &b.p);
                    let action = u.targets.iter().find(|t| t.2 == Action::Do(Cmd::Gather));
                    assert_eq!(action.is_some(), active);
                    let mut objective = None;
                    let mut cue = None;
                    for item in b.ctx.end_pass().shapes {
                        let egui::Shape::Text(t) = item.shape else {
                            continue;
                        };
                        let r = Rect::from_min_size(t.pos, t.galley.size());
                        let text = t.galley.text();
                        if text.contains("Clear the path to get them home safely.") {
                            objective = Some(r);
                        }
                        if matches!(
                            text,
                            "Mine now!" | "Cut mint now!" | "Get ready" | "On beat!"
                        ) {
                            cue = Some(r);
                        }
                    }
                    let message = objective.unwrap();
                    assert!(screen.contains_rect(message));
                    if tick < 90 {
                        let hint = cue.unwrap();
                        assert!(screen.contains_rect(hint));
                        assert!(
                            !hint.expand(8. * u.scale).intersects(message),
                            "{size:?} {pad} {way:?} {tick}"
                        );
                    }
                    if let Some((bounds, _, _)) = action {
                        assert!(!u.area(*bounds).intersects(message));
                    }
                }
            }
            g.advance(&b.p.data, 1).unwrap();
        }
        let t = g.expedition.as_ref().unwrap();
        assert!(t.trail[0].collected);
        assert_eq!(t.trail[0].contacts(), 0);
    }
}

#[test]
fn zero_guard_surge_reports_the_hp_loss_in_the_peak_window() {
    let mut b = Bench::new();
    crate::proof::select(&mut b.p, "sweep-start");
    let start = b.p.game.clone();
    for (hp, guard) in [
        ([54, 29], [0, 0]),
        ([88, 71], [0, 0]),
        ([88, 71], [6, 0]),
        ([88, 71], [6, 7]),
    ] {
        b.load(start.clone());
        let t = b.p.game.expedition.as_mut().unwrap();
        assert_eq!(t.enemy_move(&b.p.data).0, "Guard sweep");
        for (i, ally) in t.party.iter_mut().enumerate() {
            ally.hp = hp[i];
            ally.guard = guard[i];
        }
        let ticks = t.attack_in;
        b.p.game.advance(&b.p.data, ticks).unwrap();
        let t = b.p.game.expedition.as_ref().unwrap();
        assert!(t.snare_peak(&b.p.data));
        for (i, ally) in t.party.iter().enumerate() {
            assert_eq!((ally.hp, ally.guard), (hp[i] - 21, 0));
        }
        let total = guard.iter().sum::<u32>();
        let expected = if total == 0 {
            "Surge  ·  42 HP lost in total.".to_owned()
        } else {
            format!("Surge  ·  42 HP lost  ·  {total} Guard swept away.")
        };
        for size in [[1024., 640.], [1280., 720.], [1440., 900.], [3440., 1440.]] {
            for pad in [false, true] {
                b.p.controls.pad = pad;
                b.size = size;
                assert!(visible_words(&mut b).iter().any(|(_, s)| s == &expected));
            }
        }
    }
}

// Enter the same jump + mint approach as the seed-43 playtest. Keep the
// actual route generation, first three catches, and the combat clock intact.
fn moss_gate_with_branch(c: &Data) -> Game {
    let mut w = Walk::start(c, 43);
    w.opening().unwrap();
    let mut g = w.stops["foundation"].clone();
    g.apply(c, Cmd::Delve(false)).unwrap();
    for _ in 0..HZ * 100 {
        let t = g.expedition.as_ref().unwrap();
        if t.depth() == 2 && t.step == 0 && t.fork_left().is_some() {
            assert!(t.has_stop() && t.jump_contact().is_some());
            return g;
        }
        let command = if t.fork_left().is_some_and(|(left, n)| n - left == 15) {
            Some(Cmd::Steer(Turn::Right))
        } else if t.jump_window().is_some_and(|(left, n)| n - left == 2) {
            Some(Cmd::Jump)
        } else if t.phase == Phase::Fight && t.parry_window() && t.attack_in < 10 && !t.parried {
            Some(Cmd::Parry)
        } else if t.phase == Phase::Fight && t.can_catch() && t.snare_peak(c) {
            Some(Cmd::Snare)
        } else {
            None
        };
        if let Some(cmd) = command {
            g.apply(c, cmd).unwrap();
        }
        g.advance(c, 1).unwrap();
    }
    panic!("did not reach the second floor");
}

#[test]
fn lantern_opportunities_are_timed_to_the_next_action() {
    let c = Data::bundled().unwrap();
    let gate = moss_gate_with_branch(&c);
    for vault in [true, false] {
        let mut g = gate.clone();
        g.advance(&c, 15).unwrap();
        g.apply(&c, Cmd::Steer(Turn::Right)).unwrap();
        let mut spans = Vec::new();
        let mut left = 0;
        let mut swings = std::collections::BTreeSet::new();
        for _ in 0..HZ * 10 {
            let t = g.expedition.as_ref().unwrap();
            if t.phase == Phase::Fight {
                break;
            }
            if let Some((i, _, _)) = t.contact_window() {
                swings.insert(i);
            }
            if let Some((n, total)) = t.lantern_window() {
                if left == 0 {
                    spans.push(total);
                    assert_eq!(n, total);
                    for rate in [1, 2, 4] {
                        assert!(f64::from(n) / (f64::from(HZ) * t.field_rate(rate)) >= 1.);
                    }
                    left = total;
                }
                assert_eq!(n, left);
                assert!(t.jump_window().is_none() && !t.harvest_window());
                left -= 1;
                if n == 1 || n == total {
                    let mut alt = g.clone();
                    let old = t.party[0].guard;
                    alt.apply(&c, Cmd::Follow).unwrap();
                    assert_eq!(
                        alt.expedition.as_ref().unwrap().party[0].guard,
                        (old + 8).min(60)
                    );
                    assert!(alt.apply(&c, Cmd::Follow).is_err());
                }
            } else {
                assert_eq!(left, 0, "ring ran into the next action");
                if vault && t.jump_window().is_some_and(|(n, total)| total - n == 2) {
                    g.apply(&c, Cmd::Jump).unwrap();
                }
            }
            g.advance(&c, 1).unwrap();
        }
        let t = g.expedition.as_ref().unwrap();
        assert_eq!(t.phase, Phase::Fight);
        assert_eq!(swings.len(), 3);
        assert!(!t.guided);
        assert_eq!(
            spans,
            if vault {
                vec![24, 26]
            } else {
                vec![24, 56, 26]
            }
        );
        let stop = t.trail.last().unwrap();
        assert_eq!(stop.harvest.values().sum::<u32>(), 3);
        assert_eq!(
            stop.log,
            Some(if vault {
                LogCrossing::Jumped
            } else {
                LogCrossing::Passed
            })
        );
    }
}

#[test]
fn lantern_after_a_late_turn_counts_visible_frames_and_never_arms_the_jump() {
    let mut b = Bench::new();
    let gate = moss_gate_with_branch(&b.p.data);
    let (_, fork) = gate.expedition.as_ref().unwrap().fork_left().unwrap();
    let mut late = gate.clone();
    late.advance(&b.p.data, fork - 1).unwrap();
    late.apply(&b.p.data, Cmd::Steer(Turn::Right)).unwrap();
    // This route can expose just one tick of the pre-jump opportunity.
    for speed in [1, 2, 4] {
        b.p.controls = Default::default();
        b.load(late.clone());
        b.p.rate = speed;
        b.p.fractional = 0.75;
        b.p.progress(0., b.p.game.time).unwrap();
        let mut gold = 0;
        for _ in 0..100 {
            let t = b.p.game.expedition.as_ref().unwrap();
            if t.lantern_window().is_none() {
                break;
            }
            assert!(
                b.paint(vec![])
                    .iter()
                    .any(|v| v.2 == Action::Do(Cmd::Follow))
            );
            b.p.progress(1. / 30., b.p.game.time).unwrap();
            gold += 1;
        }
        assert!((30..=45).contains(&gold), "{speed}x only {gold} frames");
        let t = b.p.game.expedition.as_ref().unwrap();
        assert!(t.jump_window().is_some());
        // First E arrived between the last gold paint and the first Jump
        // paint. A held/repeated key is not a second press.
        let signal = |pressed, repeat| Event::Key {
            key: Key::E,
            physical_key: Some(Key::E),
            pressed,
            repeat,
            modifiers: Default::default(),
        };
        b.paint(vec![signal(true, false)]);
        assert_eq!(b.p.pending, None);
        b.paint(vec![signal(true, true), signal(false, false)]);
        assert_eq!(b.p.pending, None);
        b.key("E");
        let t = b.p.game.expedition.as_ref().unwrap();
        assert!(t.jump_start.is_some() && !t.guided);
    }
}

#[test]
fn flank_parry_clears_the_catch_and_retreat_rows() {
    use first_light::ArrivalSide::{Left, Surprise};

    let mut b = Bench::new();
    let mut g = Game::new(&b.p.data, 43, 1_800_000_000);
    g.apply(&b.p.data, Cmd::Delve(false)).unwrap();
    g.advance(&b.p.data, 1997).unwrap();
    let who = g
        .expedition
        .as_ref()
        .unwrap()
        .next_target(&b.p.data)
        .unwrap();
    for side in [Left, Surprise] {
        g.expedition
            .as_mut()
            .unwrap()
            .trail
            .last_mut()
            .unwrap()
            .side = side;
        b.load(g.clone());
        for size in [[1440., 900.], [3440., 1440.]] {
            for anchor in [
                None,
                Some(pos2(555., 196.)),
                Some(pos2(892., 212.)),
                Some(pos2(1200., 416.)),
            ] {
                b.ctx.begin_pass(RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size.into())),
                    focused: true,
                    ..Default::default()
                });
                let mut u = Pad::new(&b.p, &b.ctx, &b.resources);
                if let Some(pos) = anchor {
                    u.anchors.insert(Some(who), pos);
                }
                scene(&mut u, &b.p);
                let mut found = false;
                for item in b.ctx.end_pass().shapes {
                    if let egui::Shape::Circle(ring) = item.shape
                        && ring.center.x > u.p(600., 0.).x
                        && ring.radius > 39. * u.scale
                    {
                        // Reserve the entire pulse and its orbiting markers,
                        // including frames when the ring is still growing.
                        let r = 56. * u.scale;
                        let below = ring.center.y - r > u.p(0., 123.).y;
                        let between = ring.center.x - r > u.p(644., 0.).x
                            && ring.center.x + r < u.p(u.right_edge() - 207., 0.).x;
                        assert!(below || between, "{side:?} at {anchor:?}");
                        found = true;
                    }
                }
                assert!(found, "missing parry ring for {side:?} at {anchor:?}");
            }
        }
    }
}
