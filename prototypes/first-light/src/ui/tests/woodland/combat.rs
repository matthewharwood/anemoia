//! Compare the displayed choice with its ordinary, unassisted continuation.
use super::*;

fn live(g: &Game) -> &Expedition {
    g.expedition.as_ref().unwrap()
}

fn says(b: &mut Bench, text: &str) -> bool {
    visible_words(b).iter().any(|(_, line)| line.contains(text))
}

/// Earn the pincer, coat and Dead Letter Oak choice through normal commands.
fn rime(c: &Data) -> Game {
    let mut w = Walk::start(c, 43);
    for wins in [4, 1, 2] {
        w.act(Cmd::Delve(false)).unwrap();
        while let Some(t) = &w.game.expedition {
            assert!(t.tick < 18000);
            if t.wins == wins {
                w.act(Cmd::Retreat).unwrap();
            } else {
                w.ticks(1).unwrap();
            }
        }
        w.act(Cmd::Dismiss).unwrap();
        if wins == 4 {
            w.act(Cmd::Build(Project::Home)).unwrap();
        } else if wins == 1 {
            w.talk(Person::Nella, c.rules.threshold).unwrap();
            w.act(Cmd::Recruit(Person::Nella)).unwrap();
            w.talk(Person::Venn, c.rules.threshold).unwrap();
            w.act(Cmd::Listen(Person::Venn)).unwrap();
        }
    }
    w.act(Cmd::Equip(Person::Nella, "wrap".into())).unwrap();
    w.act(Cmd::Delve(false)).unwrap();
    for _ in 0..9000 {
        let t = live(&w.game);
        if t.wins == 3 && t.fork_left().is_some() {
            assert_eq!(t.opponents, [42, 41]);
            w.game.validate(c).unwrap();
            return w.game;
        }
        w.ticks(1).unwrap();
    }
    panic!("No Rime pincer")
}

fn at(c: &Data, start: &Game, way: Turn, tick: u32) -> Game {
    let mut g = start.clone();
    g.apply(c, Cmd::Steer(way)).unwrap();
    g.advance(c, tick - live(&g).tick).unwrap();
    g
}

#[test]
fn fork_damage_is_per_auto_hit_and_line_order_is_explicit() {
    let mut b = Bench::new();
    let mut g = rime(&b.p.data);
    for (bonus, amount, who) in [
        (Boon::Volley, 5, "Last living fighter in line"),
        (Boon::Might, 4, "First living fighter in line"),
        (Boon::Mercy, 6, "Below half the fighter’s own HP"),
    ] {
        let story = g
            .expedition
            .as_mut()
            .unwrap()
            .trail
            .last_mut()
            .unwrap()
            .story
            .as_mut()
            .unwrap();
        story.offers = Some([bonus, Boon::Opening, Boon::Cover]);
        b.load(g.clone());
        let effect = format!("+{amount} damage per Auto hit");
        assert!(says(&mut b, &effect));
        assert!(says(&mut b, who));
        assert!(says(&mut b, "First Auto hit +12 damage"));
        assert!(says(&mut b, "Once for the whole party"));
        assert!(bonus.detail().contains(&effect));
        if bonus != Boon::Mercy {
            assert!(bonus.detail().contains(who));
        }
    }
}

#[test]
fn active_route_names_the_living_recipient_after_a_fall() {
    let mut b = Bench::new();
    let start = rime(&b.p.data);
    for (boon, first, target, replacement) in [
        (Boon::Volley, "Nella’s Auto hits +5", 1, "Your Auto hits +5"),
        (Boon::Might, "Your Auto hits +4", 0, "Nella’s Auto hits +4"),
    ] {
        let mut g = start.clone();
        let story = g
            .expedition
            .as_mut()
            .unwrap()
            .trail
            .last_mut()
            .unwrap()
            .story
            .as_mut()
            .unwrap();
        story.offers = Some([boon, Boon::Opening, Boon::Cover]);
        g.apply(&b.p.data, Cmd::Steer(Turn::Left)).unwrap();
        b.load(g.clone());
        assert!(says(&mut b, first));
        g.expedition.as_mut().unwrap().party[target].hp = 0;
        b.load(g);
        assert!(says(&mut b, replacement));
        assert!(!says(&mut b, first));
    }
    assert!(Boon::Mercy.detail().contains("fighter’s own HP"));
}

