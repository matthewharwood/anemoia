//! Real egui hit regions, fixed domain time and Bevy's synthetic gamepad.
use super::device::PadInput;
use super::*;
use bevy::prelude::GamepadButton::{self, LeftTrigger2, RightTrigger2, South};

fn pad_edges(b: &mut Bench, pad: &mut PadInput, button: GamepadButton) {
    pad.button(button, 1.);
    pad.paint(b);
    if button == South {
        assert!(b.p.pending.is_none(), "A must wait for a matching release");
    }
    let first = b.p.pending.take();
    pad.button(button, 0.);
    pad.paint(b);
    if let Some(first) = first {
        assert!(b.p.pending.is_none(), "a trigger fired twice");
        b.p.pending = Some(first);
    }
}

fn jump_bench() -> Bench {
    let mut b = Bench::new();
    b.p.go(Panel::Tower);
    b.key("E");
    for _ in 0..40 * HZ {
        let t = b.p.game.expedition.as_ref().unwrap();
        if t.jump_window().is_some() {
            return b;
        }
        b.p.game.advance(&b.p.data, 1).unwrap();
    }
    panic!("no obstacle")
}
#[test]
fn jump_has_a_live_key_pointer_and_focused_south_action() {
    let mut source = jump_bench();
    let saved = source.p.game.clone();
    let jump = Action::Do(Cmd::Jump);
    for input in ["keyboard", "mouse", "gamepad"] {
        let b = &mut source;
        b.load(saved.clone());
        let r = b
            .paint(vec![])
            .into_iter()
            .find(|(_, _, a)| a == &jump)
            .unwrap()
            .0;
        match input {
            "mouse" => b.click(r.center().x, r.center().y),
            "gamepad" => {
                let mut pad = PadInput::new();
                b.p.controls.pad = true;
                b.p.controls.snap = false;
                // An old fork no longer has a target under this cursor.
                b.p.controls.cursor = Some(pos2(330., 323.));
                pad.paint(b);
                assert_eq!(focused(b), Some(jump.clone()), "missed a fresh jump prompt");
                pad_edges(b, &mut pad, South);
                assert_eq!(b.p.pending, Some(jump.clone()));
                b.p.progress(0., b.p.game.time).unwrap();
            }
            _ => b.key("E"),
        }
        let launch = b.p.game.expedition.as_ref().unwrap().jump_start.unwrap();
        let t = b.p.game.expedition.as_ref().unwrap();
        let before = t.pack.get("brass").copied().unwrap_or(0);
        let wait = launch - t.tick + 24;
        b.p.game.advance(&b.p.data, wait).unwrap();
        let t = b.p.game.expedition.as_ref().unwrap();
        assert_eq!(t.pack["brass"], before + 1);
        assert!(t.jump_age().is_some());
        eprintln!("{input} jumped on {launch} and gained one brass");
    }
}
#[test]
fn prompt_tracks_the_log_without_stealing_a_different_action_or_held_press() {
    let mut b = jump_bench();
    let device = &mut PadInput::new();
    let jump = Action::Do(Cmd::Jump);
    let retreat = b
        .paint(vec![])
        .into_iter()
        .find(|(_, k, _)| k == "R")
        .unwrap();
    b.p.controls.pad = true;
    b.p.controls.cursor = Some(retreat.0.center());
    device.paint(&mut b);
    assert_eq!(focused(&mut b), Some(retreat.2));
    b.p.controls.enter();
    b.p.controls.cursor = Some(pos2(320., 295.));
    device.button(South, 1.);
    device.paint(&mut b);
    device.button(South, 0.);
    device.paint(&mut b);
    assert!(b.p.pending.is_none());
    b.p.controls.enter();
    device.paint(&mut b);
    assert_eq!(focused(&mut b), Some(jump.clone()));
    let old = b.p.controls.cursor.unwrap();
    b.p.controls.navigate(
        &[(rect(512., 180., 156., 81.), "E".into(), jump)],
        Some(old),
        false,
    );
    assert_eq!(b.p.controls.cursor, Some(pos2(626., 207.5)));
}

#[test]
fn pond_throw_drop_and_recovery_use_actual_surface_and_trigger_actions() {
    let mut b = Bench::new();
    let mut w = Walk::start(&b.p.data, 7);
    w.opening().unwrap();
    let outside = w.stops["empty-house"].clone();
    for input in ["secondary", "D", "LT", "RT", "A"] {
        b.p.controls.mouse_mode();
        b.load(outside.clone());
        b.key("P");
        b.walk(1. / 60.);
        assert_eq!(b.p.panel, Panel::Pond);
        let wallet = b.p.game.amount("brass");
        let mut pad = PadInput::new();
        match input {
            "secondary" => {
                let p = pos2(341. * 1.25, 349. * 1.25);
                for pressed in [true, false] {
                    b.paint(vec![
                        Event::PointerMoved(p),
                        Event::PointerButton {
                            pos: p,
                            pressed,
                            button: PointerButton::Secondary,
                            modifiers: Default::default(),
                        },
                    ]);
                }
            }
            "D" => b.key("D"),
            _ => {
                b.p.controls.pad = true;
                b.p.controls.cursor = Some(pos2(341., 349.));
                b.p.controls.snap = false;
                pad_edges(
                    &mut b,
                    &mut pad,
                    match input {
                        "LT" => LeftTrigger2,
                        "RT" => RightTrigger2,
                        _ => South,
                    },
                );
            }
        }
        if input != "D" {
            assert!(
                matches!(b.p.pending, Some(Action::Do(Cmd::Launch(_)))),
                "{input} {:?}",
                b.p.pending
            );
            b.p.progress(0., b.p.game.time).unwrap();
        }
        let batch = b.p.game.pond.shore.as_ref().unwrap();
        assert_eq!(batch.drop, matches!(input, "secondary" | "LT" | "D"));
        assert!(batch.accepted());
        let amount = b.p.game.pond.last.as_ref().unwrap().brass;
        b.p.progress(3., b.p.game.time).unwrap();
        assert_eq!(b.p.game.amount("brass"), wallet);
        let pickup_view = crate::presentation::pond::camera(&b.p).rotation;
        let targets = b.paint(vec![]);
        let zone = targets
            .iter()
            .find(|(_, k, a)| k.is_empty() && *a == Action::Do(Cmd::CollectShore))
            .unwrap()
            .0;
        if matches!(input, "secondary" | "D") {
            // Outer edges of the scattered pile must still collect.
            b.click(zone.right() - 14., zone.center().y);
        } else {
            b.p.controls.cursor = Some(zone.center());
            pad_edges(&mut b, &mut pad, South);
            assert_eq!(b.p.pending, Some(Action::Do(Cmd::CollectShore)));
            b.p.progress(0., b.p.game.time).unwrap();
        }
        assert_eq!(b.p.game.amount("brass"), wallet + amount);
        assert!(b.p.game.pond.shore.is_none());
        let rest = crate::presentation::pond::view().rotation;
        let mut heading = crate::presentation::pond::camera(&b.p).rotation;
        assert!(heading.angle_between(pickup_view) < 0.001);
        assert!(heading.angle_between(rest) > 0.02);
        for _ in 0..24 {
            b.p.progress(1. / 60., b.p.game.time).unwrap();
            let next = crate::presentation::pond::camera(&b.p).rotation;
            assert!(heading.angle_between(next) < 0.05);
            assert!(next.angle_between(rest) <= heading.angle_between(rest) + 0.001);
            heading = next;
        }
        assert!(heading.angle_between(rest) < 0.001);
        assert_eq!(b.p.game.amount("brass"), wallet + amount);
        eprintln!("{input}: aimed retrieval paid {amount} once");
    }
}
#[test]
fn each_of_three_vein_swings_accepts_a_fresh_left_trigger_but_not_a_held_one() {
    let mut b = Bench::new();
    b.p.go(Panel::Tower);
    b.key("E");
    b.key("ArrowLeft");
    let mut pad = PadInput::new();
    let mut n = 0;
    for _ in 0..20 * HZ {
        let t = b.p.game.expedition.as_ref().unwrap();
        if t.harvest_window() {
            let tick = t.tick;
            pad.button(LeftTrigger2, 1.);
            pad.paint(&mut b);
            assert_eq!(b.p.pending, Some(Action::Do(Cmd::Gather)));
            b.p.progress(0., b.p.game.time).unwrap();
            pad.paint(&mut b);
            assert!(b.p.pending.is_none());
            pad.button(LeftTrigger2, 0.);
            pad.paint(&mut b);
            assert!(b.p.pending.is_none());
            n += 1;
            eprintln!("Fresh LT at {tick}");
        }
        b.p.game.advance(&b.p.data, 1).unwrap();
        if n == 3 {
            break;
        }
    }
    assert_eq!(n, 3);
}

