//! Check the actual foreground after dispatch, including the first frame
//! of a direction change, without a renderer, a save or a live profile.
use super::*;
use bevy::prelude::GamepadButton::{LeftTrigger2, RightTrigger2, South};

const SIZES: [[f32; 2]; 7] = [
    [640., 360.],
    [844., 390.],
    [1280., 720.],
    [1440., 900.],
    [2560., 1020.],
    [3440., 1440.],
    [2880., 1800.],
];

struct Words {
    targets: Vec<(Rect, String, Action)>,
    text: Vec<(String, Rect, f32)>,
    gold_rings: Vec<Rect>,
}

impl Words {
    fn one(&self, label: &str) -> Rect {
        let mut words = self.text.iter().filter(|(s, _, _)| s == label);
        let r = words.next().unwrap_or_else(|| panic!("missing {label}")).1;
        assert!(words.next().is_none(), "repeated {label}");
        r
    }
}

fn frame(b: &mut Bench, light: Option<Pos2>) -> Words {
    b.ctx.begin_pass(RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, b.size.into())),
        focused: true,
        ..Default::default()
    });
    let mut u = Pad::new(&b.p, &b.ctx, &b.resources);
    u.waylight = light;
    scene(&mut u, &b.p);
    let (origin, scale, targets) = (u.origin, u.scale, u.targets.clone());
    dispatch(&mut b.p, u);
    let shapes = b.ctx.end_pass().shapes;
    let gold_rings = shapes
        .iter()
        .filter_map(|item| match &item.shape {
            egui::Shape::Circle(circle) if circle.stroke.color == GOLD => {
                let bounds = item.shape.visual_bounding_rect();
                Some(Rect::from_min_size(
                    ((bounds.min - origin) / scale).to_pos2(),
                    bounds.size() / scale,
                ))
            }
            _ => None,
        })
        .collect();
    let text = shapes
        .into_iter()
        .filter_map(|item| {
            let egui::Shape::Text(t) = item.shape else {
                return None;
            };
            if t.override_text_color.is_some() {
                return None;
            }
            let r = Rect::from_min_size(
                ((t.pos - origin) / scale).to_pos2(),
                t.galley.size() / scale,
            );
            Some((
                t.galley.text().to_string(),
                r,
                t.galley.job.sections[0].format.font_id.size / scale,
            ))
        })
        .collect();
    Words {
        targets,
        text,
        gold_rings,
    }
}

#[test]
fn the_printed_face_and_its_press_stay_inside_the_free_reply() {
    let mut b = Bench::new();
    b.p.go(Panel::Talk(Person::Nella));
    for size in SIZES {
        for selected in [false, true] {
            for pulse in [false, true] {
                b.ctx.begin_pass(RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size.into())),
                    ..Default::default()
                });
                let mut u = Pad::new(&b.p, &b.ctx, &b.resources);
                u.focus = selected.then_some(0);
                u.cmd(
                    293.,
                    369.,
                    460.,
                    "E",
                    "What’s that sound in your staff?",
                    true,
                    Action::Ask,
                );
                let hit = u.targets[0].0;
                b.p.controls.ripple = pulse.then_some((hit, b.p.real_time - 0.13));
                pointer::finish(&mut u, &mut b.p);
                let out = b.ctx.end_pass();
                let bounds = u.area(hit);
                for item in &out.shapes {
                    let pixels = item.shape.visual_bounding_rect();
                    assert!(
                        bounds.expand(0.1).contains_rect(pixels),
                        "{pixels:?} escaped {bounds:?}"
                    );
                }
                let dark = out.shapes.iter().find_map(|item| match &item.shape {
                    egui::Shape::Text(t) if t.galley.text().starts_with("What") => {
                        let ink = t.galley.job.sections[0].format.color;
                        Some(ink.r() < 60 && ink.g() < 60 && ink.b() < 60)
                    }
                    _ => None,
                });
                assert_eq!(dark, Some(selected));
            }
        }
    }
}

#[test]
fn a_question_and_a_purchase_remain_distinct_at_their_shared_edge() {
    let mut b = Bench::new();
    let mut w = Walk::start(&b.p.data, 7);
    w.opening().unwrap();
    let trust = w.stops["trust"].clone();
    drop(w);
    for size in SIZES {
        for (down, up, cost) in [(-1., -1., 0), (1.5, 1.5, 3), (-1., 1.5, 0), (1.5, -1., 0)] {
            b.size = size;
            b.p.controls = Default::default();
            b.load(trust.clone());
            crate::proof::select(&mut b.p, "trust");
            b.p.proof = false;
            b.p.panel_age = 14.;
            let keys = b.paint(vec![Event::PointerGone]);
            let ask = keys.iter().find(|t| t.2 == Action::Ask).unwrap().0;
            let buy = keys
                .iter()
                .find(|t| t.2 == Action::Tip(Person::Nella))
                .unwrap()
                .0;
            assert_eq!(ask.bottom(), buy.top());
            let before = b.p.game.amount("brass");
            let old = b.p.game.people[&Person::Nella].trust;
            let scale = (size[0] / 1024.).min(size[1] / 640.);
            for (dy, pressed) in [(down, true), (up, false)] {
                let pos = pos2(
                    (ask.left() + 48. - 512.) * scale + size[0] * 0.5,
                    (ask.bottom() + dy - 320.) * scale + size[1] * 0.5,
                );
                b.paint(vec![
                    Event::PointerMoved(pos),
                    Event::PointerButton {
                        pos,
                        button: PointerButton::Primary,
                        pressed,
                        modifiers: Default::default(),
                    },
                ]);
                if pressed || down != up {
                    assert!(b.p.pending.is_none());
                }
            }
            if down == up {
                assert_eq!(
                    b.p.pending,
                    Some(if cost == 0 {
                        Action::Ask
                    } else {
                        Action::Tip(Person::Nella)
                    })
                );
            }
            b.p.progress(0., b.p.game.time).unwrap();
            assert_eq!(before - b.p.game.amount("brass"), cost);
            assert_eq!(
                b.p.game.people[&Person::Nella].trust - old,
                if cost == 0 { 0 } else { 1 }
            );
        }
    }
}

