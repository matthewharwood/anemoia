//! A deliberately impatient second visitor. Follow the live cursor path
//! instead of resampling the director's camera, and validate the reward.
use super::{Action, Lesson, Player, Take, Target, View, aim, pick, slot, turn};
use crate::{
    camera::Panel,
    first_catch::Encounter,
    runtime::{self, Game},
};
use bevy::{
    prelude::*,
    render::view::screenshot::{Screenshot, save_to_disk},
    time::TimeUpdateStrategy,
};
use std::time::{Duration, Instant};

pub(crate) fn install(app: &mut App) {
    app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f64(
        1. / 60.,
    )))
    .add_systems(
        Last,
        evidence
            .run_if(runtime::free)
            .run_if(any_with_component::<Encounter>),
    );
}
pub(super) fn step(p: &mut Player, t: &Take, v: &View, size: Vec2, dt: f32) {
    use Lesson::*;
    assert!(
        !p.guided && p.age < 68.,
        "free walk stalled at {:?}, {}s",
        p.phase,
        p.t
    );
    if p.age < 2.3 {
        p.pitch = (p.pitch - dt * 2.6).max(-1.52);
        return;
    }
    let (name, offset, expected) = match (p.proof, p.phase) {
        (0, Waiting) => ("Copper", 0., Target::Follow),
        (1, Offered) if p.t > t.mark(Offered) + 1.06 => ("Rose", 0., Target::Object(Action::Jar)),
        (2, Borrowed) => ("", 0., Target::Object(Action::Pocket)),
        (3, Equipped) if p.t > t.mark(Equipped) + 0.98 => {
            ("Copper", 0., Target::Object(Action::Butterfly))
        }
        (4, Filled) if p.t > t.mark(Filled) + 1.54 => {
            ("Venn", 1.28, Target::Object(Action::Collector))
        }
        (5, Reward) if p.t > t.mark(Reward) + 0.94 => ("Mint", 0., Target::Object(Action::Gift)),
        _ => return,
    };
    let point = if name.is_empty() {
        slot()
    } else {
        let d = t.root(name, p.t).translation + Vec3::Y * offset - v.position;
        let (y, x) = aim(d);
        p.auto_turn = false;
        let step = dt * 3.85;
        p.yaw += turn(p.yaw, y).clamp(-step, step);
        p.pitch += (x - p.pitch).clamp(-step, step);
        let q = v.rotation().inverse() * d;
        if q.z >= -0.04 {
            return;
        }
        let pixel = size * 0.5 + Vec2::new(q.x, -q.y) * size.y / (-2. * q.z * (v.fov * 0.5).tan());
        if pixel.distance(size * 0.5) > size.y * 0.115 {
            return;
        }
        pixel
    };
    assert_eq!(pick(t, p, v, size, point), Some(expected));
    p.queue_click(t, v, size, point);
    p.proof += 1;
    info!("Player · click {} at {:.2}s · {expected:?}", p.proof, p.age);
}
#[derive(Default)]
struct Profile {
    last: Option<Instant>,
    delta: Vec<f32>,
    previous: Lesson,
    frames: u32,
    shots: u32,
}
fn evidence(
    panel: Res<Panel>,
    scene: Single<&Encounter>,
    game: Res<Game>,
    mut state: Local<Profile>,
    pending: Query<(), With<Screenshot>>,
    mut cmd: Commands,
    mut exit: MessageWriter<AppExit>,
) {
    let p = &scene.play;
    let now = Instant::now();
    if let Some(before) = state.last.replace(now)
        && p.age > 1.
    {
        state
            .delta
            .push(now.duration_since(before).as_secs_f32() * 1000.);
    }
    if state.previous != p.phase {
        state.previous = p.phase;
        state.frames = 0;
    }
    state.frames += 1;
    let shot = match p.phase {
        Lesson::Waiting => {
            if state.frames < 180 {
                89
            } else {
                640
            }
        }
        Lesson::Receiving | Lesson::Catching | Lesson::Taking | Lesson::Returning => 53,
        Lesson::Borrowed => 1,
        Lesson::Complete => {
            if state.frames < 200 {
                52
            } else {
                331
            }
        }
        _ => 33,
    };
    if state.frames == shot {
        let dir = "captures/first-catch-play";
        std::fs::create_dir_all(dir).expect("capture directory");
        let name = format!("{dir}/{:02}-{:?}.png", state.shots, p.phase);
        cmd.spawn(Screenshot::image(panel.0.clone()))
            .observe(save_to_disk(name));
        state.shots += 1;
    }
    if p.phase == Lesson::Complete && state.frames >= 355 && pending.is_empty() {
        assert_eq!(p.proof, 6);
        assert!(game.state.flags.contains("grove.first-catch"));
        assert!(
            game.state.inventory.contains("jar.empty")
                && !game.state.inventory.contains("jar.loan")
                && !game.state.inventory.contains("jar.copper-butterfly")
        );
        assert!(state.shots >= 11);
        let ms = &mut state.delta;
        ms.sort_by(f32::total_cmp);
        let n = ms.len();
        let report = serde_json::json!({
            "test":"First Catch · unscripted camera · pointer targets",
            "render":[1920,1200],"clicks":p.proof,"phase":"complete","pocket":"jar.empty",
            "simulation_seconds":p.age,"sample_count":n,"excluded_initial_seconds":1,
            "wall_fps":(n as f32*1000.) / ms.iter().sum::<f32>(),
            "frame_ms_median":ms[n/2],"frame_ms_p95":ms[n*95/100],"frame_ms_p99":ms[n*99/100],"frame_ms_max":ms[n-1]
        });
        println!("{report}");
        std::fs::write(
            "captures/first-catch-play/visit.json",
            serde_json::to_string_pretty(&report).unwrap(),
        )
        .expect("walk report");
        exit.write(AppExit::Success);
    }
}
