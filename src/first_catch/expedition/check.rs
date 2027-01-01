//! Deliberately separate the scripted, hidden-window benchmark from pointer testing.
use super::*;
use bevy::render::view::screenshot::{Screenshot, save_to_disk};
use std::time::Instant;

const BLOCK: usize = 72 + 360;
const VIEWS: [&str; 3] = ["shoulder", "first", "overhead"];
static MATRIX: LazyLock<bool> =
    LazyLock::new(|| std::env::var_os("ANEMOIA_GUARDIAN_MATRIX").is_some());

// Traverse the actual trip to reproduce a live fight with identical carried HP for each view.
fn encounter(stage: u32) -> Trip {
    let mut t = Trip::default();
    t.book.opened = stage;
    t.book.rank = stage;
    t.stage = stage;
    t.act(1);
    for _ in 0..3600 {
        if t.wave == 2 {
            return t;
        }
        t.tick();
    }
    panic!("Party never reached guardian {}", stage + 1);
}

fn summary(camera: usize, times: &[f64; 360]) -> serde_json::Value {
    let mut ms = *times;
    ms.sort_by(f64::total_cmp);
    serde_json::json!({
        "view": VIEWS[camera],
        "fps": 360000. / ms.iter().sum::<f64>(),
        "p50": ms[180], "p95": ms[342], "p99": ms[356], "max": ms[359],
        "ms": times.as_slice()
    })
}