#[test]
fn blocked_turns_show_the_cliff_without_offering_a_key() {
    let mut b = Bench::new();
    let mut g = Game::new(&b.p.data, 7, 100);
    g.apply(&b.p.data, Cmd::Delve(false)).unwrap();
    // Put this left-leading junction on the east edge, facing north.
    let t = g.expedition.as_mut().unwrap();
    let f = t.survey.as_mut().unwrap();
    let dx = 254 - i32::from(f.cells[0].x());
    for cell in &mut f.cells {
        *cell =
            anemoia::world::Address::at(i32::from(cell.x()) + dx, 1, i32::from(cell.z())).unwrap();
    }
    let tr = t.trail.last_mut().unwrap();
    tr.from = f.cells[0];
    tr.to = f.cells[1];
    assert_eq!(Turn::ALL.map(|w| t.possible(w)), [true, true, false]);
    for paused in [false, true] {
        if paused {
            g.apply(&b.p.data, Cmd::Pause).unwrap();
        }
        for controller in [false, true] {
            b.load(g.clone());
            b.p.controls = Default::default();
            b.p.controls.pad = controller;
            let shot = frame(&mut b, None);
            let cliff = shot.one("Cliff");
            let is_turn = |w| {
                shot.targets
                    .iter()
                    .any(|t| t.2 == Action::Do(Cmd::Steer(w)))
            };
            assert_eq!(Turn::ALL.map(is_turn), [true, true, false]);
            assert!(
                !shot
                    .text
                    .iter()
                    .any(|(s, r, _)| s == "3" && r.center().distance(cliff.center()) < 110.)
            );
            if !controller {
                for k in ["3", "ArrowRight"] {
                    let key = Key::from_name(k).unwrap();
                    let events = [true, false].map(|pressed| Event::Key {
                        key,
                        physical_key: Some(key),
                        pressed,
                        repeat: false,
                        modifiers: Default::default(),
                    });
                    b.paint(events.into());
                    assert!(b.p.pending.is_none(), "{k}");
                }
                assert_eq!(b.p.game, g);
            }
        }
    }
}

#[test]
fn repeated_crafting_keeps_one_total_and_the_current_balance() {
    let mut b = Bench::new();
    let mut w = Walk::start(&b.p.data, 7);
    w.full().unwrap();
    let home = first_light::scenario::at_water(&b.p.data, w.stops["party"].clone()).unwrap();
    let mut stall = w.stops["venn"].clone();
    drop(w);
    for (id, count) in [("brass", 80), ("herb", 20), ("ore", 6)] {
        stall.store.insert(id.into(), count);
    }
    stall.store.remove("polish");
    stall.validate(&b.p.data).unwrap();
    for size in SIZES {
        for (start, mixed) in [(&home, false), (&stall, true)] {
            b.size = size;
            b.p.controls = Default::default();
            b.p.payments.clear();
            b.load(start.clone());
            b.p.go(Panel::Craft);
            let mut expected = start.clone();
            for (step, id) in (if mixed {
                &["polish", "polish", "blade", "blade", "polish", "polish"][..]
            } else {
                &["polish", "polish", "polish"][..]
            })
            .iter()
            .copied()
            .enumerate()
            {
                let index =
                    b.p.work_recipes()
                        .iter()
                        .position(|&key| key == id)
                        .unwrap();
                pad_click(&mut b, Action::Select(index));
                assert_eq!(b.p.game, expected);
                let craft = Cmd::Craft(id.into());
                expected.apply(&b.p.data, craft.clone()).unwrap();
                pad_click(&mut b, Action::Do(craft));
                let count = if mixed {
                    if step == 1 || step == 3 { 2 } else { 1 }
                } else {
                    step + 1
                };
                b.p.real_time += 0.4;
                let page = frame(&mut b, None);
                let mut labels = page
                    .text
                    .iter()
                    .filter(|(s, _, _)| s.starts_with("CRAFT  ·"));
                let (label, area, _) = labels.next().unwrap();
                assert!(labels.next().is_none());
                let mut caption =
                    format!("CRAFT  ·  {}", b.p.data.rules.items[id].name.to_uppercase());
                if count > 1 {
                    caption.push_str(&format!(" ×{count}"));
                }
                assert_eq!(label, &caption);
                let paid = b.p.payments.last().unwrap();
                assert_eq!(paid.crafts as usize, count);
                let column =
                    Rect::from_min_size(area.min - egui::vec2(70., 8.), [250., 91.].into());
                for (_, r, _) in page
                    .text
                    .iter()
                    .filter(|(s, _, _)| s.starts_with("PREVIEW RECIPES"))
                {
                    assert!(!column.intersects(*r));
                }
                assert!(page.targets.iter().all(|t| !column.intersects(t.0)));
                for debit in &paid.debits {
                    let item = &b.p.data.rules.items[&debit.key];
                    let total = format!("−{} {}", debit.amount * paid.crafts, item.name);
                    let balance = format!("{} left", expected.amount(&debit.key));
                    assert!(
                        page.text
                            .iter()
                            .any(|t| t.0 == total && column.contains(t.1.center()))
                    );
                    assert!(
                        page.text
                            .iter()
                            .any(|t| t.0 == balance && column.contains(t.1.center()))
                    );
                }
                if mixed && step == 3 {
                    page.one("−32 Brass");
                    page.one("−4 Iron ore");
                    page.one("−2 Fern polish");
                    b.key("I");
                    assert_eq!(b.p.panel, Panel::Stores);
                    frame(&mut b, None).one("48 left");
                    b.key("Esc");
                    assert_eq!(b.p.panel, Panel::Craft);
                }
                if mixed && step == 4 {
                    b.p.real_time += crate::desktop::payment::VISIBLE;
                    b.p.progress(0.05, b.p.game.time).unwrap();
                    assert!(b.p.payments.is_empty());
                    assert!(
                        !frame(&mut b, None)
                            .text
                            .iter()
                            .any(|t| t.0.starts_with("CRAFT  ·"))
                    );
                }
                assert_eq!(b.p.game, expected);
            }
            if !mixed {
                assert_eq!(expected.amount("herb"), 0);
                assert!(!b.p.ready("polish"));
                assert_eq!(b.p.payments.len(), 3);
                assert!(b.p.payments.iter().all(|v| v.debits[0].amount == 4));
            }
            b.key("Esc");
            assert_ne!(b.p.panel, Panel::Craft);
            assert_eq!(b.p.game, expected);
        }
    }
}

#[test]
fn preview_rows_keep_crafting_and_departure_separate() {
    let mut b = Bench::new();
    let mut w = Walk::start(&b.p.data, 7);
    w.full().unwrap();
    let ward = first_light::scenario::at_water(&b.p.data, w.stops["party"].clone()).unwrap();
    drop(w);
    for size in SIZES {
        b.size = size;
        for craft in [true, false] {
            // Each snapshot starts from the unspent save. Do not layer
            // receipts from prior saves and viewport sizes onto that save.
            b.p.payments.clear();
            b.p.controls = Default::default();
            b.load(ward.clone());
            b.p.go(if craft { Panel::Craft } else { Panel::Tower });
            let (row, action, heading) = if craft {
                let i =
                    b.p.work_recipes()
                        .iter()
                        .position(|&k| k == "polish")
                        .unwrap();
                assert!(i < 6 && b.p.ready("polish"));
                (i, Cmd::Craft("polish".into()), "PREVIEW RECIPES")
            } else {
                (0, Cmd::Delve(false), "PREVIEW ROUTES")
            };
            pad_click(&mut b, Action::Select(row));
            assert_eq!(b.p.game, ward);
            assert_eq!(b.p.selected, row);
            let page = frame(&mut b, None);
            let (_, title, font) = page.text.iter().find(|s| s.0.starts_with(heading)).unwrap();
            let row_area = page
                .targets
                .iter()
                .find(|t| t.2 == Action::Select(row))
                .unwrap()
                .0;
            assert!(*font >= 12.9 && title.right() < row_area.right() - 82.);
            let badge = page.one("A");
            let verb = page.one("View");
            assert!(row_area.contains_rect(verb) && row_area.contains(badge.center()));
            assert!(verb.top() > badge.bottom() && (verb.center().x - badge.center().x).abs() < 2.);
            for (name, b, _) in &page.text {
                assert!(
                    name == "View" || !b.intersects(verb),
                    "{name} {b:?} crossed View at {verb:?} on {size:?} craft={craft}"
                );
            }
            if craft {
                let hint = page.one("Selecting a recipe spends nothing.");
                assert!(page.targets.iter().all(|t| !t.0.intersects(hint)));
            }
            assert!(
                page.targets
                    .iter()
                    .any(|(_, k, a)| k == "E" && *a == Action::Do(action.clone()))
            );
            let mut expected = ward.clone();
            expected.apply(&b.p.data, action.clone()).unwrap();
            assert!(b.p.payments.is_empty());
            pad_click(&mut b, Action::Do(action));
            assert_eq!(b.p.game, expected);
            assert_eq!(b.p.payments.len(), usize::from(craft));
        }
    }
}