fn shows_copy(b: &mut Bench, phrase: &str) -> bool {
    let view = Rect::from_min_size(Pos2::ZERO, b.size.into());
    b.ctx.begin_pass(RawInput {
        screen_rect: Some(view),
        ..Default::default()
    });
    let mut u = Pad::new(&b.p, &b.ctx, &b.resources);
    scene(&mut u, &b.p);
    b.ctx.end_pass().shapes.into_iter().any(|item| {
        if let egui::Shape::Text(t) = item.shape
            && t.galley.text().contains(phrase)
        {
            assert!(view.contains_rect(Rect::from_min_size(t.pos, t.galley.size())));
            true
        } else {
            false
        }
    })
}

#[test]
fn copper_roof_describes_both_gates_before_spending_and_after_rescue() {
    let mut b = Bench::new();
    let mut w = Walk::start(&b.p.data, 7);
    w.full().unwrap();
    let ready = w.stops["return-proof"].clone();
    let late = w.stops["sela-home"].clone();
    for size in [[1280., 720.], [1440., 900.], [2560., 1020.], [3440., 1440.]] {
        b.size = size;
        for pad in [false, true] {
            b.load(ready.clone());
            crate::proof::select(&mut b.p, "city-copper");
            b.p.controls.pad = pad;
            assert!(!b.p.game.has("sun_seen"));
            let before = b.p.game.clone();
            assert!(shows_copy(&mut b, "sun reading from the Orrery"));
            b.p.perform(Action::Go(Panel::ConfirmBuild(Project::Stall)))
                .unwrap();
            assert!(shows_copy(&mut b, "sun reading from the Orrery"));
            b.p.perform(Action::Back).unwrap();
            assert_eq!(b.p.game, before);
        }
    }
    b.load(ready.clone());
    crate::proof::select(&mut b.p, "city-tinker");
    assert!(b.p.game.sela_due);
    assert!(town::plans::benefit(&b.p, Project::Stall).contains("Lantern Wood"));
    b.load(ready);
    crate::proof::select(&mut b.p, "city-rescued");
    assert!(b.p.game.route_open(&b.p.data, Route::Gutter).is_err());
    assert!(town::plans::benefit(&b.p, Project::Stall).contains("Read the sun"));
    b.load(late);
    assert!(b.p.game.route_open(&b.p.data, Route::Gutter).is_ok());
    assert!(town::plans::benefit(&b.p, Project::Stall).contains("high gutter is open"));
}

#[test]
fn field_guide_marks_only_a_live_opponent_and_keeps_earned_records() {
    let mut b = Bench::new();
    let mut w = Walk::start(&b.p.data, 7);
    w.opening().unwrap();
    b.load(w.stops["party"].clone());
    crate::proof::select(&mut b.p, "road-foes");
    let queued = b.p.game.expedition.as_ref().unwrap();
    assert!(queued.fork_left().is_some());
    let key = queued.foe_key(&b.p.data).to_owned();
    let n = b.p.game.seen[&key];
    assert!(n > 0);
    let before = b.p.game.clone();
    for size in [[1280., 720.], [1440., 900.], [2560., 1020.], [3440., 1440.]] {
        b.size = size;
        for pad in [true, false] {
            b.p.controls.pad = pad;
            assert!(!shows_copy(&mut b, "In this fight"));
            assert!(shows_copy(&mut b, &clears(n)));
        }
    }
    assert_eq!(before, b.p.game);
    // A new run has no earned creature records. Test the reveal on every
    // path, including Auto, and the transition out of a real first fight.
    for turn in [
        None,
        Some(Turn::Left),
        Some(Turn::Straight),
        Some(Turn::Right),
    ] {
        let c = &b.p.data;
        let mut g = Game::new(c, 43, 100);
        g.apply(c, Cmd::Delve(false)).unwrap();
        let name = g.expedition.as_ref().unwrap().enemy(c).name.clone();
        b.load(g.clone());
        b.p.go(Panel::Bestiary);
        assert!(!shows_copy(&mut b, &name));
        assert!(shows_copy(&mut b, "Unknown creature"));
        if let Some(way) = turn {
            g.apply(&b.p.data, Cmd::Steer(way)).unwrap();
        }
        let mut met = false;
        for _ in 0..90 * HZ {
            g.advance(&b.p.data, 1).unwrap();
            let t = g.expedition.as_ref().unwrap();
            if t.phase == Phase::Fight && !met {
                met = true;
                let actual = t.enemy(&b.p.data).name.clone();
                let mut paused = g.clone();
                paused.apply(&b.p.data, Cmd::Pause).unwrap();
                b.load(paused);
                b.p.go(Panel::Bestiary);
                assert!(shows_copy(&mut b, "In this fight"));
                assert!(shows_copy(&mut b, &actual));
            } else if t.wins > 0 {
                break;
            }
        }
        assert!(met && g.expedition.as_ref().unwrap().wins > 0);
        b.load(g);
        b.p.go(Panel::Bestiary);
        assert!(!shows_copy(&mut b, "In this fight"));
        assert!(shows_copy(&mut b, "1 clear"));
    }
}

