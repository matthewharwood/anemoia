use super::*;

fn key_action(b: &mut Bench, k: &str) -> Action {
    b.paint(vec![])
        .into_iter()
        .find(|(_, key, _)| key == k)
        .unwrap_or_else(|| panic!("missing {k} on {:?}", b.p.panel))
        .2
}

fn select_creature(b: &mut Bench, id: u64) {
    let n = b.p.game.captures.keys().position(|i| *i == id).unwrap();
    while b.p.page < n / 6 {
        b.key("X")
    }
    while b.p.page > n / 6 {
        b.key("Z")
    }
    b.key(digit(n % 6));
}

#[test]
fn keeper_return_keeps_live_marks_and_releases_consumed_parents() {
    use Panel::*;
    use bevy::prelude::GamepadButton::East;
    let mut b = Bench::new();
    let mut w = Walk::start(&b.p.data, 7);
    w.full().unwrap();
    let start = w.stops["case"].clone();
    drop(w);
    for mode in ["keys", "pointer", "controller"] {
        b.p.controls = Default::default();
        b.load(start.clone());
        b.p.go(Case);
        select_creature(&mut b, 9);
        b.key("Q");
        for id in [1, 6] {
            select_creature(&mut b, id);
            assert_eq!(key_action(&mut b, "Q"), Action::Mark(id));
            b.key("Q");
        }
        b.key("E");
        b.key("Q");
        assert_eq!(b.p.marks, [1, 6]);
        assert_eq!(b.p.game, start);
        b.key("E");
        b.key("E");
        assert_eq!(b.p.panel, Book);
        let result = b.p.game.clone();
        assert_eq!(result.book.len(), start.book.len() + 1);
        assert_eq!(result.captures[&10].parents, Some((1, 6)));
        match mode {
            "pointer" => {
                let r = b
                    .paint(vec![])
                    .into_iter()
                    .find(|v| v.2 == Action::Back)
                    .unwrap()
                    .0;
                b.click(r.center().x, r.center().y);
            }
            "controller" => {
                let mut pad = device::PadInput::new();
                b.p.controls.pad = true;
                pad.paint(&mut b);
                for held in [1., 0.] {
                    pad.button(East, held);
                    pad.paint(&mut b);
                    b.p.progress(0., b.p.game.time).unwrap();
                }
            }
            _ => b.key("Esc"),
        }
        assert_eq!(b.p.panel, Keeper, "{mode}");
        assert!(b.p.marks.is_empty(), "{mode} {:?}", b.p.marks);
        for id in [4, 9] {
            select_creature(&mut b, id);
            b.key("Q");
        }
        assert_eq!(b.p.marks, [4, 9]);
        assert_eq!(key_action(&mut b, "E"), Action::Go(ConfirmBreed(4, 9)));
        b.key("E");
        b.key("Esc");
        assert_eq!(b.p.marks, [4, 9]);
        b.key("Esc");
        assert_eq!(b.p.panel, Case);
        assert_eq!(
            result.captures.keys().nth(b.p.page * 6 + b.p.selected),
            Some(&9)
        );
        b.key("Esc");
        assert_eq!(b.p.panel, World);
        assert_eq!(b.p.game, result);
    }
}

#[test]
fn fitted_creature_back_restores_the_case_without_a_second_keeper() {
    use Panel::*;
    let mut b = Bench::new();
    let mut w = Walk::start(&b.p.data, 7);
    w.full().unwrap();
    let g = w.stops["case"].clone();
    drop(w);
    b.load(g.clone());
    b.p.go(Case);
    select_creature(&mut b, 7);
    b.key("Q");
    select_creature(&mut b, 3);
    assert!(g.captures[&3].fitted.is_some());
    b.key("Q");
    assert_eq!(b.p.panel, Case);
    assert_eq!(b.p.page, 1);
    b.key("Esc");
    assert_eq!(b.p.panel, World);
    b.p.go(Keeper);
    select_creature(&mut b, 3);
    b.key("Q");
    assert_eq!(b.p.panel, Case);
    assert_eq!(b.p.game, g);
}