#[test]
fn full_gear_labels_and_one_footer_follow_the_focused_filter() {
    let mut b = Bench::new();
    let mut w = Walk::start(&b.p.data, 7);
    w.full().unwrap();
    let stops = w.stops;
    for (stop, n) in [("venn", 6), ("party", 5), ("lantern", 4)] {
        for size in SIZES {
            b.size = size;
            b.p.controls = Default::default();
            b.load(stops[stop].clone());
            b.p.go(Panel::Gear(Person::Hero));
            let before = b.p.game.clone();
            let tabs = b.p.clothing_tabs();
            assert_eq!(tabs.len(), n);
            let keys = frame(&mut b, None);
            assert!(!keys.text.iter().any(|v| v.0 == "Select tab"));
            let mut p = device::PadInput::new();
            p.paint(&mut b);
            for (key, step) in [(RightTrigger2, 1), (LeftTrigger2, n - 1)] {
                for _ in 0..n {
                    let i = tabs.iter().position(|kind| *kind == b.p.filter).unwrap();
                    let target = Action::Filter(tabs[(i + step) % n]);
                    p.button(key, 1.);
                    p.sample(&mut b);
                    let shot = frame(&mut b, None);
                    assert_eq!(b.p.pending, Some(target));
                    let a = shot.one("A");
                    let verb = shot.one("Select tab");
                    let result = shot.one("Focus stays on tabs");
                    assert!(result.top() > verb.bottom() && result.bottom() <= 640.);
                    assert!(!shot.text.iter().any(|v| v.0 == "PREVIEW ONLY"));
                    assert!(shot.targets.iter().all(|t| !t.0.intersects(result)));
                    assert!(a.top() > 577. && verb.left() > a.right());
                    for (r, _, act) in &shot.targets {
                        assert!(!r.intersects(a) && !r.intersects(verb));
                        if matches!(act, Action::Filter(_)) {
                            let (_, bounds, size) =
                                shot.text.iter().find(|v| r.contains(v.1.center())).unwrap();
                            assert!(*size >= 15.69 && r.contains_rect(*bounds));
                        }
                    }
                    b.p.progress(0., b.p.game.time).unwrap();
                    p.button(key, 0.);
                    p.paint(&mut b);
                    assert_eq!(b.p.filter, tabs[(i + step) % n]);
                }
            }
            let stock = b
                .paint(vec![])
                .into_iter()
                .find(|t| matches!(t.2, Action::Select(_)))
                .unwrap()
                .0;
            b.p.controls.cursor = Some(stock.center());
            let shot = frame(&mut b, None);
            assert!(!shot.text.iter().any(|v| v.0 == "Select tab"));
            assert!(stock.contains_rect(shot.one("A")));
            assert!(!shot.text.iter().any(|v| v.0 == "Focus stays on tabs"));
            let preview = shot.one("PREVIEW ONLY");
            assert!(shot.targets.iter().all(|t| !t.0.intersects(preview)));
            assert_eq!(b.p.game, before);
        }
    }
}

#[test]
fn aiming_and_holding_over_the_glint_keeps_the_words_clear() {
    let mut b = Bench::new();
    let mut device = device::PadInput::new();
    b.p.intro = 30.;
    for size in [[1280., 720.], [1440., 900.]] {
        b.size = size;
        for light in [Some(pos2(469., 201.)), Some(pos2(45., 512.)), None] {
            let caption = if light.is_some() {
                "Follow the glint"
            } else {
                "Find the glint"
            };
            for pad in [false, true] {
                b.p.controls = Default::default();
                b.p.controls.pad = pad;
                b.p.controls.point_world = pad;
                b.p.pending = None;
                let title = frame(&mut b, light).one(caption);
                let tip = title.lerp_inside(egui::vec2(0.74, 0.72));
                let scale = (size[0] / 1024.).min(size[1] / 640.);
                let screen = Rect::from_min_size(Pos2::ZERO, size.into());
                let mouse = screen.center() + (tip - pos2(512., 320.)) * scale;
                b.p.controls.cursor = pad.then_some(tip);
                // Arrive, settle, press, hold, release. The idle pad fades.
                for step in 0..5 {
                    b.p.real_time += if step == 1 { 0.4 } else { 0.04 };
                    let mut events = Vec::new();
                    if !pad {
                        events.push(Event::PointerMoved(mouse));
                    }
                    if step == 2 || step == 4 {
                        if pad {
                            device.button(South, if step == 2 { 1. } else { 0. });
                        } else {
                            events.push(Event::PointerButton {
                                pos: mouse,
                                button: PointerButton::Primary,
                                pressed: step == 2,
                                modifiers: Default::default(),
                            });
                        }
                    }
                    if pad {
                        device.sample(&mut b);
                    }
                    b.ctx.begin_pass(RawInput {
                        screen_rect: Some(screen),
                        events,
                        focused: true,
                        ..Default::default()
                    });
                    let mut u = Pad::new(&b.p, &b.ctx, &b.resources);
                    u.waylight = light;
                    scene(&mut u, &b.p);
                    let words = u.area(title);
                    let layer = u.painter.layer_id();
                    let first = b.ctx.graphics(|g| g.get(layer).unwrap().next_idx().0);
                    dispatch(&mut b.p, u);
                    let paint = b.ctx.end_pass();
                    let mut ticks = 0;
                    for mark in &paint.shapes[first..] {
                        if matches!(&mark.shape, egui::Shape::LineSegment { .. }) {
                            ticks += 1;
                        }
                        if matches!(
                            &mark.shape,
                            egui::Shape::LineSegment { .. }
                                | egui::Shape::Circle(_)
                                | egui::Shape::Path(_)
                        ) {
                            assert!(
                                !mark.shape.visual_bounding_rect().intersects(words),
                                "{size:?} {light:?} pad={pad} step={step}"
                            );
                        }
                    }
                    assert_eq!(ticks >= 4, !pad || step != 1);
                    assert_eq!(b.p.pending, (step == 4).then_some(Action::WalkStair));
                }
            }
        }
    }
}

