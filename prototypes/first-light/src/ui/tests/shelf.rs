use super::*;

#[test]
fn save_retry_has_its_own_space_below_the_controls_across_views() {
    let mut b = Bench::new();
    let mut walk = Walk::start(&b.p.data, 7);
    walk.full().unwrap();
    let stops = walk.stops;
    for stop in ["solo", "trail", "return", "manual", "market"] {
        b.load(stops[stop].clone());
        if stop == "solo" {
            b.p.game.paused = true;
        }
        for size in [[640., 420.], [1280., 800.], [1440., 900.], [3440., 1440.]] {
            b.size = size;
            b.p.warning.clear();
            let actions: Vec<_> = b
                .paint(vec![])
                .into_iter()
                .map(|(_, key, a)| (key, a))
                .collect();
            b.p.warning = crate::desktop::CLOSE_RETRY.into();
            let view = Rect::from_min_size(Pos2::ZERO, size.into());
            b.ctx.begin_pass(RawInput {
                screen_rect: Some(view),
                focused: true,
                ..Default::default()
            });
            let mut ui = Pad::new(&b.p, &b.ctx, &b.resources);
            scene(&mut ui, &b.p);
            let strip_top = ui.area(ui.viewport).bottom();
            let protected: Vec<_> = ui
                .targets
                .iter()
                .map(|(r, key, a)| {
                    assert!(ui.area(*r).bottom() <= strip_top + 0.1, "{stop} {a:?}");
                    (key.clone(), a.clone())
                })
                .collect();
            assert_eq!(actions, protected);
            let mut seen = 0;
            for item in b.ctx.end_pass().shapes {
                if let egui::Shape::Text(t) = item.shape {
                    let bounds = Rect::from_min_size(t.pos, t.galley.size());
                    if t.galley.text() == crate::desktop::CLOSE_RETRY {
                        assert!(
                            view.contains_rect(bounds) && bounds.top() > strip_top,
                            "{stop} {bounds:?}"
                        );
                        seen += 1;
                    } else {
                        assert!(
                            bounds.bottom() <= strip_top + 1.,
                            "{stop} {size:?} {} crosses strip",
                            t.galley.text()
                        );
                    }
                }
            }
            assert_eq!(seen, 1);
            b.p.warning.clear();
            assert!(
                !title_words(&mut b)
                    .iter()
                    .any(|(t, _)| t == crate::desktop::CLOSE_RETRY)
            );
        }
    }
}
use crate::visits::Shelf;
use std::{
    fs,
    time::{SystemTime, UNIX_EPOCH},
};

fn title_words(b: &mut Bench) -> Vec<(String, Rect)> {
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
        .filter_map(|item| match item.shape {
            egui::Shape::Text(t) if t.override_text_color.is_none() => Some((
                t.galley.text().to_owned(),
                Rect::from_min_size(t.pos, t.galley.size()),
            )),
            _ => None,
        })
        .collect()
}

#[test]
fn title_names_only_the_active_profile_when_recovery_may_help() {
    let mut b = Bench::new();
    let dir = b.p.content.parent().unwrap().join("scratch").join(format!(
        "profile-case-{}-{}",
        std::process::id(),
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    let open = |b: &mut Bench, profile: &str| {
        let shelf = Shelf::read(&b.p.data, &dir, profile, Some(43)).unwrap();
        b.p = Play::title(Data::bundled().unwrap(), b.p.content.clone(), shelf);
    };
    let recovery = |b: &mut Bench, profile: &str| {
        let name = format!("Profile   ·   {profile}");
        let controls = b.paint(vec![]);
        assert_eq!(
            controls.iter().map(|(_, _, a)| a).collect::<Vec<_>>(),
            [&Action::NewGame, &Action::Quit]
        );
        let words = title_words(b);
        let bounds = |q: &str| {
            words
                .iter()
                .find(|(s, _)| s == q)
                .unwrap_or_else(|| panic!("Missing {q}"))
                .1
        };
        let label = bounds(&name);
        let help = bounds("Missing a save? Match the original capitalization.");
        assert!(label.bottom() < help.top());
        assert!(label.top() > bounds("Quit").bottom());
        assert!(Rect::from_min_size(Pos2::ZERO, b.size.into()).contains_rect(label));
        assert!(!words.iter().any(|(s, _)| s.contains("study") && s != &name));
        if b.p.shelf.as_ref().unwrap().entries.is_empty() {
            assert!(!words.iter().any(|(s, _)| s.contains("preserved")));
        } else {
            assert!(help.bottom() < bounds("Cannot read this visit. Original preserved.").top());
        }
    };
    open(&mut b, "visit");
    recovery(&mut b, "visit");
    assert!(!dir.exists());
    fs::create_dir_all(&dir).unwrap();
    let mut originals = Vec::new();
    for stem in ["dawn-0001", "grove", "wood", "light"] {
        let path = dir.join(format!("{stem}-study.ron"));
        b.p.game.save(&path).unwrap();
        originals.push((path.clone(), fs::read(path).unwrap()));
    }
    fs::write(dir.join("dawn-0002-study.ron"), "preserve").unwrap();
    fs::write(dir.join("dawn-0001-damaged.ron"), "incomplete").unwrap();
    let longest = "W".repeat(48);
    for profile in ["visit", "Study", "other", "damaged", longest.as_str()] {
        open(&mut b, profile);
        for size in [[640., 420.], [1280., 720.], [1440., 900.], [3440., 1440.]] {
            b.size = size;
            recovery(&mut b, profile);
        }
    }
    open(&mut b, "study");
    assert!(
        b.paint(vec![])
            .iter()
            .any(|(_, _, a)| *a == Action::ContinueVisit)
    );
    assert!(
        !title_words(&mut b)
            .iter()
            .any(|(s, _)| s.contains("capitalization"))
    );
    let shelf = b.p.shelf.as_ref().unwrap();
    assert_eq!(shelf.entries.len(), 5);
    assert_eq!(shelf.entries.iter().filter(|e| e.readable).count(), 4);
    let n = shelf
        .entries
        .iter()
        .position(|e| e.source == originals[0].0)
        .unwrap();
    let (g, path) = shelf.start(&b.p.data, Some(n)).unwrap();
    assert_eq!(path, originals[0].0);
    assert_eq!(g, Game::load(&b.p.data, &path).unwrap());
    for (file, old) in originals {
        assert_eq!(fs::read(file).unwrap(), old);
    }
    assert_eq!(
        fs::read(dir.join("dawn-0002-study.ron")).unwrap(),
        b"preserve"
    );
    assert_eq!(
        fs::read(dir.join("dawn-0001-damaged.ron")).unwrap(),
        b"incomplete"
    );
}
