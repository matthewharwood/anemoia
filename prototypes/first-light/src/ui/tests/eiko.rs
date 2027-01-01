//! Check the actual painted glyphs and the visible reply in both modes.
use super::*;
struct Sample {
    text: String,
    face: egui::FontFamily,
    bounds: Rect,
}
fn read(b: &mut Bench) -> Vec<Sample> {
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
        .filter_map(|item| {
            let egui::Shape::Text(t) = item.shape else {
                return None;
            };
            Some(Sample {
                text: t.galley.text().to_owned(),
                face: t.galley.job.sections.first()?.format.font_id.family.clone(),
                bounds: t.galley.mesh_bounds.translate(t.pos.to_vec2()),
            })
        })
        .collect()
}
fn select<'a>(words: &'a [Sample], name: &str, role: &'static str) -> &'a Sample {
    words
        .iter()
        .filter(|v| v.text == name && v.face == egui::FontFamily::Name(role.into()))
        .min_by(|a, b| a.bounds.top().total_cmp(&b.bounds.top()))
        .unwrap_or_else(|| panic!("missing {name:?} in {role}"))
}

#[test]
fn eiko_speech_has_a_reading_face_and_a_separate_reply() {
    let mut b = Bench::new();
    let mut w = Walk::start(&b.p.data, 7);
    w.full().unwrap();
    let g = crate::proof::state(&mut w.stops, "meet-nella").unwrap();
    drop(w);
    b.load(g);
    crate::proof::select(&mut b.p, "meet-nella");
    for size in [[1280., 720.], [1440., 900.], [3440., 1440.]] {
        b.size = size;
        let letters = read(&mut b);
        let face = |a, bundled| b.resources.face(a, bundled);
        let name = select(&letters, "Nella", face(SIGNATURE, CAPS));
        let first = select(&letters, "I’m", face(VOICE, BODY));
        let last = select(&letters, "hill.", face(VOICE, BODY));
        let reply = select(
            &letters,
            "Was that your window in the pond?",
            face(COMMAND, SANS),
        );
        let key = select(&letters, "ENTER", face(KEYS, LABEL));
        let trust = select(&letters, "0 / 6", face(VALUE, LABEL));
        let milestone = select(&letters, "INVITE AT 2", LABEL);
        assert!(trust.bounds.right() < milestone.bounds.left());
        select(&letters, "Q", SANS);
        assert!(name.bounds.bottom() < first.bounds.top());
        assert!(last.bounds.bottom() < reply.bounds.top());
        assert!(key.bounds.right() < reply.bounds.left());
        assert!(trust.bounds.left() > name.bounds.right());
    }
}

#[test]
fn eiko_headings_leave_the_first_control_clear() {
    let mut b = Bench::new();
    let mut w = Walk::start(&b.p.data, 7);
    w.full().unwrap();
    w.alternate_return().unwrap();
    let mut stops = std::mem::take(&mut w.stops);
    drop(w);
    for (key, title, control) in [
        ("archive", "Archived report", "Kept"),
        ("history", "Expedition archive", "ARROWS"),
    ] {
        b.load(crate::proof::state(&mut stops, key).unwrap());
        crate::proof::select(&mut b.p, key);
        for size in [
            [1280., 720.],
            [1440., 900.],
            [1844., 900.],
            [1845., 900.],
            [2560., 1020.],
            [3440., 1440.],
        ] {
            b.size = size;
            let letters = read(&mut b);
            let name = select(&letters, title, b.resources.face(SECTION, TITLE));
            let next = letters
                .iter()
                .filter(|v| v.text == control)
                .min_by(|a, b| a.bounds.top().total_cmp(&b.bounds.top()))
                .expect("missing first control");
            assert!(
                name.bounds.right() < next.bounds.left(),
                "{key} {size:?}: {:?} vs {:?}",
                name.bounds,
                next.bounds
            );
        }
    }
}

#[test]
fn the_title_sits_between_the_two_glints() {
    let mut b = Bench::new();
    crate::proof::select(&mut b.p, "title");
    for [width, height] in [
        [1280., 720.],
        [1440., 900.],
        [1844., 900.],
        [1845., 900.],
        [3440., 1440.],
    ] {
        b.size = [width, height];
        let letters = read(&mut b);
        let ink = select(&letters, "Anemoia", b.resources.face(SECTION, CAPS)).bounds;
        let scale = (width / 1024.).min(height / 640.);
        let center = (ink.center().y - height * 0.5) / scale + 320.;
        let target = if b.resources.studio_faces {
            (102. + 223.4) * 0.5
        } else {
            // Portable ink measured 155.56–155.83 before the type change.
            // The original layout anchor is 160, not the glyph center.
            155.7
        };
        assert!(
            (center - target).abs() < 1.5,
            "{width} × {height} title at {center}"
        );
    }
}