#[test]
fn the_glint_and_ward_keep_their_name_and_binding_on_press_and_release() {
    let mut b = Bench::new();
    let mut w = Walk::start(&b.p.data, 7);
    w.opening().unwrap();
    let stops = w.stops;
    for size in SIZES.into_iter().chain([[1024., 640.], [1543., 917.]]) {
        for (stop, key, label, light) in [
            ("meadow", "E", "Follow the glint", Some(pos2(469., 201.))),
            ("meadow", "", "Follow the glint", Some(pos2(469., 201.))),
            ("meadow", "", "Follow the glint", Some(pos2(469., 154.))),
            ("meadow", "E", "Follow the glint", Some(pos2(45., 512.))),
            ("meadow", "E", "Find the glint", None),
            ("lantern", "N", "Nella   /   Inside", None),
            ("lantern", "V", "Venn   /   Outside", None),
        ] {
            b.size = size;
            b.p.controls = Default::default();
            b.load(stops[stop].clone());
            b.p.intro = 30.;
            let mut p = device::PadInput::new();
            b.p.controls.pad = true;
            b.p.controls.point_world = true;
            let (r, _, action) = frame(&mut b, light)
                .targets
                .into_iter()
                .find(|t| t.1 == key)
                .unwrap();
            b.p.controls.cursor = Some(r.center());
            for value in [1., 1., 0.] {
                p.button(South, value);
                p.sample(&mut b);
                let shot = frame(&mut b, light);
                let a = shot.one("A");
                assert!(r.contains_rect(a));
                let title = shot.one(label);
                assert!(title.distance_to_pos(a.center()) >= 13.);
                let rings = shot
                    .gold_rings
                    .iter()
                    .filter(|r| r.center().distance(a.center()) < 1.);
                // The second target is the glint itself. Its pulsing
                // circle remains after the pressed halo disappears.
                let expected = usize::from(key.is_empty()) + usize::from(value > 0.);
                assert_eq!(rings.clone().count(), expected, "{size:?} {key} {value}");
                for ring in rings {
                    assert!(r.contains_rect(*ring) && !title.intersects(*ring));
                }
                if stop == "lantern" {
                    let verb = shot
                        .text
                        .iter()
                        .find(|v| r.contains(v.1.center()) && v.0 == "Build trust")
                        .unwrap();
                    assert!(!verb.1.intersects(a));
                }
                assert_eq!(b.p.pending.as_ref(), (value == 0.).then_some(&action));
            }
        }
    }
}

#[test]
fn ward_paper_and_a_agree_even_when_the_nearby_action_suggests_someone_else() {
    let mut b = Bench::new();
    let mut walk = Walk::start(&b.p.data, 7);
    walk.opening().unwrap();
    let stops = walk.stops;
    for size in SIZES {
        b.size = size;
        b.load(stops["lantern"].clone());
        b.p.intro = 30.;
        b.p.controls = Default::default();
        b.p.controls.pad = true;
        b.p.controls.point_world = true;
        let first = frame(&mut b, None);
        let target = |key: &str| first.targets.iter().find(|t| t.1 == key).unwrap().0;
        assert!(target("E").contains_rect(first.one("Suggested   /   Meet Nella")));
        for key in ["N", "V", "N"] {
            let card = target(key);
            b.p.controls.cursor = Some(card.center());
            b.ctx.begin_pass(RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size.into())),
                focused: true,
                ..Default::default()
            });
            let mut u = Pad::new(&b.p, &b.ctx, &b.resources);
            scene(&mut u, &b.p);
            let (focus, offer) = (u.area(card), u.area(target("E")));
            dispatch(&mut b.p, u);
            let shapes = b.ctx.end_pass().shapes;
            let printed = |color: Ink, within: Rect| {
                shapes.iter().any(|s| {
                    matches!(&s.shape,egui::Shape::Path(p) if p.fill == color)
                        && within.contains(s.shape.visual_bounding_rect().center())
                })
            };
            assert!(printed(Ink::from_rgb(247, 232, 195), focus));
            assert!(printed(Ink::from_rgb(182, 46, 48), offer));
            assert!(shapes.iter().any(|s|matches!(&s.shape,egui::Shape::Text(t) if t.galley.text()=="A" && focus.contains(t.pos))));
            assert!(b.p.pending.is_none());
        }
    }
}

#[test]
fn ward_invitations_require_the_conversation_and_the_right_proof() {
    use Person::{Nella, Venn};
    let c = Data::bundled().unwrap();
    let mut b = Bench::new();
    let mut w = Walk::start(&c, 7);
    w.opening().unwrap();
    let mut check = |g: &Game, p: Person, label: &str| {
        let ready = !g.needs_to_listen(p) && g.can_recruit(&c, p).is_ok();
        assert_eq!(
            ready,
            matches!(label, "Can join" | "Show turn" | "Show flame")
        );
        let key = if p == Nella { "N" } else { "V" };
        for size in [[640., 420.], [1440., 900.], [3440., 1440.]] {
            b.size = size;
            b.p.controls = Default::default();
            b.load(g.clone());
            b.p.intro = 30.;
            let keys = frame(&mut b, None);
            let r = keys
                .targets
                .iter()
                .find(|v| v.1 == key && v.2 == Action::Approach(p))
                .unwrap()
                .0;
            assert!(r.contains_rect(keys.one(&format!("{key}    {label}"))));
            b.p.controls.pad = true;
            b.p.controls.point_world = true;
            b.p.controls.cursor = Some(r.center());
            let pad = frame(&mut b, None);
            let a = pad.one("A");
            let (_, text, size) = pad
                .text
                .iter()
                .find(|v| v.0 == label && r.contains(v.1.center()))
                .unwrap();
            assert!(r.contains_rect(a) && text.distance_to_pos(a.center()) >= 13.);
            assert!(*size >= 13.9);
            if g.proof_of_path && g.other_traveller() == Some(p) && !g.needs_to_listen(p) && !ready
            {
                assert_eq!(
                    b.p.nearby(),
                    Some((format!("Talk to {}", c.name(p)), Action::Approach(p)))
                );
            }
        }
    };
    for (first, next) in [(Nella, Venn), (Venn, Nella)] {
        w.game = w.stops["lantern"].clone();
        w.talk(first, 1).unwrap();
        check(&w.game, first, "Build trust");
        w.talk(first, c.rules.threshold).unwrap();
        check(&w.game, first, "Can join");
        w.act(Cmd::Recruit(first)).unwrap();
        check(&w.game, first, "Talk");
        check(&w.game, next, "Listen");
        w.act(Cmd::Focus(next)).unwrap();
        w.act(Cmd::Listen(next)).unwrap();
        w.talk(next, 1).unwrap();
        let partial = w.game.clone();
        w.run(Route::FirstLight).unwrap();
        check(&w.game, next, "Build trust");
        w.game = partial;
        w.talk(next, c.rules.threshold).unwrap();
        check(
            &w.game,
            next,
            if next == Nella {
                "Find flame"
            } else {
                "Find turn"
            },
        );
        w.run(Route::FirstLight).unwrap();
        check(
            &w.game,
            next,
            if next == Nella {
                "Show flame"
            } else {
                "Show turn"
            },
        );
    }
}

