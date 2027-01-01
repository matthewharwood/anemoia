use super::*;
use Slot::{Band, Ring};
use bevy::prelude::GamepadButton::{LeftTrigger2, RightTrigger, RightTrigger2, South};
use first_light::content::LootKind::Junk;

fn gear() -> Bench {
    let mut b = load_stock("gear-band");
    b.p.proof = false;
    b
}

fn words(b: &mut Bench) -> Vec<String> {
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
        .filter_map(|s| match s.shape {
            egui::Shape::Text(t) if t.override_text_color.is_none() => {
                Some(t.galley.text().to_owned())
            }
            _ => None,
        })
        .collect()
}

#[test]
fn returning_a_ring_depends_on_the_selected_wearer_and_finger() {
    let mut b = gear();
    b.p.game.apply(&b.p.data, Cmd::Remove(Hero, Band)).unwrap();
    let brook = gear_index(&b, Hero, "brook");
    tile(&mut b, Select(brook));
    let before = b.p.game.clone();
    for person in [Hero, Person::Nella] {
        if person != Hero {
            tile(&mut b, Action::Wearer(person));
        }
        for key in ["F", "G"] {
            b.key(key);
            let replacing = person == Hero && key == "F";
            let text = words(&mut b).join(" | ");
            assert_eq!(text.contains("returns to your bag"), replacing, "{text}");
            assert!(
                text.contains(if replacing {
                    "Replace left ring"
                } else {
                    "Equip "
                }),
                "{text}"
            );
        }
    }
    tile(&mut b, Action::Wearer(Hero));
    let i = gear_index(&b, Hero, "basalt");
    tile(&mut b, Select(i));
    b.key("F");
    assert_eq!(preview(&mut b, "E"), Action::GearSlot(Hero, Ring));
    assert!(!words(&mut b).join(" ").contains("returns to your bag"));
    assert_eq!(b.p.game, before);
}

fn center(b: &mut Bench, a: Action) -> Pos2 {
    b.paint(vec![])
        .into_iter()
        .find(|v| v.2 == a)
        .unwrap()
        .0
        .center()
}

#[test]
fn a_filter_change_ends_the_drag_even_if_the_tab_returns() {
    for side in [Ring, Band] {
        let mut b = gear();
        let mut pad = device::PadInput::new();
        let before = b.p.game.clone();
        b.p.controls.pad = true;
        pad.paint(&mut b);
        let id = gear_index(&b, Hero, "brook");
        for buttons in [
            &[RightTrigger2][..],
            &[RightTrigger2, LeftTrigger2],
            &[RightTrigger],
        ] {
            let start = center(&mut b, Select(id));
            b.p.controls.cursor = Some(start);
            pad.button(South, 1.);
            pad.paint(&mut b);
            assert!(b.p.controls.gear_drag.is_some());
            for &button in buttons {
                for strength in [1., 0.] {
                    pad.button(button, strength);
                    pad.paint(&mut b);
                    b.p.progress(0.05, b.p.game.time).unwrap();
                }
                if button == RightTrigger2 {
                    assert_eq!(b.p.filter, Some(Junk));
                }
                assert!(b.p.controls.gear_drag.is_none() && b.p.controls.pressed_target.is_none());
            }
            let Gear(who) = b.p.panel else { panic!() };
            let dest = center(&mut b, Action::GearSlot(who, side));
            b.p.controls.cursor = Some(dest);
            pad.button(South, 0.);
            pad.paint(&mut b);
            assert!(b.p.pending.is_none());
            assert_eq!(before, b.p.game);
            if b.p.filter.is_some() {
                pad_click(&mut b, Action::Filter(None));
            }
        }
    }
}

#[test]
fn a_keyboard_filter_cannot_leave_a_mouse_drop_armed() {
    let mut b = gear();
    b.size = [1024., 640.];
    let id = gear_index(&b, Hero, "brook");
    let start = center(&mut b, Select(id));
    let mouse = |pos, pressed| {
        vec![
            Event::PointerMoved(pos),
            Event::PointerButton {
                pos,
                button: PointerButton::Primary,
                pressed,
                modifiers: Default::default(),
            },
        ]
    };
    let targets = b.paint(mouse(start, true));
    assert!(b.p.controls.gear_drag.is_some());
    b.p.hotkey = targets
        .iter()
        .position(|v| v.2 == Action::Filter(Some(Junk)));
    b.key("Enter");
    assert_eq!(b.p.filter, Some(Junk));
    let dest = center(&mut b, Action::GearSlot(Hero, Ring));
    b.paint(mouse(dest, false));
    assert_eq!(b.p.pending, None);
    assert!(b.p.controls.gear_drag.is_none());
}

