//! Deterministic playthroughs with the real loader, input, collision, saves and audio.
use crate::{
    camera::MainEye,
    cards::{CardRoot, Current},
    player::View,
    runtime::{Game, Page},
    validation::summary,
};
use anemoia::world::{Asset as Kind, CardId, Scene as Setting};
use bevy::{
    input::mouse::AccumulatedMouseMotion,
    prelude::*,
    render::view::screenshot::{Screenshot, save_to_disk},
};
use std::{
    collections::{BTreeMap, HashSet},
    fmt::Write,
    time::Instant,
};

enum Step {
    /// Stand at X, Y, Z and face a yaw and pitch in degrees.
    Stand([f32; 5]),
    Use,
    /// Take the glass, unless the save already has it.
    Equip,
    Show(Page),
    /// Keep a picture from the first time this step runs.
    Shot(&'static str),
}
use Step::*;
type Script = &'static [(usize, Step)];

/// Steps by frame since arrival, for each room in one lap of the first route.
const LAP: [Script; 6] = [CITY, GROVE, UPPER, GROVE, UPPER, DESCENT];
const CITY: Script = &[
    (60, Shot("city")),
    (65, Stand([-0.5, 1.48, 0.95, 0., -9.])),
    (85, Shot("lens")),
    (89, Equip),
    (97, Stand([2.92, 1.42, -1.43, 0., 2.])),
    (123, Shot("threshold")),
    (129, Stand([2.92, 1.42, -3.47, 0., 2.])),
];
const GROVE: Script = &[
    (65, Shot("grove")),
    (73, Stand([0., 1.36, -6.21, 0., 0.])),
    (96, Shot("ascent")),
    (101, Stand([0., 1.4, -8.25, 0., 0.])),
    (115, Use),
];
const UPPER: Script = &[
    (68, Shot("moon")),
    (75, Stand([0., 1.45, 2.18, 0., 11.])),
    (98, Use),
    (109, Stand([0., 1.44, 4.03, 180., 2.])),
    (126, Use),
];
const DESCENT: Script = &[
    (55, Show(Page::Map)),
    (82, Shot("map")),
    (89, Show(Page::Play)),
    (89, Stand([0., 1.45, 2.49, 180., 2.])),
    (116, Use),
];

#[derive(Default)]
pub struct Driver {
    start: Option<Instant>,
    visit: u64,
    frame: usize,
    /// Entities, meshes and images after the first arrival.
    base: Option<[usize; 3]>,
    upper: u32,
    shots: HashSet<&'static str>,
}
#[expect(
    clippy::too_many_arguments,
    reason = "Bevy system parameters inspect independent asset and entity counts"
)]
pub fn proof(
    mut commands: Commands,
    mut game: ResMut<Game>,
    active: Option<Res<Current>>,
    mut view: ResMut<View>,
    mut test: Local<Driver>,
    mut exit: MessageWriter<AppExit>,
    entities: Query<Entity>,
    roots: Query<(Entity, &Visibility), With<CardRoot>>,
    eyes: Query<&MainEye>,
    sounds: Query<Entity, With<AudioPlayer>>,
    parents: Query<&ChildOf>,
    meshes: Res<Assets<Mesh>>,
    images: Res<Assets<Image>>,
) {
    let age = test.start.get_or_insert_with(Instant::now).elapsed();
    assert!(
        age.as_secs() < 150,
        "Playthrough timed out at {}, frame {}",
        test.visit,
        test.frame
    );
    let recovery = std::env::var_os("ANEMOIA_EXPECT_RECOVERY").is_some();
    if recovery && !game.error.is_empty() {
        assert!(game.ready() && game.error.contains("Asset failed"));
        assert_eq!(game.generation, 1);
        let city = game.catalog.source().start.card;
        assert_eq!(game.current(), Some(city));
        assert_eq!(active.unwrap().card.id, city);
        assert_eq!(game.state.history.len(), 1);
        assert_eq!(game.state.equipped.as_deref(), Some("Viewing glass"));
        assert_eq!((roots.count(), eyes.count()), (1, 1));
        println!(
            "PASS · rejected destination, current scene, save, camera and inventory preserved"
        );
        exit.write(AppExit::Success);
        return;
    }
    assert!(game.error.is_empty(), "{}", game.error);
    if !game.ready() {
        return;
    }
    let current = active.unwrap();
    let card = &current.card;
    let n = game.generation;
    if n != test.visit {
        println!(
            "CONTROL {n} · request to ready {:.3}ms",
            game.request_elapsed().as_secs_f64() * 1000.
        );
        test.visit = n;
        test.frame = 0;
        if n == 1 {
            let mut cards = game.catalog.cards().iter();
            let upper = cards.find(|c| c.address.y() == 2).unwrap();
            test.upper = game.state.visits(upper.id);
            println!(
                "RESTORE · previous upper visits {} · inventory {:?}",
                test.upper, game.state.equipped
            );
        } else {
            assert_eq!(game.state.equipped.as_deref(), Some("Viewing glass"));
        }
        if card.address.y() == 2 {
            test.upper += 1;
            assert_eq!(game.state.visits(card.id), test.upper);
        }
    }
    test.frame += 1;
    let f = test.frame;
    if f == 50 {
        let playing = sounds.count();
        let counts = [entities.count(), meshes.len(), images.len()];
        let [ecs, mesh, image] = counts;
        println!(
            "RESIDENCY {n} · ecs {ecs} meshes {mesh} images {image} audio {playing} roots {}",
            roots.count()
        );
        assert_eq!(eyes.count(), 1);
        assert!(roots.count() <= 2);
        assert_ne!(*roots.get(current.root).unwrap().1, Visibility::Hidden);
        for (id, visibility) in &roots {
            if id != current.root {
                assert_eq!(
                    *visibility,
                    Visibility::Hidden,
                    "Prepared root must be hidden"
                );
            }
        }
        for emitter in &sounds {
            let mut owner = emitter;
            while let Ok(parent) = parents.get(owner) {
                owner = parent.parent();
                if owner == current.root {
                    break;
                }
            }
            assert_eq!(owner, current.root, "Emitter outside the active card");
        }
        let base = *test.base.get_or_insert(counts);
        if n % 6 == 1 {
            assert!(
                ecs <= base[0] + 12 && mesh <= base[1] + 5 && image <= base[2] + 5,
                "Card assets grew after returning to the city"
            );
        }
        if card.scene == Setting::Grove {
            assert!((7..=13).contains(&playing));
        } else {
            let sound = |a: &Kind| matches!(a, Kind::Sound { .. });
            assert_eq!(
                playing,
                card.props.iter().filter(|p| sound(&p.asset)).count()
            );
        }
    }
    let laps = std::env::var("ANEMOIA_CYCLES").map_or(1, |n| n.parse().unwrap_or(1));
    if n == laps.clamp(1, 10) * 6 + 1 && f == 65 {
        assert!(!recovery);
        assert_eq!(game.state.history.len(), 3);
        println!(
            "PASS · {n} arrivals · equipped {:?} · {} cards discovered",
            game.state.equipped,
            game.state.history.len()
        );
        exit.write(AppExit::Success);
        return;
    }
    let script = LAP[(n as usize - 1) % LAP.len()];
    for (_, step) in script.iter().filter(|(frame, _)| *frame == f) {
        match *step {
            Stand([x, y, z, yaw, pitch]) => {
                view.orient(Vec3::new(x, y, z), yaw.to_radians(), pitch.to_radians());
            }
            Use => game.input = true,
            Equip => game.input = game.state.equipped.is_none(),
            Show(page) => game.page = page,
            Shot(name) => {
                let name = match name {
                    "city" if n > 1 => "return",
                    "moon" if test.upper > 1 => "sun",
                    name => name,
                };
                if test.shots.insert(name) {
                    commands
                        .spawn(Screenshot::primary_window())
                        .observe(save_to_disk(format!("captures/route-{name}.png")));
                }
            }
        }
    }
    assert!(
        f <= 270,
        "Stuck in {} at {:?}, prompt {}",
        card.name,
        view.position,
        game.prompt
    );
}