pub(super) fn install(app: &mut App) {
    std::fs::create_dir_all("captures/expedition").unwrap();
    app.insert_resource(GlobalVolume::new(Volume::Linear(0.)))
        .add_systems(Last, evidence.run_if(runtime::free));
}
pub(super) fn script(s: &mut Visit) {
    if *MATRIX {
        let visit = s.frame / BLOCK;
        if visit < 24 && s.frame.is_multiple_of(BLOCK) {
            s.trip = encounter((visit / 3) as u32);
            s.camera = visit % 3;
            s.clock = 0.;
            s.carry = 0.;
        }
        return;
    }
    match s.frame {
        0 => {
            s.dispatch(1);
            s.dispatch(6);
            assert_eq!((s.trip.reason, s.trip.pending), (3, 0));
            s.dispatch(1);
            assert_eq!(s.trip.receipt.reason, 3);
            s.dispatch(1);
        }
        432 | 864 => s.dispatch(10),
        1296 => {
            s.dispatch(1);
            assert_eq!(s.trip.phase, HOLD);
        }
        1332 => {
            s.dispatch(1);
            s.dispatch(12);
            s.dispatch(12);
        }
        _ => {}
    }
    if s.trip.phase == CLAIM {
        assert_eq!(s.trip.reason, 1);
        if s.frame > 1400 && s.frame.is_multiple_of(60) && s.trip.stage < 7 {
            s.dispatch(8);
            s.dispatch(1);
            s.dispatch(5);
            s.dispatch(10);
            s.dispatch(1);
            for _ in 0..s.trip.stage % 3 {
                s.dispatch(14);
            }
        }
    }
}
#[derive(Default)]
struct Samples {
    previous: Option<Instant>,
    times: Vec<f64>,
    last: usize,
    wait: usize,
    boss: u32,
    done: usize,
}
fn evidence(
    mut s: ResMut<Visit>,
    pending: Query<(), With<Screenshot>>,
    mut cmd: Commands,
    mut exit: MessageWriter<AppExit>,
    mut stats: Local<Samples>,
    window: Single<&Window>,
) {
    let now = Instant::now();
    let dt = stats
        .previous
        .replace(now)
        .map_or(0., |p| now.duration_since(p).as_secs_f64() * 1000.);
    let n = s.frame;
    if n == stats.last {
        stats.wait += 1;
        assert!(stats.wait < 2400, "Guardian failed to load");
        return;
    }
    stats.wait = 0;
    stats.last = n;
    let mut save = |name: String| {
        cmd.spawn(Screenshot::primary_window())
            .observe(save_to_disk(format!("captures/expedition/{name}.png")));
    };
    if *MATRIX {
        if n <= 24 * BLOCK {
            let local = (n - 1) % BLOCK;
            let visit = (n - 1) / BLOCK;
            assert_eq!(s.trip.stage as usize, visit / 3);
            assert_eq!(s.camera, visit % 3);
            assert_eq!((s.trip.phase, s.trip.wave), (RUN, 2));
            assert!(s.trip.foe > 0);
            if local >= 72 {
                stats.times.push(dt);
            }
            if local == BLOCK - 1 {
                save(format!("{}-{}", s.trip.stage + 1, VIEWS[s.camera]));
            }
        } else if n > 24 * BLOCK + 12 && pending.is_empty() {
            assert_eq!(stats.times.len(), 24 * 360);
            let views: Vec<_> = stats
                .times
                .as_chunks::<360>()
                .0
                .iter()
                .enumerate()
                .map(|(i, times)| {
                    let mut data = summary(i % 3, times);
                    data["guardian"] = serde_json::json!(PLACES[i / 3].boss);
                    data["stage"] = serde_json::json!(i / 3 + 1);
                    data
                })
                .collect();
            let out = serde_json::json!({"views":views,"warmup":72,"intervals":360,"opening_frames":s.opening_frames,
                "render":[window.physical_width(),window.physical_height()]});
            std::fs::write(
                "captures/expedition/guardians.json",
                serde_json::to_vec_pretty(&out).unwrap(),
            )
            .unwrap();
            println!("All 24 guardian camera passes complete");
            exit.write(AppExit::Success);
        }
        return;
    }
    if n <= 3 * BLOCK {
        let local = (n - 1) % BLOCK;
        if local == 60 {
            save(format!("view-{}", s.camera));
        }
        if local >= 72 {
            stats.times.push(dt);
        }
    }
    if n == 1318 {
        save("hold".into());
    }
    if s.trip.wave == 2 && s.trip.elapsed < 4 && s.trip.beat == 0 && s.trip.stage == 1 {
        assert_eq!(s.trip.path, 1);
        save("spring".into());
    }
    if s.trip.wave == 2 && stats.boss == s.trip.stage && s.trip.beat >= 3 && s.trip.pulse < 5 {
        save(format!("guardian-{}", stats.boss + 1));
        stats.boss += 1;
    }
    if s.trip.stage == 7 && s.trip.phase == CLAIM {
        stats.done += 1;
        if stats.done == 5 {
            save("return".into());
        }
        if stats.done == 15 {
            s.dispatch(8);
            s.dispatch(10);
        }
        if stats.done == 29 {
            save("gift".into());
        }
        if stats.done == 41 {
            s.dispatch(11);
        }
        if stats.done == 50 {
            save("journal".into());
        }
        if stats.done > 64 && pending.is_empty() {
            assert_eq!(stats.boss, 8);
            assert_eq!(s.trip.book.clears, [1; 8]);
            assert_eq!(s.trip.book.gifts, 255);
            assert_eq!(stats.times.len(), 1080);
            let mut views = Vec::new();
            for (i, times) in stats.times.as_chunks::<360>().0.iter().enumerate() {
                views.push(summary(i, times));
            }
            let out = serde_json::json!({
                "views": views, "render": [window.physical_width(),window.physical_height()],
                "opening_frames": s.opening_frames,
                "warmup": 72, "intervals": 360, "result": s.trip
            });
            std::fs::write(
                "captures/expedition/results.json",
                serde_json::to_vec_pretty(&out).unwrap(),
            )
            .unwrap();
            println!("Expedition passed, eight guardian encounters, three cameras");
            exit.write(AppExit::Success);
        }
    }
    assert!(n < 8500, "Expedition stalled");
}
