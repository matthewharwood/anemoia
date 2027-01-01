use super::*;
use Action::Go;
use Panel::*;

fn rehearsal(stop: &str) -> Bench {
    let mut b = Bench::new();
    let mut walk = Walk::start(&b.p.data, 7);
    walk.full().unwrap();
    let game = walk.stops.remove(stop).unwrap();
    b.load(game);
    b
}

#[test]
fn absent_tinker_points_to_the_plot_then_to_her_rescue() {
    let mut b = Bench::new();
    let mut walk = Walk::start(&b.p.data, 7);
    walk.full().unwrap();
    let mut stops = walk.stops;
    b.load(stops.remove("party").unwrap());
    b.p.go(Companions);
    b.key("P");
    assert_eq!(b.p.panel, Projects);
    assert_eq!(b.p.sites()[b.p.selected], Project::Stall);
    b.key("Esc");
    assert_eq!(b.p.panel, Companions);
    b.load(stops.remove("stall-empty").unwrap());
    assert!(b.p.game.sela_due);
    b.p.go(Companions);
    b.key("P");
    assert_eq!(b.p.panel, Tower);
    b.load(stops.remove("stall").unwrap());
    b.p.go(Companions);
    assert!(!b.paint(vec![]).iter().any(|(_, key, _)| key == "P"));
}

#[test]
fn controls_return_to_the_calling_guide_page_without_taking_a_tab() {
    let mut b = rehearsal("manual");
    b.key("J");
    b.key("X");
    let before = b.p.game.clone();
    assert_eq!(b.p.page, 1);
    assert!(!b.paint(vec![]).iter().any(|(_, _, a)| *a == Go(Help)));
    b.key("F1");
    assert_eq!(b.p.panel, Help);
    b.key("Esc");
    assert_eq!(b.p.panel, Journal);
    assert_eq!(b.p.page, 1);
    assert_eq!(b.p.game, before);
}

#[test]
fn one_to_six_performance_rows_never_move_or_focus_empty_positions() {
    let mut b = rehearsal("manual");
    let id = b.p.game.receipts[0].id;
    let party = b.p.game.receipts[0].party.clone();
    b.p.go(Results(id, true));
    for size in [[1280., 720.], [3440., 1440.]] {
        b.size = size;
        for controller in [false, true] {
            b.p.controls.pad = controller;
            let mut full = Vec::new();
            for n in (1..=6).rev() {
                // Reuse real archived fighters to fill every possible seat in
                // this geometry fixture. The chapter has fewer than six allies.
                b.p.game.receipts[0].party = party
                    .iter()
                    .cycle()
                    .take(n)
                    .enumerate()
                    .map(|(i, fighter)| {
                        let mut fighter = fighter.clone();
                        fighter.slot = i as u8;
                        fighter
                    })
                    .collect();
                let targets = b.paint(vec![]);
                let profiles = targets
                    .iter()
                    .filter_map(|(r, _, a)| matches!(a, Go(Profile(_))).then_some(*r))
                    .collect::<Vec<_>>();
                if n == 6 {
                    full = profiles.clone();
                }
                assert_eq!(profiles.len(), n);
                assert_eq!(profiles, full[..n]);
                assert!(
                    targets
                        .iter()
                        .any(|(_, key, action)| key == "E" && *action == Action::Back)
                );
            }
        }
    }
}