#[test]
fn a_new_discovery_keeps_the_older_book_entry_selected_on_back() {
    use Panel::*;
    let mut b = Bench::new();
    let mut w = Walk::start(&b.p.data, 7);
    w.full().unwrap();
    let start = w.stops["case"].clone();
    drop(w);
    b.load(start);
    b.p.go(Keeper);
    for pair in [[1, 6], [4, 9]] {
        for id in pair {
            select_creature(&mut b, id);
            b.key("Q");
        }
        b.key("E");
        b.key("E");
        assert_eq!(b.p.panel, Book);
        if pair == [1, 6] {
            b.key("Q");
            assert_eq!(b.p.panel, Keeper);
        }
    }
    let committed = b.p.game.clone();
    b.key("Esc");
    assert_eq!(b.p.panel, Keeper);
    assert!(b.p.marks.is_empty());
    b.key("Esc");
    assert_eq!(b.p.panel, Book);
    let saved =
        b.p.game
            .book
            .iter()
            .rev()
            .nth(b.p.page * 6 + b.p.selected)
            .unwrap();
    assert_eq!(saved.offspring, 10);
    assert_eq!(b.p.game, committed);
}

fn pad_press(b: &mut Bench, pad: &mut device::PadInput, key: bevy::prelude::GamepadButton) {
    for held in [1., 1., 0.] {
        pad.button(key, held);
        pad.paint(b);
        b.p.progress(0., b.p.game.time).unwrap();
    }
}

#[test]
fn city_shortcut_respects_a_review_only_bag_and_its_caller() {
    use Panel::*;
    use bevy::prelude::GamepadButton::*;
    let mut b = Bench::new();
    let mut w = Walk::start(&b.p.data, 7);
    w.full().unwrap();
    let start = w.stops["case"].clone();
    drop(w);
    for caller in [
        World,
        ConfirmBreed(1, 6),
        Talk(Person::Nella),
        Pond,
        Profile(Person::Nella),
        Compare(Person::Nella, Person::Hero),
    ] {
        b.p.controls = Default::default();
        b.load(start.clone());
        match caller {
            World => {}
            ConfirmBreed(..) => {
                b.p.go(Keeper);
                for id in [1, 6] {
                    select_creature(&mut b, id);
                    b.key("Q");
                }
                b.key("E");
            }
            _ => b.p.go(caller.clone()),
        }
        assert_eq!(b.p.panel, caller);
        let line = b.p.line;
        b.key("I");
        assert_eq!(b.p.panel, Stores);
        assert_eq!(b.p.inspecting_bag(), caller != World);
        let mut pad = device::PadInput::new();
        b.p.controls.pad = true;
        pad.paint(&mut b);
        pad_press(&mut b, &mut pad, North);
        if caller == World {
            assert_eq!(b.p.panel, Board);
            pad_press(&mut b, &mut pad, North);
        } else {
            assert_eq!(b.p.panel, Stores, "{caller:?}");
            pad_press(&mut b, &mut pad, RightTrigger2);
            pad_press(&mut b, &mut pad, LeftTrigger2);
            pad_press(&mut b, &mut pad, Start);
            assert_eq!(b.p.panel, Help);
            pad_press(&mut b, &mut pad, Start);
            pad_press(&mut b, &mut pad, North);
        }
        assert_eq!(b.p.panel, Stores, "{caller:?}");
        pad_press(&mut b, &mut pad, East);
        assert_eq!(b.p.panel, caller);
        assert_eq!(b.p.line, line);
        assert_eq!(b.p.game, start);
        if matches!(caller, ConfirmBreed(..)) {
            b.key("Esc");
            assert_eq!(b.p.panel, Keeper);
            assert_eq!(b.p.marks, [1, 6]);
        }
    }
}

