//! Runs egui, the desktop queue and the production collision resolver without a display.
use super::*;
use crate::desktop::{Walker, walk_frame};
use bevy::prelude::{ButtonInput, KeyCode, Vec2};
use egui::{Context, Event, Key, PointerButton, Pos2, RawInput, Rect, pos2};
use first_light::scenario::Walk;
use std::path::PathBuf;

mod device;
#[cfg(windows)]
mod direct_window;
mod eiko;
mod guide_return;
mod handoff;
mod letterpress;
mod maps;
mod navigation;
mod people_progress;
mod reflow_ink;
mod reports;
mod retreat;
mod return_paths;
mod scroll;
mod shelf;
mod stock_returns;
mod surface_hold;
mod travel;
mod wishing;
mod woodland;

struct Bench {
    ctx: Context,
    resources: Library,
    p: Play,
    size: [f32; 2],
}
impl Bench {
    fn new() -> Self {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let data = Data::bundled().unwrap();
        let g = Game::new(&data, 7, 100);
        let ctx = Context::default();
        let resources = Library::read(&ctx, &root.join("assets")).unwrap();
        let p = Play::new(data, g, root.join("content"), None);
        Self {
            ctx,
            resources,
            p,
            size: [1280., 800.],
        }
    }
    fn paint(&mut self, events: Vec<Event>) -> Vec<(Rect, String, Action)> {
        self.ctx.begin_pass(RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, self.size.into())),
            events,
            focused: true,
            ..Default::default()
        });
        let mut pad = Pad::new(&self.p, &self.ctx, &self.resources);
        scene(&mut pad, &self.p);
        let targets = pad.targets.clone();
        let v = pad.viewport;
        for (i, (r, k, action)) in targets.iter().enumerate() {
            assert!(v.contains_rect(*r), "{action:?} outside {v:?}");
            if pad.controller
                && let Some(pin) = pad.cue_at(i)
            {
                if matches!(self.p.panel, Panel::Gear(_) | Panel::Stores)
                    && matches!(action, Action::Select(_) | Action::GearSlot(..))
                {
                    // The inspection command can represent the same slot as the tile.
                    // A slanted button needs extra clearance from the clipped edge.
                    let expected = if pad.slants.contains_key(&i) {
                        pos2(r.right() - 25., r.center().y)
                    } else {
                        system::socket(*r)
                    };
                    assert_eq!(
                        pin, expected,
                        "{:?} {action:?} must reserve the padded centre-right socket",
                        self.p.panel
                    );
                }
                assert!(
                    r.shrink(10.8).contains(pin),
                    "{:?} cue for {action:?} at {pin:?} clips {r:?}",
                    self.p.panel
                );
            }
            for (other, hot, next) in &targets[..i] {
                assert!(
                    k != hot || k.is_empty(),
                    "{} collision between {action:?} and {next:?}",
                    k
                );
                let shared = r.intersect(*other);
                assert!(
                    shared.width() <= 2. || shared.height() <= 2.,
                    "{:?} overlap {action:?} and {next:?} at {shared:?}",
                    self.p.panel
                );
            }
        }
        dispatch(&mut self.p, pad);
        let _ = self.ctx.end_pass();
        targets
    }
    fn until_return(&mut self) {
        for _ in 0..1200 {
            if self.p.game.reading && self.p.curtain.is_none() {
                return;
            }
            self.p.progress(0.5, self.p.game.time).unwrap();
        }
        panic!("Expedition never reached a real return");
    }
    fn finish_passage(&mut self) {
        for _ in 0..240 {
            if self.p.passage.is_none() && self.p.curtain.is_none() {
                return;
            }
            self.p.progress(1. / 60., self.p.game.time).unwrap();
        }
        panic!("Passage did not finish");
    }
    fn key(&mut self, k: &str) {
        let key = Key::from_name(k).unwrap();
        let events = [true, false].map(|pressed| Event::Key {
            key,
            physical_key: Some(key),
            pressed,
            repeat: false,
            modifiers: Default::default(),
        });
        let opts = self.paint(events.into());
        assert!(
            self.p.pending.is_some(),
            "{k} ignored on {:?} in {opts:?}",
            self.p.panel
        );
        self.p.progress(0., self.p.game.time).unwrap();
        self.finish_passage();
    }
    fn click(&mut self, x: f32, y: f32) {
        let s = (self.size[0] / 1024.).min(self.size[1] / 640.);
        let p = pos2(
            self.size[0] * 0.5 + (x - 512.) * s,
            self.size[1] * 0.5 + (y - 320.) * s,
        );
        for pressed in [true, false] {
            self.paint(vec![
                Event::PointerMoved(p),
                Event::PointerButton {
                    pos: p,
                    button: PointerButton::Primary,
                    pressed,
                    modifiers: Default::default(),
                },
            ]);
        }
        assert!(self.p.pending.is_some(), "missed click at {p:?}");
        self.p.progress(0., self.p.game.time).unwrap();
        self.finish_passage();
    }
    fn walk(&mut self, dt: f32) {
        let card = self.p.game.here();
        for _ in 0..2000 {
            self.finish_passage();
            if self.p.game.here() != card || self.p.panel != Panel::World || self.p.in_field() {
                return;
            }
            let w = &self.p.walker;
            if w.path.is_empty()
                && !w.stair
                && !w.shore
                && !w.site
                && w.plot.is_none()
                && w.door.is_none()
                && w.target.is_none()
            {
                return;
            }
            self.p.progress(dt, self.p.game.time).unwrap();
            walk_frame(
                &mut self.p,
                &Default::default(),
                &Default::default(),
                Vec2::ZERO,
                dt,
            );
            assert!(
                self.p
                    .data
                    .world
                    .get(self.p.game.here())
                    .unwrap()
                    .valid_spawn(self.p.walker.eye.to_array())
            );
            assert!(
                self.p.walker.at_safe_spawn(),
                "dynamic blocker at {:?}",
                self.p.walker.eye
            );
        }
        panic!(
            "walker stuck at {:?} next {:?}",
            self.p.walker.eye,
            self.p.walker.path.front()
        );
    }
    fn load(&mut self, g: Game) {
        self.p.walker = Walker::new(&self.p.data, &g);
        self.p.game = g;
        self.p.go(Panel::World);
        self.p.arrivals = 10.;
        self.p.pending = None;
    }
    fn read_to_choices(&mut self) {
        use crate::desktop::Line;
        for _ in 0..12 {
            if self.p.line == Line::Choices {
                return;
            }
            self.key("Enter");
        }
        panic!("Conversation did not advance past {:?}", self.p.line)
    }
    fn reply(&mut self, p: Person) {
        self.read_to_choices();
        let s = self.p.game.scene(&self.p.data, p);
        let answer = self.p.data.people[&p].scenes[s].trust;
        self.key(digit(answer));
        assert!(matches!(self.p.panel, Panel::Answer(..)));
    }
}
#[test]
fn native_input_path_from_empty_meadow() {
    use Panel::*;
    use Person::*;
    let mut b = Bench::new();
    for hz in [12, 20, 30, 60, 144] {
        b.load(Game::new(&b.p.data, 7, 100));
        b.key("E");
        assert!(b.p.walker.stair);
        b.walk(1. / hz as f32);
        assert_eq!(
            b.p.game.expedition.as_ref().unwrap().route,
            Route::FirstLight
        );
    }
    b.key("Space");
    let freeze = b.p.game.expedition.clone();
    b.p.progress(12., 100).unwrap();
    assert_eq!(b.p.game.expedition, freeze);
    b.key("Space");
    b.until_return();
    assert!(b.p.game.reading);
    b.key("E");
    b.key("E");
    assert!(b.p.walker.site);
    b.walk(1. / 60.);
    assert_eq!(b.p.panel, ConfirmBuild(Project::Home));
    let pt = b
        .paint(vec![])
        .iter()
        .find(|(_, _, a)| *a == Action::Do(Cmd::Build(Project::Home)))
        .unwrap()
        .0
        .center();
    b.click(pt.x, pt.y);
    assert!(b.p.game.built(Project::Home));
    assert!(b.p.game.rescue_due && b.p.actor_at(Nella).is_none() && b.p.actor_at(Venn).is_none());
    b.key("E");
    b.walk(1. / 30.);
    assert_eq!(b.p.panel, Tower);
    b.key("E");
    b.until_return();
    assert!(b.p.game.receipts[0].rescued);
    b.key("E");
    b.key("E");
    b.walk(1. / 30.);
    assert_eq!(b.p.panel, Talk(Nella));
    b.reply(Nella);
    b.key("E");
    b.reply(Nella);
    b.key("R");
    assert_eq!(b.p.panel, Crew);
    assert!(b.p.game.joined(Nella));
    b.key("Q");
    assert_eq!(b.p.panel, World);
    b.key("Tab");
    assert_eq!(b.p.panel, Board);
    b.key("3");
    b.key("2");
    b.key("E");
    b.walk(1. / 30.);
    assert_eq!(b.p.panel, Talk(Venn));
    b.reply(Venn);
    b.key("E");
    b.reply(Venn);
    assert!(b.paint(vec![]).iter().all(|(_, key, _)| key != "R"));
    assert!(b.p.game.can_recruit(&b.p.data, Venn).is_err());
    assert_eq!(town::next_face(&b.p.game), "venn");
    b.key("T");
    assert_eq!(b.p.panel, Tower);
    b.key("E");
    b.until_return();
    assert!(b.p.game.reading && b.p.game.proof_of_path);
    b.key("P");
    assert!(matches!(b.p.panel, Results(_, true)));
    b.key("E");
    b.key("E");
    b.key("Tab");
    b.key("E");
    b.walk(1. / 30.);
    assert_eq!(b.p.panel, Talk(Venn));
    b.key("R");
    b.key("3");
    b.key("F");
    assert_eq!(b.p.game.group, [Venn, Nella, Hero]);
    b.key("T");
    assert_eq!(b.p.panel, Tower);
    b.key("E");
    b.until_return();
    b.key("E");
    b.key("Tab");
    b.key("4");
    b.key("E");
    assert_eq!(b.p.panel, ConfirmBuild(Project::Glassworks));
    b.key("E");
    assert!(b.p.game.built(Project::Glassworks));
    b.key("Esc");
    b.key("2");
    b.key("2");
    b.key("E");
    assert_eq!(b.p.panel, Gear(Nella));
    b.key("E");
    assert_eq!(b.p.game.members[&Nella].kit[&Slot::Tool], "lens");
    b.p.game.validate(&b.p.data).unwrap();
}

#[test]
fn actual_doors_and_manual_walking() {
    let mut b = Bench::new();
    let mut w = Walk::start(&b.p.data, 7);
    w.full().unwrap();
    let home = w.stops["venn"].clone();
    for dt in [0.1, 1. / 30., 1. / 60.] {
        b.load(home.clone());
        for (door, shortcut) in [
            ("street", "2"),
            ("latch", "2"),
            ("balcony", "1"),
            ("arch", "1"),
        ] {
            let card = b.p.game.here();
            let dest = b.p.data.door(card, door).unwrap();
            b.key("M");
            b.key(shortcut);
            b.walk(dt);
            assert_eq!(b.p.game.here(), dest, "{door} at {dt}");
        }
        b.load(home.clone());
        b.key("M");
        b.key("3");
        b.walk(dt);
        assert_eq!(
            b.p.game.here(),
            b.p.data.door(b.p.data.home(), "lamps").unwrap()
        );
    }
    b.load(home);
    b.key("M");
    b.key("2");
    assert!(b.p.walker.door.is_some());
    let mut keys = ButtonInput::default();
    keys.press(KeyCode::KeyW);
    b.p.walker.yaw = 0.;
    for _ in 0..30 {
        walk_frame(&mut b.p, &Default::default(), &keys, Vec2::ZERO, 0.05);
    }
    assert!(b.p.walker.door.is_none() && b.p.walker.path.is_empty());
    // The new shore well interrupts the manual approach before collision.
    // Decline, then keep walking to test the original water boundary too.
    assert_eq!(b.p.panel, Panel::Pond);
    let stock = b.p.game.store.clone();
    b.key("Esc");
    assert_eq!(b.p.game.store, stock);
    assert_eq!(b.p.panel, Panel::World);
    b.p.walker.yaw = 0.;
    for _ in 0..30 {
        walk_frame(&mut b.p, &Default::default(), &keys, Vec2::ZERO, 0.05);
    }
    assert_eq!(b.p.panel, Panel::World);
    assert!(
        b.p.walker.eye.z > 3.2 && b.p.walker.eye.z < 3.8,
        "body should stop at pond"
    );
}

#[test]
fn screen_targets_survive_resizing() {
    use Panel::*;
    let mut b = Bench::new();
    let mut w = Walk::start(&b.p.data, 7);
    w.full().unwrap();
    w.alternate_return().unwrap();
    let states = w.stops;
    let cases = crate::proof::Shots::new(states.clone(), "all", PathBuf::new()).unwrap();
    println!(
        "{} views with both input layouts across 8 viewport sizes",
        cases.queue.len()
    );
    for size in [
        [640., 420.],
        [960., 540.],
        [1280., 800.],
        [1920., 1080.],
        [2560., 1020.],
        [2560., 1080.],
        [3440., 1440.],
        [3840., 1080.],
    ] {
        b.size = size;
        for (key, snapshot) in &cases.queue {
            b.load(snapshot.clone());
            crate::proof::select(&mut b.p, key);
            b.p.controls = Default::default();
            let buttons = b.paint(vec![]);
            b.p.controls.pad = true;
            b.p.controls.point_world = true;
            let pad_buttons = b.paint(vec![]);
            if matches!(key.as_str(), "threshold" | "unbroken") {
                assert!(pad_buttons.is_empty());
                assert!(b.p.passage.is_some());
                assert!(
                    buttons.is_empty() && b.p.pending.is_none(),
                    "Input leaked through portal: {key}"
                );
            } else {
                assert!(!buttons.is_empty() && !pad_buttons.is_empty(), "{key}");
            }
        }
        for panel in [
            Bestiary,
            Chronicles,
            Stores,
            Answer(Person::Venn, "Thank you".into()),
            Growth(states["venn"].children[0].id),
        ] {
            b.load(states["venn"].clone());
            b.p.go(panel);
            b.paint(vec![]);
        }
    }
}

