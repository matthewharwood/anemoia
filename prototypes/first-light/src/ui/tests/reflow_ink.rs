//! Compare the paint sent to egui with the actual controller destination.
use super::*;
use bevy::prelude::{
    GamepadAxis,
    GamepadButton::{DPadRight, RightTrigger2, South},
};
use device::PadInput;
use egui::Shape;
use first_light::content::LootKind;

const A: [f32; 2] = [1440., 900.];
const B: [f32; 2] = [1472., 900.];
const C: [f32; 2] = [1600., 828.];

#[derive(Debug)]
struct Paint {
    under: Option<Action>,
    focus: Option<Action>,
    lit: Vec<Action>,
    outline: Vec<Action>,
}

fn gear() -> Bench {
    let mut b = Bench::new();
    let mut w = Walk::start(&b.p.data, 7);
    w.full().unwrap();
    w.alternate_return().unwrap();
    let game = crate::proof::state(&mut w.stops, "gear").unwrap();
    drop(w);
    b.load(game);
    crate::proof::select(&mut b.p, "gear");
    b.p.proof = false;
    b.p.report_fade = 0.;
    b.p.panel_age = 2.;
    b.p.selected_for = 1.;
    b.size = A;
    assert_eq!(b.p.clothing_tabs().len(), 6);
    b
}

fn snap(b: &mut Bench, from: Action) -> PadInput {
    let mut d = PadInput::new();
    b.p.controls.enter();
    b.p.controls.pad = true;
    b.p.controls.restore = Some(from);
    d.paint(b);
    for value in [1., 0.] {
        d.button(DPadRight, value);
        d.paint(b);
    }
    d
}

fn paint(b: &mut Bench, d: &mut PadInput) -> Paint {
    paint_profile(b, d, false)
}

fn paint_profile(b: &mut Bench, d: &mut PadInput, blocked: bool) -> Paint {
    d.sample(b);
    b.ctx.begin_pass(RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, b.size.into())),
        focused: true,
        ..Default::default()
    });
    let mut u = if blocked {
        Pad::waiting(&mut b.p, &b.ctx, &b.resources, true)
    } else {
        Pad::new(&b.p, &b.ctx, &b.resources)
    };
    scene(&mut u, &b.p);
    let cells = u
        .targets
        .iter()
        .filter(|(_, _, a)| {
            matches!(
                a,
                Action::Filter(_) | Action::Wearer(_) | Action::BuildTab(_)
            )
        })
        .map(|(r, _, a)| (*r, u.area(*r), u.area(r.expand(1.4)), a.clone()))
        .collect::<Vec<_>>();
    let at = |p: Option<Pos2>| {
        p.and_then(|p| cells.iter().find(|c| c.0.contains(p)).map(|c| c.3.clone()))
    };
    let under = at(u.pointer);
    dispatch(&mut b.p, u);
    let ink = b.ctx.end_pass().shapes;
    let mut lit = vec![];
    let mut outline = vec![];
    for (_, area, border, action) in &cells {
        let face = ink
            .iter()
            .find_map(|s| match &s.shape {
                Shape::Rect(r)
                    if matches!(action, Action::Wearer(_)) && r.rect == *area && r.fill.a() > 0 =>
                {
                    Some(r.fill)
                }
                Shape::Mesh(m)
                    if m.vertices.len() == 4
                        && m.vertices[0].pos == area.left_top()
                        && m.vertices[2].pos == area.right_bottom() =>
                {
                    Some(m.vertices[0].color)
                }
                _ => None,
            })
            .unwrap_or_else(|| panic!("missing face for {action:?} at {area:?}"));
        if face.a() == 80 || face == alpha(GOLD, 12) {
            lit.push(action.clone());
        }
        if ink
            .iter()
            .any(|s| matches!(&s.shape,Shape::Rect(r) if r.rect==*border && r.stroke.width>0.))
        {
            outline.push(action.clone());
        }
    }
    let result = Paint {
        under,
        focus: at(b.p.controls.cursor),
        lit,
        outline,
    };
    println!(
        "{}x{} {result:?} pressed={:?} queued={:?}",
        b.size[0], b.size[1], b.p.controls.pressed_target, b.p.pending
    );
    result
}