#[test]
fn weapon_and_attack_descriptions_use_one_upright_run_per_line() {
    let mut b = rehearsal("defeat");
    b.p.go(Profile(Person::Venn));
    for (key, expected) in [
        (
            "W",
            [
                "Thrust uses Gate spear.",
                "The hand slot is open for a bonus.",
            ],
        ),
        (
            "K",
            [
                "Thrust deals 12 base damage every 2.17 s.",
                "10 attack + 2 from 4 magic (half, rounded down).",
            ],
        ),
    ] {
        b.key(key);
        b.ctx.begin_pass(RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, [1280., 720.].into())),
            ..Default::default()
        });
        let mut u = Pad::new(&b.p, &b.ctx, &b.resources);
        scene(&mut u, &b.p);
        let output = b.ctx.end_pass();
        for line in expected {
            let shaped = output
                .shapes
                .iter()
                .find_map(|item| match &item.shape {
                    egui::Shape::Text(shape) if shape.galley.job.text == line => {
                        Some(&shape.galley.job)
                    }
                    _ => None,
                })
                .unwrap_or_else(|| panic!("Missing one complete line of copy: {line}"));
            assert_eq!(shaped.sections.len(), 1);
            let format = &shaped.sections[0].format;
            assert!(!format.italics);
            assert_eq!(format.extra_letter_spacing, 0.);
            assert_eq!(format.font_id.family, egui::FontFamily::Name(SANS.into()));
        }
    }
}

#[test]
fn report_to_gear_and_compare_restores_every_caller() {
    let mut b = rehearsal("manual");
    let before = b.p.game.clone();
    let id = before.receipts[0].id;
    let who = Person::Venn;
    b.size = [1280., 720.];
    pad_click(&mut b, Go(Results(id, true)));
    pad_click(&mut b, Go(Profile(who)));
    pad_click(&mut b, Action::Inspect(1));
    tap_pad(&mut b, "RT");
    let targets = b.paint(vec![]);
    assert_eq!(
        (b.p.panel.clone(), b.p.page, b.p.topic),
        (Profile(who), 1, 1)
    );
    let slots = targets
        .iter()
        .filter(|(_, _, a)| matches!(a, Action::Select(_)));
    assert_eq!(slots.count(), 6);
    assert!(!targets.iter().any(|(_, _, a)| matches!(a, Action::Do(_))));
    pad_click(&mut b, Action::Select(5));
    let compare = targets
        .into_iter()
        .find(|(_, _, a)| matches!(a, Go(Compare(..))))
        .unwrap()
        .2;
    pad_click(&mut b, compare.clone());
    tap_pad(&mut b, "Esc");
    assert_eq!(focused(&mut b), Some(compare));
    assert_eq!((b.p.page, b.p.selected, b.p.topic), (1, 5, 1));
    tap_pad(&mut b, "LT");
    assert_eq!((b.p.page, b.p.topic), (0, 1));
    tap_pad(&mut b, "Esc");
    assert_eq!(b.p.panel, Results(id, true));
    assert_eq!(focused(&mut b), Some(Go(Profile(who))));
    tap_pad(&mut b, "Esc");
    assert_eq!(b.p.panel, World);
    assert_eq!(focused(&mut b), Some(Go(Results(id, true))));
    assert_eq!(b.p.game, before);
}

#[test]
fn journal_uses_only_explicit_links_to_available_battle_logs() {
    let mut b = rehearsal("manual");
    let before = b.p.game.clone();
    let id = before.receipts[0].id;
    b.key("J");
    let log = Go(Trace(id, false));
    assert_eq!(b.p.panel, Journal);
    assert_eq!(b.p.game.journal[0].expedition, Some(id));
    pad_click(&mut b, log.clone());
    assert_eq!(b.p.panel, Trace(id, false));
    tap_pad(&mut b, "Esc");
    assert_eq!(focused(&mut b), Some(log.clone()));
    assert_eq!(b.p.game, before);

    // An old save and a pruned archive may both still contain the exact
    // same text. Neither may silently open a more recent expedition.
    b.p.game.journal[0].expedition = None;
    assert!(!b.paint(vec![]).iter().any(|(_, _, a)| *a == log));
    b.p.game.journal[0].expedition = Some(id);
    b.p.game.receipts.pop_front();
    assert!(!b.paint(vec![]).iter().any(|(_, _, a)| *a == log));
}