#[test]
fn extra_light_names_real_turns_and_caps_the_heal() {
    let mut b = Bench::new();
    let start = rime(&b.p.data);
    let story = live(&start).path().unwrap();
    assert_eq!(
        (story.prior, story.call, story.reward),
        (Some(Turn::Right), Signal::Change, Boon::Tonic)
    );
    for paused in [false, true] {
        let mut g = start.clone();
        if paused {
            g.apply(&b.p.data, Cmd::Pause).unwrap();
        }
        b.load(g);
        assert!(says(&mut b, "Go Left or Straight"));
        assert_eq!(says(&mut b, "Last turn Right"), paused);
        assert_eq!(says(&mut b, "Straight (Auto)"), paused);
        assert!(says(&mut b, "0 HP now (party full)"));
    }
    for way in [
        None,
        Some(Turn::Left),
        Some(Turn::Straight),
        Some(Turn::Right),
    ] {
        let mut g = start.clone();
        if let Some(w) = way {
            g.apply(&b.p.data, Cmd::Steer(w)).unwrap();
        } else {
            g.advance(&b.p.data, live(&start).fork_left().unwrap().0)
                .unwrap();
        }
        assert_eq!(live(&g).path().unwrap().lit, way != Some(Turn::Right));
        assert!(live(&g).party.iter().all(|f| f.hp == f.max_hp));
        b.load(g);
        assert!(says(
            &mut b,
            if way == Some(Turn::Right) {
                "Extra light missed"
            } else {
                "Up to 18 HP at the fork"
            }
        ));
    }
    // A route that may heal before the light must not promise a specific amount.
    let mut mixed = start.clone();
    let trip = mixed.expedition.as_mut().unwrap();
    trip.party[1].hp -= 9;
    trip.trail
        .last_mut()
        .unwrap()
        .story
        .as_mut()
        .unwrap()
        .offers = Some([Boon::Spring, Boon::Pursuit, Boon::Cover]);
    b.load(mixed);
    assert!(says(&mut b, "Heal up to 18 HP now"));
    assert!(!says(&mut b, "Nella +9 HP now"));

    let mut injured = start;
    injured.expedition.as_mut().unwrap().party[1].hp -= 9;
    b.load(injured);
    assert!(says(&mut b, "Nella +9 HP now"));
    assert!(!says(&mut b, "party full"));
    b.p.game
        .apply(&b.p.data, Cmd::Steer(Turn::Straight))
        .unwrap();
    let nella = &live(&b.p.game).party[1];
    assert_eq!(nella.hp, nella.max_hp);
}

#[test]
fn pursuit_follows_combined_hp_and_pierce_follows_the_actual_attacker() {
    let mut b = Bench::new();
    let fork = rime(&b.p.data);
    b.load(fork.clone());
    assert!(says(&mut b, "Pursuit · Party Auto +6 this fight"));
    assert!(says(&mut b, "Below half combined enemy HP"));
    for (time, hp, active) in [(3730, 58, false), (3874, 41, true)] {
        let g = at(&b.p.data, &fork, Turn::Straight, time);
        assert_eq!((live(&g).foe_hp, live(&g).foe_max), (hp, 83));
        b.load(g.clone());
        assert!(says(&mut b, &format!("{hp} / 83")));
        assert_eq!(says(&mut b, "Active   ·   Party Auto hits +6"), active);
        if active {
            assert_eq!(live(&g).opponents, [0, 41]);
            assert!(says(&mut b, "2 › Icicle · Pierce"));
            assert!(says(&mut b, "coat stopped 3"));
            b.p.game.advance(&b.p.data, live(&g).attack_in).unwrap();
            let log = &live(&b.p.game).log[0];
            assert!(log.contains("Icicle dealt 10") && log.contains("coat stopped 1"));
        }
        let damage = |mut source: Game| {
            let strike = |mut branch: Game| {
                branch.apply(&b.p.data, Cmd::Assist).unwrap();
                hp - live(&branch).foe_hp
            };
            let early = strike(source.clone());
            source
                .advance(&b.p.data, live(&source).seam_in().unwrap())
                .unwrap();
            let gold = strike(source.clone());
            while live(&source).foe_hp == hp {
                source.advance(&b.p.data, 1).unwrap();
            }
            (early, gold, hp - live(&source).foe_hp)
        };
        let plain = damage(at(&b.p.data, &fork, Turn::Right, time));
        assert_eq!(
            damage(g),
            (plain.0, plain.1, plain.2 + if active { 6 } else { 0 })
        );
    }
}