#[test]
fn playtest03_receipt_views_and_xp_never_regrant_a_reward() {
    let mut b = Bench::new();
    b.p.go(Panel::Tower);
    b.key("E");
    b.until_return();
    let old = b.p.game.clone();
    let r = &old.receipts[0];
    assert_eq!(r.xp_each(), r.wins + 3);
    assert_eq!(r.levels.get(&Person::Hero), Some(&(0, 1)));
    for section in [true, false] {
        pad_click(&mut b, Action::Haul(section));
        assert_eq!(b.p.lost, section);
        let profile = Action::Go(Panel::Profile(Person::Hero));
        pad_click(&mut b, profile.clone());
        assert_eq!(b.p.panel, Panel::Profile(Person::Hero));
        tap_pad(&mut b, "Esc");
        assert_eq!(focused(&mut b), Some(profile.clone()));
        assert_eq!(b.p.lost, section);
        pad_click(&mut b, Action::Go(Panel::Results(r.id, true)));
        pad_click(&mut b, Action::Explain);
        assert_eq!(b.p.topic, 1);
        pad_click(&mut b, profile);
        tap_pad(&mut b, "Esc");
        assert_eq!(b.p.topic, 1);
        tap_pad(&mut b, "Esc");
        assert_eq!(b.p.game, old);
    }
}
#[test]
fn playtest03_log_and_exit_are_distinct_from_pause_and_held_release() {
    let mut b = Bench::new();
    b.p.go(Panel::Tower);
    b.key("E");
    let start = b.p.game.clone();
    tap_pad(&mut b, "Esc");
    assert_eq!(b.p.panel, Panel::Leave);
    b.p.progress(8., b.p.game.time).unwrap();
    assert_eq!(b.p.game, start);
    tap_pad(&mut b, "Esc");
    assert_eq!(b.p.panel, Panel::World);
    tap_pad(&mut b, "Start");
    assert!(b.p.game.paused);
    b.key("R");
    b.key("Esc");
    assert!(b.p.game.paused);
    tap_pad(&mut b, "Start");
    assert!(!b.p.game.paused);
    b.p.controls.pad = true;
    b.p.controls.confirm = true;
    b.p.controls.held = true;
    b.paint(vec![]);
    b.p.controls.confirm = false;
    b.until_return();
    let id = b.p.game.receipts[0].id;
    let log = Action::Go(Panel::Trace(id, true));
    let center = b
        .paint(vec![])
        .into_iter()
        .find(|v| v.2 == log)
        .unwrap()
        .0
        .center();
    b.p.controls.cursor = Some(center);
    b.p.controls.held = false;
    b.p.controls.release = true;
    b.paint(vec![]);
    b.p.controls.release = false;
    assert_eq!(b.p.pending, None);
    assert_eq!(focused(&mut b), Some(log.clone()));
    pad_click(&mut b, log.clone());
    assert_eq!(b.p.panel, Panel::Trace(id, true));
    assert!(b.p.game.reading);
    tap_pad(&mut b, "Esc");
    assert!(b.p.game.reading);
    assert_eq!(focused(&mut b), Some(log.clone()));
    tap_pad(&mut b, "Esc");
    assert_eq!(b.p.panel, Panel::Leave);
    assert!(b.p.game.reading);
    tap_pad(&mut b, "Esc");
    assert_eq!(b.p.panel, Panel::World);
    assert!(b.p.game.reading);
    assert_eq!(focused(&mut b), Some(log.clone()));
    b.key("L");
    assert_eq!(b.p.panel, Panel::Trace(id, true));
    b.key("Esc");
    // Bench feeds egui directly. Mirror controls::sample's physical mouse down.
    b.p.controls.mouse_mode();
    b.click(center.x, center.y);
    assert_eq!(b.p.panel, Panel::Trace(id, true));
    b.key("Esc");
    tap_pad(&mut b, "Esc");
    pad_click(&mut b, Action::Do(Cmd::Dismiss));
    assert!(!b.p.game.reading);
    let settled = b.p.game.clone();
    b.key("H");
    assert_eq!(b.p.panel, Panel::Trace(id, false));
    b.key("Esc");
    assert_eq!(b.p.panel, Panel::World);
    assert_eq!(b.p.game, settled);
}
#[test]
fn retreat_bag_inspection_preserves_the_decision_and_pending_rewards() {
    use Panel::*;
    let mut b = Bench::new();
    let mut walk = Walk::start(&b.p.data, 7);
    walk.full().unwrap();
    let stops = walk.stops;
    for tag in ["loot", "wax", "catch"] {
        b.load(stops[tag].clone());
        let original = b.p.game.clone();
        b.key("R");
        assert_eq!(b.p.panel, Leave);
        b.key("I");
        assert_eq!(b.p.panel, Stores);
        b.p.progress(12., b.p.game.time).unwrap();
        assert!(b.p.inspecting_bag());
        b.key("Esc");
        assert_eq!(b.p.panel, Leave);
        b.key("Esc");
        assert_eq!(b.p.panel, World);
        assert_eq!(b.p.game, original);
    }
    let mut g = Game::new(&b.p.data, 7, 100);
    g.apply(&b.p.data, Cmd::Delve(true)).unwrap();
    for _ in 0..60 * HZ {
        let t = g.expedition.as_ref().unwrap();
        if matches!(t.phase, Phase::Crossing { .. }) && t.wins == 1 {
            break;
        }
        g.advance(&b.p.data, 1).unwrap();
    }
    assert!(matches!(
        g.expedition.as_ref().unwrap().phase,
        Phase::Crossing { .. }
    ));
    g.apply(&b.p.data, Cmd::Pause).unwrap();
    let stock = g.expedition.as_ref().unwrap().pack.clone();
    b.load(g.clone());
    for width in [1280., 3440.] {
        b.size = [width, if width == 1280. { 720. } else { 1440. }];
        tap_pad(&mut b, "Esc");
        assert_eq!(b.p.panel, Leave);
        pad_click(&mut b, Action::Inventory);
        assert_eq!(b.p.panel, Stores);
        b.p.progress(10., b.p.game.time).unwrap();
        tap_pad(&mut b, "Esc");
        assert_eq!(b.p.panel, Leave);
        assert_eq!(b.p.game, g);
        tap_pad(&mut b, "Esc");
        assert_eq!(b.p.panel, World);
        assert_eq!(b.p.game, g);
    }
    tap_pad(&mut b, "Esc");
    pad_click(&mut b, Action::Do(Cmd::Retreat));
    assert_eq!(b.p.game.receipts.len(), 1);
    assert_eq!(b.p.game.receipts[0].kept, stock);
    assert!(b.p.game.again.is_none());
}

#[test]
fn playtest03_downed_bodies_rotate_without_scaling() {
    use bevy::prelude::{Transform, Vec3};
    let mut last = 1.;
    for tick in 0..=60 {
        let mut body = Transform::from_scale(Vec3::splat(1.1));
        crate::presentation::fallen_pose(&mut body, tick);
        assert_eq!(body.scale, Vec3::splat(1.1));
        let up = (body.rotation * Vec3::Y).y;
        assert!(up <= last);
        last = up;
    }
    assert!(last < 0.1);
}

#[test]
fn catch_then_choose_both_pairing_outcomes_from_the_ui() {
    use Panel::*;
    let mut b = Bench::new();
    let mut w = Walk::start(&b.p.data, 7);
    w.full().unwrap();
    let stops = w.stops;
    b.load(stops["catch"].clone());
    b.key("C");
    b.key("R");
    assert_eq!(b.p.panel, Leave);
    b.key("E");
    let receipt = b.p.game.receipts.front().unwrap();
    assert!(b.p.game.reading);
    assert_eq!(receipt.reason, Reason::Retreat);
    assert_eq!(receipt.kept, receipt.earned);
    assert!(receipt.catches.iter().all(|q| !q.lost && q.roll.is_none()));
    b.key("E");

    b.load(stops["case"].clone());
    b.p.go(Case);
    let original = b.p.game.clone();
    let targets = ["snail", "louse"].map(|kind| {
        original
            .captures
            .values()
            .enumerate()
            .find_map(|(i, c)| (c.fitted.is_none() && c.species == kind).then_some((i, c.id)))
            .unwrap()
    });
    b.key("Q");
    assert_eq!(b.p.panel, Keeper);
    for (i, id) in targets {
        while b.p.page < i / 6 {
            b.key("X");
        }
        while b.p.page > i / 6 {
            b.key("Z");
        }
        b.key(digit(i % 6));
        b.key("Q");
        assert!(b.p.marks.contains(&id));
    }
    b.key("E");
    let [(_, a), (_, d)] = targets;
    assert_eq!(b.p.panel, ConfirmBreed(a, d));
    b.key("Q");
    assert_eq!(b.p.panel, Keeper);
    assert_eq!(b.p.game, original);
    assert_eq!(b.p.marks, [a, d]);
    b.key("E");
    b.key("E");
    assert_eq!(b.p.panel, Book);
    let result = &b.p.game;
    assert_eq!(result.captures.len() + 1, original.captures.len());
    assert_eq!(result.book.len(), original.book.len() + 1);
    assert!(!result.captures.contains_key(&a) && !result.captures.contains_key(&d));
    let id = result.book.last().unwrap().offspring;
    assert_eq!(result.captures[&id].parents, Some((a, d)));
    assert!(
        original
            .captures
            .values()
            .filter(|s| s.fitted.is_some())
            .all(|s| result.captures.get(&s.id) == Some(s))
    );
    result.validate(&b.p.data).unwrap();
}

#[test]
fn from_iris_to_rowan_with_explicit_mastery_switches() {
    use Class::*;
    use Panel::*;
    let mut b = Bench::new();
    let mut w = Walk::start(&b.p.data, 7);
    w.full().unwrap();
    let stops = w.stops;
    b.load(stops["waiting"].clone());
    b.p.go(Family);
    let time = b.p.game.time;
    b.p.progress(0., time + 599).unwrap();
    assert!(b.p.game.children.is_empty());
    b.p.progress(0., time + 600).unwrap();
    assert_eq!(b.p.game.children[0].name, "Iris");
    b.key("E");
    assert!(matches!(b.p.panel, Arrival(_)));
    b.key("G");
    assert!(matches!(b.p.panel, Growth(_)));
    b.key("E");
    b.key("E");
    assert_eq!(b.p.panel, Classes);
    b.key("E");
    assert_eq!(b.p.game.practice.as_ref().unwrap().class, Bellweaver);
    b.p.progress(4.1, time + 605).unwrap();
    b.key("E");
    assert_eq!(b.p.game.proficiency[&Bellweaver], 2);
    b.p.progress(6.1, time + 611).unwrap();
    assert_eq!(b.p.panel, Classes);
    assert_eq!(b.p.game.hero, Warden);
    b.key("E");
    assert_eq!(b.p.game.hero, Bellweaver);
    assert_eq!(b.p.study_rows()[b.p.page * 5 + b.p.selected], Bellweaver);
    b.load(stops["venn"].clone());
    b.p.go(Talk(Person::Venn));
    b.key("E");
    b.key("U");
    assert_eq!(b.p.panel, ConfirmInvite(Person::Venn));
    b.key("Q");
    assert!(b.p.game.people[&Person::Venn].expecting.is_none());
    b.p.go(Talk(Person::Venn));
    b.key("E");
    b.key("U");
    b.key("E");
    assert_eq!(b.p.panel, Family);
    let time = b.p.game.time + WAIT;
    b.p.progress(0., time).unwrap();
    assert_eq!(b.p.game.children[1].name, "Rowan");
    b.key("E");
    b.key("E");
    assert_eq!(b.p.study_rows()[b.p.page * 5 + b.p.selected], Chimeguard);
    b.key("E");
    b.p.progress(10.2, time + 10).unwrap();
    assert_eq!(b.p.game.proficiency[&Chimeguard], 1);
    b.key("E");
    assert!(b.p.game.practice.is_none());
    assert_eq!(b.p.panel, Classes);
    assert_eq!(b.p.study_rows()[b.p.page * 5 + b.p.selected], Chimeguard);
    assert_eq!(b.p.game.hero, Bellweaver);
    b.key("E");
    assert_eq!(b.p.game.hero, Chimeguard);
    b.p.game.validate(&b.p.data).unwrap();
}

#[test]
fn f5_reload_commits_only_valid_content_and_preserves_progress() {
    let mut b = Bench::new();
    let mut w = Walk::start(&b.p.data, 7);
    w.opening().unwrap();
    let old = w.stops["party"].clone();
    b.load(old.clone());
    let scratch =
        b.p.content
            .parent()
            .unwrap()
            .join("target")
            .join(format!("reload-{}", std::process::id()));
    std::fs::create_dir_all(&scratch).unwrap();
    for f in std::fs::read_dir(&b.p.content).unwrap() {
        let path = f.unwrap().path();
        if path.extension().is_some_and(|v| v == "ron") {
            std::fs::copy(&path, scratch.join(path.file_name().unwrap())).unwrap();
        }
    }
    b.p.content = scratch;
    let file = b.p.content.join("residents.ron");
    let ron = std::fs::read_to_string(&file).unwrap();
    let line = b.p.data.people[&Person::Nella].scenes[0].line.clone();
    std::fs::write(&file, "(oops").unwrap();
    b.key("F5");
    assert_eq!(b.p.revision, 0);
    assert_eq!(b.p.data.people[&Person::Nella].scenes[0].line, line);
    assert_eq!(b.p.game, old);
    std::fs::write(file, ron.replace(&line, "The pond has frozen.")).unwrap();
    b.key("F5");
    assert_eq!(b.p.revision, 1);
    assert_eq!(
        b.p.data.people[&Person::Nella].scenes[0].line,
        "The pond has frozen."
    );
    assert_eq!(b.p.game, old);
}
#[test]
fn drill_into_a_defeat_without_repeating_settlement() {
    use Panel::*;
    let mut b = Bench::new();
    let mut w = Walk::start(&b.p.data, 7);
    w.full().unwrap();
    w.alternate_return().unwrap();
    let g = w.stops["risk"].clone();
    let r = &g.receipts[0];
    assert_eq!(r.reason, Reason::Defeat);
    assert!(r.catches.len() >= 2 && r.catches.iter().all(|a| a.roll.is_some()));
    assert!(r.log.iter().all(|m| exchange(m).0.contains(':')));
    assert!(r.log.iter().any(|m| m.contains(" damage to ")));
    println!(
        "Risk receipt {:?}",
        r.catches
            .iter()
            .map(|s| (s.specimen.id, s.roll, s.lost))
            .collect::<Vec<_>>()
    );
    b.load(g.clone());
    assert!(!b.p.lost);
    b.key("D");
    assert!(b.p.lost);
    b.key("X"); // second Lost page has the escaped specimens
    assert_eq!(b.p.page, 1);
    b.key("L");
    assert_eq!(b.p.panel, Trace(r.id, true));
    b.key("X");
    b.key("Z");
    b.key("Q");
    assert_eq!(b.p.panel, World);
    b.key("J");
    b.key("H");
    b.key("3");
    b.key("E");
    assert_eq!(b.p.panel, Trace(g.receipts[2].id, false));
    b.key("Esc");
    assert_eq!(b.p.panel, Chronicles);
    assert_eq!(b.p.selected, 2);
    assert_eq!(b.p.game, g);
}
#[test]
fn formation_and_a_fitted_tool_follow_the_selected_person() {
    use Panel::*;
    let mut b = Bench::new();
    let mut w = Walk::start(&b.p.data, 7);
    w.full().unwrap();
    b.load(w.stops["case"].clone());
    b.p.go(Crew);
    let who = Person::Nella;
    let i = b.p.roster().iter().position(|&p| p == who).unwrap();
    b.key(digit(i));
    b.key("F");
    assert_eq!(b.p.game.group[0], who);
    assert_eq!(b.p.selected, 0);
    b.key("B");
    assert!(!b.p.game.group.contains(&who));
    assert_eq!(b.p.roster()[b.p.page * 3 + b.p.selected], who);
    b.key("B");
    assert!(b.p.game.group.contains(&who));
    b.key("E");
    assert_eq!(b.p.panel, Gear(who));
    assert!(b.p.game.captures.values().any(|a| a.fitted == Some(who)));
    let specimen =
        b.p.game
            .captures
            .values()
            .find(|a| a.fitted == Some(who))
            .unwrap()
            .id;
    let pick = |b: &Bench| b.p.gear_rows(who)[b.p.page * 6 + b.p.selected].0.clone();
    assert_eq!(pick(&b), "lens");
    b.key("E");
    assert!(!b.p.game.members[&who].kit.contains_key(&Slot::Tool));
    assert_eq!(b.p.game.captures[&specimen].fitted, None);
    assert_eq!(pick(&b), "lens");
    b.key("E");
    assert_eq!(b.p.game.members[&who].kit[&Slot::Tool], "lens");
    assert_eq!(b.p.game.captures[&specimen].fitted, None);
    b.p.game.validate(&b.p.data).unwrap();
}