#[test]
fn glassworks_sends_the_actual_shortage_to_an_open_route() {
    let mut b = Bench::new();
    let mut w = Walk::start(&b.p.data, 7);
    w.opening().unwrap();
    b.load(w.stops["return-proof"].clone());
    crate::proof::select(&mut b.p, "city-rescued");
    let c = &b.p.data;
    let g = &mut b.p.game;
    g.apply(c, Cmd::Dismiss).unwrap();
    g.apply(c, Cmd::Build(Project::Apiary)).unwrap();
    g.apply(c, Cmd::Travel("street".into())).unwrap();
    g.apply(c, Cmd::Focus(Person::Sela)).unwrap();
    g.apply(c, Cmd::Travel("home".into())).unwrap();
    g.validate(c).unwrap();
    assert_eq!((g.amount("brass"), g.amount("wax")), (4, 4));
    assert!(g.route_open(c, Route::Orrery).is_err());
    let home = g.clone();
    // Follow the recommended route with the naturally earned shortage.
    g.apply(c, Cmd::Delve(false)).unwrap();
    assert_eq!(g.expedition.as_ref().unwrap().route, Route::FirstLight);
    for _ in 0..90 * HZ {
        if g.expedition.as_ref().unwrap().wins > 0 {
            break;
        }
        g.advance(c, 1).unwrap();
    }
    g.apply(c, Cmd::Retreat).unwrap();
    assert!(g.amount("brass") > 4 && g.amount("wax") > 4);
    assert!(g.afford(&c.rules.costs[&Project::Glassworks].cost));
    for (brass, wax, title, to) in [
        (4, 4, "Brass for the glassworks", Panel::Tower),
        (6, 1, "Wax for the glassworks", Panel::Tower),
        (5, 1, "Brass and wax", Panel::Tower),
        (6, 2, "A wheel for Nella", Panel::Projects),
    ] {
        let mut start = home.clone();
        start.store.insert("brass".into(), brass);
        start.store.insert("wax".into(), wax);
        for size in [[1280., 720.], [1440., 900.]] {
            b.size = size;
            for pad in [false, true] {
                b.load(start.clone());
                b.p.controls.pad = pad;
                b.p.go(Panel::Journal);
                let tip = town::suggestion(&b.p);
                assert_eq!((tip.0, tip.2), (title, to.clone()));
                if to == Panel::Tower {
                    assert!(tip.1.contains("Lantern Wood"));
                }
                assert!(shows_copy(&mut b, title));
                b.p.go(Panel::Board);
                assert!(shows_copy(&mut b, title));
                let action = Action::Go(to.clone());
                assert!(
                    b.paint(vec![])
                        .iter()
                        .any(|(_, k, a)| k == "E" && *a == action)
                );
                b.p.perform(action).unwrap();
                assert_eq!(b.p.panel, to);
                b.p.perform(Action::Back).unwrap();
                assert_eq!(b.p.game.store, start.store);
            }
        }
    }
}

#[test]
fn uncollected_pond_return_survives_the_city_detour_and_pays_once() {
    use Action::*;
    let mut b = Bench::new();
    let mut w = Walk::start(&b.p.data, 7);
    w.opening().unwrap();
    b.load(w.stops["return-proof"].clone());
    crate::proof::select(&mut b.p, "city-wish");
    let ready = b.p.game.clone();
    assert_eq!(town::suggestion(&b.p).0, "Venn’s pencilled roof");
    let price = b.p.data.rules.costs[&Project::Stall].cost["brass"];
    assert_eq!((ready.amount("brass"), price), (20, 24));
    pad_click(&mut b, WalkPond);
    b.walk(0.05);
    pad_click(&mut b, PlanWish(crate::desktop::WishSize::All));
    pad_click(&mut b, SetThrow(ThrowArc::Loft));
    let toss = b
        .paint(vec![])
        .into_iter()
        .find(|(_, key, _)| key == "E")
        .unwrap()
        .2;
    pad_click(&mut b, toss);
    b.p.progress(3., b.p.game.time).unwrap();
    tap_pad(&mut b, "Esc");
    assert_eq!(b.p.panel, Panel::World);
    let waiting = b.p.game.clone();
    assert_eq!(waiting.junk_count(&b.p.data), 0);
    assert_eq!(waiting.pond.last.as_ref().unwrap().brass, 18);
    assert_eq!(waiting.amount("brass"), 20);
    assert_eq!(b.p.nearby().unwrap().0, "Collect your brass");
    for size in [[1280., 720.], [1440., 900.]] {
        b.size = size;
        for pad in [false, true] {
            b.p.controls.pad = pad;
            b.p.go(Panel::Journal);
            assert!(shows_copy(&mut b, "Collect your brass"));
            b.p.go(Panel::Board);
            assert!(shows_copy(&mut b, "18 BRASS ON SHORE"));
            let actions = b.paint(vec![]);
            assert!(actions.iter().any(|(_, k, a)| k == "E" && *a == WalkPond));
            assert!(actions.iter().any(|(_, _, a)| *a == Go(Panel::Tower)));
            assert!(actions.iter().any(|(_, _, a)| *a == Go(Panel::World)));
        }
    }
    tap_pad(&mut b, "E");
    b.walk(0.05);
    assert_eq!(b.p.panel, Panel::Pond);
    assert_eq!(b.p.game.pond, waiting.pond);
    pad_click(&mut b, Do(Cmd::CollectShore));
    assert_eq!(b.p.game.amount("brass"), 38);
    assert!(b.p.game.pond.shore.is_none());
    assert!(b.p.game.apply(&b.p.data, Cmd::CollectShore).is_err());
    assert_eq!(b.p.game.amount("brass"), 38);
    assert_eq!(town::suggestion(&b.p).2, Panel::Plots);

    // A smaller balance should still retrieve the pending return, then ask
    // for another trip only if the house remains out of reach.
    b.load(waiting.clone());
    b.p.game.store.insert("brass".into(), 1);
    assert_eq!(town::suggestion(&b.p).2, Panel::Pond);
    b.p.game.apply(&b.p.data, Cmd::CollectShore).unwrap();
    assert_eq!(town::suggestion(&b.p).2, Panel::Tower);
    b.load(waiting);
    b.p.game.store.insert("brass".into(), price);
    assert_eq!(town::suggestion(&b.p).2, Panel::Plots);
    b.p.game.proof_of_path = false;
    assert_ne!(town::suggestion(&b.p).2, Panel::Plots);

    b.load(ready.clone());
    let cast = ShoreCast {
        items: ready.junk(&b.p.data),
        aim: [179, 299],
        arc: ThrowArc::Skip,
        drop: false,
    };
    assert!(!cast.accepted());
    b.p.game.apply(&b.p.data, Cmd::Launch(cast)).unwrap();
    assert_eq!(town::suggestion(&b.p).0, "Recover your wish");
    assert_eq!(town::suggestion(&b.p).2, Panel::Pond);
    b.p.game.apply(&b.p.data, Cmd::CollectShore).unwrap();
    assert_eq!(b.p.game.store, ready.store);
    assert_eq!(town::suggestion(&b.p).0, "Venn’s pencilled roof");
}

