//! Launch modes, fixed capture timelines and frame time reports.
use crate::{
    camera::{PANEL, Panel},
    exercise,
    grove::terrain,
    player::View,
    runtime::{Advance, Game},
};
use bevy::{
    input::InputSystems,
    prelude::*,
    render::view::screenshot::{Screenshot, save_to_disk},
    time::TimeUpdateStrategy,
    window::{MonitorSelection, PresentMode, WindowMode, WindowResolution},
};
use std::{
    f32::consts::{PI, TAU},
    path::PathBuf,
    time::Duration,
};

pub fn plugin(app: &mut App) {
    app.add_systems(Startup, overlay)
        .add_systems(Update, diagnostics);
    // Test-only systems do not participate in ordinary gameplay scheduling.
    let run = app.world().resource::<Run>();
    let mode = run.mode;
    if run.automatic() {
        app.add_systems(Last, capture);
    }
    if mode == Mode::Exercise {
        app.add_systems(Last, exercise::proof);
    }
    if mode == Mode::Film {
        let step = Duration::from_secs_f64(1. / 24.);
        app.insert_resource(TimeUpdateStrategy::ManualDuration(step))
            .init_resource::<exercise::Film>()
            .add_systems(Last, exercise::record_route);
    }
    if matches!(mode, Mode::Walk | Mode::Film) {
        app.add_systems(
            PreUpdate,
            exercise::walk_route.after(InputSystems).before(Advance),
        );
    }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
enum Mode {
    #[default]
    Play,
    Editor,
    EditorCheck,
    Validate,
    Exercise,
    Walk,
    Film,
    Panel,
    Bench,
    Tour,
    Movie,
    Proof,
    Check,
}
const MODES: [(&str, Mode); 12] = [
    ("--editor", Mode::Editor),
    ("--editor-check", Mode::EditorCheck),
    ("--validate-world", Mode::Validate),
    ("--exercise", Mode::Exercise),
    ("--walk-route", Mode::Walk),
    ("--film-route", Mode::Film),
    ("--panel", Mode::Panel),
    ("--bench", Mode::Bench),
    ("--tour", Mode::Tour),
    ("--movie", Mode::Movie),
    ("--proof", Mode::Proof),
    ("--check", Mode::Check),
];

/// Frames to let temporal effects settle before a capture.
const WARM: usize = 72;
/// Length of the 24 fps source movie, and of each timed run.
const LENGTH: usize = 360;

#[derive(Resource, Default)]
pub struct Run {
    mode: Mode,
    pub initial: Option<String>,
    save: Option<PathBuf>,
    source: Option<PathBuf>,
    windowed: bool,
    pub lesson_only: bool,
    pub lesson_check: bool,
    pub lesson_walk: bool,
    pub expedition: bool,
    pub expedition_check: bool,
    pub lesson_film: Option<PathBuf>,
    pub equipped: bool,
    n: usize,
    samples: Vec<f64>,
}

fn campaign_path() -> PathBuf {
    #[cfg(windows)]
    let base = std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
        .or_else(|| std::env::home_dir().map(|home| home.join("AppData/Local")))
        .unwrap_or_else(|| crate::fail("Cannot locate the Windows profile. Use --save PATH."));
    #[cfg(not(windows))]
    let base = PathBuf::from(std::env::var_os("HOME").unwrap_or_default())
        .join("Library/Application Support");

    base.join("Anemoia").join("campaign.ron")
}

impl Run {
    pub fn from_args() -> Self {
        let mut run = Self::default();
        let mut args = std::env::args().skip(1);
        while let Some(arg) = args.next() {
            let mut value = || {
                args.next()
                    .unwrap_or_else(|| crate::fail(&format!("{arg} needs a value")))
            };
            match arg.as_str() {
                "--world" => run.source = Some(value().into()),
                "--save" => run.save = Some(value().into()),
                "--card" => run.initial = Some(value()),
                "--window" => run.windowed = true,
                "--first-catch-film" => {
                    run.lesson_only = true;
                    run.lesson_film = Some(value().into());
                    run.initial = Some("grove".into());
                    run.lesson_check = true;
                    run.windowed = true;
                }
                "--expedition" | "--expedition-check" => {
                    run.initial = Some("grove".into());
                    run.lesson_only = true;
                    run.expedition = true;
                    // A later alias must never turn a check into a live save.
                    run.expedition_check |= arg.ends_with("-check");
                    run.windowed |= run.expedition_check;
                }
                "--first-catch" | "--first-catch-check" | "--first-catch-walk" => {
                    run.initial = Some("grove".into());
                    run.lesson_only = true;
                    run.lesson_walk = arg.ends_with("-walk");
                    run.lesson_check = arg.ends_with("-check") || run.lesson_walk;
                    run.windowed |= run.lesson_check;
                }
                "--equipped" => run.equipped = true,
                other => match MODES.iter().find(|(flag, _)| *flag == other) {
                    Some((_, mode)) if run.mode == Mode::Play => run.mode = *mode,
                    Some(_) => crate::fail("Specify only one launch mode"),
                    None if other.starts_with("-psn_") => {}
                    None => crate::fail(&format!(
                        "Use --window, --card NAME, --expedition, --expedition-check, --first-catch, --first-catch-check, --first-catch-walk, --first-catch-film OUT, --world PATH, --save PATH, --equipped or one of {}",
                        MODES.map(|(flag, _)| flag).join(", ")
                    )),
                },
            }
        }
        if run.expedition && (run.lesson_check || run.save.is_some()) {
            crate::fail("Expedition has its own journal. Launch it separately.");
        }
        if run.lesson_only
            && (run.mode != Mode::Play
                || run.source.is_some()
                || run.initial.as_deref() != Some("grove")
                || (run.lesson_walk && run.lesson_film.is_some()))
        {
            crate::fail("Use the project Grove for First Catch previews");
        }
        if run.mode == Mode::Play
            && run.initial.is_none()
            && run.source.is_none()
            && std::env::current_exe()
                .ok()
                .as_deref()
                .and_then(|p| p.file_stem())
                .is_some_and(|n| n == "Anemoia - First Catch")
        {
            run.initial = Some("grove".into());
            run.lesson_only = true;
            run.windowed = true;
        }
        let studio = || {
            let app = std::env::current_exe().ok()?;
            Some(app.file_stem()? == "Anemoia Studio")
        };
        if run.mode == Mode::Play && cfg!(feature = "editor") && studio() == Some(true) {
            run.mode = Mode::Editor;
        }
        if run.equipped && !run.timed() {
            crate::fail("--equipped requires --panel or --bench");
        }
        if run.editor() && !cfg!(feature = "editor") {
            crate::fail("The editor requires cargo run --release --features editor -- --editor");
        }
        if run.automatic() || run.exercise() {
            std::fs::create_dir_all("captures").unwrap();
        }
        run
    }
    /// Custom maps, the card editor and the historical capture targets retain their own framing.
    pub fn lesson(&self) -> bool {
        self.mode == Mode::Play && self.source.is_none()
    }
    pub fn editor(&self) -> bool {
        matches!(self.mode, Mode::Editor | Mode::EditorCheck)
    }
    #[cfg(feature = "editor")]
    pub fn editor_check(&self) -> bool {
        self.mode == Mode::EditorCheck
    }
    /// Scripted play through the real input and travel systems.
    pub fn exercise(&self) -> bool {
        matches!(
            self.mode,
            Mode::Exercise | Mode::EditorCheck | Mode::Walk | Mode::Film
        )
    }
    pub fn validate(&self) -> bool {
        self.mode == Mode::Validate
    }
    /// Only the scripted walk synthesizes its own movement in an invisible window.
    pub fn hidden_walk(&self, window: &Window) -> bool {
        self.mode == Mode::Walk && !window.visible
    }
    pub fn panel(&self) -> bool {
        self.mode == Mode::Panel
    }
    fn timed(&self) -> bool {
        matches!(self.mode, Mode::Panel | Mode::Bench)
    }
    fn stills(&self) -> bool {
        matches!(self.mode, Mode::Proof | Mode::Check)
    }
    /// Unattended captures of the grove, without story, saves or input.
    pub fn automatic(&self) -> bool {
        self.timed() || self.stills() || matches!(self.mode, Mode::Tour | Mode::Movie)
    }
    /// Previews, captures and custom worlds never touch the campaign. Only play, or an
    /// exercise with an explicit `--save`, writes progress.
    pub fn save_path(&self) -> Option<PathBuf> {
        match self.mode {
            Mode::Play if self.initial.is_some() => None,
            Mode::Play if self.source.is_none() => {
                Some(self.save.clone().unwrap_or_else(campaign_path))
            }
            Mode::Play | Mode::Exercise => self.save.clone(),
            _ => None,
        }
    }
    pub fn world_path(&self) -> PathBuf {
        let default = || anemoia::author::assets_root().join("world.ron");
        self.source.clone().unwrap_or_else(default)
    }
    pub fn window(&self) -> Window {
        let mut window = Window {
            title: "Anemoia".into(),
            ..default()
        };
        window.resolution = match self.mode {
            Mode::Editor | Mode::EditorCheck => {
                window.title = "Anemoia   /   Card studio".into();
                WindowResolution::new(1420, 868)
            }
            Mode::Exercise => WindowResolution::new(1120, 700),
            Mode::Play | Mode::Walk if self.windowed => WindowResolution::new(1080, 675),
            Mode::Play | Mode::Walk | Mode::Bench => {
                window.mode = WindowMode::BorderlessFullscreen(MonitorSelection::Primary);
                default()
            }
            Mode::Tour | Mode::Film => WindowResolution::new(960, 600),
            _ => WindowResolution::new(360, 640),
        };
        if self.expedition_check {
            window.resolution = WindowResolution::new(1920, 1200).with_scale_factor_override(1.);
        }
        if self.expedition_check
            || (self.lesson_check || self.automatic() || self.exercise())
                && std::env::var_os("ANEMOIA_HIDE_CHECK").is_some()
        {
            window.visible = false;
            window.focused = false;
            if self.stills() {
                window.resolution = WindowResolution::new(720, 1280).with_scale_factor_override(1.);
            }
            if self.mode == Mode::Walk {
                window.mode = WindowMode::Windowed;
                window.resolution =
                    WindowResolution::new(3456, 2160).with_scale_factor_override(1.);
            }
        }
        if self.automatic() || self.lesson_walk || self.expedition_check {
            window.present_mode = PresentMode::AutoNoVsync;
        }
        window
    }
    fn frame(&self) -> usize {
        self.n.saturating_sub(WARM)
    }
    /// Source frames to compare, each held for ten rendered frames.
    fn frames(&self) -> &'static [usize] {
        if self.mode == Mode::Check {
            &[0, 102, 181, 236, 311]
        } else {
            &[
                0, 24, 48, 72, 96, 120, 132, 144, 156, 168, 180, 192, 216, 240, 264, 288, 312, 336,
                359,
            ]
        }
    }
    pub fn playhead(&self) -> Option<f32> {
        let f = self.frame();
        let frame = if self.stills() {
            *self.frames().get(f / 10).unwrap_or(&(LENGTH - 1))
        } else if self.mode == Mode::Movie {
            f.min(LENGTH - 1)
        } else {
            return None;
        };
        Some(frame as f32 / 24.)
    }
    pub fn cut(&self) -> bool {
        self.stills() && self.frame().is_multiple_of(10)
    }
    pub fn tour(&self) -> Option<(Vec3, f32, f32)> {
        if !self.timed() && self.mode != Mode::Tour {
            return None;
        }
        let t = self.frame().min(LENGTH - 1) as f32 / (LENGTH - 1) as f32;
        let x = 0.64 * (t * PI).sin();
        let z = -7. * t;
        Some((
            Vec3::new(x, 1.34 + terrain::floor(x, z), z),
            t * TAU - 0.23 * (t * TAU).sin(),
            -0.12 - 0.18 * (t * (2. * TAU)).sin(),
        ))
    }
}

