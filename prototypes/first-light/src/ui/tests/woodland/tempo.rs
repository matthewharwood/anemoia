//! Frame time that elapsed before a cue cannot spend its first chance.
use super::*;

fn before_open(g: &Game, c: &Data, gather: bool) -> Game {
    let mut g = g.clone();
    g.advance(c, 15).unwrap();
    g.apply(c, Cmd::Steer(Turn::Right)).unwrap();
    for _ in 0..HZ * 9 {
        let t = g.expedition.as_ref().unwrap();
        if gather && matches!(t.phase, Phase::Forage { remaining: 1 }) {
            return g;
        }
        let mut next = g.clone();
        next.advance(c, 1).unwrap();
        if !gather && next.expedition.as_ref().unwrap().lantern_window().is_some() {
            assert!(t.lantern_window().is_none());
            return g;
        }
        g = next;
    }
    panic!("missing delayed-frame checkpoint");
}

fn check_opening(turn: bool, gather: bool, expected: u32) {
    let mut b = Bench::new();
    let gate = moss_gate_with_branch(&b.p.data);
    let start = if turn {
        let mut late = gate;
        let (_, span) = late.expedition.as_ref().unwrap().fork_left().unwrap();
        late.advance(&b.p.data, span - 1).unwrap();
        late
    } else {
        before_open(&gate, &b.p.data, gather)
    };
    let mut misses = vec![];
    for speed in [1, 2, 4] {
        // Include either side of the 4x boundary and the application's frame cap.
        for ms in [
            0, 16, 34, 66, 84, 100, 104, 105, 110, 120, 200, 250, 267, 333, 420, 500,
        ] {
            b.p = Play::new(
                Data::bundled().unwrap(),
                start.clone(),
                b.p.content.clone(),
                None,
            );
            b.p.go(Panel::World);
            b.p.arrivals = 10.;
            b.p.rate = speed;
            let mut reference = start.clone();
            if turn {
                b.p.fractional = 0.75;
                let steer = Cmd::Steer(Turn::Right);
                reference.apply(&b.p.data, steer.clone()).unwrap();
                b.p.pending = Some(Action::Do(steer));
            }
            let tick = start.expedition.as_ref().unwrap().tick;
            b.p.progress(ms as f32 / 1000., b.p.game.time).unwrap();
            for _ in 0..3 {
                let t = b.p.game.expedition.as_ref().unwrap();
                if t.lantern_window().is_some() || t.jump_window().is_some() {
                    break;
                }
                b.p.progress(1. / 60., b.p.game.time).unwrap();
            }
            let first =
                b.p.game
                    .expedition
                    .as_ref()
                    .unwrap()
                    .lantern_window()
                    .map(|w| w.0);
            let mut visible = 0;
            while b
                .p
                .game
                .expedition
                .as_ref()
                .unwrap()
                .lantern_window()
                .is_some()
            {
                if visible == 0 || visible == 74 {
                    assert!(
                        visible_words(&mut b)
                            .iter()
                            .any(|(_, w)| w.contains("Light lantern now!"))
                    );
                    assert!(
                        b.paint(vec![])
                            .iter()
                            .any(|v| v.2 == Action::Do(Cmd::Follow))
                    );
                }
                visible += 1;
                assert!(visible < 160);
                b.p.progress(1. / 60., b.p.game.time).unwrap();
            }
            let actual = b.p.game.expedition.as_ref().unwrap();
            reference.advance(&b.p.data, actual.tick - tick).unwrap();
            assert_eq!(reference.expedition, b.p.game.expedition);
            if first != Some(expected) || visible != 75 {
                misses.push((speed, ms, first, visible));
            }
        }
    }
    assert!(
        misses.is_empty(),
        "lost or shortened first opportunity (speed, ms, ticks, frames) {misses:?}"
    );
}

#[test]
fn first_lantern_survives_a_delayed_approach() {
    check_opening(false, false, 24);
}
#[test]
fn a_late_turn_cannot_consume_the_light_it_reveals() {
    check_opening(true, false, 1);
}
#[test]
fn a_gather_result_keeps_the_full_lantern_opportunity() {
    check_opening(false, true, 26);
}

#[test]
fn menu_cancels_the_original_lantern_press_but_allows_a_fresh_one() {
    use GamepadButton::{South, Start};
    let mut b = Bench::new();
    let mut g = before_open(&moss_gate_with_branch(&b.p.data), &b.p.data, false);
    g.advance(&b.p.data, 1).unwrap();
    b.load(g);
    let mut pad = PadInput::new();
    let light = Action::Do(Cmd::Follow);
    b.p.controls.enter();
    b.p.controls.pad = true;
    b.p.controls.restore = Some(light.clone());
    pad.paint(&mut b);
    pad.button(South, 1.);
    pad.paint(&mut b);
    assert_eq!(b.p.controls.pressed_target, Some(light.clone()));
    for paused in [true, false] {
        pad.button(Start, 1.);
        pad.paint(&mut b);
        assert_eq!(b.p.pending, Some(Action::Do(Cmd::Pause)));
        b.p.progress(0., b.p.game.time).unwrap();
        assert_eq!(b.p.game.paused, paused);
        pad.button(Start, 0.);
        pad.paint(&mut b);
    }
    pad.button(South, 0.);
    pad.paint(&mut b);
    assert_eq!(b.p.pending, None);
    for value in [1., 0.] {
        pad.button(South, value);
        pad.paint(&mut b);
    }
    assert_eq!(b.p.pending, Some(light));
}