#[test]
fn inspect_then_return_preserves_the_decision_across_focus_and_reload_shortcuts() {
    use Panel::*;
    let mut b = Bench::new();
    let mut w = Walk::start(&b.p.data, 7);
    w.full().unwrap();
    let start = w.stops["case"].clone();
    drop(w);
    for caller in [ConfirmBreed(1, 6), Talk(Person::Nella)] {
        b.load(start.clone());
        b.p.go(caller.clone());
        let line = b.p.line;
        for close in ["I", "E", "Esc", "click"] {
            b.key("I");
            let revision = b.p.revision;
            b.key("F5");
            assert_eq!(b.p.panel, Stores, "{caller:?}");
            assert_eq!(b.p.revision, revision);
            b.key("F1");
            assert_eq!(b.p.panel, Help);
            b.key("Esc");
            assert_eq!(b.p.panel, Stores);
            let button = b
                .paint(
                    [true, false]
                        .map(|pressed| Event::Key {
                            key: Key::Tab,
                            physical_key: Some(Key::Tab),
                            pressed,
                            repeat: false,
                            modifiers: Default::default(),
                        })
                        .into(),
                )
                .into_iter()
                .find(|v| v.1 == "E")
                .unwrap()
                .0
                .center();
            assert!(b.p.pending.is_none());
            assert!(b.p.hotkey.is_some());
            if close == "click" {
                b.click(button.x, button.y)
            } else {
                b.key(close)
            }
            assert_eq!(b.p.panel, caller, "{close}");
            assert_eq!(b.p.line, line);
            assert_eq!(b.p.game, start);
        }
    }
    b.load(start);
    b.key("I");
    let revision = b.p.revision;
    b.key("F5");
    assert_eq!(b.p.revision, revision + 1);
    assert_eq!(b.p.panel, World);
}

fn family_deadline(p: &Play) -> Game {
    use first_light::{Command::*, Person::Nella};
    let mut w = Walk::start(&p.data, 7);
    w.opening().unwrap();
    w.game = w.stops["party"].clone();
    for _ in 0..5 {
        if w.game.amount("brass") >= 40 && w.game.amount("wax") >= 4 {
            break;
        }
        w.run(Route::FirstLight).unwrap();
    }
    w.talk(Nella, p.data.rules.maximum).unwrap();
    w.act(Build(Project::Bedroom)).unwrap();
    w.act(Invite(Nella)).unwrap();
    let due = w.game.people[&Nella].expecting.as_ref().unwrap().due;
    w.wait(due - w.game.time - 1).unwrap();
    w.game
}

fn ward_center(b: &mut Bench, g: Game) {
    b.p.controls = Default::default();
    b.load(g);
    b.p.walker.eye.x = 1.;
    b.p.walker.eye.z = -6.;
    assert!(matches!(b.p.nearby(), Some((_, Action::Go(Panel::Board)))));
}

#[test]
fn ward_talk_after_back_offers_the_closest_resident_in_reach() {
    let mut b = Bench::new();
    let mut w = Walk::start(&b.p.data, 7);
    w.opening().unwrap();
    let home = w.stops["lantern"].clone();
    drop(w);
    for who in [Person::Venn, Person::Kiva, Person::Nella] {
        b.load(home.clone());
        b.p.perform(Action::Approach(who)).unwrap();
        b.walk(1. / 60.);
        assert_eq!(b.p.panel, Panel::Talk(who));
        b.key("Escape");
        assert_eq!(b.p.panel, Panel::World);
        assert_eq!(key_action(&mut b, "E"), Action::Do(Cmd::Focus(who)));
        b.key("E");
        assert_eq!(b.p.panel, Panel::Talk(who));
    }
}