#[derive(Component)]
struct Hud;
fn overlay(mut cmd: Commands) {
    cmd.spawn((
        Hud,
        Text::new(""),
        TextFont {
            font_size: FontSize::Px(14.),
            ..default()
        },
        Node {
            position_type: PositionType::Absolute,
            top: px(16.),
            left: px(16.),
            ..default()
        },
        ZIndex(1),
    ));
}
fn diagnostics(
    keys: Res<ButtonInput<KeyCode>>,
    mut shown: Local<bool>,
    time: Res<Time<Real>>,
    mut hud: Single<&mut Text, With<Hud>>,
    v: Res<View>,
) {
    *shown ^= keys.just_pressed(KeyCode::F3);
    if *shown {
        hud.0 = format!(
            "{:.1} FPS   {:.1?} m   focus {:.2} m    f/{:.1}",
            1. / time.delta_secs(),
            v.position,
            v.focus,
            v.aperture
        );
    } else if !hud.0.is_empty() {
        hud.0.clear();
    }
}

/// Mean and 95th percentile. Sorts the samples.
pub fn summary(samples: &mut [f64]) -> (f64, f64) {
    let mean = samples.iter().sum::<f64>() / samples.len() as f64;
    samples.sort_by(f64::total_cmp);
    (mean, samples[samples.len() * 95 / 100])
}