#[test]
fn live_battle_log_and_archived_report_are_separate_read_only_views() {
    let mut b = rehearsal("market");
    b.size = [3440., 1440.];
    let before = b.p.game.clone();
    let live = before.expedition.as_ref().unwrap().id;
    b.p.go(Journal);
    b.key("L");
    assert_eq!(b.p.panel, Trace(live, true));
    b.key("Esc");
    assert_eq!(b.p.panel, Journal);
    b.key("H");
    assert_eq!(b.p.panel, Chronicles);
    b.key("3");
    let previous = before.receipts[2].id;
    b.key("R");
    assert_eq!(b.p.panel, Archive(previous));
    let targets = b.paint(vec![]);
    assert!(!targets.iter().any(|(_, _, a)| matches!(a, Action::Do(_))));
    b.key("D");
    assert!(b.p.lost);
    b.key("L");
    assert_eq!(b.p.panel, Trace(previous, true));
    b.key("Esc");
    assert!(b.p.lost);
    assert_eq!(b.p.panel, Archive(previous));
    b.key("Esc");
    assert_eq!(b.p.panel, Chronicles);
    assert_eq!((b.p.page, b.p.selected), (0, 2));
    assert_eq!(focused(&mut b), Some(Go(Archive(previous))));
    assert_eq!(b.p.game, before);
}

#[test]
fn scrolling_receipt_never_exposes_moving_or_clipped_inventory_targets() {
    let mut b = rehearsal("manual");
    let before = b.p.game.clone();
    b.p.go(Archive(before.receipts[0].id));
    let items = |b: &mut Bench| {
        b.paint(vec![])
            .into_iter()
            .filter(|(_, _, a)| matches!(a, Action::Select(_)))
            .count()
    };
    let scroll = |delta: f32| Event::MouseWheel {
        unit: egui::MouseWheelUnit::Line,
        delta: egui::vec2(0., delta),
        modifiers: Default::default(),
        phase: egui::TouchPhase::Move,
    };
    assert_eq!(items(&mut b), 8);
    b.paint(vec![scroll(1.)]);
    assert!(b.p.pending.is_none());
    b.paint(vec![scroll(-1.)]);
    assert_eq!(b.p.pending, Some(Action::Flip(1)));
    b.p.progress(0., b.p.game.time).unwrap();
    b.p.real_time += 0.10;
    assert_eq!(items(&mut b), 0);
    b.p.real_time += 0.11;
    assert_eq!(
        items(&mut b),
        before.receipts[0].catches.len() + before.receipts[0].kept.len() - 8
    );
    b.key("F");
    assert_eq!(b.p.page, 2);
    assert_eq!(items(&mut b), 0);
    b.paint(vec![scroll(-1.)]);
    assert!(b.p.pending.is_none());
    b.p.controls.pad = true;
    b.p.controls.scroll = -1;
    b.paint(vec![]);
    assert_eq!(b.p.pending, Some(Action::Flip(-1)));
    b.p.controls.scroll = 0;
    b.p.progress(0., b.p.game.time).unwrap();
    b.p.real_time += 0.21;
    assert_eq!(b.p.page, 1);
    tap_pad(&mut b, "LB");
    assert_eq!(b.p.page, 0);
    assert_eq!(items(&mut b), 8);
    assert_eq!(b.p.game, before);
}

