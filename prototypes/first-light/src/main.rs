#[cfg(windows)]
mod compat;
mod controls;
mod desktop;
mod emblem;
mod exercise;
mod presentation;
mod proof;
mod ui;
mod visits;

use anemoia::author;
use bevy::prelude::*;
use desktop::{Play, clock};
use first_light::{Data, Game, Replay, scenario::Walk};
use std::{env, path::PathBuf};

fn folder() -> PathBuf {
    if let Ok(exe) = env::current_exe()
        && let Some(dir) = exe.parent()
    {
        // A portable build must never fall back to a developer's working
        // copy, even if a user has moved or damaged the portable data.
        if dir.join("content").is_dir()
            || exe
                .file_stem()
                .is_some_and(|f| f.eq_ignore_ascii_case("FirstLight"))
        {
            return dir.to_path_buf();
        }
    }
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}
fn main() {
    if let Err(e) = launch() {
        eprintln!("ANEMOIA  •  First Light  /  {e}");
        std::process::exit(2);
    }
}
fn launch() -> first_light::Result {
    let mut args = env::args().skip(1);
    let (mut preview, mut proof, mut profile, mut size, mut seed) =
        (None, None, String::from("visit"), (1440u32, 900u32), None);
    let mut exercise = false;
    let mut from_copy = None;
    let mut venn_first = false;
    let mut pad_path = false;
    let mut report_path = false;
    let mut equipment_path = false;
    let mut road_watch: Option<u32> = None;
    let mut timing = false;
    let mut direct = false;
    let mut offscreen = false;
    let root = folder();
    let content = root.join("content");
    let data = Data::load(&content)?;
    while let Some(arg) = args.next() {
        let mut value = || {
            args.next()
                .ok_or_else(|| format!("Missing value for {arg}"))
        };
        match arg.as_str() {
            "--size" => {
                let v = value()?;
                let (x, y) = v.split_once('x').ok_or("Use --size 1440x900")?;
                size = (
                    x.parse().map_err(|_| "Bad width")?,
                    y.parse().map_err(|_| "Bad height")?,
                );
                if size.0 < 640 || size.1 < 420 {
                    return Err("Minimum requested window is 640x420.".into());
                }
            }
            "--exercise" => exercise = true,
            "--exercise-roads" => {
                exercise = true;
                road_watch = Some(value()?.parse().map_err(
                    |_| "Use --exercise-roads 3600 for an hour, or 0 for navigation only",
                )?);
            }
            "--exercise-equipment" => {
                exercise = true;
                equipment_path = true;
            }
            "--exercise-reports" => {
                exercise = true;
                report_path = true;
            }
            "--exercise-pad" => {
                exercise = true;
                pad_path = true;
            }
            "--exercise-venn" => {
                exercise = true;
                venn_first = true;
            }
            "--exercise-copy" => {
                exercise = true;
                from_copy = Some(PathBuf::from(value()?));
            }
            "--timing" => timing = true,
            "--offscreen" => offscreen = true,
            "--direct" => direct = true,
            "--preview" => preview = Some(value()?),
            "--proof" => proof = Some(value()?),
            "--profile" => profile = value()?,
            "--seed" => seed = Some(value()?.parse::<u64>().map_err(|_| "Invalid seed")?),
            "--check-save" => {
                let source = PathBuf::from(value()?);
                let g = Game::load(&data, &source)?;
                let copy: Game = ron::from_str(&ron::to_string(&g).map_err(|e| e.to_string())?)
                    .map_err(|e| e.to_string())?;
                copy.validate(&data)?;
                if copy != g {
                    return Err("Save did not round-trip".into());
                }
                println!(
                    "Visit OK • {} trips • {} companions • {} events • {} • pause {} • checked in memory only",
                    g.trips,
                    g.people.values().filter(|r| r.joined).count(),
                    g.sequence,
                    data.world.get(g.here()).unwrap().name,
                    g.paused
                );
                return Ok(());
            }
            "--export-icon" => {
                std::fs::write(
                    root.join("FirstLight.ico"),
                    include_bytes!(concat!(env!("OUT_DIR"), "/FirstLight.ico")),
                )
                .map_err(|e| e.to_string())?;
                return Ok(());
            }
            "--validate-world" => {
                println!(
                    "First Light  •  {} cards, {} directed exits, {} unreachable cards, {} routes, {} residents, {} forms.",
                    data.world.cards().len(),
                    data.world.edge_count(),
                    data.world.disconnected().len(),
                    data.road.routes.len(),
                    data.people.len(),
                    data.look.forms.len()
                );
                return Ok(());
            }
            "--walkthrough" => {
                let mut w = Walk::start(&data, seed.unwrap_or(7));
                w.full()?;
                let path = root.join("evidence/run.ron");
                author::write(&path, &w.replay)?;
                let saved: Replay = author::read(&path)?;
                if saved.play(&data)? != w.game {
                    return Err("Replay diverged".into());
                }
                for r in w.game.receipts.iter().rev() {
                    println!(
                        "#{} {:?} {:?} · {} wins, {} ticks · {} creatures · {}",
                        r.id,
                        r.route,
                        r.reason,
                        r.wins,
                        r.ticks,
                        r.catches.len(),
                        data.goods(&r.kept)
                    );
                }
                println!(
                    "{} stops • {} inputs • replay matched at {}",
                    w.stops.len(),
                    w.replay.inputs.len(),
                    path.display()
                );
                return Ok(());
            }
            "--replay" => {
                let tape: Replay = author::read(&PathBuf::from(value()?))?;
                let g = tape.play(&data)?;
                g.validate(&data)?;
                println!(
                    "{} climbs, {} journal events, {} arrivals. {}",
                    g.trips,
                    g.sequence,
                    g.children.len(),
                    g.last().unwrap_or_default()
                );
                return Ok(());
            }
            "--help" | "-h" => {
                println!(
                    "first-light [--profile visit] [--size 1440x900] [--seed 7] [--direct]
    --preview meadow | --proof all | --proof meadow,market,nella
    --timing [--preview meadow] | --offscreen [--proof all | --timing]
    --check-save <visit.ron> | --exercise | --exercise-venn | --exercise-pad | --exercise-reports | --exercise-equipment | --exercise-roads <seconds> | --exercise-copy <visit.ron>\n    --walkthrough | --replay <run.ron> | --validate-world"
                );
                return Ok(());
            }
            _ => return Err(format!("Unknown option {arg}")),
        }
    }
    if profile.is_empty()
        || profile.len() > 48
        || !profile
            .bytes()
            .all(|x| x.is_ascii_alphanumeric() || x == b'-' || x == b'_')
    {
        return Err("Use letters, numbers, hyphens or underscores in profile names.".into());
    }
    if timing {
        if proof.is_some() || exercise {
            return Err("Time a preview separately from a proof or input exercise.".into());
        }
        preview.get_or_insert_with(|| "meadow".into());
    }
    if direct && offscreen {
        return Err("Choose either a direct window or an offscreen texture.".into());
    }

    if offscreen && !exercise && !timing && proof.is_none() {
        return Err("Use --offscreen with --timing, --proof or an exercise.".into());
    }
    let proof_mode = proof.is_some() || exercise;
    let mut app = App::new();
    if timing {
        app.add_systems(First, exercise::timing);
    }
    if proof_mode {
        app.insert_resource(bevy::winit::WinitSettings::continuous());
    }
    let (mut play, title) = if exercise {
        let base = root.join("evidence");
        std::fs::create_dir_all(&base).map_err(|e| e.to_string())?;
        let dir = base.join(format!("input-{}-{}", clock(), std::process::id()));
        std::fs::create_dir(&dir).map_err(|e| e.to_string())?;
        if equipment_path || road_watch.is_some() {
            if from_copy.is_some()
                || report_path
                || pad_path
                || venn_first
                || (equipment_path && road_watch.is_some())
            {
                return Err("Run each stocked-party check separately.".into());
            }
            // Earn the inventory on disposable, deterministic climbs. The pad
            // exercise must then open this journey through the real title.
            let mut study = Walk::start(&data, seed.unwrap_or(7));
            study.opening()?;
            let party = study.stops["party"].clone();
            let start = match road_watch {
                Some(0) => exercise::roads::quick_visit(&data, party)?,
                Some(_) => party,
                None => first_light::scenario::at_water(&data, party)?,
            };
            start.save(&dir.join("dawn-0001-test.ron"))?;
        }
        // Use production profile selection for both fresh and migration trials.
        // Only this newly created evidence directory is ever writable here.
        if let Some(source) = &from_copy {
            let name = if source
                .file_name()
                .is_some_and(|s| s.to_string_lossy().contains("dawn-"))
            {
                "dawn-0001-test.ron"
            } else if source
                .file_name()
                .is_some_and(|s| s.to_string_lossy().contains("grove-"))
            {
                "grove-test.ron"
            } else if source
                .file_name()
                .is_some_and(|v| v.to_string_lossy().contains("wood-"))
            {
                "wood-test.ron"
            } else {
                "light-test.ron"
            };
            std::fs::copy(source, dir.join(name)).map_err(|e| e.to_string())?;
        }
        let shelf = visits::Shelf::read(&data, &dir, "test", Some(seed.unwrap_or(7)))?;
        let g = if from_copy.is_some() || equipment_path || road_watch.is_some() {
            Game::load(
                &data,
                &shelf.entries.first().ok_or("Missing test visit")?.source,
            )?
        } else {
            Game::new(&data, seed.unwrap_or(7), clock())
        };
        if from_copy.is_some()
            && (!g.built(first_light::Project::Home)
                || g.expedition.is_some()
                || g.practice.is_some()
                || g.here() != data.home())
        {
            return Err(
                "For this input check, choose a city visit between activities with a house.".into(),
            );
        }
        let run = if from_copy.is_some() {
            exercise::Path::Continue
        } else if let Some(seconds) = road_watch {
            exercise::Path::Roads(seconds)
        } else if equipment_path {
            exercise::Path::Equipment
        } else if report_path {
            exercise::Path::Reports
        } else if pad_path {
            exercise::Path::Controller
        } else if venn_first {
            exercise::Path::Venn
        } else {
            exercise::Path::Nella
        };
        app.insert_resource(exercise::Check::new(dir.clone(), run, &g))
            .add_systems(First, exercise::run);
        (Play::title(data, content, shelf), String::new())
    } else if proof.is_some() || preview.is_some() {
        let mut w = Walk::start(&data, seed.unwrap_or(7));
        w.full()?;
        if preview.as_deref() == Some("risk")
            || proof
                .as_ref()
                .is_some_and(|s| s == "all" || s.split(',').any(|k| k == "risk"))
        {
            w.alternate_return()?;
        }
        let mut stops = std::mem::take(&mut w.stops);
        if let Some(request) = proof {
            let mut base = root.join("evidence");
            if offscreen {
                base.push("offscreen");
            }
            let dir = base.join(format!("{}x{}", size.0, size.1));
            std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
            if let Some(name) = request.strip_prefix("film-") {
                if !offscreen {
                    return Err("Motion checks require --offscreen.".into());
                }
                let (key, _) = proof::film::scene(name)?;
                let game = proof::state(&mut stops, key)?;
                let mut play = Play::new(data, game, content, None);
                if name != "offer" {
                    proof::select(&mut play, key);
                }
                proof::film::install(&mut app, &mut play, name, &dir, size)?;
                (play, "Motion check".to_string())
            } else {
                let mut shots = proof::Shots::new(stops, &request, dir)?;
                let mut play = Play::new(data, shots.queue[0].1.clone(), content, None);
                play.proof = true;
                shots.select(&mut play);
                app.insert_resource(shots)
                    .add_systems(Update, proof::capture.after(desktop::walk));
                (play, "Frame check".to_string())
            }
        } else {
            let name = preview.unwrap();
            let game = proof::state(&mut stops, &name)?;
            let mut play = Play::new(data, game, content, None);
            proof::select(&mut play, &name);
            play.rehearsal_start = Some(play.game.time);
            (play, format!("Preview  /  {name}  /  no save"))
        }
    } else {
        let shelf = visits::Shelf::read(&data, &root.join("saves"), &profile, seed)?;
        (Play::title(data, content, shelf), String::new())
    };
    play.dirty = play.file.is_some();
    app.insert_resource(play);
    let plugins = DefaultPlugins
        .set(bevy::render::RenderPlugin {
            // Do not show a blank background behind the first prompt while
            // shaders for the meadow are still compiling.
            synchronous_pipeline_compilation: true,
            ..default()
        })
        .set(AssetPlugin {
            file_path: root.join("assets").to_string_lossy().into_owned(),
            ..default()
        });
    if offscreen {
        app.add_plugins(
            plugins
                .set(WindowPlugin {
                    // With Winit disabled this is only an ECS entity. No OS
                    // window is created and no desktop events are received.
                    primary_window: exercise.then(|| Window {
                        visible: false,
                        focused: true,
                        resolution: bevy::window::WindowResolution::new(size.0, size.1)
                            .with_scale_factor_override(1.0),
                        ..default()
                    }),
                    exit_condition: bevy::window::ExitCondition::DontExit,
                    ..default()
                })
                .disable::<bevy::winit::WinitPlugin>()
                .disable::<bevy::gilrs::GilrsPlugin>(),
        )
        .add_plugins(bevy::app::ScheduleRunnerPlugin::run_loop(
            std::time::Duration::from_millis(if road_watch.is_some() { 30 } else { 5 }),
        ));
        presentation::output::target(&mut app, size, false);
        if exercise {
            presentation::output::bind_input(&mut app);
            app.insert_resource(bevy::audio::GlobalVolume::new(bevy::audio::Volume::SILENT));
        }
    } else {
        app.add_plugins(
            plugins.set(WindowPlugin {
                // The primary window must survive a failed save.
                close_when_requested: false,
                primary_window: Some(Window {
                    title: if title.is_empty() {
                        "ANEMOIA".into()
                    } else {
                        format!("ANEMOIA  ·  {title}")
                    },
                    resolution: bevy::window::WindowResolution::new(size.0, size.1)
                        .with_scale_factor_override(1.0),
                    present_mode: if proof_mode {
                        bevy::window::PresentMode::AutoNoVsync
                    } else {
                        bevy::window::PresentMode::AutoVsync
                    },
                    resize_constraints: bevy::window::WindowResizeConstraints {
                        min_width: 640.,
                        min_height: 420.,
                        ..default()
                    },
                    ..default()
                }),
                ..default()
            }),
        );
    }
    if !offscreen {
        app.add_systems(Startup, window_mark).add_systems(
            Last,
            desktop::save_on_close.before(bevy::window::ExitSystems),
        );
        if title.is_empty() {
            app.add_systems(Update, location.after(desktop::walk));
        }
    }
    #[cfg(windows)]
    if !direct && !offscreen {
        presentation::output::target(&mut app, size, true);
        app.add_plugins(compat::plugin);
    }
    app.add_plugins(bevy_egui::EguiPlugin {
        bindless_mode_array_size: None,
        ..default()
    })
    .add_systems(
        Update,
        (controls::sample, desktop::advance, desktop::walk).chain(),
    )
    .add_plugins((presentation::plugin, ui::plugin));
    if app.run().is_error() {
        return Err("Native window exited with an error.".into());
    }
    Ok(())
}

fn window_mark(_: bevy::ecs::system::NonSendMarker, w: Query<Entity, With<Window>>) {
    bevy::winit::WINIT_WINDOWS.with_borrow(|win| {
        for entity in &w {
            if let Some(window) = win.get_window(entity) {
                let icon = winit::window::Icon::from_rgba(emblem::lantern(64), 64, 64).ok();
                window.set_window_icon(icon);
            }
        }
    })
}
fn location(s: Res<Play>, mut w: Single<&mut Window>) {
    let name = if s.panel == desktop::Panel::Title {
        if w.title != "ANEMOIA" {
            w.title = "ANEMOIA".into();
        }
        return;
    } else if let Some(exp) = &s.game.expedition {
        &s.data.road.routes[&exp.route].title
    } else if !s.game.built(first_light::Project::Home) {
        "The meadow"
    } else {
        &s.data.world.get(s.game.here()).unwrap().name
    };
    if !w.title.ends_with(name) {
        w.title = format!("ANEMOIA  ·  {name}");
    }
}