#[test]
fn ward_action_follows_new_arrivals_without_erasing_stall_or_local_options() {
    use Panel::*;
    use bevy::prelude::GamepadButton::South;
    use first_light::Command::*;
    let mut b = Bench::new();
    let waiting = family_deadline(&b.p);
    for state in ["funded", "short", "built"] {
        let mut g = waiting.clone();
        match state {
            "short" => {
                g.store.remove("wax");
            }
            "built" => g.apply(&b.p.data, Build(Project::Stall)).unwrap(),
            _ => {}
        }
        g.validate(&b.p.data).unwrap();
        ward_center(&mut b, g.clone());
        let before = key_action(&mut b, "E");
        if state == "funded" {
            assert!(matches!(before, Action::WalkPlot(_)));
        } else {
            assert_eq!(before, Action::Go(Tower));
        }
        g.sync_clock(&b.p.data, g.time + 1);
        let id = g.children[0].id;
        ward_center(&mut b, g.clone());
        b.p.walker.eye = crate::presentation::land::SHORE;
        assert_eq!(key_action(&mut b, "E"), Action::Go(Pond));
        let gate =
            b.p.data
                .world
                .get(g.here())
                .unwrap()
                .exits
                .iter()
                .find(|e| e.key == "grove")
                .unwrap();
        b.p.walker.eye = gate.at.into();
        assert_eq!(key_action(&mut b, "E"), Action::Go(Tower));
        for input in ["keys", "pointer", "pad"] {
            ward_center(&mut b, g.clone());
            assert_eq!(town::suggestion(&b.p).2, Family);
            assert_eq!(key_action(&mut b, "E"), Action::Go(Family), "{state}");
            match input {
                "pointer" => {
                    let r = b
                        .paint(vec![])
                        .into_iter()
                        .find(|v| v.1 == "E")
                        .unwrap()
                        .0
                        .center();
                    b.click(r.x, r.y);
                }
                "pad" => {
                    let mut pad = device::PadInput::new();
                    b.p.controls.pad = true;
                    pad.paint(&mut b);
                    pad_press(&mut b, &mut pad, South);
                }
                _ => b.key("E"),
            }
            assert_eq!(b.p.panel, Family, "{state} {input}");
            assert_eq!(b.p.game, g);
            assert_eq!(key_action(&mut b, "E"), Action::Do(Welcome(id)));
            b.key("Esc");
            assert_eq!(b.p.panel, World);
            b.p.go(Board);
            assert_eq!(key_action(&mut b, "E"), Action::Go(Family));
            b.key("E");
            b.key("E");
            assert_eq!(b.p.panel, Arrival(id));
            assert!(b.p.game.children[0].received);
            assert_eq!(b.p.game.children.len(), 1);
            let after = b.p.game.clone();
            ward_center(&mut b, after);
            assert_eq!(key_action(&mut b, "E"), before);
        }
    }
}