#[test]
fn the_house_price_in_the_return_note_matches_the_plan_and_first_build() {
    use first_light::Command::{Build, Dismiss};
    let mut b = rehearsal("return");
    let home = Project::Home;
    let game = b.p.game.clone();
    let original = b.p.data.rules.costs[&home].cost.clone();
    assert_eq!((original["wood"], original["rock"]), (3, 2));
    for (wood, stone) in [(3, 2), (5, 4)] {
        // A changed in-memory plan catches any cost baked into the report copy.
        let price = &mut b.p.data.rules.costs.get_mut(&home).unwrap().cost;
        price.insert("wood".into(), wood);
        price.insert("rock".into(), stone);
        let mut exact = game.clone();
        exact.store.insert("wood".into(), wood);
        exact.store.insert("rock".into(), stone);
        for state in ["ready", "short", "locked", "archived", "rescue"] {
            b.load(exact.clone());
            match state {
                "short" => {
                    b.p.game.store.insert("wood".into(), wood - 1);
                }
                "locked" => {
                    b.p.game.progress.flags.remove("first_light");
                }
                "archived" => b.p.go(Archive(game.receipts[0].id)),
                "rescue" => b.p.game.rescue_due = true,
                _ => {}
            }
            let before = b.p.game.clone();
            for [w, h] in [[1024., 640.], [1280., 720.], [1440., 900.], [3440., 1440.]] {
                b.ctx.begin_pass(RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, [w, h].into())),
                    ..Default::default()
                });
                let mut u = Pad::new(&b.p, &b.ctx, &b.resources);
                scene(&mut u, &b.p);
                let rail = u.area(rect(u.left(), 472., 338. + u.extra() * 0.72, 77.));
                let mut labels = std::collections::BTreeMap::new();
                for item in b.ctx.end_pass().shapes {
                    if let egui::Shape::Text(t) = item.shape {
                        let r = Rect::from_min_size(t.pos, t.galley.size());
                        if rail.contains(r.center()) {
                            labels.insert(
                                t.galley.text().to_owned(),
                                (r, t.galley.job.sections[0].format.font_id.size / u.scale),
                            );
                        }
                    }
                }
                let prices = [format!("{wood} wood"), format!("{stone} stone")];
                assert_eq!(
                    labels.keys().any(|v| v.contains("HOUSE COST")),
                    state == "ready"
                );
                if state == "ready" {
                    let (a, fa) = labels[&prices[0]];
                    let (z, fz) = labels[&prices[1]];
                    let (where_to, _) = labels["Find the plans in the gold light by the pond."];
                    assert!(
                        rail.contains_rect(a)
                            && rail.contains_rect(z)
                            && rail.contains_rect(where_to)
                    );
                    assert!(fa >= 20. && fz >= 20.);
                    assert!(a.right() < z.left() && a.bottom().max(z.bottom()) < where_to.top());
                } else {
                    assert!(!prices.iter().any(|p| labels.contains_key(p)));
                }
            }
            assert_eq!(b.p.game, before);
        }
        exact.apply(&b.p.data, Dismiss).unwrap();
        exact.apply(&b.p.data, Build(home)).unwrap();
        assert_eq!((exact.amount("wood"), exact.amount("rock")), (0, 0));
        assert!(exact.built(home));
    }
}

/// Read UI coordinates so the same checks cover compact and wide sheets.
fn receipt_ink(b: &Bench) -> Vec<(Pos2, String)> {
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
        .filter_map(|v| {
            let egui::Shape::Text(t) = v.shape else {
                return None;
            };
            let center = t.pos + t.galley.size() * 0.5;
            Some((
                ((center - u.origin) / u.scale).to_pos2(),
                t.galley.text().to_owned(),
            ))
        })
        .collect()
}