#[test]
fn reopening_after_a_ring_reversal_restores_stock_and_the_wearer() {
    for (who, slot) in [(Hero, Band), (Person::Nella, Ring)] {
        let mut b = gear();
        let before = b.p.game.amount("brook");
        b.p.perform(Action::Do(Cmd::EquipAt(who, "brook".into(), slot)))
            .unwrap();
        assert_eq!(b.p.game.amount("brook"), before - 1);
        b.p.progress(0.5, b.p.game.time).unwrap();
        b.p.perform(Action::Do(Cmd::Remove(who, slot))).unwrap();
        assert_eq!(b.p.game.amount("brook"), before);
        assert!(!b.p.game.members[&who].kit.contains_key(&slot));
        b.key("I");
        assert_eq!(b.p.panel, Stores);
        assert!(words(&mut b).contains(&"+1 Brook ring".to_owned()));

        let file = std::env::temp_dir().join(format!(
            "first-light-ring-{}-{}.ron",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        b.p.game.save(&file).unwrap();
        let reopened = Game::load(&b.p.data, &file).unwrap();
        assert_eq!(reopened, b.p.game);
        std::fs::remove_file(file).unwrap();

        let mut fresh = Bench::new();
        fresh.load(reopened);
        fresh.p.go(Gear(who));
        assert!(fresh.p.payments.is_empty());
        assert!(
            !words(&mut fresh)
                .iter()
                .any(|s| s == "+1 Brook ring" || s == "−1 Brook ring")
        );
    }
}

#[test]
fn quick_unequip_shows_the_return_in_gear_and_the_bag() {
    for delay in [0.5, 2.3] {
        let mut b = gear();
        let before = b.p.game.amount("brook");
        b.key("E");
        b.p.progress(delay, b.p.game.time).unwrap();
        b.key("E");
        assert_eq!(b.p.game.amount("brook"), before);
        for panel in [Gear(Hero), Stores] {
            if panel == Stores {
                b.key("I");
            }
            assert_eq!(b.p.panel, panel);
            let names = words(&mut b);
            assert!(
                names.iter().any(|t| t == "+1 Brook ring"),
                "{panel:?} {names:?}"
            );
            assert!(!names.iter().any(|t| t == "−1 Brook ring"));
            assert!(names.contains(&format!("{before} left")));
            assert!(!names.contains(&format!("{} left", before - 1)));
        }
    }
}

#[test]
fn repeated_equips_keep_both_wearers_and_one_current_balance() {
    let mut b = gear();
    b.key("E");
    b.p.perform(Action::Do(Cmd::EquipAt(
        Person::Nella,
        "brook".into(),
        Ring,
    )))
    .unwrap();
    assert_eq!(b.p.game.amount("brook"), 0);
    let events = b.p.payments.clone();
    assert!(
        b.p.perform(Action::Do(Cmd::EquipAt(Hero, "brook".into(), Band)))
            .is_err()
    );
    assert_eq!(events, b.p.payments);
    for panel in [Gear(Hero), Stores] {
        if panel == Stores {
            b.key("I");
        }
        let names = words(&mut b);
        let count = |s: &str| names.iter().filter(|t| *t == s).count();
        assert_eq!(count("−1 Brook ring"), 2, "{panel:?} {names:?}");
        assert_eq!(count("0 left"), 1);
        assert_eq!(count("1 left"), 0);
        assert!(count("NELLA") > 0 && count("YOU") > 0);
    }
    b.key("I");
    b.p.perform(Action::Do(Cmd::EquipAt(Hero, "ember".into(), Band)))
        .unwrap();
    let names = words(&mut b);
    for text in ["+1 Brook ring", "−1 Brook ring", "−1 Cinder ring", "1 left"] {
        assert!(names.iter().any(|t| t == text), "{text} {names:?}");
    }
}

#[test]
fn gear_receipts_clear_the_heading_comparison_and_all_controls() {
    let mut b = gear();
    b.key("E");
    for key in ["bellcap", "greaves"] {
        b.p.perform(Action::Do(Cmd::Equip(Hero, key.into())))
            .unwrap();
    }
    let paid = b.p.real_time;
    for size in [
        [640., 420.],
        [1024., 640.],
        [1280., 720.],
        [1440., 900.],
        [3440., 1440.],
    ] {
        b.size = size;
        for pad in [false, true] {
            b.p.controls.pad = pad;
            for age in [0., 0.33, 1.3, 2.17, 2.19] {
                b.p.real_time = paid + age;
                let screen = Rect::from_min_size(Pos2::ZERO, size.into());
                b.ctx.begin_pass(RawInput {
                    screen_rect: Some(screen),
                    focused: true,
                    ..Default::default()
                });
                let mut u = Pad::new(&b.p, &b.ctx, &b.resources);
                scene(&mut u, &b.p);
                let mut plates = Vec::new();
                let mut heading = None;
                let mut text = Vec::new();
                for s in b.ctx.end_pass().shapes {
                    match s.shape {
                        egui::Shape::Text(t) if t.galley.text() == "PARTY   /   EQUIPMENT" => {
                            heading = Some(Rect::from_min_size(t.pos, t.galley.size()))
                        }
                        egui::Shape::Text(t) if t.override_text_color.is_none() => {
                            text.push(Rect::from_min_size(t.pos, t.galley.size()))
                        }
                        egui::Shape::Mesh(m)
                            if (m.calc_bounds().width() / u.scale - 250.).abs() < 0.1 =>
                        {
                            plates.push(m.calc_bounds())
                        }
                        _ => {}
                    }
                }
                assert_eq!(plates.len(), usize::from(age < 2.18));
                for r in plates {
                    assert!(screen.contains_rect(r));
                    assert!(!heading.unwrap().intersects(r));
                    assert!(r.bottom() < u.p(0., 103.).y);
                    for (i, line) in text
                        .iter()
                        .enumerate()
                        .filter(|(_, t)| r.contains(t.center()))
                    {
                        assert!(r.contains_rect(*line));
                        assert!(text[..i].iter().all(|t| !line.intersect(*t).is_positive()));
                    }
                    for target in &u.targets {
                        assert!(!u.area(target.0).intersects(r), "{target:?} {r:?}");
                    }
                }
            }
        }
    }
}

#[test]
fn ring_settings_have_distinct_contours_without_color() {
    let b = Bench::new();
    let paths = |id: &str| {
        b.ctx.begin_pass(RawInput::default());
        let u = Pad::new(&b.p, &b.ctx, &b.resources);
        u.art(item_art(id), rect(0., 0., 35., 35.));
        b.ctx
            .end_pass()
            .shapes
            .into_iter()
            .filter_map(|s| match s.shape {
                egui::Shape::Path(p)
                    if p.closed && p.fill == Ink::TRANSPARENT && p.points.len() > 4 =>
                {
                    Some(p.points)
                }
                _ => None,
            })
            .collect::<Vec<_>>()
    };
    let [root, brook, cinder] = ["basalt", "brook", "ember"].map(paths);
    assert!(!root.is_empty() && !brook.is_empty() && !cinder.is_empty());
    assert!(root != brook && brook != cinder && root != cinder);
}

#[test]
fn the_plan_and_payment_keep_the_report_material_illustrations() {
    // Compare drawing operations independently of position and scale.
    // A single image of the gate or the cog is not the material drawing.
    fn signature(b: &Bench, draw: impl FnOnce(&mut Pad)) -> Vec<(Ink, usize)> {
        b.ctx.begin_pass(RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, b.size.into())),
            ..Default::default()
        });
        let mut u = Pad::new(&b.p, &b.ctx, &b.resources);
        draw(&mut u);
        b.ctx
            .end_pass()
            .shapes
            .into_iter()
            .filter_map(|s| match s.shape {
                egui::Shape::Path(path) => Some((path.fill, path.points.len())),
                egui::Shape::Circle(c) => Some((c.fill, 0)),
                egui::Shape::LineSegment { stroke, .. } => Some((stroke.color, 2)),
                _ => None,
            })
            .collect()
    }
    let mut b = Bench::new();
    let mut walk = Walk::start(&b.p.data, 7);
    walk.opening().unwrap();
    b.load(walk.stops["foundation"].clone());
    b.key("E");
    b.walk(1. / 30.);
    assert_eq!(b.p.panel, Panel::ConfirmBuild(Project::Home));
    let plan = signature(&b, |u| scene(u, &b.p));
    b.key("E");
    let paid = signature(&b, |u| scene(u, &b.p));
    for key in ["wood", "rock"] {
        let image = signature(&b, |u| u.art(item_art(key), rect(0., 0., 25., 25.)));
        let glyph = signature(&b, |u| {
            u.item_mark(key, &b.p.data.rules.items[key].icon, 14., 14., 22.)
        });
        assert!(glyph.len() > 1);
        for surface in [&image, &plan, &paid] {
            assert!(
                surface.windows(glyph.len()).any(|drawing| drawing == glyph),
                "{key}"
            );
        }
    }
}