#[test]
fn family_returns_follow_the_child_through_growth_study_and_a_page_change() {
    use Panel::*;
    use bevy::prelude::GamepadButton::{East, South};
    use first_light::{Command::*, Person::*};
    let mut b = Bench::new();
    let mut w = Walk::start(&b.p.data, 7);
    w.full().unwrap();
    let mut g = w.stops["venn"].clone();
    let iris = g.children[0].id;
    for extra in 0..=4 {
        if extra > 0 {
            g.apply(&b.p.data, Invite(Nella)).unwrap();
            g.sync_clock(&b.p.data, g.time + WAIT);
            let id = g.children.last().unwrap().id;
            g.apply(&b.p.data, Welcome(id)).unwrap();
        }
        g.validate(&b.p.data).unwrap();
        for back in ["Q", "Esc", "click", "pad"] {
            b.p.controls = Default::default();
            b.load(g.clone());
            b.p.go(Family);
            let i =
                b.p.family_rows()
                    .iter()
                    .position(|r| matches!(r,crate::desktop::FamilyRow::Child(c) if c.id==iris))
                    .unwrap();
            for parent in [Nella, Venn, Sela, Kiva] {
                assert!(b.p.family_rows()[..i].iter().any(
                    |row| matches!(row,crate::desktop::FamilyRow::Parent(who) if *who == parent)
                ));
            }
            assert_eq!(i, 4 + extra);
            if extra == 4 {
                assert!(i >= 6);
            }
            for _ in 0..i / 6 {
                b.key("X");
            }
            b.key(digit(i % 6));
            b.key("E");
            assert_eq!(b.p.panel, Arrival(iris));
            b.key("G");
            assert_eq!(b.p.panel, Growth(iris));
            b.key("E");
            assert_eq!(b.p.panel, Arrival(iris));
            b.key("E");
            assert_eq!(b.p.panel, Classes);
            assert_eq!(
                b.p.study_rows()[b.p.page * 5 + b.p.selected],
                g.children[0].class
            );
            b.key("Esc");
            assert_eq!(b.p.panel, Arrival(iris));
            match back {
                "pad" => {
                    let mut pad = device::PadInput::new();
                    b.p.controls.pad = true;
                    pad.paint(&mut b);
                    pad_press(&mut b, &mut pad, East);
                    assert_eq!(b.p.panel, Family);
                    assert_eq!(b.p.page * 6 + b.p.selected, i);
                    pad_press(&mut b, &mut pad, South);
                    assert_eq!(b.p.panel, Arrival(iris));
                    pad_press(&mut b, &mut pad, East);
                }
                "click" => {
                    let r = b
                        .paint(vec![])
                        .into_iter()
                        .find(|(_, k, _)| k == "Q")
                        .unwrap()
                        .0
                        .center();
                    b.click(r.x, r.y);
                }
                _ => b.key(back),
            }
            assert_eq!(b.p.panel, Family);
            assert_eq!(b.p.page * 6 + b.p.selected, i);
            assert_eq!(key_action(&mut b, "E"), Action::Go(Arrival(iris)));
            b.key("Esc");
            assert_eq!(b.p.panel, World);
            assert_eq!(b.p.game, g);
        }
    }
}

#[test]
fn concurrent_arrivals_and_a_committed_invitation_have_one_return_each() {
    use Panel::*;
    use first_light::{Command::*, Person::*};
    let mut b = Bench::new();
    let mut w = Walk::start(&b.p.data, 7);
    w.full().unwrap();
    let mut g = w.stops["venn"].clone();
    for p in [Nella, Venn] {
        b.load(g.clone());
        b.p.go(Family);
        let i =
            b.p.family_rows()
                .iter()
                .position(|r| matches!(r,crate::desktop::FamilyRow::Parent(q) if *q==p))
                .unwrap();
        b.key(digit(i));
        b.key("E");
        assert_eq!(b.p.panel, ConfirmInvite(p));
        b.key("Q");
        assert_eq!(b.p.panel, Family);
        assert_eq!(b.p.selected, i);
        assert_eq!(b.p.game, g);
        b.key("E");
        b.key("E");
        assert_eq!(b.p.panel, Family);
        assert!(
            matches!(b.p.family_rows()[b.p.selected],crate::desktop::FamilyRow::Parent(q) if q==p)
        );
        g.apply(&b.p.data, Invite(p)).unwrap();
        b.key("Esc");
        assert_eq!(b.p.panel, World);
        assert_eq!(b.p.game, g);
    }
    g.sync_clock(&b.p.data, g.time + WAIT);
    let due = g
        .children
        .iter()
        .rev()
        .filter(|ch| !ch.received)
        .map(|ch| ch.id)
        .collect::<Vec<_>>();
    assert_eq!(due.len(), 2);
    for id in due {
        ward_center(&mut b, g.clone());
        assert_eq!(key_action(&mut b, "E"), Action::Go(Family));
        b.key("E");
        assert_eq!(key_action(&mut b, "E"), Action::Do(Welcome(id)));
        b.key("E");
        g.apply(&b.p.data, Welcome(id)).unwrap();
        assert_eq!(b.p.panel, Arrival(id));
        b.key("Esc");
        assert_eq!(b.p.panel, Family);
        // Even on the first returned frame, Enter reopens this child and never replays Welcome.
        b.key("Enter");
        assert_eq!(b.p.panel, Arrival(id));
        b.key("Q");
        b.key("Esc");
        assert_eq!(b.p.panel, World);
        assert_eq!(b.p.game, g);
        g.validate(&b.p.data).unwrap();
    }
    assert_ne!(town::suggestion(&b.p).2, Family);
}