fn late_fork(c: &Data) -> Game {
    let mut g = moss_gate_with_branch(c);
    let (_, span) = g.expedition.as_ref().unwrap().fork_left().unwrap();
    g.advance(c, span - 1).unwrap();
    g
}

fn reveal(b: &mut Bench, fork: &Game, speed: u32) {
    b.p.controls = Default::default();
    b.load(fork.clone());
    b.p.rate = speed;
    b.p.progress(0., b.p.game.time).unwrap();
    b.p.fractional = 0.75;
    b.p.pending = Some(Action::Do(Cmd::Steer(Turn::Right)));
    b.p.progress(0.5, b.p.game.time).unwrap();
    assert_eq!(b.p.fractional, 0.);
    assert_eq!(
        b.p.lantern_window(b.p.game.expedition.as_ref().unwrap()),
        Some((1, 1))
    );
}

#[test]
fn pausing_freezes_the_partial_ring_and_the_first_resumed_action() {
    let mut b = Bench::new();
    let fork = late_fork(&b.p.data);
    for speed in [1, 2, 4] {
        for (elapsed, held, resume) in [
            (0, 74, 1. / 60.),
            (50, 25, 0.),
            (50, 99, 1. / 60.),
            (74, 1, 0.5),
        ] {
            reveal(&mut b, &fork, speed);
            for _ in 0..elapsed {
                b.p.progress(1. / 60., b.p.game.time).unwrap();
            }
            let partial = b.p.fractional;
            let before = b.p.game.expedition.clone();
            b.p.pending = Some(Action::Do(Cmd::Pause));
            for _ in 0..held {
                b.p.progress(1. / 60., b.p.game.time).unwrap();
            }
            assert!(b.p.game.paused);
            assert_eq!(b.p.game.expedition, before);
            assert_eq!(b.p.fractional, partial);
            b.p.pending = Some(Action::Do(Cmd::Pause));
            b.p.progress(resume, b.p.game.time).unwrap();
            assert!(!b.p.game.paused);
            assert_eq!(b.p.game.expedition, before);
            assert_eq!(b.p.fractional, partial);
            assert!(
                visible_words(&mut b)
                    .iter()
                    .any(|(_, w)| w == "Light lantern now!")
            );
            b.key("E");
            let t = b.p.game.expedition.as_ref().unwrap();
            assert!(t.guided && t.jump_start.is_none());
        }
    }
}

#[test]
fn closing_the_field_guide_preserves_the_last_gold_paint() {
    let mut b = Bench::new();
    let fork = late_fork(&b.p.data);
    reveal(&mut b, &fork, 4);
    for _ in 0..74 {
        b.p.progress(1. / 60., b.p.game.time).unwrap();
    }
    let partial = b.p.fractional;
    let trip = b.p.game.expedition.clone();
    b.key("J");
    assert_eq!(b.p.panel, Panel::Journal);
    b.p.progress(0.5, b.p.game.time).unwrap();
    b.p.pending = Some(Action::Back);
    b.p.progress(0.5, b.p.game.time).unwrap();
    assert_eq!(b.p.panel, Panel::World);
    assert_eq!(b.p.game.expedition, trip);
    assert_eq!(b.p.fractional, partial);
    b.p.progress(1. / 60., b.p.game.time).unwrap();
    assert!(
        b.p.game
            .expedition
            .as_ref()
            .unwrap()
            .jump_window()
            .is_some()
    );
}

#[test]
fn a_choice_while_paused_can_still_start_a_new_lantern_clock() {
    let mut b = Bench::new();
    let fork = late_fork(&b.p.data);
    b.load(fork);
    b.p.fractional = 0.75;
    b.key("Space");
    b.p.progress(0.5, b.p.game.time).unwrap();
    assert!(b.p.game.paused);
    b.p.pending = Some(Action::Do(Cmd::Steer(Turn::Right)));
    b.p.progress(0.5, b.p.game.time).unwrap();
    assert!(!b.p.game.paused);
    assert_eq!(b.p.fractional, 0.);
    for _ in 0..75 {
        assert!(
            b.p.game
                .expedition
                .as_ref()
                .unwrap()
                .lantern_window()
                .is_some()
        );
        b.p.progress(1. / 60., b.p.game.time).unwrap();
    }
    assert!(
        b.p.game
            .expedition
            .as_ref()
            .unwrap()
            .jump_window()
            .is_some()
    );
}