#[test]
fn numbered_replies_keep_the_readable_command_face_on_both_devices() {
    let mut b = Bench::new();
    let mut w = Walk::start(&b.p.data, 7);
    w.full().unwrap();
    let mut stops = std::mem::take(&mut w.stops);
    drop(w);
    for (key, person) in [("nella", Person::Nella), ("venn", Person::Venn)] {
        b.load(crate::proof::state(&mut stops, key).unwrap());
        crate::proof::select(&mut b.p, key);
        b.p.line = crate::desktop::Line::Choices;
        let index = b.p.game.scene(&b.p.data, person);
        let replies = b.p.data.people[&person].scenes[index].replies.clone();
        assert!(!replies.is_empty());
        for pad in [false, true] {
            b.p.controls.pad = pad;
            for size in [[1280., 720.], [1440., 900.], [3440., 1440.]] {
                b.size = size;
                let words = read(&mut b);
                let mut last = 0.;
                for (i, reply) in replies.iter().enumerate() {
                    let row = select(&words, reply, b.resources.face(COMMAND, BODY)).bounds;
                    assert!(last < row.top() && row.right() < size[0]);
                    if !pad {
                        let digit = select(&words, digit(i), b.resources.face(KEYS, LABEL));
                        assert!(digit.bounds.right() < row.left());
                    }
                    last = row.bottom();
                }
            }
        }
    }
}

#[test]
fn dialogue_fades_reach_the_footer_without_a_rounded_join() {
    let mut b = Bench::new();
    let mut w = Walk::start(&b.p.data, 7);
    w.full().unwrap();
    let saved = crate::proof::state(&mut w.stops, "kiva").unwrap();
    drop(w);
    b.load(saved);
    crate::proof::select(&mut b.p, "kiva");
    for size in [[640., 420.], [1280., 720.], [1440., 900.], [3440., 1440.]] {
        b.size = size;
        b.ctx.begin_pass(RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size.into())),
            ..Default::default()
        });
        let mut u = Pad::new(&b.p, &b.ctx, &b.resources);
        scene(&mut u, &b.p);
        let out = b.ctx.end_pass();
        // At 720p, these stops land on half pixels. A separate rounded
        // rectangle after the gradient left one unshaded scanline.
        for (y, opacity) in [(244., 224), (548., 248)] {
            let stop = u.p(0., y).y;
            let tone = alpha(NIGHT, opacity);
            let spans = out.shapes.iter().any(|item| {
                let egui::Shape::Mesh(m) = &item.shape else {
                    return false;
                };
                // The very same stop vertices must belong to triangles
                // above and below the join, across the entire viewport.
                let connected = |x: f32| {
                    m.vertices.iter().enumerate().any(|(i, v)| {
                        if v.color != tone
                            || (v.pos.x - x).abs() > 0.01
                            || (v.pos.y - stop).abs() > 0.01
                        {
                            return false;
                        }
                        let mut above = false;
                        let mut below = false;
                        for face in m
                            .indices
                            .as_chunks::<3>()
                            .0
                            .iter()
                            .filter(|f| f.contains(&(i as u32)))
                        {
                            for &index in face {
                                let other = m.vertices[index as usize];
                                above |= other.pos.y < stop - 1.;
                                below |= other.pos.y > stop + 1. && other.color == tone;
                            }
                        }
                        above && below
                    })
                };
                connected(0.) && connected(size[0])
            });
            assert!(spans, "{size:?}, missing continuous fade at {stop}");
        }
    }
}