#[test]
fn keeper_and_book_leave_room_for_both_debits_on_a_quick_return() {
    use Panel::*;
    let mut b = Bench::new();
    let mut w = Walk::start(&b.p.data, 7);
    w.full().unwrap();
    let start = w.stops["case"].clone();
    b.load(start.clone());
    b.p.go(Keeper);
    for id in [1, 6] {
        select_creature(&mut b, id);
        b.key("Q");
    }
    b.key("E");
    b.key("Q");
    assert!(b.p.payments.is_empty());
    assert_eq!(b.p.game, start);
    b.key("E");
    b.key("E");
    assert_eq!(b.p.panel, Book);
    let result = b.p.game.clone();
    let paid = b.p.payments[0].at;
    for (panel, headline) in [(Book, "The keeper’s book"), (Keeper, "Choose a pair")] {
        if panel == Keeper {
            // The expiry samples above are snapshots. Commit Back at the live replay time.
            b.p.real_time = paid + 0.6;
            b.key("Esc");
        }
        assert_eq!(b.p.panel, panel);
        for [w, h] in [[1024., 640.], [1280., 720.], [1440., 900.], [3440., 1440.]] {
            for age in [0.27, 0.8, 1.2, 1.84, 2.3] {
                b.p.real_time = paid + age;
                let screen = Rect::from_min_size(Pos2::ZERO, [w, h].into());
                b.ctx.begin_pass(RawInput {
                    screen_rect: Some(screen),
                    ..Default::default()
                });
                let mut u = Pad::new(&b.p, &b.ctx, &b.resources);
                scene(&mut u, &b.p);
                let mut title = None;
                let mut receipt = None;
                let mut details = Vec::new();
                for shape in b.ctx.end_pass().shapes {
                    match shape.shape {
                        egui::Shape::Mesh(m) => {
                            let r = m.calc_bounds();
                            if (r.width() / u.scale - 250.).abs() < 0.1
                                && (r.height() / u.scale - 89.).abs() < 0.1
                            {
                                receipt = Some(r);
                            }
                        }
                        egui::Shape::Text(t) => {
                            let r = Rect::from_min_size(t.pos, t.galley.size());
                            let label = t.galley.text();
                            if label == headline {
                                assert!(
                                    t.galley.job.sections[0].format.font_id.size >= 36. * u.scale
                                );
                                title = Some(r);
                            } else if matches!(
                                label,
                                "BREEDING HOUSE"
                                    | "Fern snail №1"
                                    | "Lamp louse №6"
                                    | "2 free"
                                    | "1 free"
                            ) {
                                details.push((label.to_owned(), r));
                            }
                        }
                        _ => {}
                    }
                }
                let title = title.unwrap();
                assert!(screen.contains_rect(title));
                if age >= 2.2 {
                    assert!(receipt.is_none() && details.is_empty());
                    continue;
                }
                let slip = receipt.unwrap_or_else(|| {
                    panic!(
                        "missing {w} {panel:?} at {age} s: {:?} {details:?}",
                        b.p.payments
                    )
                });
                assert!(screen.contains_rect(slip));
                assert!(
                    title.right() + 6. * u.scale <= slip.left(),
                    "{w} {title:?} {slip:?}"
                );
                for expected in [
                    "BREEDING HOUSE",
                    "Fern snail №1",
                    "Lamp louse №6",
                    "2 free",
                    "1 free",
                ] {
                    assert!(
                        details
                            .iter()
                            .any(|(s, r)| s == expected && slip.contains_rect(*r)),
                        "{expected} {details:?}"
                    );
                }
                if panel == Keeper {
                    let link = u
                        .targets
                        .iter()
                        .find(|t| t.2 == Action::Go(Book))
                        .unwrap()
                        .0;
                    assert!(u.area(link).left() >= slip.right() + 6. * u.scale);
                }
            }
        }
    }
    assert_eq!(b.p.game, result);
    assert!(b.p.marks.is_empty());
}