#[test]
fn auto_bonuses_leave_early_and_timed_strike_unchanged() {
    let b = Bench::new();
    let c = &b.p.data;
    let mut g = rime(c);
    g.apply(c, Cmd::Steer(Turn::Straight)).unwrap();
    while live(&g).phase != Phase::Fight {
        assert!(live(&g).tick < 3800);
        g.advance(c, 1).unwrap();
    }
    assert_eq!(live(&g).foe_hp, 83);
    // Only vary the effect. Keep the same attacker, timing and rolls.
    for (boon, who, extra) in [
        (Boon::Opening, 0, 12),
        (Boon::Volley, 1, 5),
        (Boon::Might, 0, 4),
        (Boon::Mercy, 1, 6),
    ] {
        for timed in [false, true] {
            let compare = |effect| {
                let mut state = g.clone();
                let t = state.expedition.as_mut().unwrap();
                let path = t.trail.last_mut().unwrap().story.as_mut().unwrap();
                path.benefit = Some(effect);
                path.lit = true;
                path.reward = Boon::Snare;
                t.attack_in = 120;
                for f in &mut t.party {
                    f.next = 120;
                    f.special_in = 120;
                    f.hp = f.max_hp / 3;
                }
                let next = if timed { 2 } else { 42 };
                t.party[who].next = next;
                assert_eq!(t.seam_in() == Some(0), timed);
                state.apply(c, Cmd::Assist).unwrap();
                let left = live(&state).foe_hp;
                state.advance(c, next).unwrap();
                (83 - left, left - live(&state).foe_hp)
            };
            let (manual, auto) = compare(Boon::Root);
            assert_eq!(manual, if timed { 16 } else { 13 });
            let target = live(&g).enemy_health(live(&g).target_rank());
            assert_eq!(
                compare(boon),
                (manual, (auto + extra).min(target - manual)),
                "{boon:?} timed={timed}"
            );
        }
    }
}

#[test]
fn pursuit_waits_at_half_and_the_pause_agrees_with_the_live_bonus() {
    let mut b = Bench::new();
    let fork = rime(&b.p.data);
    let g = at(&b.p.data, &fork, Turn::Straight, 3874);
    for (hp, weak_for, label) in [(42, 0, "Waiting"), (41, 0, "Active"), (19, 120, "On hold")] {
        for pad in [false, true] {
            b.load(g.clone());
            b.p.controls.pad = pad;
            let t = b.p.game.expedition.as_mut().unwrap();
            t.foe_max = 84;
            t.foe_hp = hp;
            t.opponents[1] = hp;
            t.weak_for = weak_for;
            for paused in [false, true] {
                b.p.game.paused = paused;
                let before = b.p.game.clone();
                assert!(says(&mut b, &format!("{label}   ·   Party Auto hits +6")));
                assert!(says(&mut b, &format!("{hp} / 84")));
                assert_eq!(says(&mut b, "Strike gains no Pursuit bonus"), paused);
                assert_eq!(b.p.game, before);
            }
        }
    }
}