#[test]
fn kiva_keeps_the_exchange_between_the_painted_figures() {
    use crate::desktop::Line;
    use Person::Kiva;
    let mut b = Bench::new();
    let mut w = Walk::start(&b.p.data, 7);
    w.full().unwrap();
    let saved = crate::proof::state(&mut w.stops, "kiva").unwrap();
    drop(w);
    let art = image::open(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("assets/ui/art-kiva.png"))
        .unwrap()
        .into_rgba8();
    let edge = art
        .enumerate_pixels()
        .filter(|(_, _, p)| p[3] > 0)
        .map(|(x, _, _)| x + 1)
        .max()
        .unwrap() as f32
        / art.width() as f32;
    for size in [[640., 420.], [1280., 720.], [1440., 900.], [3440., 1440.]] {
        for controller in [false, true] {
            b.p.controls = Default::default();
            b.size = size;
            b.load(saved.clone());
            crate::proof::select(&mut b.p, "kiva");
            b.p.controls.pad = controller;
            for turn in 0..4 {
                match turn {
                    0 => assert_eq!(b.p.line, Line::Introduced),
                    1 => b.p.line = Line::Choices,
                    _ => {
                        let scene = b.p.game.scene(&b.p.data, Kiva);
                        let choice = b.p.data.people[&Kiva].scenes[scene].trust;
                        b.p.perform(Action::Reply(Kiva, choice)).unwrap();
                    }
                }
                for revealing in [true, false] {
                    b.p.panel_age = if revealing { 0.03 } else { 8. };
                    b.ctx.begin_pass(RawInput {
                        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size.into())),
                        ..Default::default()
                    });
                    let mut u = Pad::new(&b.p, &b.ctx, &b.resources);
                    scene(&mut u, &b.p);
                    let out = b.ctx.end_pass();
                    let rendered = |name: &str| {
                        let tex = b.resources.images[name].id();
                        out.shapes
                            .iter()
                            .find_map(|q| match &q.shape {
                                egui::Shape::Mesh(m) if m.texture_id == tex => {
                                    Some(q.shape.visual_bounding_rect())
                                }
                                _ => None,
                            })
                            .unwrap()
                    };
                    // Transparent padding overlaps the text. The painted arm must not.
                    let portrait = rendered("art-kiva");
                    let arm = portrait.left() + portrait.width() * edge;
                    let cloak = rendered("art-orchard-guard").left();
                    let between =
                        |r: Rect| r.left() > arm + 3. * u.scale && r.right() < cloak - 3. * u.scale;
                    let rows = u
                        .targets
                        .iter()
                        .filter(|(r, _, _)| (80.0..550.0).contains(&r.center().y))
                        .collect::<Vec<_>>();
                    assert_eq!(
                        rows.iter().filter(|(_, _, a)| *a == Action::Read).count(),
                        usize::from(revealing)
                    );
                    assert_eq!(
                        rows.len(),
                        [1, 4, 3, 6][turn] + usize::from(revealing && turn > 0),
                        "{size:?} {turn} {rows:?}"
                    );
                    for (r, _, act) in rows {
                        assert!(between(u.area(*r)), "{size:?} {turn} {act:?}");
                    }
                    let mut names = 0;
                    let mut gains = 0;
                    for q in &out.shapes {
                        let egui::Shape::Text(t) = &q.shape else {
                            continue;
                        };
                        let text = t.galley.text();
                        if t.override_text_color.is_none() {
                            names += usize::from(text.eq_ignore_ascii_case("Kiva"));
                            gains += usize::from(text == "+1 TRUST");
                        }
                        if text.eq_ignore_ascii_case("Kiva")
                            || text == "+1 TRUST"
                            || (turn == 0 && text == "axe")
                        {
                            assert!(
                                between(t.galley.mesh_bounds.translate(t.pos.to_vec2())),
                                "{size:?} {turn} {text}"
                            );
                        }
                    }
                    assert_eq!(names, 1);
                    assert_eq!(gains, usize::from(turn >= 2));
                }
            }
        }
    }
}

