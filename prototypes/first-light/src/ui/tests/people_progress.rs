//! Match the response, meter and next step to the resident on this page.
use super::*;
use crate::desktop::{FamilyRow, Line};
use Person::{Nella, Venn};

fn words(b: &mut Bench) -> String {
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
        .filter_map(|v| match v.shape {
            egui::Shape::Text(t) if t.override_text_color.is_none() => {
                Some(t.galley.text().replace('\n', " "))
            }
            _ => None,
        })
        .collect::<Vec<_>>()
        .join(" ")
}

#[test]
fn conversation_receipts_clear_the_next_question() {
    use Person::Kiva;
    let mut b = Bench::new();
    let mut w = Walk::start(&b.p.data, 7);
    w.opening().unwrap();
    let stops = w.stops;
    for (first, second, cost) in [("G", "B", 1), ("B", "G", 3)] {
        b.load(stops["lantern"].clone());
        b.p.perform(Action::Do(Cmd::Focus(Kiva))).unwrap();
        b.reply(Kiva);
        let balance = b.p.game.amount("brass");
        for (delay, key) in [
            (0.25, first),
            (0.5, second),
            (0.25, "E"),
            (0.125, "Enter"),
            (0.125, "Enter"),
        ] {
            b.p.progress(delay, b.p.game.time).unwrap();
            b.key(key);
        }
        assert_eq!(b.p.panel, Panel::Talk(Kiva));
        assert_eq!(b.p.line, Line::Choices);
        assert_eq!(b.p.game.amount("brass"), balance - 4);
        b.p.progress(0.25, b.p.game.time).unwrap();
        for size in [[640., 420.], [1280., 720.], [1440., 900.], [3440., 1440.]] {
            let screen = Rect::from_min_size(Pos2::ZERO, size.into());
            b.ctx.begin_pass(RawInput {
                screen_rect: Some(screen),
                ..Default::default()
            });
            let mut u = Pad::new(&b.p, &b.ctx, &b.resources);
            scene(&mut u, &b.p);
            let mut card = None;
            let mut labels = vec![];
            for v in b.ctx.end_pass().shapes {
                match v.shape {
                    egui::Shape::Text(t) if t.override_text_color.is_none() => {
                        labels.push((
                            t.galley.text().to_owned(),
                            Rect::from_min_size(t.pos, t.galley.size()),
                        ));
                    }
                    egui::Shape::Mesh(m)
                        if (m.calc_bounds().size() / u.scale - egui::vec2(352., 42.)).length()
                            < 0.1 =>
                    {
                        let r = m.calc_bounds();
                        assert!(screen.contains_rect(r) && card.replace(r).is_none());
                        assert!(u.targets.iter().all(|(a, ..)| !u.area(*a).intersects(r)));
                        for (label, area) in &labels {
                            assert!(!r.intersects(*area), "{size:?} receipt covers {label}");
                        }
                    }
                    _ => {}
                }
            }
            let row = |text: String| {
                let r = labels.iter().find(|(s, _)| *s == text).unwrap().1;
                assert!(card.unwrap().contains(r.center()));
                r.center().y
            };
            let then = row(format!("−{cost} Brass"));
            let now = row(format!("−{} Brass", 4 - cost));
            assert!(then < now);
            assert!((then - row(format!("{} then", balance - cost))).abs() < 1.);
            assert!((now - row(format!("{} now", balance - 4))).abs() < 1.);
        }
        b.p.progress(1., b.p.game.time).unwrap();
        assert_eq!(b.p.payments.len(), 1);
        let last = words(&mut b);
        assert!(last.contains(&format!("−{} Brass {} left", 4 - cost, balance - 4)));
        assert!(!last.contains(&format!("−{cost} Brass")));
        b.p.progress(0.5, b.p.game.time).unwrap();
        assert!(b.p.payments.is_empty());
    }
}

#[test]
fn conversation_receipts_keep_separate_item_balances() {
    let mut b = Bench::new();
    let mut w = Walk::start(&b.p.data, 7);
    w.opening().unwrap();
    w.game = w.stops["lantern"].clone();
    w.act(Cmd::Craft("tracing".into())).unwrap();
    b.load(w.game);
    b.p.perform(Action::Do(Cmd::Focus(Venn))).unwrap();
    b.reply(Venn);
    b.key("G");
    b.p.progress(0.5, b.p.game.time).unwrap();
    b.key("B");
    let receipt = words(&mut b);
    for (amount, item, key) in [(1, "Street tracing", "tracing"), (3, "Brass", "brass")] {
        let row = format!("−{amount} {item} {} left", b.p.game.amount(key));
        assert!(receipt.contains(&row), "{row} missing in {receipt}");
    }
}