#[test]
fn party_round_keys_are_distinct_and_keep_their_original_destinations() {
    use Panel::*;
    use Person::Hero;
    use bevy::prelude::GamepadButton::{East, South};
    let mut b = Bench::new();
    let mut w = Walk::start(&b.p.data, 7);
    w.full().unwrap();
    let stops = w.stops;
    for size in [[1024., 640.], [1280., 720.], [1440., 900.], [3440., 1440.]] {
        for state in ["party", "stall"] {
            b.size = size;
            b.p.controls = Default::default();
            b.load(stops[state].clone());
            b.p.go(Crew);
            let hero = b.p.roster().iter().position(|p| *p == Hero).unwrap();
            b.key(digit(hero));
            let before = b.p.game.clone();
            let mut at = Vec::new();
            b.ctx.begin_pass(RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size.into())),
                ..Default::default()
            });
            let mut u = Pad::new(&b.p, &b.ctx, &b.resources);
            scene(&mut u, &b.p);
            let out = b.ctx.end_pass();
            for (key, act) in [("O", Action::Go(Profile(Hero))), ("Q", Action::Go(World))] {
                let matches = u
                    .targets
                    .iter()
                    .filter(|(_, k, _)| k == key)
                    .collect::<Vec<_>>();
                assert_eq!(matches.len(), 1);
                let (r, _, a) = matches[0];
                assert_eq!(*a, act);
                let key_box = u.area(rect(r.left(), r.center().y - 12., 25., 24.));
                let glyph = out
                    .shapes
                    .iter()
                    .find_map(|item| match &item.shape {
                        egui::Shape::Text(t)
                            if t.galley.text() == key
                                && key_box.contains(t.pos + t.galley.size() * 0.5) =>
                        {
                            Some(t)
                        }
                        _ => None,
                    })
                    .unwrap();
                let face = &glyph.galley.job.sections[0].format.font_id;
                assert_eq!(face.family, egui::FontFamily::Name(SANS.into()));
                assert!(
                    glyph.galley.size().x >= 11. * u.scale
                        && glyph.galley.size().x <= 20. * u.scale
                );
                assert!(face.size >= 17.5 * u.scale);
                at.push(r.center());
            }
            b.key("O");
            assert_eq!(b.p.panel, Profile(Hero));
            b.key("Esc");
            assert_eq!(b.p.panel, Crew);
            assert_eq!(b.p.roster()[b.p.page * 3 + b.p.selected], Hero);
            let key = Key::Num0;
            b.paint(
                [true, false]
                    .map(|pressed| Event::Key {
                        key,
                        physical_key: Some(key),
                        pressed,
                        repeat: false,
                        modifiers: Default::default(),
                    })
                    .into(),
            );
            assert!(b.p.pending.is_none());
            b.key("Q");
            assert_eq!(b.p.panel, World);
            b.p.go(Crew);
            b.key(digit(hero));
            b.click(at[0].x, at[0].y);
            assert_eq!(b.p.panel, Profile(Hero));
            b.key("Esc");
            b.click(at[1].x, at[1].y);
            assert_eq!(b.p.panel, World);
            b.p.go(Crew);
            b.key(digit(hero));
            let mut pad = device::PadInput::new();
            b.p.controls.pad = true;
            b.p.controls.enter();
            b.p.controls.restore = Some(Action::Go(Profile(Hero)));
            pad.paint(&mut b);
            pad_press(&mut b, &mut pad, South);
            assert_eq!(b.p.panel, Profile(Hero));
            pad_press(&mut b, &mut pad, East);
            assert_eq!(b.p.panel, Crew);
            assert_eq!(b.p.roster()[b.p.page * 3 + b.p.selected], Hero);
            b.p.controls.enter();
            b.p.controls.restore = Some(Action::Go(World));
            pad.paint(&mut b);
            pad_press(&mut b, &mut pad, South);
            assert_eq!(b.p.panel, World);
            assert_eq!(b.p.game, before);
        }
    }
}