#[test]
fn the_orrery_opens_with_the_glassworks_and_the_spare_is_optional() {
    let mut b = Bench::new();
    let c = Data::bundled().unwrap();
    let mut w = Walk::start(&c, 7);
    w.opening().unwrap();
    b.load(w.stops["return-proof"].clone());
    crate::proof::select(&mut b.p, "city-rescued");
    let mut base = b.p.game.clone();
    for cmd in [
        Cmd::Dismiss,
        Cmd::Travel("street".into()),
        Cmd::Focus(Person::Sela),
        Cmd::Travel("home".into()),
        Cmd::Lead(Person::Venn),
    ] {
        base.apply(&c, cmd).unwrap();
    }
    assert!(base.route_open(&c, Route::Orrery).is_err());
    let row = Route::ALL.iter().position(|&r| r == Route::Orrery).unwrap();
    let review = Action::OpenAt(Panel::Tower, row);
    b.load(base.clone());
    b.p.perform(review.clone()).unwrap();
    assert!(shows_copy(&mut b, "Build the glassworks"));
    b.p.perform(Action::Back).unwrap();
    assert_eq!(b.p.game, base);
    base.apply(&c, Cmd::Build(Project::Glassworks)).unwrap();
    assert_eq!(base.amount("lens"), 1);
    let description = &c.rules.items["lens"].use_text;
    assert!(description.contains("+6 Magic for the wearer"));
    assert!(description.contains("glassworks opens the Orrery"));
    for who in [
        None,
        Some(Person::Hero),
        Some(Person::Venn),
        Some(Person::Nella),
    ] {
        let mut trip = Walk::start(&c, 7);
        trip.game = base.clone();
        if let Some(person) = who {
            let before = base.fighter(&c, person);
            let proposed = base.compare(&c, person, "lens").unwrap();
            assert_eq!(proposed.magic, before.magic + 6);
            trip.act(Cmd::Equip(person, "lens".into())).unwrap();
            assert_eq!(trip.game.fighter(&c, person), proposed);
            let mut removed = trip.game.clone();
            removed.apply(&c, Cmd::Remove(person, Slot::Tool)).unwrap();
            assert_eq!(removed.fighter(&c, person), before);
            assert_eq!(removed.amount("lens"), 1);
            assert!(removed.route_open(&c, Route::Orrery).is_ok());
            removed.validate(&c).unwrap();
        }
        for second in [false, true] {
            assert_eq!(trip.game.has("read_dial"), second);
            assert!(!trip.game.has("sun_seen"));
            let cue = if second {
                "The other face"
            } else {
                "The spare lens is optional"
            };
            for size in [[1280., 720.], [1440., 900.], [2560., 1020.], [3440., 1440.]] {
                for pad in [false, true] {
                    b.load(trip.game.clone());
                    b.p.controls.pad = pad;
                    b.size = size;
                    b.p.go(Panel::Journal);
                    assert!(shows_copy(&mut b, cue), "{:?}", town::suggestion(&b.p));
                    b.p.go(Panel::Board);
                    assert!(shows_copy(&mut b, cue));
                    assert!(
                        b.paint(vec![])
                            .iter()
                            .any(|(_, key, a)| key == "E" && *a == review)
                    );
                    b.p.perform(review.clone()).unwrap();
                    assert_eq!(b.p.panel, Panel::Tower);
                    assert_eq!(Route::ALL[b.p.selected], Route::Orrery);
                    assert!(shows_copy(&mut b, "Enter The Orrery"));
                    b.p.perform(Action::Back).unwrap();
                    assert_eq!(b.p.panel, Panel::Board);
                    assert_eq!(b.p.game, trip.game);
                }
            }
            assert_eq!(trip.run(Route::Orrery).unwrap(), Reason::Passage);
        }
        assert!(trip.game.has("sun_seen"));
        trip.game.validate(&c).unwrap();
    }
}

fn activate_primary(b: &mut Bench, action: Action, input: &str) {
    let (r, _, _) = b
        .paint(vec![])
        .into_iter()
        .find(|(_, key, a)| key == "E" && *a == action)
        .unwrap_or_else(|| panic!("missing primary {action:?} on {:?}", b.p.panel));
    match input {
        "keys" => b.key("E"),
        "mouse" => b.click(r.center().x, r.center().y),
        "pad" => pad_click(b, action),
        _ => unreachable!(),
    }
}