#[test]
fn kivas_invitation_leaves_the_rescued_travellers_choice_open() {
    use Person::Kiva;
    let mut b = Bench::new();
    let mut w = Walk::start(&b.p.data, 7);
    w.full().unwrap();
    let stops = w.stops;
    let text = |b: &mut Bench| words(b).split_whitespace().collect::<Vec<_>>().join(" ");
    for size in [[640., 420.], [1440., 900.]] {
        b.size = size;
        for stop in ["empty-house", "lantern", "venn"] {
            b.load(stops[stop].clone());
            let first = b.p.game.first_companion;
            let pending = b.p.game.rescue_due;
            assert_eq!(pending, stop == "empty-house");
            let list =
                b.p.data
                    .people
                    .keys()
                    .filter(|&&p| b.p.game.present(&b.p.data, p))
                    .copied()
                    .collect::<Vec<_>>();
            b.p.go(Panel::Companions);
            b.p.selected = list.iter().position(|&p| p == Kiva).unwrap();
            let roster = text(&mut b);
            assert!(!roster.contains("both travellers"), "{stop} {roster}");
            assert!(
                roster.contains(&b.p.data.people[&Kiva].greeting),
                "{stop} {roster}"
            );
            b.p.perform(Action::Do(Cmd::Focus(Kiva))).unwrap();
            b.read_to_choices();
            let prompt = text(&mut b);
            assert!(!prompt.contains("both travellers"), "{stop} {prompt}");
            assert_eq!(prompt.contains("before the rescue"), pending);
            b.p.game.store.insert("brass".into(), 3);
            b.reply(Kiva);
            let response = text(&mut b);
            assert!(
                response.contains("Give 1 brass") && response.contains("3 brass"),
                "{response}"
            );
            b.key("G");
            assert_eq!(b.p.game.amount("brass"), 2);
            b.key("R");
            assert!(b.p.game.joined(Kiva));
            assert_eq!(b.p.game.first_companion, first);
            assert_eq!(b.p.game.rescue_due, pending);
        }
        for p in [Nella, Venn] {
            b.load(stops["lantern"].clone());
            b.p.perform(Action::Do(Cmd::Focus(p))).unwrap();
            b.read_to_choices();
            assert!(text(&mut b).contains("talk to both"));
        }
    }
}

#[test]
fn only_the_recipient_gets_a_trust_meter_or_portrait_pulse() {
    let mut b = Bench::new();
    let mut w = Walk::start(&b.p.data, 7);
    w.opening().unwrap();
    let stops = w.stops;
    for earn in [true, false] {
        b.load(stops["return-proof"].clone());
        b.p.go(Panel::Talk(Venn));
        b.read_to_choices();
        let v = &b.p.data.people[&Venn].scenes[b.p.game.scene(&b.p.data, Venn)];
        b.key(digit((v.trust + usize::from(!earn)) % v.replies.len()));
        assert_eq!(b.p.trust_heat(Venn) > 0., earn);
        assert_eq!(words(&mut b).contains("+1 TRUST"), earn);
        for key in ["Q", "Tab", "3", "1"] {
            b.p.progress(0.1, b.p.game.time).unwrap();
            b.key(key);
        }
        assert_eq!(b.p.panel, Panel::Companions);
        assert_eq!(b.p.game.people[&Nella].trust, 3);
        assert_eq!(b.p.trust_heat(Nella), 0.);
        let label = words(&mut b);
        assert!(
            label.contains("3 / 6") && !label.contains("+1 TRUST") && !label.contains("+1 Trust")
        );
        b.key("2");
        assert_eq!(words(&mut b).contains("Venn  +1 Trust"), earn);
    }
    b.load(stops["return-proof"].clone());
    b.p.perform(Action::Do(Cmd::Focus(Venn))).unwrap();
    b.p.perform(Action::Do(Cmd::AutoTalk(true))).unwrap();
    b.p.go(Panel::Companions);
    b.key("1");
    for _ in 0..3000 {
        b.p.progress(0.01, b.p.game.time).unwrap();
        if b.p.trust_heat(Venn) > 0. {
            break;
        }
    }
    assert!(b.p.trust_heat(Venn) > 0.);
    assert_eq!(b.p.trust_heat(Nella), 0.);
    let auto = words(&mut b);
    assert!(auto.contains("Stop Auto with Venn") && !auto.contains("+1 TRUST"));
    b.key("2");
    assert!(words(&mut b).contains("Venn  +1 Trust"));
    b.key("A");
    assert!(!b.p.game.auto_talk);
}