#[test]
fn climb_speed_counts_down_in_real_seconds_and_stays_on_the_stair() {
    use Panel::*;
    let mut b = Bench::new();
    let mut w = Walk::start(&b.p.data, 7);
    w.full().unwrap();
    let stops = w.stops;
    b.load(stops["party"].clone());
    b.p.go(Tower);
    b.key("V");
    b.key("V");
    b.key("B");
    assert_eq!(b.p.rate, 4);
    assert_eq!(b.p.climb_seconds(4 * HZ), 1);
    assert_eq!(b.p.climb_seconds(4 * HZ + 1), 2);
    assert!(b.p.repeat);
    b.key("E");
    // Only an open junction borrows time. A decision restores the full
    // stair speed from the same tick, including on a repeating climb.
    assert!(b.p.game.expedition.as_ref().unwrap().fork_left().is_some());
    b.key("2");
    b.p.progress(0.25, b.p.game.time).unwrap();
    assert_eq!(b.p.game.expedition.as_ref().unwrap().tick, HZ);
    b.key("R");
    assert_eq!(b.p.panel, Leave);
    b.key("E");
    assert!(!b.p.repeat && b.p.game.again.is_none());
    b.key("B");
    assert!(b.p.repeat && b.p.game.again.is_some());
    b.key("B");
    assert!(!b.p.repeat && b.p.game.again.is_none());
    b.key("B");
    b.key("E");
    assert!(!b.p.repeat && b.p.game.again.is_none());
    b.load(stops["study"].clone());
    let before = b.p.game.practice.as_ref().unwrap().next;
    b.p.progress(1., b.p.game.time + 1).unwrap();
    assert_eq!(b.p.game.practice.as_ref().unwrap().next, before - HZ);
    b.load(stops["nella"].clone());
    b.p.go(Talk(Person::Nella));
    b.key("A");
    let before = b.p.game.talk_in;
    b.p.progress(1., b.p.game.time + 1).unwrap();
    assert_eq!(b.p.game.talk_in, before - HZ);
}

#[test]
fn expedition_links_and_recipes_leave_only_owned_objects_in_the_equipment_grid() {
    use Panel::*;
    use Person::Hero;
    let mut b = Bench::new();
    let mut w = Walk::start(&b.p.data, 7);
    w.full().unwrap();
    let states = w.stops;
    b.load(states["party"].clone());
    b.p.go(Board);
    b.key("2");
    b.key("E");
    assert_eq!(b.p.panel, Gear(Hero));
    for item in ["blade", "pike"] {
        assert_eq!(b.p.game.amount(item), 0);
        assert!(!b.p.gear_rows(Hero).iter().any(|(v, _)| v.as_str() == item));
    }
    let gear = b.paint(vec![]);
    assert!(
        !gear
            .iter()
            .any(|(_, _, a)| matches!(a, Action::Go(Craft) | Action::OpenAt(Craft, _)))
    );
    b.key("M");
    b.key("2");
    assert_eq!(b.p.panel, Tower);
    assert_eq!(b.p.selected, 1);
    assert!(b.p.data.road.offers.iter().any(|key| key == "pike"));
    b.key("Esc");
    assert_eq!(b.p.panel, Gear(Hero));
    b.key("Q");
    assert_eq!(b.p.panel, Crew);
    b.key("Esc");
    assert_eq!(b.p.panel, Board);
    b.key("5");
    assert_eq!(b.p.panel, Craft);
    let i =
        b.p.work_recipes()
            .iter()
            .position(|&v| v == "blade")
            .unwrap();
    assert!(b.p.introduced("blade") && !b.p.ready("blade"));
    b.key(digit(i));
    let start = b.p.game.clone();
    b.key("E");
    assert_eq!(b.p.panel, Projects);
    assert_eq!(b.p.sites()[b.p.selected], Project::Stall);
    b.key("Esc");
    assert_eq!(b.p.panel, Craft);
    assert_eq!(b.p.work_recipes()[b.p.selected], "blade");
    b.key("Q");
    assert_eq!(b.p.panel, Board);
    assert_eq!(b.p.game, start);
    // This later building really can make it. The blueprint remains
    // separate from inventory until the purchase succeeds.
    b.load(states["venn"].clone());
    assert!(b.p.ready("blade"));
    b.p.go(Craft);
    let i =
        b.p.work_recipes()
            .iter()
            .position(|&v| v == "blade")
            .unwrap();
    b.key(digit(i));
    b.key("E");
    assert_eq!(b.p.game.amount("blade"), 1);
    assert_eq!(b.p.work_recipes()[b.p.selected], "blade");
    assert!(
        b.p.gear_rows(Hero)
            .iter()
            .any(|(v, _)| v.as_str() == "blade")
    );
}

#[test]
fn street_tracing_stays_live_while_unknown_actions_are_neither_focusable_nor_clickable() {
    use Panel::*;
    let mut b = Bench::new();
    let mut w = Walk::start(&b.p.data, 7);
    w.full().unwrap();
    let states = w.stops;
    b.load(states["lantern"].clone());
    b.p.go(Board);
    let tiles = b.paint(vec![]);
    assert!(
        !tiles
            .iter()
            .any(|(_, _, a)| matches!(a, Action::Go(Case | Keeper | Book)))
    );
    assert!(
        tiles
            .iter()
            .any(|(_, k, a)| k == "5" && *a == Action::Go(Craft))
    );
    b.key("5");
    let before = b.p.game.amount("wax");
    assert!(before > 0 && b.p.ready("tracing"));
    assert_eq!(b.p.work_recipes()[0], "tracing");
    let rows = b.paint(vec![]);
    assert!(
        rows.iter()
            .any(|(_, k, a)| k == "E" && *a == Action::Do(Cmd::Craft("tracing".into())))
    );
    for (i, &name) in b.p.work_recipes().iter().enumerate() {
        let shown = rows.iter().any(|(_, _, a)| *a == Action::Select(i));
        assert_eq!(shown, b.p.introduced(name), "{name}");
        if name != "tracing" {
            assert!(!shown);
        }
    }
    assert_eq!(b.p.game.amount("tracing"), 0);
    b.key("E");
    assert_eq!(b.p.game.amount("wax"), before - 1);
    assert_eq!(b.p.game.amount("tracing"), 1);
    assert_eq!(b.p.payments.last().unwrap().debits[0].key, "wax");
    b.key("Q");
    assert_eq!(b.p.panel, Board);
    let mut sample = states["manual"].clone();
    assert!(sample.reading);
    sample.apply(&b.p.data, Cmd::Dismiss).unwrap();
    b.load(sample);
    b.p.go(Board);
    b.key("6");
    assert_eq!(b.p.panel, Case);
    let options = b.paint(vec![]);
    assert!(
        !options
            .iter()
            .any(|(_, _, a)| matches!(a, Action::Go(Book | Keeper) | Action::Do(Cmd::Fit(..))))
    );
    b.key("E");
    assert_eq!(b.p.panel, Craft);
    assert_eq!(b.p.work_recipes()[b.p.selected], "rim");
    b.key("Esc");
    assert_eq!(b.p.panel, Case);
    b.load(states["case"].clone());
    b.p.go(Case);
    let id =
        b.p.game
            .captures
            .values()
            .find(|a| a.fitted.is_none())
            .unwrap()
            .id;
    let old =
        b.p.game
            .captures
            .values()
            .find(|a| a.fitted == Some(Person::Nella))
            .unwrap()
            .id;
    let idx = b.p.game.captures.keys().position(|k| *k == id).unwrap();
    pad_click(&mut b, Action::Select(idx));
    pad_click(&mut b, Action::Target(Person::Nella));
    pad_click(&mut b, Action::Do(Cmd::Fit(id, Some(Person::Nella))));
    assert_eq!(b.p.game.captures[&old].fitted, None);
    assert_eq!(b.p.game.captures[&id].fitted, Some(Person::Nella));
    pad_click(&mut b, Action::Do(Cmd::Fit(id, None)));
    assert_eq!(b.p.game.captures[&id].fitted, None);
    b.p.game.validate(&b.p.data).unwrap();
}

#[test]
fn people_uses_individual_status_and_restores_walk_targets() {
    use Panel::*;
    use Person::*;
    let mut b = Bench::new();
    let mut w = Walk::start(&b.p.data, 7);
    w.full().unwrap();
    let states = w.stops;
    b.load(states["left-behind"].clone());
    assert_eq!(people::status(&b.p, Nella), "In party");
    assert_eq!(people::status(&b.p, Venn), "Not recruited · Talk");
    let (_, body, _) = town::suggestion(&b.p);
    assert!(body.contains("third fight") && body.contains("floor 1"));
    b.p.go(Board);
    pad_click(&mut b, Action::Go(Companions));
    assert_eq!(b.p.selected, 0);
    tap_pad(&mut b, "RT");
    assert_eq!(b.p.selected, 1);
    assert!(
        !b.paint(vec![])
            .iter()
            .any(|(_, _, a)| matches!(a, Action::Do(Cmd::Recruit(_))))
    );
    tap_pad(&mut b, "Esc");
    assert_eq!(b.p.panel, Board);
    assert_eq!(focused(&mut b), Some(Action::Go(Companions)));
    pad_click(&mut b, Action::Go(Companions));
    pad_click(&mut b, Action::Select(1));
    pad_click(&mut b, Action::Approach(Venn));
    b.walk(1. / 30.);
    assert_eq!(b.p.panel, Talk(Venn));
    assert!(!b.p.game.joined(Venn));
    assert_eq!(b.p.line, crate::desktop::Line::Hurt);
    b.load(states["return-proof"].clone());
    assert_eq!(people::status(&b.p, Venn), "Ready to recruit");
    b.load(states["party"].clone());
    b.p.perform(Action::Do(Cmd::Seat(Nella))).unwrap();
    assert_eq!(people::status(&b.p, Nella), "In reserve");
}

#[test]
fn mouse_over_a_previous_coat_does_not_redirect_keyboard_e_on_a_new_wearer() {
    use Person::{Hero, Nella};
    let mut b = Bench::new();
    let mut w = Walk::start(&b.p.data, 7);
    w.full().unwrap();
    // After the hero's drag, leave the pointer where the new wearer's
    // coat will be. No PointerMoved event before inspecting Nella.
    let mut ready = w.stops["sun"].clone();
    ready
        .apply(&b.p.data, Cmd::Remove(Nella, Slot::Tool))
        .unwrap();
    b.load(ready);
    b.p.go(Panel::Gear(Hero));
    let (slot, _, _) = b
        .paint(vec![])
        .into_iter()
        .find(|(_, _, a)| *a == Action::GearSlot(Hero, Slot::Coat))
        .unwrap();
    let here = slot.center();
    b.paint(vec![Event::PointerMoved(pos2(
        here.x * 1.25,
        here.y * 1.25,
    ))]);
    b.p.go(Panel::Gear(Nella));
    let select = Action::Do(Cmd::Equip(Nella, "lens".into()));
    let targets = b.paint(vec![]);
    assert!(targets.iter().any(|(_, k, a)| k == "E" && a == &select));
    assert!(b.p.controls.parked_at.is_some());
    b.key("E");
    assert_eq!(b.p.game.members[&Nella].kit[&Slot::Tool], "lens");
    // A real click still works at the same location even without movement.
    b.click(here.x, here.y);
    assert_eq!(b.p.controls.parked_at, None);
    let rows = b.p.gear_rows(Nella);
    assert!(b.p.socket == Some(Slot::Coat) || rows[b.p.selected].1.slot == Some(Slot::Coat));
}

#[test]
fn controller_gear_glides_to_owned_stock_and_swaps_categories_and_wearers() {
    use Panel::*;
    use Person::*;
    let mut b = Bench::new();
    let mut w = Walk::start(&b.p.data, 7);
    w.full().unwrap();
    let states = w.stops;
    b.load(states["party"].clone());
    b.p.go(Crew);
    pad_click(&mut b, Action::Go(Gear(Hero)));
    let stock = focused(&mut b).unwrap();
    assert_eq!(stock, Action::Select(0));
    assert!(b.p.controls.glide.is_some());
    b.p.progress(0.22, b.p.game.time).unwrap();
    b.paint(vec![]);
    assert!(b.p.controls.glide.is_none());
    tap_pad(&mut b, "RT");
    assert!(b.p.filter.is_some());
    assert!(
        !b.paint(vec![])
            .iter()
            .any(|(_, _, a)| matches!(a, Action::Do(Cmd::Equip(..))))
    );
    tap_pad(&mut b, "LT");
    assert!(b.p.filter.is_none());
    let ids = b.p.gear_rows(Hero);
    let wrap = ids
        .iter()
        .position(|(k, _)| k.as_str() == "wrap")
        .expect("owned wrap");
    pad_click(&mut b, Action::Select(wrap));
    pad_click(&mut b, Action::SortBag);
    assert_eq!(b.p.gear_rows(Hero)[b.p.selected].0, "wrap");
    let count = b.p.game.amount("wrap");
    pad_click(&mut b, Action::Do(Cmd::Equip(Hero, "wrap".into())));
    assert_eq!(b.p.game.members[&Hero].kit[&Slot::Coat], "wrap");
    assert_eq!(b.p.game.amount("wrap"), count - 1);
    pad_click(&mut b, Action::GearSlot(Hero, Slot::Coat));
    pad_click(&mut b, Action::Do(Cmd::Remove(Hero, Slot::Coat)));
    assert_eq!(b.p.game.amount("wrap"), count);
    tap_pad(&mut b, "LB");
    assert_eq!(b.p.panel, Gear(Nella));
    tap_pad(&mut b, "RB");
    assert_eq!(b.p.panel, Gear(Hero));
    tap_pad(&mut b, "Esc");
    assert_eq!(b.p.panel, Crew);
    assert_eq!(focused(&mut b), Some(Action::Go(Gear(Hero))));
}