#[test]
fn workbench_shortages_respect_the_missing_ingredient_and_open_gates() {
    use Action::OpenAt;
    use Panel::{Craft, Projects, Tower};
    let mut b = Bench::new();
    let c = Data::bundled().unwrap();
    let mut w = Walk::start(&c, 7);
    w.opening().unwrap();
    b.load(w.stops["return-proof"].clone());
    crate::proof::select(&mut b.p, "bench-short");
    let early = b.p.game.clone();
    assert_eq!(early.amount("brass"), 4);
    assert!(early.route_open(&c, Route::Orrery).is_err());
    b.key("E");
    assert_eq!(b.p.panel, Tower);
    assert_eq!(Route::ALL[b.p.selected], Route::FirstLight);
    b.key("Escape");
    assert_eq!(b.p.work_recipes()[b.p.page * 6 + b.p.selected], "blade");
    b.load(w.stops["return-proof"].clone());
    crate::proof::select(&mut b.p, "city-rescued");
    let mut trip = Walk::start(&c, 7);
    trip.game = b.p.game.clone();
    trip.series([
        Cmd::Dismiss,
        Cmd::Lead(Person::Venn),
        Cmd::Build(Project::Glassworks),
    ])
    .unwrap();
    let works = trip.game.clone();
    for _ in 0..2 {
        assert_eq!(trip.run(Route::Orrery).unwrap(), Reason::Passage);
    }
    let sun = trip.game;
    let mut attempts = 0;
    for base in [&early, &works, &sun] {
        for recipe in ["blade", "cuff"] {
            let rare = if recipe == "blade" { "polish" } else { "glass" };
            for deficit in 1..8 {
                for mint in [0, 4] {
                    let mut g = base.clone();
                    for (i, k) in ["brass", "ore", rare].into_iter().enumerate() {
                        let have =
                            c.rules.recipes[recipe].cost[k] - u32::from(deficit & (1 << i) != 0);
                        g.store.insert(k.into(), have);
                    }
                    g.store.insert("herb".into(), mint);
                    for size in [[1280., 720.], [1440., 900.], [2560., 1020.], [3440., 1440.]] {
                        for input in ["keys", "mouse", "pad"] {
                            b.load(g.clone());
                            b.p.controls.pad = input == "pad";
                            b.size = size;
                            let i =
                                b.p.work_recipes()
                                    .iter()
                                    .position(|&id| id == recipe)
                                    .unwrap();
                            b.p.perform(OpenAt(Craft, i)).unwrap();
                            let to =
                                |r| OpenAt(Tower, Route::ALL.iter().position(|&v| v == r).unwrap());
                            let (lead, action) = if deficit & 1 != 0 {
                                ("Lantern Wood for brass", to(Route::FirstLight))
                            } else if deficit & 2 != 0 {
                                ("Lantern Wood for iron ore", to(Route::FirstLight))
                            } else if !g.built(Project::Glassworks) {
                                let row =
                                    b.p.sites()
                                        .iter()
                                        .position(|&p| p == Project::Glassworks)
                                        .unwrap();
                                ("Review the glassworks first", OpenAt(Projects, row))
                            } else if rare == "glass" {
                                if g.has("sun_seen") {
                                    ("Rain Arcade for green glass", to(Route::Arcade))
                                } else {
                                    ("Read the sun in the Orrery first", to(Route::Orrery))
                                }
                            } else if mint >= 4 {
                                let row =
                                    b.p.work_recipes()
                                        .iter()
                                        .position(|&k| k == "polish")
                                        .unwrap();
                                ("View Fern polish recipe", OpenAt(Craft, row))
                            } else {
                                ("Orrery for Fern polish", to(Route::Orrery))
                            };
                            assert!(
                                shows_copy(&mut b, lead),
                                "{recipe} {deficit} {mint} {input} {lead}"
                            );
                            activate_primary(&mut b, action.clone(), input);
                            match b.p.panel {
                                Tower => g.route_open(&c, Route::ALL[b.p.selected]).unwrap(),
                                Projects => {
                                    assert_eq!(b.p.sites()[b.p.selected], Project::Glassworks)
                                }
                                Craft => assert_eq!(
                                    b.p.work_recipes()[b.p.page * 6 + b.p.selected],
                                    "polish"
                                ),
                                _ => panic!("Unexpected workbench handoff"),
                            }
                            if input == "pad" {
                                tap_pad(&mut b, "Esc");
                            } else {
                                b.key("Escape");
                            }
                            assert_eq!(b.p.panel, Craft);
                            assert_eq!(b.p.work_recipes()[b.p.page * 6 + b.p.selected], recipe);
                            assert_eq!(b.p.game, g);
                            attempts += 1;
                        }
                    }
                }
            }
        }
    }
    assert_eq!(attempts, 1008);
}

#[test]
fn people_points_to_selas_stall_after_rescue_and_keeps_the_workshop_separate() {
    use Action::{Approach, Go, WalkExit};
    use Panel::{Chart, Companions, Talk, World};
    let mut b = Bench::new();
    let c = Data::bundled().unwrap();
    let stall = c.door(c.home(), "street").unwrap();
    let mut checks = 0;
    for seed in 1..=11 {
        let mut w = Walk::start(&c, seed);
        w.opening().unwrap();
        b.load(w.stops["return-proof"].clone());
        crate::proof::select(&mut b.p, "city-tinker");
        b.p.go(Companions);
        assert!(shows_copy(&mut b, "Win one fight in Lantern Wood"));
        assert!(!shows_copy(&mut b, "Visit Sela on East Street"));
        b.load(w.stops["return-proof"].clone());
        crate::proof::select(&mut b.p, "people-stall");
        let row = b.p.selected;
        let mut home = b.p.game.clone();
        assert!(!home.sela_due && !home.people[&Person::Sela].met);
        for met in [false, true] {
            if met {
                home.apply(&c, Cmd::Travel("street".into())).unwrap();
                home.apply(&c, Cmd::Focus(Person::Sela)).unwrap();
                home.apply(&c, Cmd::Travel("home".into())).unwrap();
            }
            let mut place = home.clone();
            for door in ["", "street", "latch", "balcony"] {
                if !door.is_empty() {
                    place.apply(&c, Cmd::Travel(door.into())).unwrap();
                }
                place.validate(&c).unwrap();
                for size in [[1280., 720.], [1440., 900.], [2560., 1020.], [3440., 1440.]] {
                    for input in ["keys", "mouse", "pad"] {
                        b.load(place.clone());
                        b.p.controls.pad = input == "pad";
                        b.size = size;
                        b.p.perform(Action::OpenAt(Companions, row)).unwrap();
                        assert!(shows_copy(&mut b, "EAST STREET"));
                        assert!(!shows_copy(&mut b, "Find Copper field"));
                        let (label, action) = match door {
                            "" => ("Visit Sela on East Street", WalkExit("street".into())),
                            "street" => ("Walk to Sela", Approach(Person::Sela)),
                            _ => ("Find the tinker’s stall on the map", Go(Chart)),
                        };
                        assert!(shows_copy(&mut b, label));
                        activate_primary(&mut b, action, input);
                        assert_eq!(b.p.game, place);
                        match door {
                            "" => {
                                assert_eq!(b.p.panel, World);
                                assert_eq!(b.p.walker.door.as_deref(), Some("street"));
                                if seed == 7 {
                                    b.walk(1. / 30.);
                                    assert_eq!(b.p.game.here(), stall);
                                    assert!(b.p.actor_at(Person::Sela).is_some());
                                    assert_eq!(b.p.game.people[&Person::Sela].met, met);
                                } else {
                                    b.p.perform(Action::Back).unwrap();
                                    assert!(
                                        b.p.walker.path.is_empty() && b.p.walker.door.is_none()
                                    );
                                }
                            }
                            "street" => {
                                assert_eq!(b.p.walker.target, Some(Person::Sela));
                                if seed == 7 {
                                    b.walk(1. / 30.);
                                    assert_eq!(b.p.panel, Talk(Person::Sela));
                                }
                            }
                            _ => {
                                assert_eq!(b.p.panel, Chart);
                                if input == "pad" {
                                    tap_pad(&mut b, "Esc");
                                } else {
                                    b.key("Escape");
                                }
                                assert_eq!(b.p.panel, Companions);
                                assert_eq!(b.p.selected, row);
                                assert_eq!(b.p.game, place);
                            }
                        }
                        checks += 1;
                    }
                }
            }
        }
    }
    assert_eq!(checks, 1056);
}

