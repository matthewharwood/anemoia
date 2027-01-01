//! Inspect the marks sent to egui separately from the commands they describe.
use super::*;
use Panel::*;
use device::PadInput;
use egui::Shape;

const SIZES: [[f32; 2]; 4] = [[1280., 720.], [1440., 900.], [2560., 1020.], [3440., 1440.]];

struct Sheet {
    ink: Vec<Shape>,
    scale: f32,
    origin: Pos2,
}

impl Sheet {
    fn shows(&self, s: &str) -> bool {
        self.ink
            .iter()
            .any(|shape| matches!(shape, Shape::Text(t) if t.galley.text() == s))
    }

    fn point(&self, at: Pos2) -> Pos2 {
        ((at - self.origin) / self.scale).to_pos2()
    }

    // Read the pin's perimeter and solid core independently of its colour.
    fn pin(&self, cell: Rect) -> Option<bool> {
        let outline = self.ink.iter().find_map(|shape| {
            let Shape::Path(p) = shape else { return None };
            (p.closed && p.points.len() == 8 && cell.contains(self.point(p.points[0])))
                .then(|| Rect::from_points(&p.points).center())
        })?;
        Some(self.ink.iter().any(|shape| {
            matches!(shape, Shape::Rect(r)
            if r.rect.contains(outline) && r.rect.width() < 8. * self.scale && r.fill.a() > 0)
        }))
    }

    // A spark has a tall ray. The empty circle has a horizontal bar.
    fn light(&self, area: Rect) -> Option<bool> {
        let mut spark = false;
        let mut empty = false;
        let mut dash = false;
        for shape in &self.ink {
            match shape {
                Shape::Circle(c)
                    if area.contains(self.point(c.center))
                        && c.fill.a() == 0
                        && (c.radius / self.scale - 6.5).abs() < 0.1 =>
                {
                    empty = true
                }
                Shape::LineSegment { points, .. } if area.contains(self.point(points[0])) => {
                    let size = (points[1] - points[0]).abs() / self.scale;
                    spark |= size.y > 17. && size.x < 0.1;
                    dash |= (size.x - 6.).abs() < 0.1 && size.y < 0.1;
                }
                _ => {}
            }
        }
        assert_eq!(empty, dash);
        assert!(!(spark && empty));
        (spark || empty).then_some(spark)
    }
}

fn read(b: &Bench) -> Sheet {
    b.ctx.begin_pass(RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, b.size.into())),
        focused: true,
        ..Default::default()
    });
    let mut u = Pad::new(&b.p, &b.ctx, &b.resources);
    scene(&mut u, &b.p);
    let ink = b
        .ctx
        .end_pass()
        .shapes
        .into_iter()
        .map(|s| s.shape)
        .collect();
    Sheet {
        ink,
        scale: u.scale,
        origin: u.origin,
    }
}

#[test]
fn the_street_map_names_the_open_arch_in_front_from_either_entrance() {
    let mut b = Bench::new();
    let mut w = Walk::start(&b.p.data, 7);
    w.full().unwrap();
    let stops = w.stops;
    let mut routes = 0;
    for path in [
        &["lamps"][..],
        &["street", "latch", "balcony"],
        &["street"],
        &["lamps", "east", "latch"],
        &["lamps", "east"],
        &["street", "latch"],
    ] {
        let mut here = stops["book"].clone();
        for key in path {
            here.apply(&b.p.data, Cmd::Travel(key.to_string())).unwrap();
        }
        let card = b.p.data.world.get(here.here()).unwrap().clone();
        for (i, gate) in card.exits.iter().enumerate() {
            let destination = &b.p.data.world.get(gate.to.card).unwrap().name;
            let label = format!("Ahead  ·  {destination}");
            for size in SIZES {
                b.size = size;
                b.load(here.clone());
                b.p.walker.face(Vec3::from(gate.at));
                let sheet = read(&b);
                assert!(sheet.shows(&label), "{path:?} {} -> {label}", gate.key);
                assert!(!sheet.shows("N"), "fixed diagram");
                b.p.walker.yaw += std::f32::consts::PI;
                assert!(!read(&b).shows(&label));
                assert_eq!(b.p.game, here);
            }
            b.p.walker.face(Vec3::from(gate.at));
            b.key("M");
            b.key(digit(i));
            assert_eq!(b.p.walker.door.as_ref(), Some(&gate.key));
            b.walk(1. / 30.);
            assert_eq!(b.p.game.here(), gate.to.card);
            routes += 1;
        }
    }
    assert_eq!(routes, 12);
    // Ward plots still use the local compass. The unopened latch cannot
    // provide a destination even when facing it directly.
    for size in SIZES {
        b.size = size;
        b.load(stops["party"].clone());
        assert!(read(&b).shows("N"));
        let mut closed = b.p.game.clone();
        closed
            .apply(&b.p.data, Cmd::Travel("street".into()))
            .unwrap();
        b.load(closed);
        let card = b.p.data.world.get(b.p.game.here()).unwrap();
        let latch = card.exits.iter().find(|e| e.key == "latch").unwrap();
        assert!(!b.p.game.progress.allows(card.id, &latch.when));
        b.p.walker.face(Vec3::from(latch.at));
        assert!(read(&b).shows("City map"));
    }
}