#[test]
fn world_strafing_is_distinct_from_auto_replies_and_each_visit_has_its_own_memory() {
    use Panel::*;
    use Person::{Nella, Venn};
    let mut b = Bench::new();
    let mut w = Walk::start(&b.p.data, 7);
    w.full().unwrap();
    let stops = w.stops;
    b.load(stops["nella"].clone());
    b.p.go(Talk(Nella));
    b.key("A");
    b.key("Q");
    assert_eq!(b.p.panel, World);
    assert!(b.p.game.auto_talk);
    let keys = b.paint(vec![]);
    assert!(
        keys.iter()
            .all(|(_, k, _)| !matches!(k.as_str(), "W" | "A" | "S" | "D"))
    );
    b.key("P");
    assert!(!b.p.game.auto_talk);
    b.load(stops["venn"].clone());
    let at = b.p.game.here();
    let old = b.p.game.people[&Nella].clone();
    let trust = b.p.game.people[&Venn].trust;
    b.p.go(Talk(Venn));
    for (key, choice) in [("F", Bond::Friends), ("D", Bond::Date)] {
        b.key("E");
        b.key(key);
        assert_eq!(b.p.panel, Visit(Venn, choice));
        assert_eq!(b.p.game.people[&Venn].ending, Some(choice));
        assert_eq!(b.p.game.people[&Venn].trust, trust);
        assert_eq!(b.p.game.people[&Nella], old);
        assert_eq!(b.p.game.here(), at);
        for i in 0..3 {
            assert_eq!(b.p.line, crate::desktop::Line::Outing(i));
            if i == 1 {
                let before = b.p.show_portrait;
                b.key("P");
                assert_ne!(b.p.show_portrait, before);
            }
            b.key("Enter");
            b.key("Enter");
        }
        assert!(matches!(b.p.panel, Answer(Venn, _)));
        b.key("E");
        b.read_to_choices();
        assert_eq!(b.p.panel, Talk(Venn));
    }
    b.p.game.validate(&b.p.data).unwrap();
}

#[test]
fn pond_targets_track_the_water_and_cancel_outside_at_four_aspects() {
    use Panel::*;
    let mut bench = Bench::new();
    let mut walk = Walk::start(&bench.p.data, 7);
    walk.opening().unwrap();
    // Only the first run is banked at this point, so there is one wish left.
    let outside = walk.stops["empty-house"].clone();
    for size in [[960., 540.], [1440., 900.], [2560., 1080.], [820., 680.]] {
        let b = &mut bench;
        b.size = size;
        b.load(outside.clone());
        b.key("P");
        b.walk(1. / 60.);
        assert_eq!(b.p.panel, Pond);
        let before = b.p.game.clone();
        let scale = (size[0] / 1024.).min(size[1] / 640.);
        let point = |x: f32, y: f32| {
            pos2(
                (x - 512.) * scale + size[0] * 0.5,
                (y - 320.) * scale + size[1] * 0.5,
            )
        };
        for (p, pressed) in [(point(322., 441.), true), (point(112., 147.), false)] {
            b.paint(vec![
                Event::PointerMoved(p),
                Event::PointerButton {
                    pos: p,
                    button: PointerButton::Primary,
                    pressed,
                    modifiers: Default::default(),
                },
            ]);
            assert!(b.p.pending.is_none());
        }
        assert_eq!(b.p.game, before);
        b.click(341., 349.);
        let g = &b.p.game;
        let r = g.pond.last.as_ref().unwrap();
        assert!(PondReturn::on_light(r.landing));
        assert_eq!(g.pond.throws, 1);
        let amount = r.brass;
        assert_eq!(g.amount("brass"), before.amount("brass"));
        assert!(g.pond.shore.as_ref().is_some_and(|v| v.accepted()));
        assert_eq!(g.amount("pebble"), 0);
        // During the animation, a second E cannot trigger a reward.
        let actions = b.paint(vec![]);
        assert!(!actions.iter().any(|(_, k, _)| k == "E"));
        b.key("Esc");
        assert_eq!(b.p.panel, World);
        b.key("E");
        assert_eq!(b.p.panel, Pond);
        assert_eq!(b.p.game.amount("brass"), before.amount("brass"));
        b.p.progress(3., b.p.game.time).unwrap();
        b.key("E");
        assert_eq!(b.p.game.amount("brass"), before.amount("brass") + amount);
        assert!(b.p.game.pond.shore.is_none());
        let actions = b.paint(vec![]);
        assert!(
            actions
                .iter()
                .any(|(_, key, cmd)| key == "E" && matches!(cmd, Action::Go(Tower)))
        );
        b.key("E");
        assert_eq!(b.p.panel, Tower);
        assert_eq!(b.p.game.pond.throws, 1);
    }
}

#[test]
fn pond_drag_only_spends_selected_junk_and_hides_coats_ore_and_materials() {
    let mut b = Bench::new();
    let mut w = Walk::start(&b.p.data, 7);
    w.full().unwrap();
    b.load(w.stops["venn"].clone());
    b.key("Tab");
    b.key("I");
    b.key("P");
    b.walk(1. / 60.);
    assert_eq!(b.p.panel, Panel::Pond);
    let all = b.p.game.junk(&b.p.data);
    assert!(all.contains_key("pebble"));
    for id in [
        "ore", "wrap", "wax", "herb", "lens", "rock", "wood", "glass", "brass",
    ] {
        assert!(!all.contains_key(id));
    }
    assert!(b.p.game.amount("wrap") > 0);
    b.key("X"); // add one
    assert_eq!(b.p.wish_items()["pebble"], 2);
    b.key("L"); // low arc
    let before = b.p.game.clone();
    for (x, y, pressed) in [(322., 441., true), (237., 362., false)] {
        let p = pos2(x * 1.25, y * 1.25);
        b.paint(vec![
            Event::PointerMoved(p),
            Event::PointerButton {
                pos: p,
                button: PointerButton::Primary,
                pressed,
                modifiers: Default::default(),
            },
        ]);
    }
    assert!(b.p.pending.is_some());
    b.p.progress(0., before.time).unwrap();
    let r = b.p.game.pond.last.as_ref().unwrap();
    assert_eq!(r.item, "pebble");
    assert_eq!((r.count, r.arc), (2, ThrowArc::Low));
    assert!(!PondReturn::on_light(r.landing));
    assert_eq!(b.p.game.amount("wrap"), before.amount("wrap"));
    assert_eq!(b.p.game.amount("pebble") + 2, before.amount("pebble"));
    b.p.progress(3., before.time + 3).unwrap();
    b.key("E"); // pick up the brass
    assert!(b.p.game.pond.shore.is_none());
    b.key("E"); // another
    b.key("E"); // timed release
    assert_eq!(b.p.game.pond.throws, 3);
    assert_eq!(b.p.game.pond.last.as_ref().unwrap().item, "pebble");
}

#[test]
fn fingertip_activates_every_rendered_control_and_never_a_replacement() {
    let mut b = Bench::new();
    let mut walk = Walk::start(&b.p.data, 7);
    walk.full().unwrap();
    walk.alternate_return().unwrap();
    let cases = crate::proof::Shots::new(walk.stops, "all", PathBuf::new()).unwrap();
    let mut count = 0;
    for size in [[1280., 720.], [3440., 1440.]] {
        b.size = size;
        for (key, snapshot) in &cases.queue {
            b.load(snapshot.clone());
            crate::proof::select(&mut b.p, key);
            b.p.controls = Default::default();
            b.p.controls.pad = true;
            b.p.controls.point_world = true;
            for (r, shortcut, expected) in b.paint(vec![]) {
                b.p.controls.cursor = Some(r.center());
                b.p.controls.confirm = true;
                b.p.controls.held = true;
                b.p.controls.release = false;
                b.paint(vec![]);
                let hold = shortcut == "H" && expected == Action::Do(Cmd::Pause);
                assert_eq!(
                    b.p.pending.take(),
                    hold.then_some(expected.clone()),
                    "press in {key}"
                );
                b.p.controls.confirm = false;
                b.p.controls.held = false;
                b.p.controls.release = true;
                b.paint(vec![]);
                assert_eq!(
                    b.p.pending.take(),
                    (!hold).then_some(expected),
                    "release at {r:?} in {key} / {size:?}"
                );
                count += 1;
            }
        }
    }
    println!("{count} virtual fingertip presses and releases");
    b.load(Game::new(&b.p.data, 7, 0));
    b.p.controls = Default::default();
    b.p.controls.pad = true;
    b.p.controls.point_world = true;
    let (r, _, _) = b.paint(vec![]).remove(0);
    b.p.controls.cursor = Some(r.center());
    b.p.controls.pressed_target = Some(Action::Do(Cmd::Snare));
    b.p.controls.release = true;
    b.paint(vec![]);
    assert_eq!(b.p.pending, None);
}

#[test]
fn formation_interpolates_both_moved_cards_and_preserves_the_third() {
    use crate::desktop::FormationShift;
    use Person::{Hero, Nella, Venn};
    let mut b = Bench::new();
    let mut w = Walk::start(&b.p.data, 7);
    w.full().unwrap();
    b.load(w.stops["party"].clone());
    b.p.go(Panel::Crew);
    let selected = |p: &Play| p.roster()[p.page * 3 + p.selected];
    assert_eq!(selected(&b.p), Hero);
    let hero = loadout::numbers(&b.p, selected(&b.p));
    pad_click(&mut b, Action::Ally(Nella));
    assert_eq!(b.p.panel, Panel::Crew);
    assert_eq!(selected(&b.p), Nella);
    assert_ne!(hero, loadout::numbers(&b.p, selected(&b.p)));
    let start = b.p.game.ranks();
    assert_eq!(&start[..4], &[Some(Venn), Some(Nella), Some(Hero), None]);
    pad_click(&mut b, Action::Do(Cmd::Place(Nella, 3)));
    assert_eq!(b.p.game.position(Nella), Some(3));
    assert_eq!(selected(&b.p), Nella);
    let sh = b.p.shift.unwrap();
    assert_eq!(sh.old, start);
    assert_eq!(sh.offset(Nella, 3, sh.began).to_array(), [1., -1.]);
    assert_eq!(sh.offset(Hero, 2, sh.began + 0.18).length(), 0.);
    assert_eq!(
        sh.offset(Nella, 3, sh.began + FormationShift::SECONDS)
            .length(),
        0.
    );
    b.p.progress(0.6, b.p.game.time).unwrap();
    b.key("G");
    b.key("1");
    let sh = b.p.shift.unwrap();
    assert_eq!(b.p.game.position(Nella), Some(0));
    assert_eq!(b.p.game.position(Venn), Some(3));
    assert_eq!(b.p.game.position(Hero), Some(2));
    assert_eq!(selected(&b.p), Nella);
    assert_eq!(sh.offset(Nella, 0, sh.began).to_array(), [0., 1.]);
    assert_eq!(sh.offset(Venn, 3, sh.began).to_array(), [0., -1.]);
    for i in 0..=16 {
        let t = sh.began + FormationShift::SECONDS * i as f32 / 16.;
        let a = sh.offset(Nella, 0, t);
        let b = sh.offset(Venn, 3, t);
        assert!((a + b).length() < 0.001);
        if i == 8 {
            assert!(a.x.abs() > 0.20 && b.x.abs() > 0.20);
        }
        assert_eq!(sh.offset(Hero, 2, t).length(), 0.);
    }
    assert!(b.p.panel_age >= 1.);
    assert!(
        b.paint(vec![])
            .iter()
            .any(|(_, k, a)| k == "T" && a == &Action::Go(Panel::Tower))
    );
    b.key("E");
    assert_eq!(b.p.panel, Panel::Gear(Nella));
}

#[test]
fn receipt_preserves_the_discovery_even_if_the_other_traveller_wasnt_heard_yet() {
    use crate::desktop::Line;
    use Person::Venn;
    let mut b = Bench::new();
    let mut walk = Walk::start(&b.p.data, 7);
    walk.opening().unwrap();
    let mut g = walk.stops["left-behind"].clone();
    let c = &b.p.data;
    g.apply(c, Cmd::Delve(false)).unwrap();
    g.advance(c, HZ * 600).unwrap();
    assert!(g.proof_of_path && g.reading && g.needs_to_listen(Venn));
    assert!(g.receipts[0].summary.contains("turn"));
    assert!(!g.receipts[0].summary.contains("Venn"));
    assert!(!g.path_story(true).contains("turn"));
    g.apply(c, Cmd::Dismiss).unwrap();
    b.load(g);
    assert_eq!(people::status(&b.p, Venn), "Not recruited · Talk");
    assert_eq!(town::suggestion(&b.p).0, "Someone is waiting");
    b.p.perform(Action::Do(Cmd::Focus(Venn))).unwrap();
    assert_eq!(b.p.line, Line::Hurt);
    let story = b.p.game.invitation_line(Venn).unwrap();
    assert!(story.contains("Nella") && !story.contains("turn"));
    assert!(!b.paint(vec![]).iter().any(|(_, k, _)| k == "R"));
    b.read_to_choices();
    assert_eq!(people::status(&b.p, Venn), "Ready to recruit");
    assert!(b.p.game.invitation_line(Venn).unwrap().contains("turn"));
    b.key("R");
    assert!(b.p.game.joined(Venn));
    assert!(b.p.game.receipts[0].summary.contains("turn"));
}

#[test]
fn listening_does_not_advance_the_dialogue_rng_or_recruitment() {
    use crate::desktop::Line;
    use Person::{Nella, Venn};
    let mut b = Bench::new();
    let mut w = Walk::start(&b.p.data, 7);
    w.full().unwrap();
    let start = w.stops["nella"].clone();
    let other = w.stops["left-behind"].clone();
    b.load(start);
    b.p.perform(Action::Do(Cmd::Focus(Nella))).unwrap();
    let initial = b.p.game.clone();
    for l in [Line::Welcome, Line::AskName, Line::Introduced, Line::Ask] {
        assert_eq!(b.p.line, l);
        let keys = b.paint(vec![]);
        assert!(
            keys.iter()
                .any(|(_, k, a)| k == "Enter" && *a == Action::Read)
        );
        assert!(!keys.iter().any(|(_, _, a)| matches!(a, Action::Reply(..))));
        b.key("Enter");
        assert_eq!(b.p.line, l);
        assert!(b.p.panel_age >= 8.);
        b.key("Enter");
    }
    assert_eq!(b.p.line, Line::Choices);
    assert!(b.p.game.people[&Nella].knows_name);
    assert_eq!(b.p.game.rng, initial.rng);
    assert_eq!(b.p.game.people[&Nella].trust, 0);
    b.key("S");
    assert_eq!(b.p.panel, Panel::Profile(Nella));
    for (i, key) in ["W", "K", "L"].into_iter().enumerate() {
        b.key(key);
        assert_eq!(b.p.topic, i);
    }
    b.key("Esc");
    assert_eq!(b.p.panel, Panel::Talk(Nella));
    assert_eq!(b.p.line, Line::Choices);
    let sc = b.p.game.scene(&b.p.data, Nella);
    b.key("1");
    assert_eq!(b.p.game.people[&Nella].trust, 0);
    assert_ne!(sc, b.p.game.scene(&b.p.data, Nella));
    b.key("E");
    assert_eq!(b.p.line, Line::Ask);
    b.reply(Nella);
    assert_eq!(b.p.gained, 1);
    assert!(b.p.warmth > 1.5);
    b.load(other);
    b.p.perform(Action::Do(Cmd::Focus(Venn))).unwrap();
    assert_eq!(b.p.line, Line::Hurt);
    let before = b.p.game.people[&Venn].clone();
    assert!(!b.p.game.invitation_line(Venn).unwrap().contains("map"));
    assert!(!b.p.game.path_story(false).contains("map"));
    assert!(b.paint(vec![]).iter().all(|(_, k, _)| k != "R" && k != "T"));
    b.key("Enter");
    b.key("Enter");
    assert_eq!(b.p.line, Line::Hear);
    assert_eq!(b.p.game.people[&Venn], before);
    b.key("Enter");
    b.key("Enter");
    assert_eq!(b.p.line, Line::Promise);
    assert!(b.p.game.invitation_line(Venn).unwrap().contains("map"));
    assert_eq!(b.p.game.people[&Venn].trust, before.trust);
    assert!(!b.p.game.proof_of_path);
    b.key("J");
    b.key("Esc");
    assert_eq!(b.p.line, Line::Promise);
    // Back restores the guide button, so immediate Enter would open the guide again.
    let choices = b.paint(vec![]);
    assert_eq!(choices[b.p.hotkey.unwrap()].1, "J");
    let next = choices
        .iter()
        .find(|(_, _, a)| *a == Action::AdvanceLine)
        .unwrap()
        .0
        .center();
    b.click(next.x, next.y);
    assert_eq!(b.p.line, Line::Ask);
    b.read_to_choices();
    assert_eq!(b.p.panel, Panel::Talk(Venn));
    let actions = b.paint(vec![]);
    assert!(
        actions.iter().any(|(_, k, _)| k == "T"),
        "{:?} {:?} {:?} {} {:?}",
        b.p.panel,
        b.p.line,
        b.p.game.people[&Venn],
        b.p.game.proof_of_path,
        actions
    );
}