#[test]
fn the_recruit_shortcut_never_buys_the_highlighted_reply() {
    use bevy::prelude::GamepadButton::West;
    let mut b = Bench::new();
    let c = Data::bundled().unwrap();
    let mut w = Walk::start(&c, 7);
    w.opening().unwrap();
    for p in [Nella, Venn] {
        for ready in [false, true] {
            w.game = w.stops["lantern"].clone();
            w.talk(p, if ready { c.rules.threshold } else { 1 })
                .unwrap();
            // Expose the gift row between the question and the paid reply.
            w.game.store.insert(c.people[&p].favorite.clone(), 1);
            let mut expected = w.game.clone();
            if ready {
                expected.apply(&c, Cmd::Recruit(p)).unwrap();
            }
            for size in [[640., 420.], [844., 390.], [1440., 900.]] {
                b.size = size;
                b.p.controls = Default::default();
                b.load(w.game.clone());
                b.p.go(Panel::Answer(p, w.game.last().unwrap().to_owned()));
                let rows = b.paint(vec![]);
                assert!(rows.iter().any(|v| v.2 == Action::Give(p)));
                let paid = rows.iter().find(|v| v.2 == Action::Tip(p)).unwrap().0;
                b.p.controls.pad = true;
                b.p.controls.cursor = Some(paid.center());
                let mut pad = device::PadInput::new();
                pad.paint(&mut b);
                assert_eq!(focused(&mut b), Some(Action::Tip(p)));
                pad.button(West, 1.);
                pad.paint(&mut b);
                assert_eq!(b.p.pending, ready.then_some(Action::Do(Cmd::Recruit(p))));
                b.p.progress(0., b.p.game.time).unwrap();
                assert_eq!(b.p.game, expected);
                assert!(b.p.payments.is_empty());
            }
        }
    }
}

#[test]
fn the_first_journal_entry_is_the_spoken_choice_even_before_a_shared_trip() {
    let mut b = Bench::new();
    let c = Data::bundled().unwrap();
    let mut w = Walk::start(&c, 7);
    w.opening().unwrap();
    for (first, next) in [(Nella, Venn), (Venn, Nella)] {
        for prior in [false, true] {
            let mut trip = Walk::start(&c, 7);
            trip.game = w.stops["lantern"].clone();
            if prior {
                trip.act(Cmd::Focus(next)).unwrap();
            }
            trip.talk(first, c.rules.threshold).unwrap();
            trip.act(Cmd::Recruit(first)).unwrap();
            let journal = trip.game.journal.clone();
            let words = trip.game.invitation_line(next).unwrap();
            assert!(words.contains(&format!("chose {}", c.name(first))));
            b.load(trip.game);
            b.p.perform(Action::Do(Cmd::Focus(next))).unwrap();
            assert_eq!(b.p.line, Line::Hurt);
            if prior {
                assert_eq!(b.p.game.journal, journal);
            } else {
                assert_eq!(b.p.game.last(), Some(words));
            }
            b.key("J");
            b.key("Esc");
            assert_eq!(b.p.line, Line::Hurt);
            let saved = ron::to_string(&b.p.game).unwrap();
            let copy: Game = ron::from_str(&saved).unwrap();
            copy.validate(&c).unwrap();
            assert_eq!(copy.journal, b.p.game.journal);
            b.load(copy);
            b.p.perform(Action::Do(Cmd::Focus(next))).unwrap();
            let before = b.p.game.people[&next].trust;
            b.p.perform(Action::AdvanceLine).unwrap();
            b.p.perform(Action::AdvanceLine).unwrap();
            assert_eq!(b.p.line, Line::Promise);
            assert!(b.p.game.people[&next].heard_promise);
            assert_eq!(b.p.game.people[&next].trust, before);
            assert_eq!(b.p.game.journal.len(), journal.len() + usize::from(!prior));
            assert!(!b.p.game.proof_of_path);
        }
    }
}