#[test]
fn every_numbered_response_fits_its_own_row_during_reveal_and_at_rest() {
    use Person::{Kiva, Nella, Sela, Venn};
    let mut b = Bench::new();
    let mut w = Walk::start(&b.p.data, 7);
    w.full().unwrap();
    let stops = w.stops;
    for p in [Kiva, Sela, Nella, Venn] {
        // A joined traveller skips the first two exchanges. Start before
        // recruitment so this exercise actually paints those replies too.
        b.load(stops[if p == Sela { "find-sela" } else { "lantern" }].clone());
        b.p.perform(Action::Do(Cmd::Focus(p))).unwrap();
        b.p.line = crate::desktop::Line::Choices;
        for i in 0..b.p.data.people[&p].scenes.len() {
            b.p.game.people.get_mut(&p).unwrap().scene = i as u32;
            let scene_no = b.p.game.scene(&b.p.data, p);
            assert_eq!(scene_no, i);
            let replies = b.p.data.people[&p].scenes[scene_no].replies.clone();
            for size in [[640., 420.], [1280., 720.], [1440., 900.], [3440., 1440.]] {
                b.size = size;
                for controller in [false, true] {
                    b.p.controls.pad = controller;
                    for age in [0.03, 8.] {
                        b.p.panel_age = age;
                        b.ctx.begin_pass(RawInput {
                            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size.into())),
                            ..Default::default()
                        });
                        let mut u = Pad::new(&b.p, &b.ctx, &b.resources);
                        scene(&mut u, &b.p);
                        let out = b.ctx.end_pass();
                        for (row, reply) in replies.iter().enumerate() {
                            let r = u
                                .targets
                                .iter()
                                .find(|(_, _, a)| *a == Action::Reply(p, row))
                                .unwrap()
                                .0;
                            let actual = out
                                .shapes
                                .iter()
                                .find_map(|e| {
                                    let egui::Shape::Text(t) = &e.shape else {
                                        return None;
                                    };
                                    (t.galley.text() == reply).then_some(t)
                                })
                                .expect("missing response");
                            let ink = actual.galley.mesh_bounds.translate(actual.pos.to_vec2());
                            assert!(
                                u.area(r).contains_rect(ink),
                                "{p:?} {size:?} {controller} {reply} {ink:?}"
                            );
                            if !controller {
                                let key = out
                                    .shapes
                                    .iter()
                                    .find_map(|e| {
                                        let egui::Shape::Text(t) = &e.shape else {
                                            return None;
                                        };
                                        let a = t.galley.mesh_bounds.translate(t.pos.to_vec2());
                                        (t.galley.text() == digit(row)
                                            && u.area(r).contains(a.center()))
                                        .then_some(a)
                                    })
                                    .unwrap();
                                assert!(key.right() < ink.left(), "{p:?} {reply}");
                            }
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn visits_keep_the_sky_controls_and_speech_on_soft_backing() {
    let mut b = Bench::new();
    let mut w = Walk::start(&b.p.data, 7);
    w.full().unwrap();
    let mut stops = std::mem::take(&mut w.stops);
    drop(w);
    for key in ["date", "date-you", "date-wide", "long-way", "cups"] {
        b.load(crate::proof::state(&mut stops, key).unwrap());
        crate::proof::select(&mut b.p, key);
        assert!(matches!(b.p.panel, Panel::Visit(..)));
        for size in [[640., 420.], [1280., 720.], [3440., 1440.]] {
            b.size = size;
            b.ctx.begin_pass(RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size.into())),
                ..Default::default()
            });
            let mut u = Pad::new(&b.p, &b.ctx, &b.resources);
            scene(&mut u, &b.p);
            let shapes = b.ctx.end_pass().shapes;
            // The fades should reach both edges behind the controls and
            // the speaker, with open scenery in the centre of the view.
            let shade = |y: f32| {
                let line = u.p(0., y).y;
                shapes
                    .iter()
                    .filter_map(|item| {
                        let egui::Shape::Mesh(m) = &item.shape else {
                            return None;
                        };
                        let (v, w) = m.vertices.first().zip(m.vertices.last())?;
                        if v.pos.x > 0.01
                            || m.vertices.get(1)?.pos.x < size[0] - 0.01
                            || !(v.pos.y..w.pos.y).contains(&line)
                        {
                            return None;
                        }
                        let t = (line - v.pos.y) / (w.pos.y - v.pos.y);
                        Some((1. - t) * v.color.a() as f32 + t * w.color.a() as f32)
                    })
                    .fold(0_f32, f32::max)
            };
            assert!(shade(42.) >= 190. && shade(240.) == 0., "{key} {size:?}");
            assert!(
                shade(418.) < shade(440.) && shade(459.) >= 180. && shade(510.) >= 200.,
                "{key} {size:?}"
            );
        }
    }
}

#[test]
fn kivas_name_and_trust_stay_put_as_choices_unlock() {
    use crate::desktop::Line;
    use Person::Kiva;
    let mut b = Bench::new();
    let mut w = Walk::start(&b.p.data, 7);
    w.full().unwrap();
    let saved = crate::proof::state(&mut w.stops, "kiva").unwrap();
    drop(w);
    for size in [[640., 420.], [1280., 720.], [1440., 900.], [3440., 1440.]] {
        b.size = size;
        b.load(saved.clone());
        b.p.payments.clear();
        crate::proof::select(&mut b.p, "kiva");
        b.p.line = Line::Choices;
        let heading = |b: &mut Bench| {
            b.p.panel_age = 8.;
            let words = read(b);
            let face = b.resources.face(SIGNATURE, CAPS);
            let name = select(&words, "Kiva", face).bounds;
            let trust = select(&words, "TRUST", LABEL).bounds;
            (name, trust.top())
        };
        let first = heading(&mut b);
        for _ in 0..2 {
            let index = b.p.game.scene(&b.p.data, Kiva);
            let choice = b.p.data.people[&Kiva].scenes[index].trust;
            b.p.perform(Action::Reply(Kiva, choice)).unwrap();
            assert_eq!(heading(&mut b), first, "{size:?}");
        }
        let rows = b.paint(vec![]);
        assert!(rows.iter().any(|r| r.2 == Action::Give(Kiva)));
        assert!(rows.iter().any(|r| r.2 == Action::Tip(Kiva)));
        for action in [Action::Give(Kiva), Action::Tip(Kiva)] {
            b.p.perform(action).unwrap();
            assert_eq!(heading(&mut b), first, "{size:?}");
        }
        b.p.perform(Action::Ask).unwrap();
        assert_eq!(b.p.line, Line::Ask);
        let words = read(&mut b);
        select(&words, "You", b.resources.face(SIGNATURE, CAPS));
        b.p.perform(Action::AdvanceLine).unwrap();
        assert_eq!(heading(&mut b), first, "{size:?}");
    }
}