#[test]
fn only_successful_costs_fly_and_they_settle_once() {
    use Person::Nella;
    let mut b = Bench::new();
    let mut w = Walk::start(&b.p.data, 7);
    w.full().unwrap();
    let mut trust = w.stops["trust"].clone();
    let home = w.stops["foundation"].clone();
    trust.store.insert("tin".into(), 1);
    let coins = trust.amount("brass");
    let starting_trust = trust.people[&Nella].trust;
    b.load(trust);
    b.p.go(Panel::Answer(Nella, b.p.game.last().unwrap().into()));
    b.key("B");
    let paid = &b.p.payments[0];
    assert_eq!(paid.recipient, Some(Nella));
    assert_eq!(paid.debits.len(), 1);
    let a = &paid.debits[0];
    assert_eq!((a.key.as_str(), a.amount, a.left), ("brass", 3, coins - 3));
    assert_eq!(b.p.game.people[&Nella].trust, starting_trust + 1);
    assert_eq!(b.p.gained, 1);
    let after = b.p.game.clone();
    assert!(b.p.perform(Action::Tip(Nella)).is_err());
    assert_eq!(b.p.game, after);
    assert_eq!(b.p.payments.len(), 1);
    b.key("Enter");
    assert_eq!(b.p.game, after);
    pad_click(&mut b, Action::Give(Nella));
    assert_eq!(b.p.gained, 2);
    let a = &b.p.payments[1].debits[0];
    assert_eq!((a.key.as_str(), a.amount, a.left), ("tin", 1, 0));
    assert!(b.p.perform(Action::Give(Nella)).is_err());
    let saved = b.p.game.clone();
    assert_eq!(saved.people[&Nella].trust, starting_trust + 3);
    assert_eq!(saved.amount("tin"), 0);
    b.p.progress(3., saved.time).unwrap();
    assert!(b.p.payments.is_empty());
    assert_eq!(b.p.game, saved);
    let text = ron::ser::to_string(&saved).unwrap();
    let copy: Game = ron::de::from_str(&text).unwrap();
    copy.validate(&b.p.data).unwrap();
    assert_eq!(saved, copy);
    b.load(home);
    b.key("E");
    b.walk(1. / 30.);
    assert_eq!(b.p.panel, Panel::ConfirmBuild(Project::Home));
    b.key("E");
    let d = &b.p.payments[0].debits;
    assert_eq!(d.len(), 2);
    assert!(d.iter().any(|v| v.key == "rock" && v.amount == 2));
    assert!(d.iter().any(|v| v.key == "wood" && v.amount == 3));
    assert!(b.p.perform(Action::Do(Cmd::Build(Project::Home))).is_err());
    assert_eq!(b.p.payments.len(), 1);
}

#[test]
fn plan_deferral_keeps_wood_and_stone_and_the_city_key_respects_modal_focus() {
    use Panel::*;
    let mut b = Bench::new();
    let mut w = Walk::start(&b.p.data, 7);
    w.opening().unwrap();
    b.load(w.stops["foundation"].clone());
    let starting = b.p.game.clone();
    b.key("E");
    assert!(b.p.walker.site);
    b.walk(1. / 60.);
    assert_eq!(b.p.panel, ConfirmBuild(Project::Home));
    b.key("Q");
    assert_eq!(b.p.game, starting);
    assert_eq!(b.p.panel, World);
    let targets = b.paint(vec![]);
    assert!(
        targets
            .iter()
            .any(|(_, key, a)| key == "T" && *a == Action::WalkStair)
    );
    b.key("E");
    b.key("E");
    assert!(b.p.game.built(Project::Home));
    assert_eq!(starting.amount("wood"), 3 + b.p.game.amount("wood"));
    assert_eq!(starting.amount("rock"), 2 + b.p.game.amount("rock"));
    assert!(b.p.arrivals < 0.12);
    let after = b.p.game.clone();
    assert!(b.p.perform(Action::Do(Cmd::Build(Project::Home))).is_err());
    assert_eq!(b.p.game, after);
    b.p.go(Panel::Gear(Person::Hero));
    tap_pad(&mut b, "Tab");
    assert_eq!(b.p.panel, Board);
    tap_pad(&mut b, "Esc");
    assert_eq!(b.p.panel, Gear(Person::Hero));
    b.p.go(ConfirmBuild(Project::Glassworks));
    b.p.controls.shortcut = Some("Tab");
    b.paint(vec![]);
    assert_eq!(b.p.pending, None);
    assert_eq!(b.p.game, after);
}

fn tap_pad(b: &mut Bench, key: &'static str) {
    b.p.controls.pad = true;
    b.p.controls.shortcut = Some(key);
    b.paint(vec![]);
    b.p.controls.shortcut = None;
    let v = b.p.pending.clone();
    assert!(v.is_some(), "No direct {key} on {:?}", b.p.panel);
    b.p.progress(0., b.p.game.time).unwrap();
    b.finish_passage();
    b.paint(vec![]);
}
fn pad_click(b: &mut Bench, target: Action) {
    b.p.controls.pad = true;
    let r = b
        .paint(vec![])
        .into_iter()
        .find(|(_, _, a)| *a == target)
        .unwrap_or_else(|| panic!("Missing {target:?} in {:?}", b.p.panel))
        .0;
    b.p.controls.cursor = Some(r.center());
    b.p.controls.confirm = true;
    b.p.controls.held = true;
    b.paint(vec![]);
    b.p.controls.confirm = false;
    b.p.controls.held = false;
    b.p.controls.release = true;
    b.paint(vec![]);
    b.p.controls.release = false;
    assert_eq!(b.p.pending, Some(target));
    b.p.progress(0., b.p.game.time).unwrap();
    b.finish_passage();
    b.paint(vec![]);
}
fn focused(b: &mut Bench) -> Option<Action> {
    let targets = b.paint(vec![]);
    if b.p.controls.pad {
        let p = b.p.controls.cursor?;
        targets
            .iter()
            .find(|(r, _, _)| r.contains(p))
            .map(|v| v.2.clone())
    } else {
        targets.get(b.p.hotkey?).map(|v| v.2.clone())
    }
}
#[test]
fn playtest03_map_supports_long_runs_on_pad_keys_and_pointer() {
    let mut b = Bench::new();
    b.p.go(Panel::Tower);
    let before = b.p.game.clone();
    b.paint(vec![]);
    b.key("M");
    b.key("Esc");
    assert_eq!(b.p.game, before, "Preview consumed a route");
    b.key("E");
    let f = &mut b.p.game.expedition.as_mut().unwrap().party[0];
    f.hp = 50_000_000;
    f.max_hp = f.hp;
    f.attack = 4_000_000;
    for _ in 0..450_000 {
        if b.p.game.expedition.as_ref().unwrap().wins >= 300 {
            break;
        }
        b.p.game.advance(&b.p.data, 1).unwrap();
    }
    b.key("R");
    b.key("E");
    b.key("M");
    let g = b.p.game.clone();
    assert_eq!(g.receipts[0].depth, 100);
    assert_eq!(g.receipts[0].trail.len(), 300);
    b.key("X");
    assert_eq!(b.p.page, 1);
    let r = b
        .paint(vec![])
        .into_iter()
        .find(|(_, k, _)| k == "F")
        .unwrap()
        .0;
    b.click(r.center().x, r.center().y);
    assert_eq!(b.p.page, 99);
    tap_pad(&mut b, "LT");
    assert_eq!(b.p.page, 98);
    tap_pad(&mut b, "RT");
    assert_eq!(b.p.page, 99);
    // Pages are now adjacent numbered stops with endpoint links.
    pad_click(&mut b, Action::Offset(98));
    assert_eq!(b.p.page, 98);
    for i in 0..5 {
        pad_click(&mut b, Action::Highlight(i));
        assert_eq!(b.p.topic, 10 + i);
        pad_click(&mut b, Action::Highlight(i));
        assert_eq!(b.p.topic, 2);
        assert_eq!(b.p.page, 98);
    }
    pad_click(&mut b, Action::Offset(0));
    assert_eq!(b.p.page, 0);
    tap_pad(&mut b, "Esc");
    assert_eq!(b.p.game, g);
}
#[test]
fn controls_reach_all_three_directions_and_route_map_remembers() {
    for (i, way) in Turn::ALL.iter().enumerate() {
        let mut b = Bench::new();
        b.p.go(Panel::Tower);
        let before = b.p.game.clone();
        b.key("M");
        assert_eq!(b.p.panel, Panel::Survey(Route::FirstLight, None));
        b.key("Esc");
        assert_eq!(b.p.panel, Panel::Tower);
        assert_eq!(
            focused(&mut b),
            Some(Action::Go(Panel::Survey(Route::FirstLight, None)))
        );
        assert_eq!(b.p.game, before);
        b.key("E");
        let opts = b.paint(vec![]);
        let btn = |v| {
            opts.iter()
                .find(|(_, _, a)| *a == Action::Do(Cmd::Steer(v)))
                .unwrap()
        };
        assert!(btn(Turn::Left).0.center().x < btn(Turn::Straight).0.center().x);
        assert!(btn(Turn::Straight).0.center().x < btn(Turn::Right).0.center().x);
        let (r, key, a) = btn(*way);
        match i {
            0 => b.click(r.center().x, r.center().y),
            1 => b.key(key),
            _ => pad_click(&mut b, a.clone()),
        }
        let leg = &b.p.game.expedition.as_ref().unwrap().trail[0];
        assert!(leg.chosen && leg.committed);
        assert_eq!(leg.turn, *way);
        let saved = leg.clone();
        b.p.perform(Action::Do(Cmd::Retreat)).unwrap();
        assert_eq!(b.p.curtain, Some(0.));
        assert!(b.paint(vec![]).is_empty());
        b.finish_passage();
        b.key("M");
        let id = b.p.game.receipts[0].id;
        assert_eq!(b.p.panel, Panel::Survey(Route::FirstLight, Some(id)));
        assert_eq!(b.p.game.receipts[0].trail[0], saved);
        b.key("Esc");
        assert!(b.p.game.reading);
        b.key("E");
        b.p.go(Panel::Tower);
        let before = b.p.game.clone();
        b.key("L");
        assert_eq!(b.p.panel, Panel::Survey(Route::FirstLight, Some(id)));
        b.key("Esc");
        assert_eq!(b.p.game, before);
        assert_eq!(b.p.panel, Panel::Tower);
    }
}
#[test]
fn controller_trigger_peers_and_nested_back_keep_the_callers_control() {
    use Panel::*;
    let mut b = Bench::new();
    let mut w = Walk::start(&b.p.data, 7);
    w.full().unwrap();
    w.alternate_return().unwrap();
    b.load(w.stops["risk"].clone());
    let initial = b.p.game.clone();
    let id = b.p.game.receipts[0].id;
    b.p.controls.pad = true;
    b.paint(vec![]);
    assert!(!b.p.lost);
    tap_pad(&mut b, "RT");
    assert!(b.p.lost);
    pad_click(&mut b, Action::Flip(1));
    let results = Action::Go(Results(id, true));
    pad_click(&mut b, results.clone());
    let at = b.p.controls.cursor.unwrap();
    assert!(
        b.paint(vec![])
            .iter()
            .any(|(rect, key, a)| rect.contains(at) && key == "E" && *a == Action::Back),
        "Opening performance should focus Close, even with inspectable members"
    );
    let log = Action::Go(Trace(id, true));
    pad_click(&mut b, log.clone());
    tap_pad(&mut b, "Esc");
    assert_eq!(b.p.panel, Results(id, true));
    assert_eq!(focused(&mut b), Some(log));
    tap_pad(&mut b, "Esc");
    assert!(b.p.panel == World && b.p.game.reading);
    assert_eq!(b.p.page, 1);
    assert!(b.p.lost);
    assert_eq!(focused(&mut b), Some(results));
    tap_pad(&mut b, "J");
    for (key, pane) in [
        ("RT", Chart),
        ("RT", Bestiary),
        ("RT", Chronicles),
        ("RT", Journal),
        ("LT", Chronicles),
    ] {
        tap_pad(&mut b, key);
        assert_eq!(b.p.panel, pane);
    }
    tap_pad(&mut b, "Esc");
    assert_eq!(b.p.panel, World);
    assert_eq!(b.p.page, 1);
    assert_eq!(focused(&mut b), Some(Action::Go(Journal)));
    assert!(b.p.lost);
    tap_pad(&mut b, "LT");
    assert!(!b.p.lost);
    assert_eq!(b.p.page, 0);
    assert_eq!(b.p.game, initial);
    b.p.go(ConfirmBuild(Project::Home));
    for key in ["Start", "RT", "LT", "Tab", "West", "J"] {
        b.p.controls.shortcut = Some(key);
        b.paint(vec![]);
        assert_eq!(b.p.pending, None, "{key} escaped modal");
    }
    tap_pad(&mut b, "Esc");
    assert_eq!(b.p.panel, World);
}