#[test]
fn aiming_at_stock_keeps_the_quantity_visible_and_the_tile_clickable() {
    let mut b = gear();
    b.size = [1024., 640.];
    let i = gear_index(&b, Hero, "brook");
    let target = Select(i);
    let cell = b
        .paint(vec![])
        .into_iter()
        .find(|t| t.2 == target)
        .unwrap()
        .0;
    let count = pos2(cell.right() - system::GLYPH_SPACE - 13., cell.top() + 14.);
    // Approach from above-left. The tip is outside the count circle, but
    // the wrist of a full glove would cross the middle of the numeral.
    let approach = count - egui::vec2(7., 10.);
    let ink = Rect::from_center_size(count, egui::vec2(5., 8.));
    let before = b.p.game.clone();
    for (tip, pad) in [
        (approach, false),
        (approach, true),
        (count, false),
        (count, true),
    ] {
        b.p.controls = Default::default();
        b.p.controls.pad = pad;
        if pad {
            b.p.controls.cursor = Some(tip);
        }
        b.ctx.begin_pass(RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, b.size.into())),
            events: if pad {
                vec![Event::PointerGone]
            } else {
                vec![Event::PointerMoved(tip)]
            },
            focused: true,
            ..Default::default()
        });
        let mut ui = Pad::new(&b.p, &b.ctx, &b.resources);
        scene(&mut ui, &b.p);
        assert_eq!(ui.pointer, Some(tip));
        let layer = ui.painter.layer_id();
        let first = b.ctx.graphics(|layers| {
            let list = layers.get(layer).unwrap();
            assert!(list.all_entries().any(|s| matches!(&s.shape,
                egui::Shape::Text(t) if t.galley.text() == before.amount("brook").to_string()
                && t.visual_bounding_rect().contains(count))));
            list.next_idx().0
        });
        dispatch(&mut b.p, ui);
        let frames = b.ctx.end_pass().shapes;
        let marks = &frames[first..];
        if tip == count {
            // On the count the tip is indicated by opposing ticks instead of a central dot.
            assert!(
                marks
                    .iter()
                    .filter(|s| matches!(s.shape, egui::Shape::LineSegment { .. }))
                    .count()
                    >= 4
            );
        } else {
            assert!(marks.iter().any(|s| matches!(&s.shape,
                egui::Shape::Circle(c) if c.center.distance(tip) < 0.1 && c.fill.a() > 0)));
        }
        for s in marks {
            if let egui::Shape::Circle(c) = &s.shape
                && c.fill.a() == 0
                && c.center.distance(count) + ink.size().length() * 0.5 < c.radius - c.stroke.width
            {
                continue; // The clear interior of the rim can contain the number.
            }
            if matches!(
                s.shape,
                egui::Shape::LineSegment { .. } | egui::Shape::Circle(_)
            ) {
                assert!(
                    !s.shape.visual_bounding_rect().intersects(ink),
                    "{pad} {:?}",
                    s.shape
                );
            }
        }
        if pad {
            let mut device = device::PadInput::new();
            for value in [1., 1., 0.] {
                device.button(South, value);
                device.paint(&mut b);
                if value > 0. {
                    assert!(b.p.pending.is_none() && b.p.controls.gear_drag.is_some());
                }
            }
            assert_eq!(b.p.pending, Some(target.clone()));
            b.p.progress(0., b.p.game.time).unwrap();
        } else {
            b.click(tip.x, tip.y);
        }
        assert_eq!(b.p.selected, i);
        assert_eq!(b.p.game, before);
    }
}