fn south(b: &mut Bench, pad: &mut PadInput, action: Action) {
    for level in [1., 0.] {
        pad.button(bevy::prelude::GamepadButton::South, level);
        pad.paint(b);
        assert_eq!(b.p.pending.as_ref(), (level == 0.).then_some(&action));
        b.p.progress(0., b.p.game.time).unwrap();
    }
}

#[test]
fn a_focused_route_category_changes_both_the_pin_and_the_next_action() {
    let mut b = Bench::new();
    let mut w = Walk::start(&b.p.data, 7);
    w.full().unwrap();
    w.alternate_return().unwrap();
    let mut stops = w.stops;
    let mut pad = PadInput::new();
    for source in ["floor-51", "receipt-map", "route-live"] {
        let g = crate::proof::state(&mut stops, source).unwrap();
        for size in SIZES {
            b.size = size;
            b.p.controls = Default::default();
            b.load(g.clone());
            crate::proof::select(&mut b.p, source);
            b.p.proof = false;
            let before = b.p.game.clone();
            let page = b.p.page;
            b.p.controls.pad = true;
            let targets = b.paint(vec![]);
            let key = |i| {
                targets
                    .iter()
                    .find(|t| t.2 == Action::Highlight(i))
                    .unwrap()
                    .0
            };
            for (i, noun) in ["entry", "fights", "gathering", "logs", "deaths"]
                .iter()
                .enumerate()
            {
                let tab = key(i);
                let next = key((i + 1) % 5);
                b.p.controls.cursor = Some(tab.center());
                b.p.controls.snap = false;
                let preview = read(&b);
                assert!(
                    preview.shows(&format!("Pin {noun}")),
                    "{source} {noun} {size:?}"
                );
                assert_eq!(preview.pin(tab), Some(false));
                assert_eq!(b.p.topic, 2);
                south(&mut b, &mut pad, Action::Highlight(i));
                let set = read(&b);
                assert_eq!(b.p.topic, i + 10);
                assert!(set.shows(&format!("Unpin {noun}")));
                assert_eq!(set.pin(tab), Some(true));
                // Looking elsewhere must not replace the stored pin.
                b.p.controls.cursor = Some(next.center());
                let other = read(&b);
                assert_eq!(other.pin(tab), Some(true));
                assert_eq!(other.pin(next), Some(false));
                b.p.controls.cursor = Some(pos2(12., 12.));
                let away = read(&b);
                assert_eq!(away.pin(tab), Some(true));
                assert_eq!(away.pin(next), None);
                assert!(!away.shows(&format!("Unpin {noun}")));
                b.p.controls.cursor = Some(tab.center());
                south(&mut b, &mut pad, Action::Highlight(i));
                assert_eq!(read(&b).pin(tab), Some(false));
                assert_eq!(b.p.topic, 2);
                assert_eq!(b.p.game, before);
                assert_eq!(b.p.page, page);
            }
            // Press over Fight, release over Gather. Neither should stick.
            b.p.controls.cursor = Some(key(1).center());
            pad.button(bevy::prelude::GamepadButton::South, 1.);
            pad.paint(&mut b);
            b.p.controls.cursor = Some(key(2).center());
            pad.button(bevy::prelude::GamepadButton::South, 0.);
            pad.paint(&mut b);
            assert_eq!(b.p.pending, None);
            assert_eq!(b.p.topic, 2);
        }
    }
}