#[test]
fn a_held_report_survives_the_guide_and_resumes_over_the_same_floor() {
    let mut b = Bench::new();
    b.p.perform(Action::Do(Cmd::Delve(false))).unwrap();
    assert!(b.p.game.expedition.is_none());
    for _ in 0..5 {
        b.p.progress(0.09, 100).unwrap();
    }
    assert!(b.p.game.expedition.is_none());
    b.p.progress(0.095, 100).unwrap();
    assert_eq!(b.p.passage.as_ref().unwrap().coverage(), 1.);
    assert_eq!(b.p.game.trips, 1);
    b.finish_passage();
    loop {
        b.p.progress(0.1, 100).unwrap();
        if matches!(b.p.game.expedition.as_ref().unwrap().phase, Phase::Crossing { remaining } if remaining < HZ*3)
        {
            break;
        }
    }
    b.key("Space");
    let held = b.p.game.expedition.clone();
    b.key("J");
    b.key("M");
    b.key("B");
    b.key("F1");
    b.p.progress(8., 100).unwrap();
    b.key("Esc");
    assert_eq!(b.p.panel, Panel::Bestiary);
    b.key("Esc");
    assert_eq!(b.p.panel, Panel::World);
    assert!(b.p.game.paused);
    assert_eq!(b.p.game.expedition, held);
    b.key("Space");
    // Fully displayed counts must not wind backwards on an early resume.
    let read = held.as_ref().unwrap();
    assert_eq!(b.p.read_report, Some((read.id, read.wins)));
    b.key("E");
    b.p.progress(0.12, 100).unwrap();
    assert!(b.p.passage.is_none());
    assert_eq!(b.p.game.expedition, held);
    b.p.progress(0.12, 100).unwrap();
    let t = b.p.game.expedition.as_ref().unwrap();
    assert_eq!(t.wins, 1);
    assert_eq!(t.step, 1);
    assert_eq!(t.tick, held.unwrap().tick);
    assert!(matches!(t.phase, Phase::Trail { .. }));
    assert!(b.p.passage.is_none());
    assert_eq!(b.p.game.trips, 1);
    assert!(!b.p.game.reading);
}

#[test]
fn no_reward_is_claimed_by_input_that_started_during_the_fall() {
    let mut b = Bench::new();
    let mut w = Walk::start(&b.p.data, 7);
    w.full().unwrap();
    let loot = w.stops["loot"].clone();
    b.load(loot.clone());
    crate::proof::select(&mut b.p, "loot");
    let (r, _, _) = b
        .paint(vec![])
        .into_iter()
        .find(|(_, _, a)| *a == Action::Do(Cmd::Choose(1)))
        .unwrap();
    let pt = r.center();
    let screen = pos2(pt.x * 1.25, pt.y * 1.25);
    let mouse = |pressed| {
        vec![
            Event::PointerMoved(screen),
            Event::PointerButton {
                pos: screen,
                button: PointerButton::Primary,
                pressed,
                modifiers: Default::default(),
            },
        ]
    };
    b.load(loot.clone());
    let buttons = b.paint(mouse(true));
    assert!(buttons.iter().any(|(_, _, a)| *a == Action::Do(Cmd::Pause)));
    assert!(
        !buttons
            .iter()
            .any(|(_, _, a)| matches!(a, Action::Do(Cmd::Choose(_))))
    );
    b.p.progress(0.8, 100).unwrap();
    b.paint(mouse(false));
    assert_eq!(b.p.pending, None);
    b.p.progress(5., 100).unwrap();
    assert!(
        b.paint(vec![])
            .iter()
            .any(|(_, _, a)| *a == Action::Do(Cmd::Choose(1)))
    );
    b.click(pt.x, pt.y);
    assert_eq!(
        b.p.game.expedition.as_ref().unwrap().choice.as_deref(),
        Some("pike")
    );
    b.load(loot);
    b.p.controls.pad = true;
    b.p.controls.cursor = Some(pt);
    b.p.controls.confirm = true;
    b.paint(vec![]);
    b.p.progress(0.8, 100).unwrap();
    b.p.controls.confirm = false;
    b.p.controls.release = true;
    b.paint(vec![]);
    assert_eq!(b.p.pending, None);
}

#[test]
fn junction_gives_four_and_a_half_seconds_at_every_rate_and_fresh_direct_input() {
    for rate in [1, 2, 4] {
        for (i, way) in Turn::ALL.into_iter().enumerate() {
            let mut b = Bench::new();
            b.p.go(Panel::Tower);
            b.p.rate = rate;
            b.key("E");
            for _ in 0..40 {
                b.p.progress(0.1, b.p.game.time).unwrap();
            }
            let t = b.p.game.expedition.as_ref().unwrap();
            assert!(t.fork_left().is_some());
            let tick = t.tick;
            b.key("Space");
            b.p.progress(4., b.p.game.time).unwrap();
            assert_eq!(tick, b.p.game.expedition.as_ref().unwrap().tick);
            b.key("Space");
            if rate == 1 {
                b.key(["ArrowLeft", "ArrowUp", "ArrowRight"][i]);
            } else if rate == 2 {
                b.p.controls.pad = true;
                b.p.controls.fork = Some(way);
                b.paint(vec![]);
                b.p.controls.fork = None;
                assert_eq!(b.p.pending, Some(Action::Do(Cmd::Steer(way))));
                b.p.progress(0., b.p.game.time).unwrap();
            } else {
                for _ in 0..6 {
                    b.p.progress(0.1, b.p.game.time).unwrap();
                }
            }
            let t = b.p.game.expedition.as_ref().unwrap();
            assert!(t.fork_left().is_none());
            let node = t.trail.last().unwrap();
            assert!(node.committed);
            assert_eq!(node.chosen, rate != 4);
            if node.chosen {
                assert_eq!(node.turn, way);
            }
            assert_eq!(b.p.field_rate(), f64::from(rate));
        }
    }
}

#[test]
fn compact_fork_stays_readable_and_actionable_on_pause_and_reload() {
    for (i, way) in Turn::ALL.into_iter().enumerate() {
        let mut b = Bench::new();
        b.size = [1280., 720.];
        b.p.go(Panel::Tower);
        b.key("E");
        b.p.progress(0.2, b.p.game.time).unwrap();
        b.key("Space");
        let before = b.p.game.expedition.clone().unwrap();
        assert!(b.p.game.paused && before.path().is_none() && before.fork_left().is_some());
        for _ in 0..60 {
            b.p.progress(0.1, b.p.game.time).unwrap();
        }
        let data = ron::ser::to_string(&b.p.game).unwrap();
        b.load(ron::de::from_str(&data).unwrap());
        b.p.game.validate(&b.p.data).unwrap();
        assert_eq!(b.p.game.expedition.as_ref(), Some(&before));
        let opts = b.paint(vec![]);
        for cmd in Turn::ALL
            .map(|v| Action::Do(Cmd::Steer(v)))
            .into_iter()
            .chain([Action::Go(Panel::Chart), Action::Go(Panel::Help)])
        {
            assert!(
                opts.iter().any(|(_, _, a)| a == &cmd),
                "Missing {cmd:?} while paused"
            );
        }
        let action = Action::Do(Cmd::Steer(way));
        match i {
            0 => {
                let r = opts.iter().find(|(_, _, a)| *a == action).unwrap().0;
                b.click(r.center().x, r.center().y);
            }
            1 => b.key("ArrowUp"),
            _ => pad_click(&mut b, action),
        }
        let t = b.p.game.expedition.as_ref().unwrap();
        let node = t.trail.last().unwrap();
        assert!(!b.p.game.paused && t.fork_left().is_none());
        assert!(node.chosen && node.committed && node.turn == way);
        let committed = b.p.game.clone();
        assert!(b.p.game.apply(&b.p.data, Cmd::Steer(way)).is_err());
        assert_eq!(committed, b.p.game);
    }
}

#[test]
fn optional_harvest_beat_uses_keyboard_pointer_or_direct_trigger() {
    for style in 0..3 {
        let mut b = Bench::new();
        b.p.go(Panel::Tower);
        b.key("E");
        b.key("ArrowLeft");
        for _ in 0..860 {
            if b.p.game.expedition.as_ref().unwrap().harvest_window() {
                break;
            }
            b.p.game.advance(&b.p.data, 1).unwrap();
        }
        let goal = Action::Do(Cmd::Gather);
        let ctr = b
            .paint(vec![])
            .iter()
            .find(|(_, _, a)| *a == goal)
            .unwrap()
            .0
            .center();
        match style {
            0 => b.key("E"),
            1 => b.click(ctr.x, ctr.y),
            _ => {
                b.p.controls.pad = true;
                b.p.controls.shortcut = Some("LT");
                b.paint(vec![]);
                b.p.controls.shortcut = None;
                assert_eq!(b.p.pending, Some(goal.clone()));
                b.p.progress(0., b.p.game.time).unwrap();
            }
        }
        assert!(b.p.game.expedition.as_ref().unwrap().trail[0].timed_pick);
        assert!(!b.paint(vec![]).iter().any(|(_, _, a)| *a == goal));
    }
}

#[test]
fn a_ready_site_triggers_on_entry_cancel_keeps_supplies_build_resets_to_safe_ground() {
    use crate::presentation::land;
    let mut b = Bench::new();
    let mut walk = Walk::start(&b.p.data, 7);
    walk.opening().unwrap();
    let site = walk.stops["foundation"].clone();
    b.load(site.clone());
    assert_eq!(b.p.nearby().unwrap().1, Action::WalkSite);
    let actions = b.paint(vec![]);
    assert!(
        !actions
            .iter()
            .any(|(_, _, a)| *a == Action::Go(Panel::ConfirmBuild(Project::Home)))
    );
    b.p.walker.face(land::SITE + Vec3::Y * 1.72);
    let mut keys = ButtonInput::default();
    keys.press(KeyCode::KeyW);
    for _ in 0..95 {
        if b.p.panel != Panel::World {
            break;
        }
        walk_frame(&mut b.p, &Default::default(), &keys, Vec2::ZERO, 1. / 60.);
    }
    assert_eq!(b.p.panel, Panel::ConfirmBuild(Project::Home));
    let a = b.paint(vec![]);
    assert!(
        a.iter()
            .all(|(r, _, _)| r.center().y < 95. || r.center().y > 500.),
        "material rows should be inert"
    );
    b.key("Q");
    assert_eq!(b.p.game, site);
    walk_frame(
        &mut b.p,
        &Default::default(),
        &Default::default(),
        Vec2::ZERO,
        0.01,
    );
    assert_eq!(b.p.panel, Panel::World);
    b.key("E");
    b.key("E");
    assert!(b.p.game.built(Project::Home));
    assert!(!b.p.inside());
    let d = (b.p.walker.eye - land::HOUSE).with_y(0.).length();
    assert!(d > 4.);
    assert!(b.p.walker.at_safe_spawn());
    eprintln!(
        "After building: {:?}, exterior distance {d:.1} m",
        b.p.walker.eye
    );
}

#[test]
fn playtest03_comparison_selects_either_side_without_equipping_or_recruiting() {
    use Panel::*;
    use Person::*;
    let mut b = Bench::new();
    let mut w = Walk::start(&b.p.data, 7);
    w.opening().unwrap();
    let party = w.stops["party"].clone();
    let mut home = w.stops["lantern"].clone();
    home.apply(&b.p.data, Cmd::Focus(Nella)).unwrap();
    b.load(home.clone());
    b.p.go(Talk(Nella));
    b.key("S");
    assert_eq!(b.p.panel, Profile(Nella));
    b.key("X");
    assert_eq!(b.p.panel, Compare(Nella, Hero));
    pad_click(&mut b, Action::CompareSide(false, Venn));
    assert_eq!(b.p.panel, Compare(Nella, Venn));
    pad_click(&mut b, Action::CompareSide(true, Venn));
    assert_eq!(b.p.panel, Compare(Venn, Nella));
    tap_pad(&mut b, "RB");
    assert_eq!(b.p.panel, Compare(Kiva, Nella));
    tap_pad(&mut b, "RB");
    assert_eq!(b.p.panel, Compare(Hero, Nella));
    tap_pad(&mut b, "RT");
    assert_eq!(b.p.panel, Compare(Hero, Venn));
    tap_pad(&mut b, "Esc");
    assert_eq!(b.p.panel, Profile(Nella));
    tap_pad(&mut b, "Esc");
    assert_eq!(b.p.panel, Talk(Nella));
    assert_eq!(b.p.game, home);
    b.load(party);
    b.p.go(Crew);
    let before = b.p.game.clone();
    b.key("X");
    for &a in &b.p.roster() {
        for &z in &b.p.roster() {
            if a == z {
                continue;
            }
            pad_click(&mut b, Action::CompareSide(true, a));
            pad_click(&mut b, Action::CompareSide(false, z));
            assert_eq!(b.p.panel, Compare(a, z));
            assert_eq!(b.p.game, before);
        }
    }
    tap_pad(&mut b, "Esc");
    assert_eq!(b.p.panel, Crew);
}

#[test]
fn playtest03_purse_from_dialogue_trail_and_report_is_reversible() {
    use Panel::*;
    let mut b = Bench::new();
    let mut w = Walk::start(&b.p.data, 7);
    w.opening().unwrap();
    let meadow = w.stops["meadow"].clone();
    let mut home = w.stops["lantern"].clone();
    home.apply(&b.p.data, Cmd::Focus(Person::Nella)).unwrap();
    b.load(home);
    b.p.go(Talk(Person::Nella));
    let line = b.p.line;
    let purse = b
        .paint(vec![])
        .into_iter()
        .find(|(_, key, act)| key == "I" && *act == Action::Inventory)
        .unwrap()
        .0
        .center();
    b.click(purse.x, purse.y);
    assert_eq!(b.p.panel, Stores);
    assert!(b.p.inspecting_bag());
    assert!(
        !b.paint(vec![]).iter().any(|(_, _, act)| matches!(
            act,
            Action::WalkPond | Action::Do(_) | Action::OpenAt(..)
        ))
    );
    b.key("I");
    assert_eq!(b.p.panel, Talk(Person::Nella));
    assert_eq!(b.p.line, line);
    b.load(meadow);
    b.p.intro = 10.;
    b.key("I");
    assert_eq!(b.p.panel, Stores);
    b.key("E");
    assert_eq!(b.p.panel, World);
    b.p.game.apply(&b.p.data, Cmd::Delve(false)).unwrap();
    while b.p.game.expedition.as_ref().unwrap().pack.is_empty() {
        b.p.game.advance(&b.p.data, 1).unwrap();
    }
    let snapshot = b.p.game.clone();
    pad_click(&mut b, Action::Inventory);
    assert_eq!(b.p.panel, Stores);
    b.p.progress(12., b.p.game.time).unwrap();
    assert_eq!(b.p.game.expedition, snapshot.expedition);
    assert_eq!(b.p.game.store, snapshot.store);
    tap_pad(&mut b, "Esc");
    assert_eq!(b.p.panel, World);
    b.until_return();
    let post = b.p.game.clone();
    pad_click(&mut b, Action::Inventory);
    assert_eq!(b.p.panel, Stores);
    assert!(b.p.inspecting_bag());
    pad_click(&mut b, Action::Inventory);
    assert_eq!(b.p.panel, World);
    assert!(b.p.game.reading);
    assert_eq!(post, b.p.game);
}