#[test]
fn aiming_and_holding_on_a_preview_row_keeps_the_detail_readable() {
    check_preview_aim(false);
}

#[test]
fn aiming_and_holding_on_a_preview_command_preserves_the_action_text() {
    check_preview_aim(true);
}

fn check_preview_aim(command: bool) {
    let mut b = Bench::new();
    let mut w = Walk::start(&b.p.data, 7);
    w.full().unwrap();
    let ward = first_light::scenario::at_water(&b.p.data, w.stops["party"].clone()).unwrap();
    drop(w);
    for size in SIZES {
        b.size = size;
        for panel in [Panel::Craft, Panel::Tower] {
            for pad in [false, true] {
                let mut device = device::PadInput::new();
                b.p.controls = Default::default();
                b.load(ward.clone());
                b.p.go(panel.clone());
                b.p.controls.pad = pad;
                b.p.pending = None;
                let snapshot = frame(&mut b, None);
                let (row, _, action) = snapshot
                    .targets
                    .iter()
                    .find(|t| {
                        if command {
                            t.1 == "E"
                        } else {
                            matches!(t.2, Action::Select(_))
                        }
                    })
                    .unwrap();
                let words = snapshot
                    .text
                    .iter()
                    .filter(|t| {
                        row.contains(t.1.center())
                            && if command {
                                t.0.chars().count() > 4
                            } else {
                                t.1.center().y > row.center().y && t.1.left() < row.center().x
                            }
                    })
                    .map(|t| t.1)
                    .next()
                    .unwrap();
                let tip = words.lerp_inside(egui::vec2(0.88, 0.60));
                let scale = (size[0] / 1024.).min(size[1] / 640.);
                let screen = Rect::from_min_size(Pos2::ZERO, size.into());
                let mouse = screen.center() + (tip - pos2(512., 320.)) * scale;
                b.p.controls.cursor = pad.then_some(tip);
                for step in 0..5 {
                    b.p.real_time += if step == 1 { 0.4 } else { 0.04 };
                    let mut events = Vec::new();
                    if !pad {
                        events.push(Event::PointerMoved(mouse));
                    }
                    if step == 2 || step == 4 {
                        if pad {
                            device.button(South, if step == 2 { 1. } else { 0. });
                        } else {
                            events.push(Event::PointerButton {
                                pos: mouse,
                                button: PointerButton::Primary,
                                pressed: step == 2,
                                modifiers: Default::default(),
                            });
                        }
                    }
                    if pad {
                        device.sample(&mut b);
                    }
                    b.ctx.begin_pass(RawInput {
                        screen_rect: Some(screen),
                        events,
                        focused: true,
                        ..Default::default()
                    });
                    let mut u = Pad::new(&b.p, &b.ctx, &b.resources);
                    scene(&mut u, &b.p);
                    let box_px = u.area(words);
                    let layer = u.painter.layer_id();
                    let first = b.ctx.graphics(|g| g.get(layer).unwrap().next_idx().0);
                    dispatch(&mut b.p, u);
                    let out = b.ctx.end_pass();
                    let mut markers = 0;
                    for mark in &out.shapes[first..] {
                        if matches!(&mark.shape, egui::Shape::LineSegment { .. }) {
                            markers += 1;
                        }
                        if matches!(
                            &mark.shape,
                            egui::Shape::LineSegment { .. } | egui::Shape::Circle(_)
                        ) || !command && matches!(&mark.shape, egui::Shape::Path(_))
                        {
                            // While pressed the command intentionally shades its entire face.
                            // Cursor circles and edge markers must still clear its label.
                            assert!(
                                !mark.shape.visual_bounding_rect().intersects(box_px),
                                "{size:?} {panel:?} {pad} {step} {box_px:?}"
                            );
                        }
                    }
                    assert!(
                        markers >= 4,
                        "missing preview cursor at {size:?} {panel:?} {pad} {step}"
                    );
                    assert_eq!(b.p.pending, (step == 4).then(|| action.clone()));
                    assert_eq!(b.p.game, ward);
                }
            }
        }
    }
}

#[test]
fn route_status_and_confirm_leave_the_full_description_visible() {
    let mut b = Bench::new();
    let mut w = Walk::start(&b.p.data, 7);
    w.full().unwrap();
    let stops = w.stops;
    for (stop, n) in [("meadow", 1), ("party", 3), ("venn", 5)] {
        for size in SIZES {
            b.size = size;
            b.p.controls = Default::default();
            b.load(stops[stop].clone());
            b.p.go(Panel::Tower);
            b.p.controls.pad = true;
            let before = b.p.game.clone();
            let rows = frame(&mut b, None)
                .targets
                .into_iter()
                .filter(|t| matches!(t.2, Action::Select(_)))
                .collect::<Vec<_>>();
            assert_eq!(rows.len(), n);
            let mut p = device::PadInput::new();
            for (i, (r, key, action)) in rows.into_iter().enumerate() {
                assert_eq!(key, digit(i));
                assert_eq!(action, Action::Select(i));
                b.p.controls.cursor = Some(r.center());
                for value in [1., 0.] {
                    p.button(South, value);
                    p.sample(&mut b);
                    let shot = frame(&mut b, None);
                    let a = shot.one("A");
                    assert!(r.contains_rect(a));
                    let parts = shot
                        .text
                        .iter()
                        .filter(|t| r.contains(t.1.center()) && t.0 != "A")
                        .collect::<Vec<_>>();
                    assert_eq!(parts.len(), 4);
                    let verb = shot.one("View");
                    assert_eq!(parts[3].0, "View");
                    assert!(
                        parts[..3].iter().all(|v| !v.1.intersects(verb)),
                        "{size:?} {parts:?}"
                    );
                    for (_, text, pt) in &parts {
                        assert!(*pt >= 13.49 && r.contains_rect(*text));
                        assert!(
                            text.distance_to_pos(a.center()) > 13.,
                            "{parts:?} {a:?} {size:?}"
                        );
                    }
                    assert!(!parts[0].1.intersects(parts[1].1));
                    assert!(parts[2].0.contains(" / ") && parts[2].1.top() > parts[0].1.bottom());
                    assert_eq!(b.p.pending.as_ref(), (value == 0.).then_some(&action));
                }
                b.p.progress(0., b.p.game.time).unwrap();
                assert_eq!(b.p.selected, i);
                assert_eq!(b.p.game, before);
            }
        }
    }
}