#[test]
fn family_and_arrival_point_to_the_selected_childs_actual_class_action() {
    let mut b = Bench::new();
    let mut w = Walk::start(&b.p.data, 7);
    w.full().unwrap();
    let stops = w.stops;
    let mut new = stops["iris"].clone();
    let id = new.children[0].id;
    let class = new.children[0].class;
    new.apply(&b.p.data, Cmd::Welcome(id)).unwrap();
    let mut partial = new.clone();
    partial.apply(&b.p.data, Cmd::Practice(class)).unwrap();
    partial
        .advance(&b.p.data, b.p.data.rules.beat_seconds * HZ)
        .unwrap();
    partial.apply(&b.p.data, Cmd::StopStudy).unwrap();
    let active = stops["venn"].clone();
    let mut known = active.clone();
    known.apply(&b.p.data, Cmd::Switch(Class::Warden)).unwrap();
    known.children[0].level = b.p.data.rules.level_cap;
    let learn = Action::Do(Cmd::Practice(class));
    for (game, phrase, expected) in [
        (new, "Ready to learn", learn.clone()),
        (partial, "to continue", learn),
        (known, "Switch to Bard", Action::Do(Cmd::Switch(class))),
        (active, "active class", Action::Go(Panel::Crew)),
    ] {
        for size in [[640., 420.], [844., 390.], [1440., 900.]] {
            b.size = size;
            b.p.controls = Default::default();
            b.load(game.clone());
            b.p.go(Panel::Family);
            let i =
                b.p.family_rows()
                    .iter()
                    .position(|r| matches!(r,FamilyRow::Child(k) if k.id==id))
                    .unwrap();
            b.key(digit(i));
            assert!(words(&mut b).contains(phrase));
            for key in ["Q", "S", "E"] {
                b.key(key);
                if key == "E" {
                    assert_eq!(b.p.panel, Panel::Arrival(id));
                    let arrival = words(&mut b);
                    assert!(arrival.contains(phrase));
                    let capped = game.children[0].level == b.p.data.rules.level_cap;
                    assert_eq!(arrival.contains("AT LEVEL CAP"), capped);
                    assert_eq!(arrival.contains("PER TRIP WITH A WIN"), !capped);
                    b.key("G");
                    b.key("E");
                    assert_eq!(b.p.panel, Panel::Arrival(id));
                    b.key("E");
                }
                assert_eq!(b.p.panel, Panel::Classes);
                assert_eq!(b.p.study_rows()[b.p.page * 5 + b.p.selected], class);
                assert!(
                    b.paint(vec![])
                        .iter()
                        .any(|t| t.1 == "E" && t.2 == expected)
                );
                b.key("Esc");
                if key == "E" {
                    b.key("Esc");
                }
                assert_eq!(b.p.panel, Panel::Family);
                assert_eq!(b.p.selected, i);
                assert!(words(&mut b).contains(phrase));
            }
        }
    }
}

#[test]
fn invitation_names_the_traveller_and_explains_shared_progress() {
    let mut b = Bench::new();
    let mut walk = Walk::start(&b.p.data, 7);
    walk.full().unwrap();
    let home = walk.stops["venn"].clone();
    drop(walk);
    for person in [Nella, Venn] {
        let name = b.p.data.name(person).to_owned();
        for (size, pad) in [([640., 420.], true), ([1440., 900.], false)] {
            b.load(home.clone());
            b.size = size;
            b.p.go(Panel::ConfirmInvite(person));
            b.p.controls.pad = pad;
            let text = words(&mut b)
                .split_whitespace()
                .collect::<Vec<_>>()
                .join(" ");
            assert!(
                text.contains(&format!("{name} can still climb with you.")),
                "{text}"
            );
            assert!(text.contains(
                "Your child arrives in ten minutes. The clock keeps running while you’re away."
            ));
            assert!(text.contains("Known classes keep their progress."));
            assert!(text.contains("Changing your class later won’t change this pair."));
            assert_eq!(b.p.game, home);
        }
    }
}