#[test]
fn playtest03_select_destination_and_drag_each_finger_independently() {
    use Person::*;
    let mut b = Bench::new();
    let mut w = Walk::start(&b.p.data, 7);
    w.opening().unwrap();
    let g = first_light::scenario::outfitted(&b.p.data, w.stops["party"].clone()).unwrap();
    b.load(g);
    b.p.go(Panel::Gear(Hero));
    let idx =
        b.p.gear_rows(Hero)
            .iter()
            .position(|(id, _)| id.as_str() == "brook")
            .unwrap();
    pad_click(&mut b, Action::Select(idx));
    // The real stick traverses other tiles on the way to either hand.
    // Focus previews must never remove the selected ring's destinations.
    let controls = b.paint(vec![]);
    for (target, _, action) in controls {
        if !matches!(action, Action::Select(_) | Action::GearSlot(..)) {
            continue;
        }
        b.p.controls.cursor = Some(target.center());
        let actions = b.paint(vec![]);
        for side in [Slot::Ring, Slot::Band] {
            assert!(
                actions.iter().any(|v| v.2 == Action::RingHand(side)),
                "{side:?} disappeared while crossing {action:?}"
            );
        }
    }
    pad_click(&mut b, Action::RingHand(Slot::Band));
    pad_click(
        &mut b,
        Action::Do(Cmd::EquipAt(Hero, "brook".into(), Slot::Band)),
    );
    assert_eq!(b.p.socket, Some(Slot::Band));
    assert_eq!(b.p.game.members[&Hero].kit[&Slot::Band], "brook");
    assert_eq!(b.p.game.members[&Hero].kit[&Slot::Ring], "basalt");
    b.p.controls = Default::default();
    let drag = |b: &mut Bench, slot: Slot| {
        let idx =
            b.p.gear_rows(Hero)
                .iter()
                .position(|(id, _)| id.as_str() == "brook")
                .unwrap();
        for (action, pressed) in [
            (Action::Select(idx), true),
            (Action::GearSlot(Hero, slot), false),
        ] {
            let at = b
                .paint(vec![])
                .into_iter()
                .find(|(_, _, v)| *v == action)
                .unwrap()
                .0
                .center();
            let pos = pos2(at.x * 1.25, at.y * 1.25);
            b.paint(vec![
                Event::PointerMoved(pos),
                Event::PointerButton {
                    pos,
                    button: PointerButton::Primary,
                    pressed,
                    modifiers: Default::default(),
                },
            ]);
        }
        b.p.progress(0., b.p.game.time).unwrap();
    };
    let before = b.p.game.clone();
    drag(&mut b, Slot::Boots);
    assert_eq!(before, b.p.game);
    drag(&mut b, Slot::Ring);
    assert_eq!(b.p.socket, Some(Slot::Ring));
    assert_eq!(b.p.game.amount("brook"), 0);
    b.key("R");
    b.key("E");
    assert_eq!(b.p.game.amount("brook"), 1);
    assert_eq!(b.p.game.members[&Hero].kit[&Slot::Ring], "brook");
    assert!(!b.p.game.members[&Hero].kit.contains_key(&Slot::Band));
    b.p.game.validate(&b.p.data).unwrap();
}

#[test]
fn a_funded_plot_never_replaces_the_next_throw_while_junk_remains() {
    use crate::presentation::land::plots::lot_for;
    let mut b = Bench::new();
    let mut w = Walk::start(&b.p.data, 7);
    w.opening().unwrap();
    let snapshot = first_light::scenario::at_water(&b.p.data, w.stops["party"].clone()).unwrap();
    b.load(snapshot);
    b.p.game.proof_of_path = true;
    for (key, value) in &b.p.data.rules.costs[&Project::Stall].cost {
        b.p.game.store.insert(key.clone(), *value);
    }
    b.p.go(Panel::Pond);
    let launch = b
        .paint(vec![])
        .into_iter()
        .find(|(_, k, _)| k == "E")
        .unwrap()
        .2;
    pad_click(&mut b, launch);
    b.p.progress(3., b.p.game.time).unwrap();
    pad_click(&mut b, Action::Do(Cmd::CollectShore));
    assert!(b.p.game.junk_count(&b.p.data) > 0);
    let choices = b.paint(vec![]);
    assert!(
        choices
            .iter()
            .any(|(_, k, a)| k == "C" && *a == Action::WalkPlot(lot_for(Project::Stall)))
    );
    assert!(
        choices
            .iter()
            .any(|(_, k, a)| k == "E" && *a == Action::Go(Panel::Pond))
    );
    let bank = b.p.game.store.clone();
    pad_click(&mut b, Action::Go(Panel::Pond));
    assert_eq!(b.p.panel, Panel::Pond);
    assert!(b.p.cast_age.is_none());
    assert_eq!(b.p.game.store, bank);
}

#[test]
fn playtest03_controller_mixed_wish_can_change_and_cancel_then_settle_once() {
    use crate::desktop::WishSize::*;
    let mut b = Bench::new();
    let mut w = Walk::start(&b.p.data, 7);
    w.opening().unwrap();
    let snapshot = first_light::scenario::at_water(&b.p.data, w.stops["party"].clone()).unwrap();
    b.load(snapshot.clone());
    b.p.go(Panel::Pond);
    assert_eq!(b.p.wish_items().values().sum::<u32>(), 1);
    let available = b.p.game.junk(&b.p.data);
    pad_click(&mut b, Action::PlanWish(All));
    assert_eq!(b.p.wish_items(), available);
    pad_click(&mut b, Action::PlanWish(Stack("chip".into())));
    assert_eq!(b.p.wish_items().len(), 2);
    pad_click(&mut b, Action::Inventory);
    tap_pad(&mut b, "Esc");
    assert_eq!(b.p.panel, Panel::Pond);
    assert_eq!(b.p.wish_items().len(), 2);
    tap_pad(&mut b, "Esc");
    assert_eq!(b.p.panel, Panel::World);
    assert_eq!(b.p.game, snapshot);
    b.p.go(Panel::Pond);
    pad_click(&mut b, Action::PlanWish(All));
    pad_click(&mut b, Action::SetThrow(ThrowArc::Loft));
    let act = b
        .paint(vec![])
        .into_iter()
        .find(|(_, k, _)| k == "E")
        .unwrap()
        .2;
    pad_click(&mut b, act);
    assert_eq!(b.p.game.pond.last.as_ref().unwrap().contents, available);
    assert!(b.p.cast_age.is_some());
    assert!(!b.paint(vec![]).into_iter().any(|(_, _, a)| matches!(
        a,
        Action::Inventory | Action::Do(Cmd::Wish { .. } | Cmd::Launch(_))
    )));
    let bank = b.p.game.store.clone();
    b.p.progress(3., b.p.game.time).unwrap();
    tap_pad(&mut b, "Esc");
    assert_eq!(b.p.game.store, bank);
    assert_eq!(b.p.game.junk_count(&b.p.data), 0);
    assert_eq!(b.p.game.members, snapshot.members);
}

#[test]
fn playtest03_connected_district_all_landings_and_build() {
    use crate::presentation::land::plots::*;
    use Action::*;
    use bevy::prelude::Vec3Swizzles;
    let mut b = Bench::new();
    let mut w = Walk::start(&b.p.data, 7);
    w.full().unwrap();
    let before = w.stops["foundation"].clone();
    let early = w.stops["lantern"].clone();
    let late = w.stops["venn"].clone();
    let ready = w.stops["return-proof"].clone();
    b.load(before);
    assert!(
        !b.paint(vec![])
            .iter()
            .any(|(_, _, a)| matches!(a, OpenAt(Panel::Plots, _)))
    );
    assert!(b.p.perform(WalkPlot(4)).is_err());
    let mut routes = 0;
    for sample in [early, late] {
        b.load(sample);
        assert!(b.p.at_pond());
        let old = b.p.game.store.clone();
        b.key("M");
        b.key("L");
        assert_eq!(b.p.panel, Panel::Plots);
        assert_eq!(b.p.selected, CENTER);
        b.key("9");
        assert!(
            !b.paint(vec![])
                .iter()
                .any(|(_, _, a)| matches!(a, Go(Panel::ConfirmBuild(_))))
        );
        b.key("Escape");
        assert_eq!(b.p.panel, Panel::Chart);
        b.key("Escape");
        assert_eq!(b.p.panel, Panel::World);
        for from in 0..9 {
            for to in 0..9 {
                b.p.walker.eye = landing(from) + Vec3::Y * 1.72;
                assert!(b.p.walker.at_safe_spawn());
                b.p.perform(WalkPlot(to)).unwrap();
                b.walk(0.12);
                assert_eq!(b.p.panel, Panel::Projects, "{from} to {to}");
                assert_eq!(b.p.sites()[b.p.selected], project(to));
                assert_eq!(b.p.walker.plot, None);
                let d = (b.p.walker.eye - landing(to)).xz().length();
                assert!(d < 0.52, "{from} to {to}: {d} {}", b.p.warning);
                assert_eq!(index(b.p.walker.eye), to);
                assert_eq!(b.p.game.store, old);
                b.key("Escape");
                assert_eq!(b.p.panel, Panel::World);
                routes += 1;
            }
        }
        b.p.perform(WalkPlot(0)).unwrap();
        b.walk(0.04);
        assert_eq!(b.p.panel, Panel::Projects);
        assert_eq!(b.p.sites()[b.p.selected], Project::Glassworks);
        b.key("Escape");
        let open = b.p.nearby().unwrap().1;
        if b.p.game.built(Project::Glassworks) {
            assert!(matches!(open, OpenAt(Panel::Craft, _)));
        } else {
            assert_eq!(open, Go(Panel::ConfirmBuild(Project::Glassworks)));
        }
    }
    b.load(ready.clone());
    b.size = [2560., 1020.];
    b.p.controls.point_world = true; // D-pad hand while walking
    assert!(
        !b.paint(vec![])
            .iter()
            .any(|(_, _, action)| matches!(action, OpenAt(Panel::Plots, _)))
    );
    pad_click(&mut b, Go(Panel::Board));
    pad_click(&mut b, OpenAt(Panel::Plots, CENTER));
    pad_click(&mut b, Select(0));
    pad_click(&mut b, WalkPlot(0));
    b.walk(0.04);
    assert_eq!(b.p.panel, Panel::Projects);
    assert_eq!(b.p.sites()[b.p.selected], Project::Glassworks);
    pad_click(&mut b, Go(Panel::ConfirmBuild(Project::Glassworks)));
    assert!(!b.p.game.built(Project::Glassworks));
    let before = b.p.game.amount("brass");
    let cost = b.p.data.rules.costs[&Project::Glassworks].cost["brass"];
    pad_click(&mut b, Do(Cmd::Build(Project::Glassworks)));
    assert_eq!(b.p.game.amount("brass") + cost, before);
    assert!(b.p.walker.at_safe_spawn());
    assert!(b.p.game.joined(Person::Copper));
    assert_eq!(index(b.p.walker.eye), 0);
    assert_eq!(b.p.panel, Panel::Projects);
    tap_pad(&mut b, "Esc");
    assert_eq!(b.p.panel, Panel::World);
    b.p.controls.point_world = true;
    pad_click(&mut b, Go(Panel::Board));
    pad_click(&mut b, OpenAt(Panel::Plots, 0));
    pad_click(&mut b, Select(2));
    pad_click(&mut b, WalkPlot(2));
    b.walk(0.08);
    assert_eq!(index(b.p.walker.eye), 2);
    assert_eq!(b.p.panel, Panel::Projects);
    assert_eq!(b.p.sites()[b.p.selected], Project::Stall);
    assert_eq!(routes, 162);
    // A second controller route goes from Venn's map to the wishing pond.
    // Unlike the glassworks, Copper field requires a visit before payment.
    b.load(ready);
    crate::proof::select(&mut b.p, "city-wish");
    let stall = &b.p.data.rules.costs[&Project::Stall].cost;
    assert!(!b.p.game.afford(stall));
    let cost_of_house = stall["brass"];
    pad_click(&mut b, WalkPond);
    b.walk(0.05);
    assert_eq!(b.p.panel, Panel::Pond);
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
    assert!(!b.p.game.afford(&b.p.data.rules.costs[&Project::Stall].cost));
    pad_click(&mut b, Do(Cmd::CollectShore));
    let funded = b.p.game.amount("brass");
    pad_click(&mut b, WalkPlot(lot_for(Project::Stall)));
    b.walk(0.05);
    assert_eq!(b.p.panel, Panel::Projects);
    assert_eq!(b.p.sites()[b.p.selected], Project::Stall);
    pad_click(&mut b, Go(Panel::ConfirmBuild(Project::Stall)));
    assert_eq!(b.p.game.amount("brass"), funded);
    pad_click(&mut b, Do(Cmd::Build(Project::Stall)));
    assert_eq!(b.p.game.amount("brass") + cost_of_house, funded);
    assert!(b.p.game.sela_due && !b.p.game.present(&b.p.data, Person::Sela));
    pad_click(&mut b, Go(Panel::Tower));
    tap_pad(&mut b, "Esc");
    assert_eq!(b.p.panel, Panel::Projects);
    assert_eq!(b.p.game.amount("brass") + cost_of_house, funded);
    println!(
        "{routes} routes checked. The controller unlocked Copper for {cost} brass plus wax and put the wish proceeds toward the house at {cost_of_house} brass plus wax."
    );
}