#[test]
fn pursuit_details_survive_auto_old_memories_and_each_pause_binding() {
    let mut b = Bench::new();
    let fork = rime(&b.p.data);
    // Let Auto take the same exit, then choose it explicitly. Only the
    // second run may count toward collapsing the condition.
    for chosen in [false, true] {
        let mut run = fork.clone();
        if chosen {
            run.apply(&b.p.data, Cmd::Steer(Turn::Straight)).unwrap();
        }
        for _ in 0..3000 {
            if run.memories.len() > fork.memories.len() {
                break;
            }
            run.advance(&b.p.data, 1).unwrap();
        }
        let last = &run.memories[fork.memories.len()];
        assert_eq!((last.chosen, last.benefit), (chosen, Some(Boon::Pursuit)));
    }
    let g = at(&b.p.data, &fork, Turn::Straight, 3874);
    // Only the history varies. An Auto pick, a repeated trip or an ambiguous
    // pre-effect save cannot hide the condition.
    for (chosen, known, trip, compact) in [
        (false, true, 2, false),
        (true, false, 2, false),
        (true, true, 1, false),
        (true, true, 2, true),
    ] {
        b.load(g.clone());
        for (i, m) in b.p.game.memories.iter_mut().enumerate().take(2) {
            m.benefit = (i == 0 || known).then_some(Boon::Pursuit);
            m.chosen = i == 0 || chosen;
            m.trip = if i == 0 { 1 } else { trip };
        }
        assert_eq!(says(&mut b, "Below half combined enemy HP"), !compact);
        assert!(says(&mut b, "Party Auto hits +6"));
    }
    let compact = b.p.game.clone();
    for mode in ["keyboard", "mouse", "pad"] {
        b.load(compact.clone());
        let button = b
            .paint(vec![])
            .into_iter()
            .find(|v| v.1 == "Space")
            .unwrap();
        assert_eq!(button.2, Action::Do(Cmd::Pause));
        assert!(says(&mut b, "Pause / Details"));
        match mode {
            "keyboard" => b.key("Space"),
            "mouse" => b.click(button.0.center().x, button.0.center().y),
            _ => {
                let mut pad = PadInput::new();
                pad.button(GamepadButton::Start, 1.);
                pad.paint(&mut b);
                assert_eq!(b.p.pending, Some(Action::Do(Cmd::Pause)));
                b.p.progress(0., b.p.game.time).unwrap();
            }
        }
        assert!(b.p.game.paused);
        assert!(says(&mut b, "Below half combined enemy HP"));
        assert!(says(&mut b, "Strike gains no Pursuit bonus"));
        assert_eq!(live(&b.p.game), live(&compact));
    }
}

#[test]
fn the_book_names_the_result_talent_separately_from_its_parents() {
    let mut b = Bench::new();
    let mut w = Walk::start(&b.p.data, 7);
    w.full().unwrap();
    let mut g = w.stops["case"].clone();
    drop(w);
    let fitted: Vec<_> = g
        .captures
        .values()
        .filter(|v| v.fitted.is_some())
        .map(|v| v.id)
        .collect();
    for id in fitted {
        g.apply(&b.p.data, Cmd::Fit(id, None)).unwrap();
    }
    g.apply(&b.p.data, Cmd::Breed(6, 1)).unwrap();
    let child = g.book.last().unwrap().offspring;
    assert_eq!(g.captures[&child].talent, Talent::Flash);
    b.load(g.clone());
    b.p.go(Panel::Book);
    for size in [[640., 360.], [1280., 720.], [1440., 900.], [3440., 1440.]] {
        b.size = size;
        for pad in [false, true] {
            b.p.controls.pad = pad;
            assert!(says(
                &mut b,
                "RESULT   /   FLASH    /    OTHER OUTCOMES POSSIBLE"
            ));
            assert!(says(&mut b, "Fit to a tool."));
            let keys = says(&mut b, "Press F once per fight");
            let shoulder = says(&mut b, "Press LB once per fight");
            assert_eq!((keys, shoulder), (!pad, pad));
            assert!(says(
                &mut b,
                "next sweep or the next hit on foes without sweeps"
            ));
            assert_eq!(b.p.game, g);
        }
    }
}

#[test]
fn fitted_flash_stops_a_regular_hit_but_waits_for_a_sweep() {
    let mut b = Bench::new();
    let mut w = Walk::start(&b.p.data, 7);
    w.full().unwrap();
    let stops = w.stops;
    let case = &stops["case"];
    let id = case
        .captures
        .values()
        .find(|s| s.talent == Talent::Flash && s.fitted.is_some())
        .unwrap()
        .id;
    for adjustment in [
        Some(Cmd::Fit(id, None)),
        Some(Cmd::Seat(Person::Nella)),
        None,
    ] {
        b.load(case.clone());
        let ready = adjustment.is_none();
        if let Some(cmd) = adjustment {
            b.p.game.apply(&b.p.data, cmd).unwrap();
        }
        b.p.game
            .apply(&b.p.data, Cmd::Depart(Route::Arcade, false))
            .unwrap();
        assert_eq!(
            b.paint(vec![])
                .iter()
                .any(|v| v.2 == Action::Do(Cmd::Flash)),
            ready
        );
        if ready {
            b.key("F");
            assert!(says(&mut b, "Shell bump · Flash stops it"));
            let ticks = live(&b.p.game).attack_in;
            b.p.game.advance(&b.p.data, ticks).unwrap();
            assert!(!live(&b.p.game).interrupt);
            assert!(says(&mut b, "Shell bump broke against the glass"));
        }
    }
    b.load(stops["flash"].clone());
    assert!(says(&mut b, "Shell press · Flash waits"));
    for stopped in [false, true] {
        let e = live(&b.p.game);
        assert_eq!(e.flash_stops_next(&b.p.data), stopped);
        let ticks = e.attack_in;
        b.p.game.advance(&b.p.data, ticks).unwrap();
        assert_eq!(live(&b.p.game).interrupt, !stopped);
    }
    assert!(says(&mut b, "Guard sweep broke against the glass"));
}