#[test]
fn route_map_pins_stay_inside_the_report_and_keep_their_caller() {
    let mut b = Bench::new();
    crate::proof::select(&mut b.p, "receipt-map");
    let recent = b.p.game.clone();
    let mut past = recent.clone();
    past.apply(&b.p.data, Cmd::Dismiss).unwrap();
    for size in SIZES {
        b.size = size;
        for source in [&recent, &past] {
            b.p.controls = Default::default();
            b.load(source.clone());
            let id = b.p.game.receipts[0].id;
            if !source.reading {
                b.p.go(Archive(id));
            }
            let original = b.p.panel.clone();
            let game = b.p.game.clone();
            b.key("M");
            let map = Survey(first_light::Route::FirstLight, Some(id));
            assert_eq!(b.p.panel, map);
            let hits = b.paint(vec![]);
            let i = hits
                .iter()
                .position(|t| t.2 == Action::Highlight(1))
                .unwrap();
            let r = hits[i].0;
            b.p.hotkey = Some(i);
            assert!(read(&b).shows("Pin fights"));
            b.key("Enter");
            assert!(read(&b).shows("Unpin fights"));
            b.click(r.center().x, r.center().y);
            assert_eq!(b.p.topic, 2);
            b.click(r.center().x, r.center().y);
            assert_eq!(b.p.topic, 11);
            b.key("Esc");
            assert_eq!(b.p.panel, original);
            assert_eq!(focused(&mut b), Some(Action::Go(map)));
            assert_eq!(b.p.game, game);
        }
        b.p.go(Tower);
        b.key("M");
        assert_eq!(b.p.panel, Survey(first_light::Route::FirstLight, None));
        assert!(
            !b.paint(vec![])
                .iter()
                .any(|t| matches!(t.2, Action::Highlight(_)))
        );
    }
}

#[test]
fn the_grid_and_key_distinguish_every_saved_light_without_hue() {
    let mut b = Bench::new();
    let mut w = Walk::start(&b.p.data, 7);
    w.opening().unwrap();
    let g = crate::exercise::roads::quick_visit(&b.p.data, w.stops["party"].clone()).unwrap();
    assert_eq!(g.memories.len(), 13);
    check_grid(&mut b, &g);
    // Hold a non-contiguous six-and-six mix on the first page. The last
    // page has a cleared light, a pending crossing and ten hidden entries.
    let mut mixed = g.clone();
    for (i, m) in mixed.memories.iter_mut().enumerate() {
        m.lit = matches!(i, 0 | 2 | 4 | 5 | 6 | 10 | 12);
    }
    check_grid(&mut b, &mixed);
}

#[test]
fn the_pointer_leaves_the_map_category_and_review_label_clear() {
    let mut b = Bench::new();
    let mut w = Walk::start(&b.p.data, 7);
    w.full().unwrap();
    w.alternate_return().unwrap();
    let map = crate::proof::state(&mut w.stops, "floor-51").unwrap();
    drop(w);
    b.size = [1024., 640.];
    for (command, label) in [
        (Action::Go(Leave), "Review retreat"),
        (Action::Highlight(2), "Gather"),
    ] {
        if command == Action::Go(Leave) {
            b.p.go(Tower);
            b.key("E");
            b.key("Space");
        } else {
            b.load(map.clone());
            crate::proof::select(&mut b.p, "floor-51");
            b.p.proof = false;
            b.p.hotkey = None;
        }
        let game = b.p.game.clone();
        let cell = b
            .paint(vec![])
            .into_iter()
            .find(|row| row.2 == command)
            .unwrap()
            .0;
        for pad in [false, true] {
            let at = cell.center() - egui::vec2(6., 0.);
            b.p.controls = Default::default();
            b.p.controls.pad = pad;
            if pad {
                b.p.controls.cursor = Some(at);
            }
            b.ctx.begin_pass(RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, b.size.into())),
                events: if pad {
                    vec![Event::PointerGone]
                } else {
                    vec![Event::PointerMoved(at)]
                },
                focused: true,
                ..Default::default()
            });
            let mut ui = Pad::new(&b.p, &b.ctx, &b.resources);
            scene(&mut ui, &b.p);
            assert_eq!(ui.pointer, Some(at));
            let layer = ui.painter.layer_id();
            let (start, ink) = b.ctx.graphics(|layers| {
                let list = layers.get(layer).unwrap();
                let ink = list
                    .all_entries()
                    .find_map(|entry| match &entry.shape {
                        Shape::Text(t) if t.galley.text().eq_ignore_ascii_case(label) => {
                            Some(t.visual_bounding_rect())
                        }
                        _ => None,
                    })
                    .unwrap();
                (list.next_idx().0, ink)
            });
            assert!(ink.contains(at), "{ink:?} {at:?}");
            dispatch(&mut b.p, ui);
            let frames = b.ctx.end_pass().shapes;
            let mut ticks = 0;
            for entry in &frames[start..] {
                if let Shape::LineSegment { .. } = entry.shape {
                    ticks += 1;
                }
                if matches!(
                    entry.shape,
                    Shape::LineSegment { .. } | Shape::Circle(_) | Shape::Path(_)
                ) {
                    assert!(
                        !entry.shape.visual_bounding_rect().intersects(ink),
                        "{label} {pad} {:?}",
                        entry.shape
                    );
                }
            }
            assert!(ticks >= 4);
            assert_eq!(b.p.game, game);
            assert!(b.p.pending.is_none());
        }
    }
}