#[test]
fn city_review_follows_the_named_destination_without_committing() {
    use Action::{Go, OpenAt};
    use Panel::{Board, Journal, Projects, Tower};
    let c = Data::bundled().unwrap();
    let mut w = Walk::start(&c, 7);
    w.full().unwrap();
    let mut b = Bench::new();
    b.load(w.stops["return-proof"].clone());
    crate::proof::select(&mut b.p, "city-rescued");
    let mut trip = Walk::start(&c, 7);
    trip.game = b.p.game.clone();
    trip.series([
        Cmd::Dismiss,
        Cmd::Travel("street".into()),
        Cmd::Focus(Person::Sela),
        Cmd::Travel("home".into()),
        Cmd::Lead(Person::Venn),
        Cmd::Build(Project::Glassworks),
    ])
    .unwrap();
    for _ in 0..2 {
        assert_eq!(trip.run(Route::Orrery).unwrap(), Reason::Passage);
    }
    // Leave the upstairs room unbuilt until after the bell. No granted stock,
    // edited progress flags or changes to the catalogue order.
    let mut late = Walk::start(&c, 7);
    late.game = w.stops["date"].clone();
    late.act(Cmd::Depart(Route::Arcade, false)).unwrap();
    for _ in 0..1200 {
        let Some(t) = &late.game.expedition else {
            break;
        };
        match t.phase {
            Phase::Offer { .. } => late.act(Cmd::Choose(2)).unwrap(),
            Phase::Wax { .. } => late.act(Cmd::Gather).unwrap(),
            Phase::Fight if t.enemy(&c).trick == first_light::Trick::Surge && t.flash => {
                late.act(Cmd::Flash).unwrap()
            }
            Phase::Fight if !t.helped && t.foe_hp > t.foe_max / 2 => late.act(Cmd::Assist).unwrap(),
            Phase::Crossing { .. } if t.wave(&c).foe == "tortoise" => {
                late.act(Cmd::Retreat).unwrap()
            }
            _ => late.ticks(15).unwrap(),
        }
    }
    late.act(Cmd::Dismiss).unwrap();
    let school = late.game.clone();
    assert_eq!(late.run(Route::School).unwrap(), Reason::Passage);
    let mut checks = 0;
    for (g, beat, label, route) in [
        (
            &trip.game,
            Moment::UnderRoof,
            "Review the Rain Arcade",
            Some(Route::Arcade),
        ),
        (
            &school,
            Moment::SchoolOpens,
            "Review the flooded school",
            Some(Route::School),
        ),
        (
            &w.stops["venn"],
            Moment::SchoolOpens,
            "Review the flooded school",
            Some(Route::School),
        ),
        (
            &w.stops["study"],
            Moment::SchoolOpens,
            "Review the flooded school",
            Some(Route::School),
        ),
        (
            &w.stops["mastery"],
            Moment::SchoolOpens,
            "Review the flooded school",
            Some(Route::School),
        ),
        (
            &late.game,
            Moment::SpareRoom,
            "Review the upstairs room",
            None,
        ),
    ] {
        g.validate(&c).unwrap();
        for size in [
            [1280., 720.],
            [1440., 900.],
            [1920., 1080.],
            [1600., 1200.],
            [2560., 1020.],
            [3440., 1440.],
        ] {
            for input in ["keys", "mouse", "pad"] {
                b.load(g.clone());
                b.p.controls.pad = input == "pad";
                b.size = size;
                let (view, row) = match route {
                    Some(r) => (Tower, Route::ALL.iter().position(|&v| v == r).unwrap()),
                    None => (
                        Projects,
                        b.p.sites()
                            .iter()
                            .position(|&v| v == Project::Bedroom)
                            .unwrap(),
                    ),
                };
                let story = &c.story[&beat];
                b.p.go(Journal);
                assert_eq!(
                    town::suggestion(&b.p),
                    (story.title.as_str(), story.text.as_str(), view.clone())
                );
                b.p.go(Board);
                assert!(shows_copy(&mut b, label), "{label} on {size:?}");
                let target = OpenAt(view.clone(), row);
                assert!(
                    b.paint(vec![])
                        .iter()
                        .any(|(_, _, a)| *a == Go(view.clone()))
                );
                activate_primary(&mut b, target.clone(), input);
                assert_eq!((b.p.panel.clone(), b.p.selected), (view, row));
                if let Some(r) = route {
                    g.route_open(&c, r).unwrap();
                    assert_eq!(Route::ALL[b.p.selected], r);
                    assert!(shows_copy(
                        &mut b,
                        &format!("Enter {}", c.road.routes[&r].title)
                    ));
                } else {
                    assert!(b.p.display_site(Project::Bedroom));
                    assert_eq!(b.p.sites()[b.p.selected], Project::Bedroom);
                    assert!(shows_copy(&mut b, "A room upstairs"));
                }
                assert_eq!(b.p.game, *g);
                if input == "pad" {
                    tap_pad(&mut b, "Esc");
                } else {
                    b.key("Escape");
                }
                assert_eq!(b.p.panel, Board);
                assert_eq!(b.p.game, *g);
                assert!(shows_copy(&mut b, label));
                checks += 1;
            }
        }
    }
    assert_eq!(checks, 108);
}