#[test]
fn the_stock_cue_names_the_target_and_ends_before_the_commit() {
    let mut b = Bench::new();
    let mut walk = Walk::start(&b.p.data, 7);
    walk.full().unwrap();
    let game = first_light::scenario::at_water(&b.p.data, walk.stops["party"].clone()).unwrap();
    drop(walk);
    let who = Person::Hero;
    for size in SIZES {
        b.size = size;
        b.p.controls = Default::default();
        b.load(game.clone());
        b.p.go(Panel::Gear(who));
        let row = |b: &Bench, id: &str| b.p.gear_rows(who).iter().position(|r| r.0 == id).unwrap();
        let brook = row(&b, "brook");
        let hood = row(&b, "hood");
        pad_click(&mut b, Action::Select(brook));
        let targets = b.paint(vec![]);
        b.p.controls.snap_to(
            targets
                .iter()
                .find(|r| r.2 == Action::Select(hood))
                .unwrap(),
        );
        let shot = frame(&mut b, None);
        let cue = shot.one("PREVIEW ONLY");
        let name = shot
            .text
            .iter()
            .find(|v| v.0 == "Moss hood" && v.1.top() > 577.)
            .unwrap()
            .1;
        assert!(name.top() > cue.bottom() && name.bottom() <= 640.);
        assert!(shot.targets.iter().all(|t| !t.0.intersects(name)));
        assert_eq!(b.p.selected, brook);
        assert!(shot.text.iter().any(|v| v.0 == "Brook ring"));
        pad_click(&mut b, Action::RingHand(Slot::Band));
        let rows = b.paint(vec![]);
        b.p.controls
            .snap_to(rows.iter().find(|r| r.1 == "E").unwrap());
        let shot = frame(&mut b, None);
        assert!(!shot.text.iter().any(|v| v.0 == "PREVIEW ONLY"));
        assert_eq!(b.p.game, game);
    }
}

// Keep native order. A queued action is consumed after the next device poll
// and before the first frame of its destination.
fn ward_frame(b: &mut Bench, pad: &mut device::PadInput) -> Words {
    pad.sample(b);
    b.p.progress(0.05, b.p.game.time).unwrap();
    walk_frame(
        &mut b.p,
        &Default::default(),
        &Default::default(),
        Vec2::ZERO,
        0.05,
    );
    frame(b, None)
}

fn ward_tap(b: &mut Bench, pad: &mut device::PadInput, key: bevy::prelude::GamepadButton) -> Words {
    pad.button(key, 1.);
    ward_frame(b, pad);
    if key == South {
        assert!(b.p.pending.is_none());
    }
    pad.button(key, 0.);
    ward_frame(b, pad)
}

#[test]
fn ward_expedition_back_restores_the_pointed_control_before_another_a() {
    use bevy::prelude::GamepadButton::{DPadRight, East, RightThumb, West};
    let mut b = Bench::new();
    let mut w = Walk::start(&b.p.data, 7);
    w.opening().unwrap();
    let ward = first_light::scenario::at_water(&b.p.data, w.stops["party"].clone()).unwrap();
    drop(w);
    for size in SIZES {
        for (gate, key, input) in [
            (false, "T", South),
            (true, "T", South),
            (true, "E", South),
            (true, "T", West),
        ] {
            let mut pad = device::PadInput::new();
            b.size = size;
            b.p.controls = Default::default();
            b.load(ward.clone());
            if gate {
                // The nearby interaction and the Expedition link both open Tower.
                b.p.walker.eye = crate::presentation::land::GATE;
            }
            let first = ward_tap(&mut b, &mut pad, RightThumb);
            let area = |k| first.targets.iter().find(|t| t.1 == k).unwrap().0;
            assert!(area("E").contains_rect(first.one("A")));
            if key == "T" && input == South {
                let aim = ward_tap(&mut b, &mut pad, DPadRight);
                assert!(area(key).contains_rect(aim.one("A")));
            }
            ward_tap(&mut b, &mut pad, input);
            ward_frame(&mut b, &mut pad);
            assert_eq!(b.p.panel, Panel::Tower);
            let routes = ward_tap(&mut b, &mut pad, RightTrigger2);
            assert_eq!(b.p.selected, 1);
            ward_tap(&mut b, &mut pad, South);
            assert_eq!(b.p.pending, Some(Action::Select(1)));
            ward_frame(&mut b, &mut pad);
            let map = routes.targets.iter().find(|t| t.1 == "M").unwrap();
            b.p.controls.snap_to(map);
            ward_tap(&mut b, &mut pad, South);
            ward_frame(&mut b, &mut pad);
            assert_eq!(b.p.panel, Panel::Survey(Route::Orrery, None));
            ward_tap(&mut b, &mut pad, East);
            assert_eq!(b.p.panel, Panel::Tower);
            assert_eq!(b.p.selected, 1);
            assert_eq!(b.p.controls.cursor, Some(map.0.center()));
            // A held on the map link cannot reopen the picker after B.
            pad.button(South, 1.);
            ward_frame(&mut b, &mut pad);
            let returned = ward_tap(&mut b, &mut pad, East);
            assert_eq!(b.p.panel, Panel::World);
            assert!(b.p.controls.point_world, "{size:?} {gate} {key} {input:?}");
            assert!(area(key).contains_rect(returned.one("A")));
            pad.button(South, 0.);
            for _ in 0..8 {
                let shot = ward_frame(&mut b, &mut pad);
                assert!(area(key).contains_rect(shot.one("A")));
                assert!(b.p.pending.is_none());
                assert_eq!(b.p.game, ward);
            }
            ward_tap(&mut b, &mut pad, South);
            assert_eq!(b.p.pending, Some(Action::Go(Panel::Tower)));
            ward_frame(&mut b, &mut pad);
            assert_eq!(b.p.panel, Panel::Tower);
            ward_tap(&mut b, &mut pad, East);
            ward_tap(&mut b, &mut pad, East);
            assert_eq!(b.p.panel, Panel::World);
            assert!(!b.p.controls.point_world && b.p.controls.cursor.is_none());
            assert!(b.p.pending.is_none());
        }
    }
}

#[test]
fn ward_expedition_preserves_walking_and_never_retargets_a_missing_control() {
    use bevy::prelude::{
        GamepadAxis::LeftStickY,
        GamepadButton::{East, RightThumb, West},
    };
    let mut b = Bench::new();
    let mut w = Walk::start(&b.p.data, 7);
    w.opening().unwrap();
    let ward = first_light::scenario::at_water(&b.p.data, w.stops["party"].clone()).unwrap();
    drop(w);
    b.load(ward.clone());
    let mut pad = device::PadInput::new();
    ward_tap(&mut b, &mut pad, West);
    assert_eq!(b.p.panel, Panel::Tower);
    let walking = ward_tap(&mut b, &mut pad, East);
    assert_eq!(b.p.panel, Panel::World);
    let near = walking.targets.iter().find(|t| t.1 == "E").unwrap();
    assert!(near.0.contains_rect(walking.one("A")));
    let start = b.p.walker.eye;
    pad.axis(LeftStickY, 1.);
    ward_frame(&mut b, &mut pad);
    assert_ne!(b.p.walker.eye, start);
    pad.axis(LeftStickY, 0.);
    let aiming = ward_tap(&mut b, &mut pad, RightThumb);
    assert!(near.0.contains_rect(aiming.one("A")), "stale X focus");
    b.p.walker.eye = crate::presentation::land::GATE;
    ward_tap(&mut b, &mut pad, South);
    ward_frame(&mut b, &mut pad);
    assert_eq!(b.p.panel, Panel::Tower);
    // Simulate a new proximity offer on return. T still opens the picker,
    // but neither that control nor E's replacement owns the old focus.
    b.p.walker.eye = start;
    let changed = ward_tap(&mut b, &mut pad, East);
    assert!(b.p.controls.point_world && b.p.controls.cursor.is_none());
    assert!(!changed.text.iter().any(|t| t.0 == "A"));
    ward_tap(&mut b, &mut pad, South);
    assert!(b.p.pending.is_none());
    assert_eq!(b.p.game, ward);
}