#[test]
fn finishing_a_line_keeps_enter_on_the_same_reply_or_gift() {
    use Person::Kiva;
    let mut b = Bench::new();
    let mut w = Walk::start(&b.p.data, 7);
    w.opening().unwrap();
    let mut home = w.stops.remove("lantern").unwrap();
    home.apply(&b.p.data, Cmd::Focus(Kiva)).unwrap();
    home.apply(&b.p.data, Cmd::Introduce(Kiva)).unwrap();
    let stroke = |b: &mut Bench, key| {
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
        )
    };
    for (focus, command) in [
        (Action::Give(Kiva), Some(Cmd::Gift(Kiva))),
        (Action::Tip(Kiva), Some(Cmd::Tip(Kiva))),
        (Action::Reply(Kiva, 0), Some(Cmd::Reply(0))),
        (Action::Read, None),
    ] {
        b.load(home.clone());
        b.p.go(Panel::Talk(Kiva));
        if !matches!(focus, Action::Reply(..)) {
            b.key("1");
        }
        let rows = b.paint(vec![]);
        assert!(rows.iter().any(|r| r.2 == Action::Read));
        for _ in 0..=rows.iter().position(|r| r.2 == focus).unwrap() {
            stroke(&mut b, Key::Tab);
        }
        assert_eq!(focused(&mut b), Some(focus.clone()));
        let mut expected = b.p.game.clone();
        // Enter arrives on the very first paint without Show full line.
        b.p.progress(4., expected.time).unwrap();
        let after = stroke(&mut b, Key::Enter);
        assert!(!after.iter().any(|r| r.2 == Action::Read));
        assert_eq!(b.p.pending, command.as_ref().map(|_| focus));
        if let Some(cmd) = command {
            expected.apply(&b.p.data, cmd).unwrap();
        }
        b.p.progress(0., expected.time).unwrap();
        assert_eq!(b.p.game, expected);
    }
}

#[test]
fn trust_uses_one_scale_before_and_after_an_invitation() {
    use Person::Kiva;
    let mut b = Bench::new();
    let mut w = Walk::start(&b.p.data, 7);
    w.opening().unwrap();
    let stops = w.stops;
    for size in [[640., 420.], [1440., 900.]] {
        b.size = size;
        b.load(stops["empty-house"].clone());
        b.p.payments.clear();
        b.p.game.store.insert("brass".into(), 9);
        b.p.perform(Action::Do(Cmd::Focus(Kiva))).unwrap();
        b.read_to_choices();
        let first = words(&mut b);
        assert!(
            first.contains("0 / 6") && first.contains("INVITE AT 2"),
            "{first}"
        );
        b.reply(Kiva);
        let one = words(&mut b);
        assert!(one.contains("1 / 6") && !one.contains("CAN JOIN"));
        let after_one = b.p.game.clone();
        let next = b.p.data.people[&Kiva].scenes[b.p.game.scene(&b.p.data, Kiva)].trust;
        b.p.perform(Action::Reply(Kiva, next)).unwrap();
        let ready = words(&mut b);
        assert!(
            ready.contains("2 / 6") && ready.contains("CAN JOIN"),
            "{ready}"
        );
        // Take the other branch. The gift crosses the milestone in a single step.
        b.load(after_one);
        b.p.go(Panel::Talk(Kiva));
        b.p.perform(Action::Give(Kiva)).unwrap();
        assert_eq!(b.p.game.amount("brass"), 8);
        let paid = words(&mut b);
        assert!(
            paid.contains("3 / 6") && paid.contains("CAN JOIN"),
            "{paid}"
        );
        b.p.go(Panel::Companions);
        b.p.selected = 0;
        let people = words(&mut b);
        assert!(
            people.contains("3 / 6")
                && !people.contains("3 / 2")
                && people.contains("Ready to recruit"),
            "{people}"
        );
        b.p.go(Panel::Talk(Kiva));
        b.p.perform(Action::Do(Cmd::Recruit(Kiva))).unwrap();
        b.p.go(Panel::Talk(Kiva));
        b.p.line = Line::Choices;
        let joined = words(&mut b);
        assert!(joined.contains("3 / 6") && !joined.contains("CAN JOIN"));
    }
}

#[test]
fn offer_ribbons_wait_for_the_last_word_without_disabling_the_action() {
    use Person::Kiva;
    let mut b = Bench::new();
    let mut w = Walk::start(&b.p.data, 7);
    w.opening().unwrap();
    b.load(w.stops.remove("lantern").unwrap());
    b.p.perform(Action::Do(Cmd::Focus(Kiva))).unwrap();
    b.reply(Kiva);
    for action in [Action::Ask, Action::Do(Cmd::Recruit(Kiva))] {
        if action != Action::Ask {
            b.key("G");
        }
        let game = b.p.game.clone();
        for revealing in [true, false] {
            b.p.controls.pad = true;
            b.ctx.begin_pass(RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, b.size.into())),
                focused: true,
                ..Default::default()
            });
            let mut u = Pad::new(&b.p, &b.ctx, &b.resources);
            scene(&mut u, &b.p);
            let i = u.targets.iter().position(|v| v.2 == action).unwrap();
            let Some(system::Prompt::Command { primary, .. }) = u.prompts.get(&i) else {
                panic!("missing offer for {action:?}");
            };
            assert_eq!(u.targets.iter().any(|v| v.2 == Action::Read), revealing);
            assert_eq!(*primary, !revealing, "{action:?}");
            let _ = b.ctx.end_pass();
            b.p.controls.pad = false;
            if revealing {
                b.key("Enter");
                assert_eq!(b.p.game, game);
            }
        }
    }
}