#[test]
fn opening_and_last_dealt_find_show_the_final_signed_change() {
    let mut b = rehearsal("venn");
    // Eight real stacks, varied amounts in both halves of a synthetic loss.
    let mut g = b.p.game.clone();
    g.reading = true;
    let r = &mut g.receipts[0];
    assert_eq!(r.earned.len(), 8);
    r.reason = Reason::Defeat;
    for n in [1, 2, 41] {
        let r = &mut g.receipts[0];
        r.earned.values_mut().for_each(|v| *v = 2 * n);
        r.kept.values_mut().for_each(|v| *v = n);
        for lost in [false, true] {
            let expected = format!("{}{n}", if lost { "−" } else { "+" });
            for pad in [false, true] {
                b.load(g.clone());
                b.p.controls.pad = pad;
                b.p.lost = lost;
                for i in [0, 7] {
                    b.p.selected = i;
                    let slot = b
                        .paint(Vec::new())
                        .into_iter()
                        .find(|v| v.2 == Action::Select(i))
                        .unwrap()
                        .0;
                    for age in [0.12, 0.51, 0.82, 1.15, 2.0] {
                        b.p.panel_age = age;
                        let lines = receipt_ink(&b);
                        let heading = match (lost, age < 0.6, age >= 2.) {
                            (true, true, _) => Some("Counting losses"),
                            (false, true, _) => Some("Counting gains"),
                            (true, _, true) => Some("Lost on the trail"),
                            (false, _, true) => Some("Brought home"),
                            _ => None,
                        };
                        if let Some(title) = heading {
                            assert!(lines.iter().any(|(_, text)| text == title));
                        }
                        let visible = age > i as f32 * 0.064;
                        let in_badge = |p: &Pos2| {
                            slot.contains(*p) && p.x > slot.right() - 32. && p.y < slot.top() + 32.
                        };
                        assert_eq!(
                            lines.iter().any(|(p, s)| in_badge(p) && s == &expected),
                            visible,
                            "{i} {expected} at {age}"
                        );
                        assert!(lines.iter().any(|(p, s)| p.y > 510. && s == &expected));
                    }
                }
                assert_eq!(b.p.game, g);
            }
        }
    }
}

#[test]
fn archive_counts_items_brass_and_catches_without_borrowing_a_newer_balance() {
    let mut b = rehearsal("venn");
    let history = b.p.game.clone();
    assert_eq!(history.amount("pebble"), 17);
    b.p.go(Chronicles);
    for size in [[1280., 720.], [1440., 900.], [2560., 1020.], [3440., 1440.]] {
        b.size = size;
        for pad in [false, true] {
            b.p.controls.pad = pad;
            for (i, units, brass, catches) in [
                (0, "18", "44", "0"),
                (1, "10", "4", "0"),
                (2, "16", "24", "3"),
            ] {
                b.p.selected = i;
                let lines = receipt_ink(&b);
                let text = |s: &str| lines.iter().any(|(_, t)| s == t);
                assert!(text("ADDED ON THIS TRIP") && text("Balances in report"));
                for (row, n) in [("ITEMS", units), ("BRASS", brass), ("CATCHES", catches)] {
                    let y = lines
                        .iter()
                        .find(|(p, s)| p.y >= 315. && s == row)
                        .unwrap()
                        .0
                        .y;
                    for column in ["FOUND", "KEPT"] {
                        let x = lines.iter().find(|(_, s)| s == column).unwrap().0.x;
                        assert!(
                            lines.iter().any(|(p, s)| (p.x - x).abs() < 30.
                                && (p.y - y).abs() < 2.
                                && s == n),
                            "{size:?} {row} {column}, expected {n}"
                        );
                    }
                }
                if i == 2 && size[0] == 1440. {
                    assert!(text("entries") && text("3 more"));
                }
            }
            assert_eq!(b.p.game, history);
        }
    }
    b.p.controls = Default::default();
    b.p.selected = 1;
    b.key("R");
    assert_eq!(b.p.panel, Archive(10));
    b.p.selected = 0;
    let labels = receipt_ink(&b);
    assert!(labels.iter().any(|(_, s)| s == "Brought home"));
    assert!(!labels.iter().any(|(_, s)| s.starts_with("Counting ")));
    for word in ["Window pebble", "After", "13", "+2", "15"] {
        assert!(
            labels.iter().any(|(p, s)| p.y > 390. && s == word),
            "missing {word}"
        );
    }
    b.key("Esc");
    assert_eq!((&b.p.panel, b.p.selected), (&Chronicles, 1));
    assert_eq!(b.p.game, history);
    let old = &mut b.p.game.receipts[1];
    old.before = None;
    old.kept.clear();
    assert!(
        receipt_ink(&b)
            .iter()
            .any(|(_, s)| s == "No balances recorded")
    );
    assert!(
        receipt_ink(&b)
            .iter()
            .any(|(_, s)| s == "Nothing added on this trip.")
    );
}