#[test]
fn ward_expedition_keys_mouse_and_departure_keep_their_own_return_paths() {
    use bevy::prelude::GamepadButton::{DPadRight, East, RightThumb};
    let mut b = Bench::new();
    let mut w = Walk::start(&b.p.data, 7);
    w.opening().unwrap();
    let ward = w.stops["party"].clone();
    drop(w);
    b.load(ward.clone());
    b.key("T");
    b.key("Esc");
    let targets = b.paint(vec![]);
    let caller = &targets[b.p.hotkey.unwrap()];
    assert_eq!(caller.1, "T");
    let tip = caller.0.center();
    b.click(tip.x, tip.y);
    assert_eq!(b.p.panel, Panel::Tower);
    b.key("Esc");
    b.paint(vec![]);
    assert!(b.p.hotkey.is_none() && b.p.controls.cursor.is_none());
    let mut pad = device::PadInput::new();
    ward_tap(&mut b, &mut pad, RightThumb);
    ward_tap(&mut b, &mut pad, DPadRight);
    ward_tap(&mut b, &mut pad, South);
    let routes = ward_frame(&mut b, &mut pad);
    b.p.controls
        .snap_to(routes.targets.iter().find(|t| t.1 == "E").unwrap());
    ward_tap(&mut b, &mut pad, South);
    assert_eq!(b.p.pending, Some(Action::Do(Cmd::Delve(false))));
    ward_frame(&mut b, &mut pad);
    b.finish_passage();
    ward_tap(&mut b, &mut pad, East);
    assert_eq!(b.p.panel, Panel::Leave);
    ward_tap(&mut b, &mut pad, East);
    assert_eq!(b.p.panel, Panel::World);
    assert!(b.p.game.expedition.is_some() && b.p.passage.is_none());
    assert_eq!(b.p.game.trips, ward.trips + 1);
    assert!(!b.p.controls.point_world && b.p.pending.is_none());
}

#[test]
fn the_tool_tile_names_the_replaceable_item_separately_from_the_weapon() {
    use Person::{Hero, Nella};
    use Slot::Tool;
    let mut b = Bench::new();
    let mut walk = Walk::start(&b.p.data, 7);
    walk.full().unwrap();
    let early = walk.stops["party"].clone();
    let fitted = walk.stops["case"].clone();
    drop(walk);
    let mut changed = fitted.clone();
    changed
        .apply(&b.p.data, Cmd::Craft("blade".into()))
        .unwrap();
    changed
        .apply(&b.p.data, Cmd::Equip(Nella, "blade".into()))
        .unwrap();
    changed
        .apply(&b.p.data, Cmd::Equip(Hero, "lens".into()))
        .unwrap();
    for (game, who, name, weapon) in [
        (&early, Hero, "Empty", "Wayfarer sword"),
        (&early, Nella, "Viewing glass", "Sun staff"),
        (&fitted, Nella, "Viewing glass", "Sun staff"),
        (&changed, Nella, "Rain blade", "Sun staff"),
        (&changed, Hero, "Viewing glass", "Wayfarer sword"),
    ] {
        for size in SIZES {
            for pad in [false, true] {
                b.p.controls = Default::default();
                b.size = size;
                b.load(game.clone());
                b.p.go(Panel::Gear(who));
                b.p.controls.pad = pad;
                let targets = b.paint(vec![]);
                let i = targets.iter().position(|t| t.1 == "T").unwrap();
                assert_eq!(targets[i].2, Action::GearSlot(who, Tool));
                if pad {
                    b.p.controls.snap_to(&targets[i]);
                } else {
                    b.p.hotkey = Some(i);
                }
                let shot = frame(&mut b, None);
                let tile = targets[i].0;
                let text = |s: &str| {
                    let (_, r, pt) = shot
                        .text
                        .iter()
                        .find(|t| t.0 == s && tile.contains(t.1.center()))
                        .unwrap();
                    assert!(*pt >= 13.39 && tile.contains_rect(*r));
                    *r
                };
                let heading = text("Tool");
                let item = text(name);
                assert!(heading.bottom() + 26. <= item.top());
                let caption = shot.one(&format!("Weapon · {weapon}"));
                assert!(shot.text.iter().any(|t| t.1 == caption && t.2 >= 13.39));
                assert!(shot.targets.iter().all(|t| !t.0.intersects(caption)));
                assert!(
                    !shot
                        .text
                        .iter()
                        .any(|t| t.0 == weapon && tile.contains(t.1.center()))
                );
                if let Some(creature) = game.captures.values().find(|v| v.fitted == Some(who)) {
                    let link = shot.targets.iter().find(|t| t.1 == "K").unwrap();
                    assert_eq!(link.2, Action::InspectFit(who, creature.id));
                    let talent = format!("Fitted / {}", creature.talent.key());
                    assert!(
                        shot.text
                            .iter()
                            .any(|t| t.0 == talent && t.2 >= 13.99 && link.0.contains_rect(t.1))
                    );
                }
                assert_eq!(b.p.game, *game);
            }
        }
    }
}