/// Where to walk on each visit, what to use there, and where the film should look.
struct Stop {
    at: Vec2,
    action: &'static str,
    pitch: f32,
}
const fn stop(x: f32, z: f32, action: &'static str, pitch: f32) -> Stop {
    let at = Vec2::new(x, z);
    Stop { at, action, pitch }
}
const ROUTE: [&[Stop]; 6] = [
    &[
        stop(-0.5, 1.1, "Equip", -0.18),
        stop(2.92, 1.1, "", -0.035),
        stop(2.92, -4.2, "Walk", -0.035),
    ],
    &[ASCEND],
    &[stop(0., 2.28, "lunar", 0.15), DESCEND],
    &[ASCEND],
    &[stop(0., 2.28, "solar", 0.15), DESCEND],
    &[stop(0., 2.83, "Return", -0.035)],
];
const ASCEND: Stop = stop(0., -8.55, "Ascend", 0.012);
const DESCEND: Stop = stop(0., 4.65, "Descend", -0.035);

#[derive(Default)]
pub struct Walk {
    start: Option<Instant>,
    visit: usize,
    step: usize,
    last: Vec2,
    walked: f32,
    /// Frames spent waiting for a prompt.
    wait: usize,
    pause: usize,
    map_frames: usize,
    lingered: bool,
    // Associate the last presented interval with the room that owned it.
    prior: Option<CardId>,
    intervals: BTreeMap<CardId, Vec<f64>>,
}
/// Drive the authored route by injecting only keyboard and mouse input. No
/// transform writes, state edits, scripted arrivals or collision exceptions.
#[expect(
    clippy::too_many_arguments,
    reason = "Test harness drives the normal keyboard and mouse systems"
)]
pub fn walk_route(
    mut film: Option<ResMut<Film>>,
    window: Single<&Window>,
    game: Res<Game>,
    v: Res<View>,
    time: Res<Time<Real>>,
    mut t: Local<Walk>,
    mut keys: ResMut<ButtonInput<KeyCode>>,
    mut mouse: ResMut<AccumulatedMouseMotion>,
    mut exit: MessageWriter<AppExit>,
) {
    keys.reset_all();
    mouse.delta = Vec2::ZERO;
    assert!(game.error.is_empty(), "{}", game.error);
    if film.as_ref().is_some_and(|f| f.done) {
        return;
    }
    let record = film.is_some();
    let age = t.start.get_or_insert_with(Instant::now).elapsed();
    assert!(
        age.as_secs() < if record { 500 } else { 100 },
        "Walk stalled at {} step {} {:?}, {} · {}",
        t.visit,
        t.step,
        v.position,
        game.prompt,
        game.notice
    );
    if let Some(id) = t.prior.take() {
        let frames = t.intervals.entry(id).or_default();
        frames.push(time.delta_secs_f64() * 1000.);
    }
    if game.free() {
        t.prior = game.current();
    }
    if !game.ready() {
        return;
    }
    if game.page == Page::Map {
        t.map_frames += 1;
        if t.map_frames == if record { 47 } else { 8 } {
            keys.press(KeyCode::KeyM);
        }
        return;
    }
    let pos = v.position.xz();
    if game.generation as usize != t.visit {
        t.visit = game.generation as usize;
        t.step = 0;
        t.wait = 0;
        t.last = pos;
        t.pause = match t.visit {
            _ if !record => 0,
            1 => 38,
            3 | 5 => 35,
            7 => 24,
            _ => 12,
        };
        println!("WALK · visit {} at {pos:?}", t.visit);
    }
    t.walked += pos.distance(t.last);
    t.last = pos;
    if t.pause > 0 {
        t.pause -= 1;
        return;
    }
    if t.visit == 6 && t.map_frames == 0 {
        keys.press(KeyCode::KeyM);
        return;
    }
    let Some(stops) = ROUTE.get(t.visit - 1) else {
        finish(&game, &mut t);
        if let Some(film) = &mut film {
            film.done = true;
        } else {
            println!(
                "WALK RENDER {}x{}",
                window.physical_width(),
                window.physical_height()
            );
            report(&game, &mut t.intervals);
            exit.write(AppExit::Success);
        }
        return;
    };
    let stop = &stops[t.step.min(stops.len() - 1)];
    let goal = stop.at - pos;
    if goal.length() <= 0.24 && stop.action != "Walk" {
        if stop.action.is_empty() {
            t.step += 1;
        } else if !game.prompt.contains(stop.action) {
            t.wait += 1;
            assert!(
                t.wait < 90,
                "Could not find {} at {:?} · {}",
                stop.action,
                v.position,
                game.prompt
            );
        } else if record && !t.lingered {
            t.pause = 10;
            t.lingered = true;
        } else {
            println!("USE · {pos:?} · {}", game.prompt);
            keys.press(KeyCode::KeyE);
            if record && matches!(stop.action, "Equip" | "lunar" | "solar") {
                t.pause = 28;
            }
            t.lingered = false;
            t.step += 1;
            t.wait = 0;
        }
        return;
    }
    let angle = v.forward.xz().angle_to(goal);
    let turn = time.delta_secs().clamp(0.008, 0.05) * if record { 2.85 } else { 3.9 };
    mouse.delta.x = angle.clamp(-turn, turn) / 0.0021;
    if record {
        mouse.delta.y = (v.forward.y.asin() - stop.pitch).clamp(-0.019, 0.019) / 0.0021;
    }
    if angle.abs() < 0.28 {
        keys.press(KeyCode::KeyW);
        if goal.length() > 1.2 {
            keys.press(KeyCode::ShiftLeft);
        }
    }
}
fn finish(game: &Game, t: &mut Walk) {
    let state = &game.state;
    let mut cards = game.catalog.cards().iter();
    let upper = cards.find(|c| c.address.y() == 2).unwrap().id;
    assert_eq!(state.equipped.as_deref(), Some("Viewing glass"));
    assert!(state.flags.contains("sun_seen"));
    assert!(state.history[&upper].facts.contains("read_moon"));
    assert_eq!((state.visits(upper), state.history.len()), (2, 3));
    assert!(t.walked > 27. && t.map_frames >= 8);
    println!(
        "PASS · {:.2} m walked with keyboard and mouse events, both dial interactions, all four passages and second visit state verified",
        t.walked
    );
}
fn report(game: &Game, intervals: &mut BTreeMap<CardId, Vec<f64>>) {
    let mut csv = String::from("card_uuid,frame_ms\n");
    for (id, frames) in intervals {
        for ms in frames.iter() {
            writeln!(csv, "{id},{ms}").unwrap();
        }
        let (mean, p95) = summary(frames);
        println!(
            "PLAY · {} · {} frames · {:.2} FPS · p95 {p95:.2} ms",
            game.catalog.get(*id).unwrap().name,
            frames.len(),
            1000. / mean
        );
    }
    std::fs::write("captures/walk-times.csv", csv).unwrap();
}

#[derive(Resource, Default)]
pub struct Film {
    done: bool,
    frame: usize,
    drain: u8,
}
/// Save every frame of the walk for tools/route-film.py.
pub fn record_route(
    mut commands: Commands,
    mut film: ResMut<Film>,
    game: Res<Game>,
    view: Res<View>,
    mut exit: MessageWriter<AppExit>,
) {
    let i = film.frame;
    if film.done {
        film.drain += 1;
        if film.drain > 18 {
            println!("FILMED · {i} frames");
            exit.write(AppExit::Success);
        }
        return;
    }
    if game.generation == 0 {
        return;
    }
    let dir = std::env::var("ANEMOIA_FRAMES").unwrap_or_else(|_| "captures/route-film".into());
    if i == 0 {
        std::fs::create_dir_all(&dir).unwrap();
    }
    commands
        .spawn(Screenshot::primary_window())
        .observe(save_to_disk(format!("{dir}/{i:04}.png")));
    println!(
        "FRAME,{i},{},{:.3},{:.3},{:.3}",
        game.generation, view.position.x, view.position.z, game.fade
    );
    film.frame += 1;
}