#[test]
fn rain_arcade_wait_replays_support_and_parry_without_spending_a_throw() {
    let mut b = Bench::new();
    let mut w = Walk::start(&b.p.data, 7);
    w.full().unwrap();
    let open = w.stops["catch"].clone();
    for parry in [false, true] {
        let mut g = open.clone();
        if parry {
            g.apply(&b.p.data, Cmd::Parry).unwrap();
        }
        let mut wait = g.clone();
        for _ in 0..107 {
            wait.advance(&b.p.data, 1).unwrap();
        }
        let leader = &live(&wait).party[0];
        assert_eq!((leader.hp, leader.guard), (133 + u32::from(parry), 7));
        assert!(live(&wait).snare_peak(&b.p.data));
        for rate in [1, 2, 4] {
            for pad in [false, true] {
                for paused in [false, true] {
                    b.load(g.clone());
                    b.p.rate = rate;
                    b.p.controls.pad = pad;
                    b.p.game.paused = paused;
                    let before = b.p.game.clone();
                    assert!(says(&mut b, "Now 72%   /   Peak 90% per throw"));
                    assert!(says(
                        &mut b,
                        if parry {
                            "Parry set for Headbutt   ·   No net HP loss"
                        } else {
                            "Headbutt   ·   Venn   −1 HP"
                        }
                    ));
                    assert!(says(&mut b, "7 Guard at peak start"));
                    assert_eq!(before, b.p.game);
                }
            }
        }
    }
    b.load(open);
    let remaining = live(&b.p.game).weak_for;
    b.p.game.advance(&b.p.data, remaining).unwrap();
    assert!(!says(&mut b, "Peak 90%"));
    assert!(
        !b.paint(vec![])
            .iter()
            .any(|t| t.2 == Action::Do(Cmd::Snare))
    );
}

#[test]
fn gathering_receipt_matches_the_log_for_each_timed_count() {
    let mut b = Bench::new();
    for way in [Turn::Left, Turn::Right] {
        let start = new_node(&b, way);
        for count in 0..=3 {
            for guided in [false, true] {
                b.load(start.clone());
                b.p.game.expedition.as_mut().unwrap().guided = guided;
                for elapsed in 0..90 {
                    if elapsed % 30 == 9 && elapsed / 30 < count {
                        b.p.game.apply(&b.p.data, Cmd::Gather).unwrap();
                    }
                    b.p.game.advance(&b.p.data, 1).unwrap();
                }
                let t = live(&b.p.game);
                let track = t.trail.last().unwrap();
                assert_eq!(track.contacts(), count);
                let expected = format!("{count} timed hit{}", if count == 1 { "" } else { "s" });
                assert!(t.log.iter().any(|line| line.ends_with(&expected)));
                let total = track.harvest.values().sum::<u32>();
                for size in [[844., 390.], [1440., 900.]] {
                    b.size = size;
                    assert!(says(
                        &mut b,
                        &format!("{}   ·   {total} ", expected.to_uppercase())
                    ));
                    assert_eq!(says(&mut b, "LANTERN NEXT"), !guided);
                }
            }
        }
    }
}