fn check_grid(b: &mut Bench, g: &Game) {
    for size in SIZES {
        b.size = size;
        for mode in ["keys", "pointer", "pad"] {
            b.p.controls = Default::default();
            b.load(g.clone());
            b.p.go(Journal);
            b.key("W");
            assert_eq!(b.p.panel, WindowRoads);
            b.p.controls.pad = mode == "pad";
            for page in [1, 0] {
                if page == 0 {
                    b.key("Z");
                }
                let grid = b.paint(vec![]);
                let cells: Vec<_> = grid
                    .iter()
                    .enumerate()
                    .filter(|(_, t)| matches!(t.2, Action::Select(_)))
                    .collect();
                assert_eq!(cells.len(), if page == 0 { 12 } else { 2 });
                let x = cells[0].1.0.left();
                let key = read(b);
                assert!(key.shows("Earned") && key.shows("Missed"));
                let open = b.p.selected;
                let other = (open + 1) % cells.len();
                let aim = cells[other].1.0.center();
                if mode == "pad" {
                    b.p.controls.cursor = Some(aim);
                } else if mode == "keys" {
                    b.p.hotkey = Some(cells[other].0);
                } else {
                    let at = key.origin + aim.to_vec2() * key.scale;
                    b.paint(vec![Event::PointerMoved(at)]);
                }
                let id = format!("CROSSING {:02}    /    ", open + 1);
                assert!(
                    read(b)
                        .ink
                        .iter()
                        .any(|s| matches!(s, Shape::Text(t) if t.galley.text().starts_with(&id)))
                );
                assert_eq!(b.p.selected, open);
                assert_eq!(key.light(rect(x + 101., 475., 32., 28.)), Some(true));
                assert_eq!(key.light(rect(x + 206., 475., 32., 28.)), Some(false));
                for (target, (r, _, a)) in cells {
                    let Action::Select(i) = *a else {
                        unreachable!()
                    };
                    let expected = g.memories.get(page * 12 + i).map(|m| m.lit);
                    assert_eq!(key.light(*r), expected);
                    match mode {
                        "pad" => pad_click(b, a.clone()),
                        "pointer" => b.click(r.center().x, r.center().y),
                        _ => {
                            b.p.hotkey = Some(target);
                            b.key("Enter");
                        }
                    }
                    assert_eq!((b.p.page, b.p.selected), (page, i));
                    let detail = read(b);
                    assert_eq!(detail.light(*r), expected);
                    // An aimed but unconfirmed tile must not rename the open entry.
                    let id = format!("CROSSING {:02}    /    ", i + 1);
                    assert!(detail.ink.iter().any(|s| matches!(s, Shape::Text(t)
                        if t.galley.text().starts_with(&id)
                            && t.galley.text().contains(if expected.is_some() {"CLIMB"} else {"AHEAD"})
                            && t.visual_bounding_rect().right() <= b.size[0])));
                    let outcome = match expected {
                        Some(true) => "EARNED",
                        Some(false) => "MISSED",
                        None => "OPTIONAL",
                    };
                    let title = format!("EXTRA LIGHT    /    {outcome}    /");
                    assert!(detail.ink.iter().any(|shape| {
                        matches!(shape,Shape::Text(t) if t.galley.text().starts_with(&title))
                    }));
                }
            }
            b.p.controls.mouse_mode();
            b.key("Esc");
            assert_eq!(b.p.panel, Journal);
            assert_eq!(focused(b), Some(Action::Go(WindowRoads)));
            assert_eq!(&b.p.game, g);
        }
    }
}