#[expect(
    clippy::too_many_arguments,
    reason = "Bevy window capture and benchmark inputs"
)]
fn capture(
    game: Res<Game>,
    panel: Option<Res<Panel>>,
    mut preroll: Local<usize>,
    mut commands: Commands,
    mut run: ResMut<Run>,
    time: Res<Time<Real>>,
    mut exit: MessageWriter<AppExit>,
    window: Single<&Window>,
) {
    if !game.free() {
        return;
    }
    // The hidden Windows swapchain can present before shaders finish compiling.
    // Let both builds settle on frame zero before the usual 72+360 timing run.
    if panel.is_some() && *preroll < 90 && std::env::var_os("ANEMOIA_PANEL_PREROLL").is_some() {
        *preroll += 1;
        return;
    }
    let mut save = |shot: Screenshot, name: String| {
        commands
            .spawn(shot)
            .observe(save_to_disk(format!("captures/{name}.png")));
    };
    let prefix = if run.equipped { "equipped-" } else { "" };
    if run.n == WARM / 2
        && let Some(panel) = &panel
    {
        save(Screenshot::image(panel.0.clone()), format!("{prefix}panel"));
    }
    if run.n == WARM {
        if panel.is_some() {
            println!("PANEL offscreen {}x{}", PANEL.x, PANEL.y);
        } else {
            let size = window.physical_size();
            println!("RENDER {}x{}", size.x, size.y);
        }
    }
    let f = run.frame();
    let total = if run.stills() {
        run.frames().len() * 10
    } else {
        LENGTH
    };
    if run.n >= WARM && f < total {
        let still = match run.mode {
            Mode::Movie => Some(format!("movie-{f:03}")),
            Mode::Tour => Some(format!("tour-{f:03}")),
            _ if run.timed() => {
                run.samples.push(time.delta_secs_f64() * 1000.);
                None
            }
            _ => (f % 10 == 9).then(|| format!("ref-{:03}", run.frames()[f / 10])),
        };
        if let Some(name) = still {
            save(Screenshot::primary_window(), name);
        }
    }
    if f == total + 18 {
        if run.timed() {
            let kind = if run.panel() { "panel" } else { "frame" };
            let report: String = run.samples.iter().map(|v| format!("{v}\n")).collect();
            std::fs::write(format!("captures/{prefix}{kind}-times.csv"), report).unwrap();
            let (mean, p95) = summary(&mut run.samples);
            println!(
                "BENCH {total} frames   {:.2} fps   mean {mean:.2}ms   p95 {p95:.2}ms",
                1000. / mean
            );
        }
        exit.write(AppExit::Success);
    }
    run.n += 1;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn campaign_uses_user_storage_and_previews_leave_it_alone() {
        let mut run = Run::default();
        let path = run.save_path().unwrap();
        assert!(path.ends_with("Anemoia/campaign.ron"));
        #[cfg(windows)]
        {
            assert!(path.is_absolute());
            if let Some(local) = std::env::var_os("LOCALAPPDATA").map(PathBuf::from)
                && local.is_absolute()
            {
                assert_eq!(path, local.join("Anemoia/campaign.ron"));
            }
        }
        #[cfg(target_os = "macos")]
        assert!(path.ends_with("Library/Application Support/Anemoia/campaign.ron"));
        run.save = Some(PathBuf::from("second.ron"));
        assert_eq!(run.save_path(), run.save);
        run.initial = Some("grove".into());
        assert_eq!(run.save_path(), None);
        run.initial = None;
        run.mode = Mode::Editor;
        assert_eq!(run.save_path(), None);
    }
}