#[test]
fn gear_focus_explains_a_without_committing_on_the_tile() {
    use Action::{GearSlot, InspectFit, Select};
    use Person::Nella;
    let mut b = Bench::new();
    let mut walk = Walk::start(&b.p.data, 7);
    walk.full().unwrap();
    let mut game = walk.stops["case"].clone();
    game.apply(&b.p.data, Cmd::Craft("blade".into())).unwrap();
    let fitted = game
        .captures
        .values()
        .find(|v| v.fitted == Some(Nella))
        .unwrap();
    let species = b.p.data.road.species[&fitted.species].name.clone();
    let show = |b: &mut Bench, key: &str| {
        let target = b.paint(vec![]).into_iter().find(|t| t.1 == key).unwrap();
        b.p.controls.snap_to(&target);
        let shot = frame(b, None);
        assert!(target.0.contains_rect(shot.one("A")));
        (target.2, shot)
    };
    let hint = |shot: &Words, heading: &str, name: &str| {
        let header = shot.one(heading);
        let (_, line, pt) = shot
            .text
            .iter()
            .find(|t| t.0 == name && t.1.top() > 577.)
            .unwrap();
        assert!(*pt >= 14.99 && line.top() > header.bottom() && line.bottom() <= 640.);
        for (r, _, _) in &shot.targets {
            assert!(!r.intersects(header) && !r.intersects(*line));
        }
    };
    for size in SIZES {
        b.size = size;
        b.p.controls = Default::default();
        b.load(game.clone());
        b.p.go(Panel::Gear(Nella));
        b.p.controls.pad = true;
        let (k, shot) = show(&mut b, "K");
        assert_eq!(k, InspectFit(Nella, fitted.id));
        hint(&shot, "INSPECT CREATURE", &species);
        assert!(
            shot.targets
                .iter()
                .any(|(r, key, _)| key == "K" && r.contains_rect(shot.one("View")))
        );
        let (t, shot) = show(&mut b, "T");
        assert_eq!(t, GearSlot(Nella, Slot::Tool));
        hint(&shot, "INSPECT ONLY", "Viewing glass");
        shot.one("Tool   ·   0 free");
        shot.one(&format!(
            "Unequipping stores {species} ({}).",
            fitted.talent.key()
        ));
        pad_click(&mut b, t);
        assert_eq!(b.p.socket, Some(Slot::Tool));
        let index =
            b.p.gear_rows(Nella)
                .iter()
                .position(|r| r.0 == "blade")
                .unwrap();
        pad_click(&mut b, Select(index));
        let shot = frame(&mut b, None);
        let cue = shot.one("A");
        assert!(
            shot.targets
                .iter()
                .any(|(r, key, a)| key != "E" && *a == Select(index) && r.contains_rect(cue))
        );
        hint(&shot, "PREVIEW ONLY", "Rain blade");
        let storage = format!("Swapping stores {species} ({}).", fitted.talent.key());
        shot.one(&storage);
        let instruction = shot.one("Tap to view, hold A to move");
        assert!(
            instruction.bottom() <= 640.
                && shot.targets.iter().all(|t| !t.0.intersects(instruction))
        );
        let (equip, shot) = show(&mut b, "E");
        assert_eq!(equip, Action::Do(Cmd::Equip(Nella, "blade".into())));
        assert!(!shot.text.iter().any(|t| matches!(
            t.0.as_str(),
            "INSPECT CREATURE" | "INSPECT ONLY" | "PREVIEW ONLY" | "Tap to view, hold A to move"
        )));
        shot.one(&storage);
        assert_eq!(b.p.game, game);

        // Start a new press on stock. Its preview changes only after movement.
        let tile = shot
            .targets
            .iter()
            .find(|t| t.1 != "E" && t.2 == Select(index))
            .unwrap();
        b.p.controls.snap_to(tile);
        let mut pad = device::PadInput::new();
        pad.button(South, 1.);
        pad.sample(&mut b);
        let held = frame(&mut b, None);
        held.one("Release A on Tool to equip");
        b.p.controls
            .snap_to(held.targets.iter().find(|t| t.1 == "H").unwrap());
        pad.sample(&mut b);
        let wrong = frame(&mut b, None);
        wrong.one("Wrong slot · Move to Tool");
        wrong.one("Release away from Tool to cancel.");
        assert!(b.p.pending.is_none() && b.p.game == game);
        b.p.controls
            .snap_to(held.targets.iter().find(|t| t.1 == "T").unwrap());
        pad.sample(&mut b);
        let moving = frame(&mut b, None);
        let note = moving.one(&storage);
        let cancel = moving.one("Release away from Tool to cancel.");
        let release = moving.one("Release A on Tool to equip · Nella");
        assert!(note.bottom() < cancel.top() && cancel.bottom() < release.top());
        assert!(b.p.pending.is_none());
        assert_eq!(b.p.game, game);
        pad.button(South, 0.);
        pad.paint(&mut b);
        assert_eq!(b.p.pending, Some(equip));
    }
}

#[test]
fn empty_space_above_a_preview_does_not_mask_its_words_or_take_an_action() {
    let mut b = Bench::new();
    let mut w = Walk::start(&b.p.data, 7);
    w.full().unwrap();
    let ward = first_light::scenario::at_water(&b.p.data, w.stops["party"].clone()).unwrap();
    for size in SIZES {
        b.size = size;
        for panel in [Panel::Tower, Panel::Craft] {
            for pad in [false, true] {
                let mut device = device::PadInput::new();
                b.p.controls = Default::default();
                b.load(ward.clone());
                b.p.go(panel.clone());
                b.p.controls.pad = pad;
                b.p.pending = None;
                let page = frame(&mut b, None);
                let line = |index| {
                    page.targets
                        .iter()
                        .find(|t| t.2 == Action::Select(index))
                        .unwrap()
                        .0
                };
                let second = line(1);
                let gap = (line(0).bottom() + second.top()) * 0.5;
                let status = page
                    .text
                    .iter()
                    .find(|(text, r, _)| {
                        second.contains(r.center()) && matches!(text.as_str(), "OPEN" | "READY")
                    })
                    .unwrap()
                    .1;
                let header = page
                    .text
                    .iter()
                    .find(|(text, _, _)| text.starts_with("PREVIEW "))
                    .unwrap()
                    .1;
                let screen = Rect::from_min_size(Pos2::ZERO, size.into());
                let scale = (size[0] / 1024.).min(size[1] / 640.);
                for (tip, words) in [
                    (pos2(status.left() - 4., gap), status),
                    (header.center(), header),
                ] {
                    assert!(!page.targets.iter().any(|(r, _, _)| r.contains(tip)));
                    let mouse = screen.center() + (tip - pos2(512., 320.)) * scale;
                    for step in 0..5 {
                        b.p.real_time += if step == 1 { 0.4 } else { 0.04 };
                        let mut events = Vec::new();
                        if pad {
                            b.p.controls.cursor = Some(tip);
                        } else {
                            events.push(Event::PointerMoved(mouse));
                        }
                        if step == 2 || step == 4 {
                            if pad {
                                device.button(South, if step == 2 { 1. } else { 0. });
                            } else {
                                events.push(Event::PointerButton {
                                    pos: mouse,
                                    button: PointerButton::Primary,
                                    pressed: step == 2,
                                    modifiers: Default::default(),
                                });
                            }
                        }
                        if pad {
                            device.sample(&mut b);
                        }
                        b.ctx.begin_pass(RawInput {
                            screen_rect: Some(screen),
                            events,
                            focused: true,
                            ..Default::default()
                        });
                        let mut u = Pad::new(&b.p, &b.ctx, &b.resources);
                        scene(&mut u, &b.p);
                        assert_eq!(u.targets, page.targets);
                        let protected = u.area(words).shrink(0.5);
                        let layer = u.painter.layer_id();
                        let first = b.ctx.graphics(|g| g.get(layer).unwrap().next_idx().0);
                        dispatch(&mut b.p, u);
                        let out = b.ctx.end_pass();
                        let pointer = &out.shapes[first..];
                        assert!(!pointer.is_empty());
                        assert!(
                            !pointer
                                .iter()
                                .any(|q| q.shape.visual_bounding_rect().intersects(protected)),
                            "{panel:?} {size:?} pad={pad}, step {step}, tip {tip:?} covers {words:?}"
                        );
                        assert_eq!(b.p.pending, None);
                        assert_eq!(b.p.game, ward);
                    }
                }
            }
        }
    }
}
