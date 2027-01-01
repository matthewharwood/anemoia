//! Opt-in GPU check for the single-frame flash reported on the last turn.
//! Read only our own render target. No client window, live profile or desktop input.
use crate::{
    desktop::Play,
    presentation::{self, output::Offscreen},
    ui,
};
use bevy::{
    prelude::*,
    render::gpu_readback::{Readback, ReadbackComplete},
};
use first_light::{Command, Data, Game, Phase};
use std::{fs::File, io::Write, path::PathBuf};

const SIZE: (u32, u32) = (3440, 1440);
const WARMUP: usize = 48;
// Two seconds of combat, four of results, three of walking.
const COUNT: usize = 540;

#[derive(Resource)]
struct Sample {
    number: usize,
    last: Vec<u8>,
    peak: (usize, f32),
    csv: File,
    movie: Option<File>,
}

fn stream(mut cmd: Commands, target: Res<Offscreen>) {
    cmd.spawn(Readback::texture(target.0.clone())).observe(read);
}
fn read(ready: On<ReadbackComplete>, mut frames: ResMut<Sample>) {
    frames.number += 1;
    if frames.number <= WARMUP || frames.number > WARMUP + COUNT {
        return;
    }
    let index = frames.number - WARMUP - 1;
    // Readback rows have 256-byte alignment. Average each 2 × 2 cell
    // to keep the entire 3440 × 1440 field, including narrow HUD glyphs.
    let stride = (SIZE.0 as usize * 4).next_multiple_of(256);
    let data = &ready.event().data;
    assert_eq!(data.len(), stride * SIZE.1 as usize);
    let mut rgb = Vec::with_capacity((SIZE.0 * SIZE.1 * 3 / 4) as usize);
    for pair in data.chunks_exact(2 * stride) {
        let (row, next) = pair.split_at(stride);
        for start in (0..SIZE.0 as usize * 4).step_by(8) {
            for offset in start..start + 3 {
                let a = u16::from(row[offset]) + u16::from(row[offset + 4]);
                let b = u16::from(next[offset]) + u16::from(next[offset + 4]);
                rgb.push(((a + b + 2) / 4) as u8);
            }
        }
    }
    let mean_change = rgb
        .iter()
        .zip(&frames.last)
        .map(|(a, b)| u64::from(a.abs_diff(*b)))
        .sum::<u64>() as f32
        / rgb.len() as f32;
    let light = rgb.iter().map(|v| u64::from(*v)).sum::<u64>() as f32 / rgb.len() as f32;
    writeln!(frames.csv, "{index},{light:.4},{mean_change:.4}").unwrap();
    if let Some(raw) = &mut frames.movie {
        raw.write_all(&rgb).unwrap();
    }
    assert!(
        (10.0..240.0).contains(&light),
        "empty frame {index} with mean {light}"
    );
    if mean_change > frames.peak.1 {
        frames.peak = (index, mean_change);
    }
    frames.last = rgb;
}
fn play_turn(
    frames: Res<Sample>,
    mut play: ResMut<Play>,
    mut exit: MessageWriter<AppExit>,
    mut updates: Local<usize>,
) {
    *updates += 1;
    assert!(*updates < COUNT + WARMUP + 60, "missing GPU readback");
    if frames.number < WARMUP {
        return;
    }
    if frames.number >= WARMUP + COUNT {
        let trip = play.game.expedition.as_ref().unwrap();
        assert!(matches!(trip.phase, Phase::Trail { .. }) && trip.step == 2 && trip.wins == 2);
        println!(
            "Last lantern / {COUNT} consecutive GPU samples. Largest adjacent RGB mean absolute change {:.3}/255 at frame {}.",
            frames.peak.1, frames.peak.0
        );
        // A diagnostic for a broad cut in this fixed rehearsal. No pixel
        // match to a reference video or performance claim is implied.
        assert!(
            frames.peak.1 < 17.,
            "possible cut at frame {}",
            frames.peak.0
        );
        exit.write(AppExit::Success);
        return;
    }
    let now = play.game.time;
    play.progress(1. / 60., now).unwrap();
    assert!(play.passage.is_none());
}

#[test]
#[ignore = "runs the renderer on a real graphics adapter"]
fn last_lantern_has_no_full_frame_cut() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let dir = root.join("evidence").join(format!(
        "last-lantern-{}-{}",
        crate::clock(),
        std::process::id()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    let mut csv = File::create_new(dir.join("frames.csv")).unwrap();
    writeln!(csv, "frame,mean_channel_value,mean_abs_delta").unwrap();
    let movie = std::env::var_os("FIRST_LIGHT_FRAME_DUMP")
        .filter(|v| v == "1")
        .map(|_| File::create_new(dir.join("1720x720.rgb")).unwrap());
    println!("GPU check {}", dir.display());
    let c = Data::bundled().unwrap();
    let mut game = Game::new(&c, 7, 100);
    game.apply(&c, Command::Delve(false)).unwrap();
    let mut probe = game.clone();
    for _ in 0..12_000 {
        let trip = probe.expedition.as_ref().unwrap();
        if trip.step == 1 && matches!(trip.phase, Phase::Crossing { .. }) {
            break;
        }
        probe.advance(&c, 1).unwrap();
    }
    let second_fall = probe.expedition.unwrap();
    assert_eq!(second_fall.wins, 2);
    game.advance(&c, second_fall.tick - 120).unwrap();
    assert_eq!(game.expedition.as_ref().unwrap().phase, Phase::Fight);
    let mut app = App::new();
    app.insert_resource(Play::new(c, game, root.join("content"), None))
        .insert_resource(Sample {
            number: 0,
            last: Vec::new(),
            peak: (0, 0.),
            csv,
            movie,
        })
        .add_plugins(
            DefaultPlugins
                .set(bevy::render::RenderPlugin {
                    synchronous_pipeline_compilation: true,
                    ..default()
                })
                .set(AssetPlugin {
                    file_path: root.join("assets").to_string_lossy().into_owned(),
                    ..default()
                })
                .set(WindowPlugin {
                    primary_window: None,
                    exit_condition: bevy::window::ExitCondition::DontExit,
                    ..default()
                })
                .disable::<bevy::winit::WinitPlugin>()
                .disable::<bevy::gilrs::GilrsPlugin>(),
        )
        .add_plugins(bevy::app::ScheduleRunnerPlugin::run_loop(
            std::time::Duration::from_millis(1),
        ));
    presentation::output::target(&mut app, SIZE, false);
    app.add_plugins(bevy_egui::EguiPlugin {
        bindless_mode_array_size: None,
        ..default()
    })
    .add_plugins((presentation::plugin, ui::plugin))
    .add_systems(Startup, stream)
    .add_systems(Update, play_turn.before(crate::desktop::walk));
    assert!(!app.run().is_error());
}