#[test]
fn plans_and_east_street_respect_the_current_wish_and_the_funded_roof() {
    use Action::{Do, Go, OpenAt, WalkPlot, WalkPond};
    use Panel::{Chart, Plots, Pond, Projects, Tower};
    let c = Data::bundled().unwrap();
    let mut w = Walk::start(&c, 7);
    w.opening().unwrap();
    let mut b = Bench::new();
    let lot = crate::presentation::land::plots::lot_for(Project::Stall);
    let home = &w.stops["return-proof"];
    b.load(home.clone());
    let site =
        b.p.sites()
            .iter()
            .position(|&p| p == Project::Stall)
            .unwrap();
    for (key, phrase) in [
        ("street-early", "Rain taps"),
        ("street-pickup", "Pick up the brass"),
        ("street-ready", "brass and wax are ready"),
    ] {
        b.load(
            w.stops[if key == "street-early" {
                "lantern"
            } else {
                "return-proof"
            }]
            .clone(),
        );
        crate::proof::select(&mut b.p, key);
        assert!(!b.p.at_pond());
        assert_eq!(b.p.display_site(Project::Stall), key != "street-early");
        for size in [
            [1024., 640.],
            [1280., 720.],
            [1440., 900.],
            [2560., 1020.],
            [3440., 1440.],
        ] {
            b.size = size;
            for pad in [false, true] {
                b.p.controls.pad = pad;
                assert!(shows_copy(&mut b, phrase), "{key} {size:?}");
                assert!(!shows_copy(&mut b, "Venn has marked"));
            }
        }
        b.p.perform(OpenAt(Projects, site)).unwrap();
        assert!(
            b.paint(vec![])
                .iter()
                .any(|(_, k, a)| k == "E" && *a == Go(Chart))
        );
    }
    for (key, title) in [
        ("plan-pickup", "Collect your brass"),
        ("plan-recover", "Recover your wish"),
    ] {
        b.load(home.clone());
        crate::proof::select(&mut b.p, key);
        let on_shore = b.p.game.clone();
        assert_eq!(on_shore.amount("brass"), 20);
        assert_eq!(
            on_shore.pond.shore.as_ref().unwrap().accepted(),
            key == "plan-pickup"
        );
        let junk = on_shore.pond.shore.as_ref().unwrap().items.clone();
        for size in [
            [1024., 640.],
            [1280., 720.],
            [1440., 900.],
            [2560., 1020.],
            [3440., 1440.],
        ] {
            b.size = size;
            for input in ["keys", "mouse", "pad"] {
                for compare in [false, true] {
                    b.load(on_shore.clone());
                    b.p.controls.pad = input == "pad";
                    if compare {
                        b.p.perform(OpenAt(Plots, lot)).unwrap();
                        b.key("C");
                    } else {
                        b.p.perform(OpenAt(Projects, site)).unwrap();
                    }
                    assert_eq!(b.p.panel, Projects);
                    assert_eq!(b.p.selected, site);
                    assert!(shows_copy(&mut b, title));
                    assert_eq!(b.p.game, on_shore);
                    activate_primary(&mut b, WalkPond, input);
                    b.walk(0.05);
                    assert_eq!(b.p.panel, Pond);
                    assert_eq!(b.p.game.pond, on_shore.pond);
                    activate_primary(&mut b, Do(Cmd::CollectShore), input);
                    assert!(b.p.game.pond.shore.is_none());
                    assert_eq!(
                        b.p.game.amount("brass"),
                        if key == "plan-pickup" { 38 } else { 20 }
                    );
                    if key == "plan-recover" {
                        assert_eq!(b.p.game.junk(&c), junk);
                    }
                    assert!(b.p.game.apply(&c, Cmd::CollectShore).is_err());
                }
            }
        }
        // Balance controls isolate the resource gate, without changing the pending cast.
        for (brass, wax, expected) in [
            (20, 2, WalkPond),
            (24, 2, WalkPlot(lot)),
            (24, 1, Go(Tower)),
        ] {
            b.load(on_shore.clone());
            b.p.game.store.insert("brass".into(), brass);
            b.p.game.store.insert("wax".into(), wax);
            b.p.game
                .store
                .insert(junk.keys().next().unwrap().clone(), 1);
            b.p.perform(OpenAt(Projects, site)).unwrap();
            assert!(
                b.paint(vec![])
                    .iter()
                    .any(|(_, k, a)| k == "E" && *a == expected)
            );
        }
    }
}