fn check(face: &Paint, wanted: &Action) {
    assert_eq!(face.focus.as_ref(), Some(wanted), "{face:?}");
    assert_eq!(
        face.outline.as_slice(),
        std::slice::from_ref(wanted),
        "{face:?}"
    );
    assert_eq!(
        face.lit.as_slice(),
        std::slice::from_ref(wanted),
        "{face:?}"
    );
}

#[test]
fn first_and_next_gear_paints_follow_the_same_category() {
    let mut b = gear();
    let from = Action::Filter(Some(LootKind::Ore));
    let wanted = Action::Filter(Some(LootKind::Building));
    let mut d = snap(&mut b, from.clone());
    check(&paint(&mut b, &mut d), &wanted);
    b.size = C;
    let first = paint(&mut b, &mut d);
    let next = paint(&mut b, &mut d);
    assert_eq!(first.under, Some(from));
    assert_eq!(next.under.as_ref(), Some(&wanted));
    check(&next, &wanted);
    check(&first, &wanted);
    assert!(b.p.pending.is_none());
}

#[test]
fn a_painted_destination_cannot_recover_a_displaced_press() {
    let mut b = gear();
    let wanted = Action::Filter(Some(LootKind::Building));
    let mut frames = vec![];
    for (size, held, immediate) in [
        (B, true, false),
        (C, true, true),
        (C, true, false),
        (C, false, false),
    ] {
        b.size = A;
        b.p.controls = Default::default();
        b.p.pending = None;
        let mut d = snap(&mut b, Action::Filter(Some(LootKind::Ore)));
        if held {
            d.button(South, 1.);
            d.paint(&mut b);
            assert_eq!(b.p.controls.pressed_target.as_ref(), Some(&wanted));
        }
        b.size = size;
        if !held {
            d.button(South, 1.);
        } else if immediate {
            d.button(South, 0.);
        }
        frames.push(paint(&mut b, &mut d));
        if !immediate {
            assert_eq!(
                b.p.controls.pressed_target,
                (!held || size == B).then(|| wanted.clone())
            );
            d.button(South, 0.);
            frames.push(paint(&mut b, &mut d));
        }
        assert_eq!(b.p.pending, (!held || size == B).then(|| wanted.clone()));
    }
    for frame in frames {
        check(&frame, &wanted);
    }
}

#[test]
fn a_free_stick_and_manually_moved_cursor_keep_their_physical_hit() {
    let mut b = gear();
    let ore = Action::Filter(Some(LootKind::Ore));
    for stick in [false, true] {
        b.size = A;
        b.p.controls = Default::default();
        let mut d = snap(&mut b, ore.clone());
        if stick {
            d.axis(GamepadAxis::LeftStickX, 0.42);
        } else {
            b.p.controls.cursor.as_mut().unwrap().x += 2.;
        }
        b.size = C;
        let first = paint(&mut b, &mut d);
        assert_eq!(first.under.as_ref(), Some(&ore));
        check(&first, &ore);
        d.axis(GamepadAxis::LeftStickX, 0.);
        check(&paint(&mut b, &mut d), &ore);
        assert!(b.p.pending.is_none());
    }
}

#[test]
fn snapped_wearer_and_profile_tabs_share_their_first_frame_fill() {
    let mut b = gear();
    let roster = b.p.roster();
    let mut d = snap(&mut b, Action::Wearer(roster[3]));
    let wearer = Action::Wearer(roster[4]);
    check(&paint(&mut b, &mut d), &wearer);
    b.size = C;
    let first = paint(&mut b, &mut d);
    check(&paint(&mut b, &mut d), &wearer);
    b.p.controls = Default::default();
    b.p.go(Panel::Profile(Person::Hero));
    b.size = A;
    let mut d = snap(&mut b, Action::BuildTab(false));
    let gear = Action::BuildTab(true);
    check(&paint(&mut b, &mut d), &gear);
    b.size = C;
    let changed = paint(&mut b, &mut d);
    check(&paint(&mut b, &mut d), &gear);
    check(&first, &wearer);
    check(&changed, &gear);
    assert!(b.p.pending.is_none());
}