#[test]
fn one_time_offers_show_the_cost_and_remaining_trust_before_payment() {
    use Person::{Kiva, Sela};
    let mut b = Bench::new();
    b.size = [640., 420.];
    let c = Data::bundled().unwrap();
    let mut w = Walk::start(&c, 7);
    w.full().unwrap();
    for (p, offer) in [
        (Nella, "Firewood for 3 brass"),
        (Venn, "Lunch for 3 brass"),
        (Sela, "Tip 3 brass"),
        (Kiva, "Tip 3 brass"),
    ] {
        w.game = w.stops[if p == Sela { "find-sela" } else { "lantern" }].clone();
        let item = &c.people[&p].favorite;
        w.game.store.insert(item.clone(), 2);
        w.game.store.insert("brass".into(), 9);
        let gift = format!("Give 1 {}", c.rules.items[item].name.to_lowercase());
        for (trust, effect) in [(1, "+2 trust"), (5, "+1 trust"), (6, "Trust full")] {
            w.talk(p, trust).unwrap();
            let open = |b: &mut Bench| {
                b.load(w.game.clone());
                b.p.payments.clear();
                b.p.go(Panel::Answer(p, w.game.last().unwrap().to_owned()));
            };
            open(&mut b);
            let labels = words(&mut b);
            assert!(
                labels.contains(&format!("{gift} · {effect} · Once")),
                "{labels}"
            );
            assert_eq!(
                labels.contains(&format!("{offer} · +1 trust · Once")),
                trust < 6
            );
            assert!(!labels.contains("choose your reply"));
            if trust < 6 {
                b.key("B");
                let paid = words(&mut b);
                assert_eq!(b.p.game.amount("brass"), 6);
                assert_eq!(b.p.game.people[&p].trust, trust + 1);
                assert!(!paid.contains(offer) && paid.contains(&gift));
                open(&mut b);
            }
            let before = b.p.game.amount(item);
            b.key("G");
            assert_eq!(b.p.game.amount(item), before - 1);
            assert_eq!(b.p.game.people[&p].trust, (trust + 2).min(6));
            assert!(!words(&mut b).contains(&gift));
        }
    }
}

#[test]
fn show_full_line_only_advertises_enter_when_enter_reveals_the_line() {
    use Person::Kiva;
    let mut b = Bench::new();
    b.size = [3440., 1440.];
    let mut w = Walk::start(&b.p.data, 7);
    w.opening().unwrap();
    b.load(w.stops.remove("lantern").unwrap());
    b.p.perform(Action::Do(Cmd::Focus(Kiva))).unwrap();
    b.reply(Kiva);
    let mut expected = b.p.game.clone();
    assert!(words(&mut b).contains("ENTER Show full line"));
    let rows = b.paint(vec![]);
    let give = rows.iter().position(|r| r.2 == Action::Give(Kiva)).unwrap();
    for row in &rows[..=give] {
        b.paint(
            [true, false]
                .map(|pressed| Event::Key {
                    key: Key::Tab,
                    physical_key: Some(Key::Tab),
                    pressed,
                    repeat: false,
                    modifiers: Default::default(),
                })
                .into(),
        );
        assert_eq!(focused(&mut b).as_ref(), Some(&row.2));
        let text = words(&mut b);
        assert!(text.contains("Show full line"));
        assert_eq!(
            text.contains("ENTER Show full line"),
            row.2 == Action::Read,
            "{text}"
        );
    }
    let gift = words(&mut b);
    assert!(gift.contains("G Give"), "{gift}");
    assert_eq!(gift.matches("ENTER").count(), 1, "{gift}");
    b.key("Enter");
    expected.apply(&b.p.data, Cmd::Gift(Kiva)).unwrap();
    assert_eq!(b.p.game, expected);
}