#[test]
fn the_controller_tip_reappears_on_motion_and_press_without_covering_a_resting_strike() {
    let mut b = Bench::new();
    let start = at(&b.p.data, &rime(&b.p.data), Turn::Straight, 3874);
    for size in [[844., 390.], [1280., 720.], [1440., 900.], [3440., 1440.]] {
        b.size = size;
        b.p.controls = Default::default();
        b.load(start.clone());
        let party = &mut b.p.game.expedition.as_mut().unwrap().party;
        party[0].next = 1;
        b.p.controls.pad = true;
        let r = b
            .paint(vec![])
            .into_iter()
            .find(|t| t.2 == Action::Do(Cmd::Assist))
            .unwrap()
            .0;
        for (offset, touches_ink) in [
            (egui::vec2(-34., 69.), true),
            (egui::vec2(-47., 28.), false),
        ] {
            let origin = r.center_top() + offset;
            b.p.controls.glide = None;
            b.p.controls.snap = false;
            b.p.controls.trail.clear();
            for (dt, dx, held, visible) in [
                (0., 0., false, true),
                (0.20, 0., false, true),
                (0.16, 0., false, false),
                (1., 0., false, false),
                (0.01, 2., false, true),
                (0.4, 2., false, false),
                (0.01, 2., true, true),
            ] {
                b.p.real_time += dt;
                let pt = origin + egui::vec2(dx, 0.);
                b.p.controls.cursor = Some(pt);
                b.p.controls.held = held;
                b.ctx.begin_pass(RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size.into())),
                    focused: true,
                    ..Default::default()
                });
                let mut u = Pad::new(&b.p, &b.ctx, &b.resources);
                scene(&mut u, &b.p);
                let layer = u.painter.layer_id();
                let point = u.p(pt.x, pt.y);
                let before = b.ctx.graphics(|layers| {
                    let list = layers.get(layer).unwrap();
                    let on_label = list.all_entries().any(|entry| {
                        matches!(&entry.shape, egui::Shape::Text(t)
                        if t.galley.text().starts_with("Strike now")
                            && t.visual_bounding_rect().contains(point))
                    });
                    assert_eq!(
                        on_label, touches_ink,
                        "point relative to Strike at {size:?}"
                    );
                    list.next_idx().0
                });
                pointer::finish(&mut u, &mut b.p);
                assert_eq!(b.p.controls.cursor, Some(pt));
                assert_eq!(u.next, None);
                b.ctx.graphics(|layers| {
                    let mut tip = false;
                    let mut horizontal = [false; 2];
                    let mut vertical = [false; 2];
                    let mut outline = false;
                    for item in layers.get(layer).unwrap().all_entries().skip(before) {
                        match &item.shape {
                            egui::Shape::Circle(c)
                                if c.center.distance(point) < 0.1
                                    && (c.radius / u.scale - 4.4).abs() < 0.01
                                    && c.stroke.color.a() > 0 =>
                            {
                                tip = true
                            }
                            egui::Shape::LineSegment { points, stroke }
                                if stroke.color.a() > 0 && stroke.color != NIGHT =>
                            {
                                // Over printed words the four tips must identify
                                // the exact same point on both axes, without ink loss.
                                let center = points[0].lerp(points[1], 0.5);
                                let delta = (center - point) / u.scale;
                                if delta.x.abs() < 0.1 && delta.y.abs() > 9. {
                                    horizontal[usize::from(delta.y > 0.)] = true;
                                }
                                if delta.y.abs() < 0.1 && delta.x.abs() > 25. {
                                    vertical[usize::from(delta.x > 0.)] = true;
                                }
                            }
                            egui::Shape::Rect(edge)
                                if edge.rect.contains(point) && edge.stroke.width > 0. =>
                            {
                                outline = true
                            }
                            egui::Shape::Text(t) => assert_ne!(t.galley.text(), "A"),
                            _ => {}
                        }
                    }
                    assert!(outline);
                    assert_eq!(tip, visible && !touches_ink, "{dt} {dx} {held} at {size:?}");
                    assert_eq!(
                        horizontal,
                        [visible && touches_ink; 2],
                        "x axis at {size:?} {dt} {dx} {held}"
                    );
                    assert_eq!(
                        vertical,
                        [visible && touches_ink; 2],
                        "y axis at {size:?} {dt} {dx} {held}"
                    );
                });
                let _ = b.ctx.end_pass();
            }
        }
    }
}