fn profile_gear(b: &mut Bench, trigger: bool) -> PadInput {
    b.size = A;
    b.p.controls = Default::default();
    b.p.go(Panel::Profile(Person::Hero));
    b.p.panel_age = 2.;
    b.p.report_fade = 0.;
    b.p.controls.enter();
    let mut d = PadInput::new();
    if trigger {
        d.button(RightTrigger2, 1.);
        d.paint(b);
        assert_eq!(b.p.pending, Some(Action::BuildTab(true)));
        b.p.progress(0., b.p.game.time).unwrap();
        d.button(RightTrigger2, 0.);
    } else {
        b.p.controls.pad = true;
        b.p.controls.restore = Some(Action::BuildTab(true));
        b.p.page = 1;
    }
    d.paint(b);
    assert_eq!(b.p.page, 1);
    assert_eq!(paint(b, &mut d).focus, Some(Action::BuildTab(true)));
    d
}

#[test]
fn restored_and_triggered_gear_keep_their_outline_and_the_next_a() {
    let mut b = Bench::new();
    let before = b.p.game.clone();
    let gear = Action::BuildTab(true);
    let mut failures = vec![];
    for trigger in [false, true] {
        for (size, waits) in [(A, 0), (C, 0), (C, 3)] {
            let mut d = profile_gear(&mut b, trigger);
            b.size = size;
            let first = paint_profile(&mut b, &mut d, waits > 0);
            for _ in 1..waits {
                paint_profile(&mut b, &mut d, true);
            }
            assert!(b.p.pending.is_none());
            let settled = paint(&mut b, &mut d);
            d.button(South, 1.);
            d.paint(&mut b);
            let pressed = b.p.controls.pressed_target.clone();
            d.button(South, 0.);
            d.paint(&mut b);
            let queued = b.p.pending.clone();
            b.p.progress(0., b.p.game.time).unwrap();
            assert_eq!(b.p.game, before);
            let correct = |frame: &Paint| {
                frame.focus.as_ref() == Some(&gear)
                    && frame.outline.as_slice() == std::slice::from_ref(&gear)
                    && frame.lit.is_empty()
            };
            if !correct(&first)
                || !correct(&settled)
                || pressed.as_ref() != Some(&gear)
                || queued.as_ref() != Some(&gear)
                || b.p.page != 1
            {
                failures.push((
                    trigger, size, waits, first, settled, pressed, queued, b.p.page,
                ));
            }
        }
    }
    assert!(failures.is_empty(), "{failures:?}");
}

#[test]
fn restored_gear_cancels_a_displaced_hold_and_releases_the_hand_to_the_stick() {
    let mut b = Bench::new();
    let gear = Action::BuildTab(true);
    for trigger in [false, true] {
        let mut d = profile_gear(&mut b, trigger);
        d.button(South, 1.);
        d.paint(&mut b);
        assert_eq!(b.p.controls.pressed_target.as_ref(), Some(&gear));
        b.size = C;
        d.button(South, 0.);
        let release = paint(&mut b, &mut d);
        assert_eq!(release.under, Some(Action::BuildTab(false)));
        assert_eq!(release.focus.as_ref(), Some(&gear));
        assert_eq!(b.p.pending, None);
        let mut d = profile_gear(&mut b, trigger);
        d.axis(GamepadAxis::LeftStickX, 0.42);
        b.size = C;
        check(&paint(&mut b, &mut d), &Action::BuildTab(false));
        d.axis(GamepadAxis::LeftStickX, 0.);
        check(&paint(&mut b, &mut d), &Action::BuildTab(false));
        assert!(b.p.pending.is_none());
    }
}