#[test]
fn family_remembers_the_invitation_through_switches_and_independent_waits() {
    use Class::{Bellweaver, Guard, Lensmaker, Warden};
    use Panel::{Classes, Family};
    use Person::{Nella, Sela, Venn};
    let c = Data::bundled().unwrap();
    let mut w = Walk::start(&c, 7);
    w.full().unwrap();
    let mut b = Bench::new();
    let pair = |hero, partner| {
        format!(
            "AT INVITATION  /  {}    +    {}",
            c.role_name(hero).to_uppercase(),
            c.role_name(partner).to_uppercase()
        )
    };
    b.load(w.stops["waiting"].clone());
    crate::proof::select(&mut b.p, "waiting-switched");
    assert!(shows_copy(&mut b, &pair(Warden, Lensmaker)));
    assert!(shows_copy(&mut b, "Warrior and Cleric."));
    assert_eq!(b.p.game.hero, Bellweaver);
    let pending = b.p.game.people[&Nella].expecting.clone().unwrap();
    // Replay the change in the class book itself, then Back to the same parent.
    for cl in [Warden, Bellweaver] {
        b.key("S");
        assert_eq!(b.p.panel, Classes);
        let index = b.p.study_rows().iter().position(|e| *e == cl).unwrap();
        b.key(digit(index));
        activate_primary(&mut b, Action::Do(Cmd::Switch(cl)), "keys");
        assert_eq!(b.p.game.hero, cl);
        b.key("Escape");
        assert_eq!(b.p.panel, Family);
        assert!(shows_copy(&mut b, &pair(Warden, Lensmaker)));
        assert_eq!(b.p.game.people[&Nella].expecting.as_ref(), Some(&pending));
    }
    let path = std::env::temp_dir().join(format!(
        "first-light-invitation-{}-{}.ron",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    b.p.game.save(&path).unwrap();
    let restored = Game::load(&c, &path).unwrap();
    std::fs::remove_file(path).unwrap();
    b.load(restored);
    b.p.go(Family);
    b.p.progress(0., pending.due - 1).unwrap();
    assert!(shows_copy(&mut b, &pair(Warden, Lensmaker)));
    b.p.progress(0., pending.due).unwrap();
    let kid = b.p.game.children.last().unwrap();
    assert_eq!(
        (kid.id, kid.hero, kid.partner, kid.class),
        (pending.id, Warden, Lensmaker, Bellweaver)
    );
    assert!(!shows_copy(&mut b, "AT INVITATION"));
    b.p.game.apply(&c, Cmd::Welcome(pending.id)).unwrap();
    b.p.go(Family);
    assert!(shows_copy(&mut b, "YOU  /  BARD    +    CLERIC"));
    b.p.game.apply(&c, Cmd::Invite(Nella)).unwrap();
    assert!(shows_copy(&mut b, &pair(Bellweaver, Lensmaker)));
    b.p.game.validate(&c).unwrap();
    // Two staggered commitments capture different hero classes.
    let mut g = w.stops["venn"].clone();
    g.apply(&c, Cmd::Invite(Venn)).unwrap();
    g.sync_clock(&c, g.time + 17);
    g.apply(&c, Cmd::Switch(Warden)).unwrap();
    g.apply(&c, Cmd::Invite(Nella)).unwrap();
    let due = g.people[&Venn].expecting.as_ref().unwrap().due;
    g.validate(&c).unwrap();
    b.load(g);
    b.p.go(Family);
    assert!(shows_copy(&mut b, &pair(Warden, Lensmaker)));
    b.p.selected = 1;
    assert!(shows_copy(&mut b, &pair(Bellweaver, Guard)));
    b.p.progress(0., due).unwrap();
    assert!(b.p.game.people[&Venn].expecting.is_none());
    assert_eq!(
        b.p.game.people[&Nella].expecting.as_ref().unwrap().due,
        due + 17
    );
    assert!(shows_copy(&mut b, &pair(Warden, Lensmaker)));
    // Isolated presentation matrix. These are modeled combinations, not earned unlocks.
    let mut combinations = 0;
    for who in [Nella, Venn, Sela] {
        let partner = c.people[&who].class;
        for &saved in c.rules.classes.keys() {
            for &current in c.rules.classes.keys() {
                let mut g = w.stops["waiting"].clone();
                let mut wait = g.people.get_mut(&Nella).unwrap().expecting.take().unwrap();
                wait.hero = saved;
                wait.partner = partner;
                g.people.get_mut(&who).unwrap().expecting = Some(wait);
                g.hero = current;
                b.load(g);
                b.p.go(Family);
                for size in [
                    [1024., 640.],
                    [1280., 720.],
                    [1440., 900.],
                    [2560., 1020.],
                    [3440., 1440.],
                ] {
                    b.size = size;
                    for pad in [false, true] {
                        b.p.controls.pad = pad;
                        assert!(shows_copy(&mut b, &pair(saved, partner)));
                        assert!(shows_copy(
                            &mut b,
                            &format!("{} and {}.", c.role_name(saved), c.role_name(partner))
                        ));
                    }
                }
                combinations += 1;
            }
        }
    }
    assert_eq!(combinations, 192);
}

#[test]
fn people_and_the_stall_plan_agree_across_wish_states() {
    let c = Data::bundled().unwrap();
    let mut w = Walk::start(&c, 7);
    w.opening().unwrap();
    let mut b = Bench::new();
    for (key, clue, button) in [
        ("people-trade", "Trade it for brass", "Trade junk for brass"),
        ("people-pickup", "Pick up the brass", "Collect your brass"),
        (
            "people-recover",
            "Pick it up at the wishing pond",
            "Recover your wish",
        ),
        (
            "people-ready",
            "brass and wax are ready",
            "Walk to Copper field",
        ),
        ("people-due", "bring Sela back", ""),
    ] {
        for size in [
            [1024., 640.],
            [1280., 720.],
            [1440., 900.],
            [2560., 1020.],
            [3440., 1440.],
        ] {
            for mode in ["keys", "mouse", "pad"] {
                b.p.controls = Default::default();
                b.load(w.stops["return-proof"].clone());
                b.size = size;
                crate::proof::select(&mut b.p, key);
                assert_eq!(b.p.panel, Panel::Companions);
                b.p.game.validate(&c).unwrap();
                b.p.controls.pad = mode == "pad";
                let before = b.p.game.clone();
                let row = b.p.selected;
                assert!(shows_copy(&mut b, clue));
                let (area, _, action) = b.paint(vec![]).into_iter().find(|x| x.1 == "P").unwrap();
                match mode {
                    "keys" => b.key("P"),
                    "mouse" => b.click(area.center().x, area.center().y),
                    _ => pad_click(&mut b, action),
                }
                if key == "people-due" {
                    assert_eq!(b.p.panel, Panel::Tower);
                } else {
                    assert_eq!(b.p.panel, Panel::Projects);
                    assert_eq!(b.p.sites()[b.p.selected], Project::Stall);
                    assert!(shows_copy(&mut b, button));
                }
                assert_eq!(b.p.game, before);
                if mode == "pad" {
                    tap_pad(&mut b, "Esc");
                } else {
                    b.key("Esc");
                }
                assert_eq!(b.p.panel, Panel::Companions);
                assert_eq!(b.p.selected, row);
                assert_eq!(b.p.game, before);
                assert!(shows_copy(&mut b, clue));
            }
        }
    }
    // Keep the brass balance separate from both the offering and wax.
    b.p.controls = Default::default();
    b.load(w.stops["return-proof"].clone());
    crate::proof::select(&mut b.p, "people-ready");
    b.p.game.store.insert("wax".into(), 1);
    assert!(shows_copy(&mut b, "Bring wax"));
    b.p.game.store.insert("brass".into(), 20);
    assert_eq!(b.p.game.junk_count(&c), 0);
    assert!(shows_copy(&mut b, "Collect junk"));
}

#[test]
fn fire_boosts_auto_hits_and_keeps_the_timed_strike_separate() {
    let mut b = Bench::new();
    let data = Data::bundled().unwrap();
    let mut walk = Walk::start(&data, 7);
    walk.opening().unwrap();
    for (key, turn, neighbor) in [
        ("road-2", Turn::Straight, "All +5 Guard"),
        ("road-21", Turn::Right, "Catch +10 pts"),
    ] {
        b.load(crate::proof::state(&mut walk.stops, key).unwrap());
        crate::proof::select(&mut b.p, key);
        for panel in [Panel::World, Panel::WindowRoads] {
            b.p.go(panel.clone());
            for size in [[1024., 640.], [1280., 720.], [1440., 900.], [3440., 1440.]] {
                b.size = size;
                for pad in [false, true] {
                    b.p.controls.pad = pad;
                    if panel == Panel::World {
                        assert!(shows_copy(&mut b, "Auto hits +2"));
                        assert!(shows_copy(&mut b, neighbor));
                        if turn == Turn::Right {
                            assert!(shows_copy(&mut b, "Time a gold strike for Rear +14 Guard"));
                        }
                    } else {
                        assert!(shows_copy(
                            &mut b,
                            "Party Auto hits deal 2 more damage. Strike is unchanged."
                        ));
                    }
                }
            }
        }

        let mut fire = b.p.game.clone();
        fire.apply(&data, Cmd::Steer(turn)).unwrap();
        for _ in 0..60 * HZ {
            if fire.expedition.as_ref().unwrap().phase == Phase::Fight {
                break;
            }
            fire.advance(&data, 1).unwrap();
        }
        let fight = fire.expedition.as_ref().unwrap();
        assert_eq!(fight.phase, Phase::Fight);
        assert!(fight.has_boon(Boon::Fire));
        fire.validate(&data).unwrap();

        // Hold the party, target, clock and damage rolls constant.
        let mut control = fire.clone();
        control
            .expedition
            .as_mut()
            .unwrap()
            .trail
            .last_mut()
            .unwrap()
            .story
            .as_mut()
            .unwrap()
            .benefit = None;
        let damage = |mut g: Game| {
            let hp = |g: &Game| g.expedition.as_ref().unwrap().foe_hp;
            let start = hp(&g);
            let strike = |mut g: Game| {
                g.apply(&data, Cmd::Assist).unwrap();
                start - hp(&g)
            };
            assert_ne!(g.expedition.as_ref().unwrap().seam_in(), Some(0));
            let manual = strike(g.clone());
            let ticks = g.expedition.as_ref().unwrap().seam_in().unwrap();
            g.advance(&data, ticks).unwrap();
            assert_eq!(hp(&g), start);
            assert_eq!(g.expedition.as_ref().unwrap().seam_in(), Some(0));
            let timed = strike(g.clone());
            for _ in 0..10 * HZ {
                g.advance(&data, 1).unwrap();
                if hp(&g) < start {
                    break;
                }
            }
            (manual, timed, start - hp(&g))
        };
        let (ordinary, timed, auto) = damage(control);
        assert!(ordinary > 0 && timed > ordinary && auto > 0);
        assert_eq!(damage(fire), (ordinary, timed, auto + 2));
    }
}