#[test]
fn strike_is_ready_before_gold_and_the_displayed_bonus_stops_at_remaining_hp() {
    let mut b = Bench::new();
    let early = at(&b.p.data, &rime(&b.p.data), Turn::Straight, 3874);
    for (remaining, bonus) in [(41, 3), (14, 1), (11, 0)] {
        for timed in [false, true] {
            b.load(early.clone());
            let e = b.p.game.expedition.as_mut().unwrap();
            e.foe_hp = remaining;
            e.opponents[1] = remaining;
            if timed {
                e.party[0].next = 1;
            }
            assert_eq!(e.seam_bonus(), bonus);
            assert_eq!(e.seam_in() == Some(0), timed);
            let caption = match (timed, bonus) {
                (_, 0) => "Strike · lethal".to_string(),
                (true, n) => format!("Strike now +{n}"),
                (_, n) => format!("Strike ready · Gold +{n}"),
            };
            assert!(says(&mut b, &caption));
            b.key("E");
            let dealt = remaining - live(&b.p.game).foe_hp;
            assert_eq!(dealt, remaining.min(13 + if timed { bonus } else { 0 }));
        }
    }
}

#[test]
fn the_catch_shortcut_only_appears_when_a_throw_is_available() {
    let mut b = Bench::new();
    let fork = rime(&b.p.data);
    let prediction = at(&b.p.data, &fork, Turn::Straight, 3874);
    let mut w = Walk::start(&b.p.data, 7);
    w.full().unwrap();
    let open = w.stops["catch"].clone();
    let mut peak = open.clone();
    peak.advance(&b.p.data, 107).unwrap();
    assert!(live(&peak).snare_peak(&b.p.data));
    let mut reset = open.clone();
    reset.expedition.as_mut().unwrap().cooldown = 13;
    let mut closed = open.clone();
    closed.advance(&b.p.data, live(&open).weak_for).unwrap();
    for (g, ready) in [
        (&prediction, false),
        (&open, true),
        (&peak, true),
        (&reset, false),
        (&closed, false),
    ] {
        assert_eq!(live(g).can_catch(), ready);
        for pad in [false, true] {
            for paused in [false, true] {
                b.load(g.clone());
                b.p.controls.pad = pad;
                b.p.game.paused = paused;
                let label = if pad { "X" } else { "C" };
                let words = visible_words(&mut b);
                let shortcut = words.iter().any(|(p, line)| {
                    (97.0..123.0).contains(&p.y) && (610.0..640.0).contains(&p.x) && line == label
                });
                assert_eq!(
                    shortcut,
                    ready && !paused,
                    "key={label}, ready={ready}, paused={paused}"
                );
                assert!(words.iter().any(|(p, line)| (97.0..123.0).contains(&p.y)
                    && (408.0..594.0).contains(&p.x)
                    && line.len() > 4));
                let enabled = b
                    .paint(vec![])
                    .iter()
                    .any(|v| v.2 == Action::Do(Cmd::Snare));
                assert_eq!(enabled, shortcut);
            }
        }
    }
}

#[test]
fn pierce_and_its_countdown_share_a_backing_in_both_input_layouts() {
    let mut b = Bench::new();
    let fork = rime(&b.p.data);
    let last = at(&b.p.data, &fork, Turn::Straight, 3874);
    for size in [
        [640., 420.],
        [844., 390.],
        [1280., 720.],
        [1440., 900.],
        [2560., 1080.],
    ] {
        for pad in [false, true] {
            b.size = size;
            b.load(last.clone());
            b.p.controls.pad = pad;
            b.ctx.begin_pass(RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size.into())),
                focused: true,
                ..Default::default()
            });
            let mut ui = Pad::new(&b.p, &b.ctx, &b.resources);
            scene(&mut ui, &b.p);
            let mut panels = vec![];
            let mut checked = 0;
            for item in b.ctx.end_pass().shapes {
                match item.shape {
                    egui::Shape::Rect(r) if r.fill.a() >= 225 && r.fill.r() < 32 => {
                        panels.push(r.rect)
                    }
                    egui::Shape::Text(t)
                        if t.override_text_color.is_none()
                            && t.galley.text().contains("2 › Icicle · Pierce") =>
                    {
                        assert!(t.galley.text().trim_end().ends_with(" s"));
                        let ink = Rect::from_min_size(t.pos, t.galley.size());
                        assert!(
                            panels.iter().any(|r| r.contains_rect(ink)),
                            "No backing for the whole warning at {size:?}, pad {pad}: {ink:?}"
                        );
                        checked += 1;
                    }
                    _ => {}
                }
            }
            assert_eq!(checked, 1);
            assert_eq!(b.p.game, last);
        }
    }
}