#[test]
fn playtest03_title_only_offers_real_visits_and_never_overwrites() {
    use crate::visits::Shelf;
    use Action::*;
    use std::{
        fs,
        time::{SystemTime, UNIX_EPOCH},
    };
    let mut b = Bench::new();
    let root = b.p.content.parent().unwrap().join("scratch").join(format!(
        "title-play-{}-{}",
        std::process::id(),
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    let open = |b: &mut Bench| {
        let shelf = Shelf::read(&b.p.data, &root, "trial", Some(209)).unwrap();
        b.p = Play::title(Data::bundled().unwrap(), b.p.content.clone(), shelf);
    };
    let choices = |b: &mut Bench| {
        b.paint(vec![])
            .into_iter()
            .filter(|(_, _, a)| matches!(a, NewGame | ContinueVisit | Quit))
            .map(|(r, _, a)| (r.top() as i32, a))
            .collect::<Vec<_>>()
    };
    open(&mut b);
    for sz in [[1280., 720.], [2560., 1020.], [3440., 1440.]] {
        b.size = sz;
        assert_eq!(
            choices(&mut b)
                .iter()
                .map(|v| v.1.clone())
                .collect::<Vec<_>>(),
            [NewGame, Quit]
        );
    }
    assert!(!root.exists());
    pad_click(&mut b, NewGame);
    assert!(b.p.opening());
    let one = b.p.file.clone().unwrap();
    let bytes = fs::read(&one).unwrap();
    open(&mut b);
    let present = choices(&mut b);
    assert_eq!(
        present.iter().map(|v| v.1.clone()).collect::<Vec<_>>(),
        [NewGame, ContinueVisit, Quit]
    );
    assert!(present.windows(2).all(|ab| ab[1].0 - ab[0].0 == 50));
    b.key("N");
    let two = b.p.file.clone().unwrap();
    assert_ne!(two, one);
    assert_eq!(fs::read(&one).unwrap(), bytes);
    let partial = root.join("dawn-0003-trial.ron");
    fs::write(&partial, "incomplete").unwrap();
    open(&mut b);
    let alternate = b.p.shelf.as_ref().unwrap().entries[1].source.clone();
    device::held_across_page(&mut b, ContinueVisit);
    b.key("X");
    assert_eq!(b.p.page, 1);
    pad_click(&mut b, ContinueVisit);
    assert_eq!(b.p.file.as_ref(), Some(&alternate));
    assert!(!b.p.opening());
    open(&mut b);
    b.key("X");
    b.key("X");
    assert!(!choices(&mut b).iter().any(|(_, a)| *a == ContinueVisit));
    b.key("Z");
    assert!(choices(&mut b).iter().any(|(_, a)| *a == ContinueVisit));
    b.key("Q");
    assert!(b.p.quit);
    assert_eq!(fs::read(&one).unwrap(), bytes);
    assert_eq!(fs::read_to_string(partial).unwrap(), "incomplete");
    println!(
        "No visits, two independent journeys, unreadable third, New on pad, N/X/Z/Q, Continue on pad and byte preservation."
    );
}

#[test]
fn playtest03_mint_supplies_the_existing_bench_without_changing_the_starter_choices() {
    use first_light::content::LootKind;
    let mut b = Bench::new();
    let mut walk = Walk::start(&b.p.data, 7);
    walk.full().unwrap();
    let states = walk.stops;
    b.load(states["lantern"].clone());
    assert!(!b.p.work_recipes().contains(&"polish"));
    assert_eq!(b.p.work_recipes()[0], "tracing");
    let g = first_light::scenario::at_water(&b.p.data, states["party"].clone()).unwrap();
    b.load(g);
    b.p.go(Panel::Stores);
    let before = b.p.game.clone();
    assert!(before.amount("herb") >= 4 && !before.junk(&b.p.data).contains_key("herb"));
    pad_click(&mut b, Action::Filter(Some(LootKind::Material)));
    let row =
        b.p.work_recipes()
            .iter()
            .position(|&k| k == "polish")
            .unwrap();
    pad_click(&mut b, Action::OpenAt(Panel::Craft, row));
    assert_eq!(
        focused(&mut b),
        Some(Action::Select(row % 6)),
        "A should point at the recipe opened from the bag"
    );
    assert_eq!(b.p.game, before);
    assert_eq!(b.p.work_recipes()[b.p.page * 6 + b.p.selected], "polish");
    pad_click(&mut b, Action::Do(Cmd::Craft("polish".into())));
    assert_eq!(b.p.game.amount("herb") + 4, before.amount("herb"));
    assert_eq!(b.p.game.amount("polish"), before.amount("polish") + 1);
    assert_eq!(b.p.game.amount("brass"), before.amount("brass"));
    tap_pad(&mut b, "Esc");
    assert_eq!(b.p.panel, Panel::Stores);
    assert_eq!(b.p.filter, Some(LootKind::Material));
    // The party stage has a glassworks but no captures. A later save
    // adds the rim, which must not crowd the seventh plan off the page.
    assert!(!b.p.field_case_open());
    assert_eq!(b.p.work_recipes().len(), 6);
    assert!(!b.p.work_recipes().contains(&"rim"));
    b.p.game.validate(&b.p.data).unwrap();
    b.load(states["venn"].clone());
    assert!(b.p.field_case_open());
    assert!(b.p.work_recipes().contains(&"rim"));
    assert_eq!(b.p.work_recipes().len(), 7);
    b.p.go(Panel::Craft);
    tap_pad(&mut b, "RB");
    assert_eq!(b.p.page, 1);
    assert_eq!(b.p.selected, 0);
    assert!(b.p.introduced(b.p.work_recipes()[6]));
    assert!(
        b.paint(vec![])
            .iter()
            .any(|(_, _, a)| *a == Action::Select(0))
    );
    tap_pad(&mut b, "LB");
    assert_eq!(b.p.page, 0);
    b.p.game.validate(&b.p.data).unwrap();
}

#[test]
fn rescue_shortcuts_only_offer_real_residents_at_the_pond_and_house() {
    use Panel::*;
    let mut b = Bench::new();
    let mut walk = Walk::start(&b.p.data, 7);
    walk.opening().unwrap();
    let [house, lantern] = ["empty-house", "lantern"].map(|stop| walk.stops[stop].clone());
    drop(walk);
    // Delay the road watch only in the first fixture so an empty shore stays covered.
    assert_eq!(b.p.data.people[&Person::Kiva].project, Project::Home);
    for (g, arrival, residents) in [
        (house.clone(), Project::Stall, 0),
        (house, Project::Home, 1),
        (lantern, Project::Home, 3),
    ] {
        b.p.data.people.get_mut(&Person::Kiva).unwrap().project = arrival;
        assert_eq!(
            b.p.data
                .people
                .keys()
                .filter(|&&p| g.present(&b.p.data, p))
                .count(),
            residents
        );
        let occupied = !g.rescue_due;
        b.load(g);
        b.p.go(Projects);
        b.p.selected =
            b.p.sites()
                .iter()
                .position(|&p| p == Project::Home)
                .unwrap();
        let actions = b.paint(vec![]);
        assert_eq!(
            actions.iter().any(|(_, _, a)| *a == Action::Go(Companions)),
            occupied,
            "house link"
        );
        assert!(
            actions
                .iter()
                .any(|(_, _, a)| *a == Action::Go(if occupied { Companions } else { Tower }))
        );
        b.p.go(Pond);
        b.click(341., 349.);
        assert!(b.p.game.pond.last.is_some());
        b.p.cast_age = Some(9.);
        b.key("E");
        assert!(b.p.game.pond.shore.is_none());
        let after = b.paint(vec![]);
        assert_eq!(
            after
                .iter()
                .any(|(_, _, a)| matches!(a, Action::Go(Companions) | Action::Approach(_))),
            residents > 0,
            "after a wish"
        );
        for (_, _, action) in after {
            if let Action::Approach(who) = action {
                assert!(b.p.game.present(&b.p.data, who));
                if !occupied {
                    assert_eq!(who, Person::Kiva);
                }
            }
        }
        b.p.cast_age = None;
        if !occupied {
            assert_eq!(b.p.game.junk_count(&b.p.data), 0);
            let quiet = b.paint(vec![]);
            assert_eq!(
                quiet.iter().any(|(_, _, a)| *a == Action::Go(Companions)),
                residents > 0
            );
            assert!(quiet.iter().any(|(_, _, a)| *a == Action::Go(Tower)));
        }
    }
}

#[test]
fn playtest03_gear_and_inventory_pins_use_the_same_reserved_lane() {
    let mut b = Bench::new();
    let mut w = Walk::start(&b.p.data, 7);
    w.opening().unwrap();
    let g = first_light::scenario::outfitted(&b.p.data, w.stops["party"].clone()).unwrap();
    for size in [
        [640., 420.],
        [960., 540.],
        [1024., 640.],
        [1280., 720.],
        [1280., 800.],
        [1920., 1080.],
        [2560., 1020.],
        [3440., 1440.],
        [3840., 1080.],
    ] {
        b.size = size;
        b.load(g.clone());
        b.p.controls.pad = true;
        b.p.go(Panel::Gear(Person::Hero));
        let controls = b.paint(vec![]);
        // The separate 'E' inspection command may point at one of these tiles.
        let tiles = controls.iter().filter(|(_, key, _)| key != "E");
        let piece_count =
            b.p.gear_rows(Person::Hero)
                .iter()
                .filter(|(id, _)| b.p.game.amount(id) > 0)
                .count();
        assert!(piece_count >= 6);
        assert_eq!(
            tiles
                .clone()
                .filter(|(_, _, a)| matches!(a, Action::Select(_)))
                .count(),
            piece_count
        );
        assert_eq!(
            tiles
                .clone()
                .filter(|(_, _, a)| matches!(a, Action::GearSlot(..)))
                .count(),
            6
        );
        for (r, _, _) in controls
            .iter()
            .filter(|(_, _, a)| matches!(a, Action::Select(_) | Action::GearSlot(..)))
        {
            b.p.controls.cursor = Some(r.center());
            b.paint(vec![]);
        }
        b.p.go(Panel::Stores);
        assert!(
            b.paint(vec![])
                .iter()
                .any(|(_, _, a)| matches!(a, Action::Select(_)))
        );
    }
}

/// Exercise the real hit map with the guide unlocked. In a first release
/// the Window roads link occupied the map toggle and Battle log's pixels.
#[test]
fn window_roads_share_the_guide_without_stealing_controls() {
    use Panel::*;
    let mut b = Bench::new();
    let mut w = Walk::start(&b.p.data, 7);
    w.opening().unwrap();
    let party = w.stops.remove("party").unwrap();
    let mut views = 0;
    for key in [
        "road-start",
        "road-read",
        "road-open",
        "road-guide",
        "road-map",
        "road-city",
        "road-foes",
        "road-trips",
        "road-book-2",
        "road-mini",
        "road-chest",
        "road-end",
    ] {
        b.load(party.clone());
        crate::proof::select(&mut b.p, key);
        for size in [
            [640., 420.],
            [1280., 720.],
            [1440., 900.],
            [2560., 1020.],
            [3440., 1440.],
            [3840., 1080.],
        ] {
            b.size = size;
            for use_pad in [false, true] {
                b.p.controls = Default::default();
                b.p.controls.pad = use_pad;
                b.p.controls.point_world = use_pad;
                let actions = b.paint(vec![]);
                views += 1;
                let has = |k: &str| actions.iter().any(|(_, cap, _)| cap == k);
                match key {
                    "road-map" | "road-city" => assert!(has("T") && !has("W")),
                    "road-guide" => assert!(has("W")),
                    "road-trips" => assert!(has("P") && has("E") && !has("W")),
                    "road-start" | "road-read" => {
                        assert!(has("H") && has("1") && has("2") && has("3"))
                    }
                    _ => assert!(!actions.is_empty()),
                }
            }
        }
    }
    println!("{views} guide, fork, journal and loot views with both control styles");
    for use_pad in [false, true] {
        for (key, cap, pane) in [
            ("road-guide", "W", WindowRoads),
            ("road-map", "T", Chart),
            ("road-trips", "E", Trace(0, false)),
        ] {
            b.size = [1280., 720.];
            b.p.controls = Default::default();
            b.load(party.clone());
            crate::proof::select(&mut b.p, key);
            let (r, _, a) = b
                .paint(vec![])
                .into_iter()
                .find(|(_, k, _)| k == cap)
                .unwrap();
            if use_pad {
                pad_click(&mut b, a);
            } else {
                b.click(r.center().x, r.center().y);
            }
            match pane {
                Chart => {
                    assert_eq!(b.p.panel, Chart);
                    assert_eq!(b.p.selected, 1);
                }
                Trace(..) => assert!(matches!(b.p.panel, Trace(_, false))),
                _ => assert_eq!(b.p.panel, pane),
            }
        }
    }
    for mode in ["mouse", "keyboard", "controller"] {
        b.p.controls = Default::default();
        b.load(party.clone());
        crate::proof::select(&mut b.p, "road-start");
        let choose = |b: &mut Bench, cap: &str| {
            let (r, _, a) = b
                .paint(vec![])
                .into_iter()
                .find(|(_, k, _)| k == cap)
                .unwrap();
            match mode {
                "controller" => pad_click(b, a),
                "keyboard" => b.key(cap),
                _ => b.click(r.center().x, r.center().y),
            }
        };
        choose(&mut b, "H");
        assert!(b.p.game.paused);
        let frozen = b.p.game.expedition.clone();
        for _ in 0..480 {
            b.p.progress(1. / 60., b.p.game.time).unwrap();
        }
        assert_eq!(b.p.game.expedition, frozen);
        choose(&mut b, "3");
        assert!(!b.p.game.paused);
        let track = b.p.game.expedition.as_ref().unwrap().trail.last().unwrap();
        assert!(track.chosen && track.committed);
        assert_eq!(track.turn, first_light::Turn::Right);
        println!("{mode} 8s hold, chose Right");
    }
}

#[test]
fn home_reveal_and_the_payment_stay_clear_of_each_other() {
    let mut b = Bench::new();
    let mut walk = Walk::start(&b.p.data, 7);
    walk.opening().unwrap();
    b.load(walk.stops["foundation"].clone());
    b.key("E");
    b.walk(1. / 30.);
    assert_eq!(b.p.panel, Panel::ConfirmBuild(Project::Home));
    b.key("E");
    let paid = b.p.game.clone();
    let mut age = 0.;
    for now in (0..=50)
        .map(|tick| tick as f32 / 60.)
        .chain([0.86, 1.29, 2.17, 2.21, 3.1])
    {
        b.p.progress(now - age, b.p.game.time).unwrap();
        age = now;
        for size in [
            [640., 420.],
            [1024., 640.],
            [1280., 720.],
            [1440., 900.],
            [2560., 1020.],
            [3440., 1440.],
        ] {
            let screen = Rect::from_min_size(Pos2::ZERO, size.into());
            b.ctx.begin_pass(RawInput {
                screen_rect: Some(screen),
                ..Default::default()
            });
            let mut u = Pad::new(&b.p, &b.ctx, &b.resources);
            scene(&mut u, &b.p);
            let mut line: Option<Rect> = None;
            let mut backing = None;
            let mut plate = None;
            for shape in b.ctx.end_pass().shapes {
                if let Some(text) = line
                    && let egui::Shape::Circle(c) = &shape.shape
                    && c.fill.a() > 140
                    && c.radius > u.scale * 9.
                {
                    let dist = text.distance_to_pos(c.center);
                    assert!(
                        dist > c.radius,
                        "payment seal crossed the announcement at {age}s {size:?} {dist} vs {}",
                        c.radius
                    );
                }
                match shape.shape {
                    egui::Shape::Text(t)
                        if t.galley
                            .text()
                            .to_lowercase()
                            .contains("the reflection has found") =>
                    {
                        line = Some(Rect::from_min_size(t.pos, t.galley.size()));
                    }
                    egui::Shape::Mesh(m)
                        if (m.calc_bounds().width() / u.scale - 404.).abs() < 0.1 =>
                    {
                        if age < 2.82 {
                            assert!(m.vertices.iter().all(|v| v.color.a() >= 220));
                        }
                        backing = Some(m.calc_bounds());
                    }
                    egui::Shape::Mesh(m)
                        if (m.calc_bounds().width() / u.scale - 250.).abs() < 0.1 =>
                    {
                        plate = Some(m.calc_bounds());
                    }
                    _ => {}
                }
            }
            let line = line.expect("house announcement");
            let backing = backing.expect("backing over the lit roof");
            assert!(screen.contains_rect(backing));
            assert!(backing.contains_rect(line), "{size:?} {line:?} {backing:?}");
            assert_eq!(plate.is_some(), age < crate::desktop::payment::VISIBLE);
            if let Some(strip) = plate {
                assert!(
                    strip.bottom() + 4. * u.scale < backing.top(),
                    "{size:?} {age} {strip:?} {line:?}"
                );
            }
        }
    }
    assert_eq!(paid.store, b.p.game.store);
}
