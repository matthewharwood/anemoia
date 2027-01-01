//! The expedition is an isolated visit to the real Grove. Keep the card's
//! camera, visitor rigs, terrain, lights, listener and display transform.
mod check;
mod hud;
use super::{Encounter, Run, View, runtime, stage};
use anemoia::{
    author,
    expedition::{CAMP, CLAIM, HOLD, RUN, Trip},
};
use bevy::{
    audio::Volume,
    gltf::GltfLoaderSettings,
    prelude::*,
    render::{ExtractSchedule, MainWorld, RenderApp, render_resource::PipelineCache},
    world_serialization::{WorldAsset, WorldInstanceReady},
};
use bevy_egui::EguiPrimaryContextPass;
use std::{
    f32::consts::{FRAC_PI_2, PI},
    path::PathBuf,
    sync::LazyLock,
};

#[derive(serde::Deserialize)]
struct Place {
    place: String,
    boss: String,
    trick: String,
    memory: String,
}
static PLACES: LazyLock<[Place; 8]> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../../assets/arcade/stages.json"))
        .expect("Eight expedition stages")
});
const PARTY: [&str; 3] = ["Venn", "Nella", "Copper"];
const BASE: Vec3 = Vec3::new(7.25, 0.14, -5.75);
const HERO: [Vec3; 3] = [
    Vec3::new(3.93, 0.14, -6.55),
    Vec3::new(3.92, 0.14, -4.95),
    Vec3::new(4.77, 1.52, -5.75),
];
const KEYS: [(KeyCode, u32); 13] = [
    (KeyCode::Space, 1),
    (KeyCode::KeyL, 2),
    (KeyCode::KeyR, 3),
    (KeyCode::KeyD, 4),
    (KeyCode::KeyU, 5),
    (KeyCode::KeyX, 6),
    (KeyCode::KeyE, 7),
    (KeyCode::KeyG, 8),
    (KeyCode::KeyA, 9),
    (KeyCode::KeyC, 10),
    (KeyCode::KeyJ, 11),
    (KeyCode::KeyT, 12),
    (KeyCode::KeyB, 14),
];

#[derive(Resource)]
struct Visit {
    trip: Trip,
    speed: u32,
    camera: usize,
    journal: bool,
    clock: f32,
    carry: f64,
    file: Option<PathBuf>,
    previous: Option<Trip>,
    warning: String,
    frame: usize,
    command: u32,
    loaded: Option<(u32, Entity)>,
    ready: bool,
    loading_seconds: f32,
    warm_frames: u32,
    opening_frames: u32,
}
impl Visit {
    fn open(check: bool) -> Self {
        let mut file = if check {
            None
        } else {
            #[cfg(windows)]
            let home = std::env::var_os("LOCALAPPDATA").map(PathBuf::from);
            #[cfg(not(windows))]
            let home = std::env::home_dir().map(|h| h.join("Library/Application Support"));
            home.map(|base| base.join("Anemoia/expedition-v1.ron"))
        };
        let mut trip = Trip::default();
        let mut previous = None;
        let mut warning = String::new();
        if let Some(path) = &file {
            match std::fs::read(path) {
                Ok(bytes) => match ron::de::from_bytes::<Trip>(&bytes) {
                    Ok(saved) if saved.valid() => {
                        previous = Some(saved.clone());
                        trip = saved;
                    }
                    _ => {
                        warning = "Journal unreadable. Original preserved. Playing without saving."
                            .into();
                        file = None;
                    }
                },
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
                Err(_) => {
                    warning = "Cannot read journal. Playing without saving.".into();
                    file = None;
                }
            }
        } else if !check {
            warning = "No storage available. Playing without saving.".into();
        }
        if trip.phase == RUN {
            trip.phase = HOLD;
        }
        Self {
            trip,
            speed: 1,
            camera: 0,
            journal: false,
            clock: 0.,
            carry: 0.,
            file,
            previous,
            warning,
            frame: 0,
            command: 0,
            loaded: None,
            ready: false,
            loading_seconds: 0.,
            warm_frames: 0,
            opening_frames: 0,
        }
    }
    fn save(&mut self) {
        if let Some(path) = &self.file {
            if !self.trip.valid() {
                self.warning = "Cannot save this visit. Original journal preserved.".into();
                return;
            }
            if self.previous.as_ref() == Some(&self.trip) {
                return;
            }
            let unchanged = match std::fs::read(path) {
                Ok(data) => ron::de::from_bytes::<Trip>(&data)
                    .is_ok_and(|data| Some(&data) == self.previous.as_ref()),
                Err(e) => e.kind() == std::io::ErrorKind::NotFound && self.previous.is_none(),
            };
            if !unchanged {
                self.warning = "Journal changed elsewhere. Reopen to continue that visit.".into();
                self.file = None;
                return;
            }
            self.warning = match author::write(path, &self.trip) {
                Ok(()) => {
                    self.previous = Some(self.trip.clone());
                    String::new()
                }
                Err(e) => {
                    error!("{e}");
                    "Journal not saved. Check storage.".into()
                }
            };
        }
    }
    fn dispatch(&mut self, action: u32) {
        match action {
            10 => self.camera = (self.camera + 1) % 3,
            11 => self.journal = !self.journal,
            12 => self.speed = if self.speed == 4 { 1 } else { self.speed * 2 },
            1..=9 | 14 => {
                self.trip.act(action);
                self.save();
            }
            _ => {}
        }
    }
}

#[derive(Component)]
struct Guard;
#[derive(Component)]
struct Teatime;
#[derive(Component)]
struct Flare(usize, usize);
#[derive(Component)]
struct Weather(usize);
#[derive(Component)]
struct Pivot(String);

pub(super) fn install(app: &mut App) {
    let check = app.world().resource::<Run>().expedition_check;
    app.sub_app_mut(RenderApp)
        .add_systems(ExtractSchedule, observe_opening);
    app.insert_resource(Visit::open(check))
        .add_systems(
            PreUpdate,
            control
                .after(runtime::Advance)
                .run_if(runtime::free)
                .run_if(any_with_component::<Encounter>),
        )
        .add_systems(
            Update,
            animate
                .after(stage::pose)
                .run_if(any_with_component::<Encounter>),
        )
        .add_systems(EguiPrimaryContextPass, hud::draw.run_if(runtime::free));
    if check {
        check::install(app);
    } else {
        app.add_systems(Last, checkpoint_on_close);
    }
}

// WorldInstanceReady only signals spawned entities. The grade, foliage and skin
// pipelines can still be compiling, especially on a cold Windows launch.
const SETTLED: u32 = 12;
const RETRY_AFTER: f32 = 10.;
fn observe_opening(mut main: ResMut<MainWorld>, cache: Res<PipelineCache>) {
    let Some(mut s) = main.get_resource_mut::<Visit>() else {
        return;
    };
    if !s.ready || s.warm_frames >= SETTLED {
        return;
    }
    s.opening_frames += 1;
    if cache.waiting_pipelines().next().is_none() {
        s.warm_frames += 1;
    } else {
        s.warm_frames = 0;
    }
    // An unrelated pending pipeline must not permanently lock the player out.
    if s.opening_frames == 600 && s.warm_frames < SETTLED {
        warn!("Expedition opening timed out waiting for the render queue");
        s.warm_frames = SETTLED;
    }
    if s.warm_frames == SETTLED {
        debug!("Expedition opening settled in {} frames", s.opening_frames);
    }
}

fn checkpoint_on_close(
    mut close: MessageReader<bevy::window::WindowCloseRequested>,
    mut visit: ResMut<Visit>,
) {
    if close.read().next().is_some() {
        visit.save();
    }
}

fn load_guard(cmd: &mut Commands, assets: &AssetServer, root: Entity, s: &mut Visit) {
    if let Some((_, e)) = s.loaded.take() {
        cmd.entity(e).despawn();
    }
    let handle: Handle<WorldAsset> = assets
        .load_builder()
        .with_settings(|g: &mut GltfLoaderSettings| {
            g.load_cameras = false;
            g.load_lights = false;
        })
        .load(GltfAssetLabel::Scene(0).from_asset(format!("arcade/boss{}.glb", s.trip.stage + 1)));
    let entity = cmd
        .spawn((
            ChildOf(root),
            Guard,
            WorldAssetRoot(handle),
            Transform::from_translation(BASE),
            Visibility::Hidden,
        ))
        .observe(
            |event: On<WorldInstanceReady>,
             mut commands: Commands,
             children: Query<&Children>,
             names: Query<&Name>,
             mut visit: ResMut<Visit>| {
                if visit.loaded.map(|v| v.1) != Some(event.entity) {
                    return;
                }
                for e in children.iter_descendants(event.entity) {
                    if let Ok(name) = names.get(e)
                        && matches!(
                            name.as_str(),
                            "Head"
                                | "WingL"
                                | "WingR"
                                | "Tail"
                                | "ForeL"
                                | "ForeR"
                                | "HindL"
                                | "HindR"
                                | "Crown"
                                | "Segment1"
                                | "Segment2"
                                | "Segment3"
                                | "Segment4"
                                | "Segment5"
                                | "Segment6"
                        )
                    {
                        commands.entity(e).insert(Pivot(name.to_string()));
                    }
                }
                visit.ready = true;
            },
        )
        .id();
    s.loaded = Some((s.trip.stage, entity));
    s.ready = false;
    s.loading_seconds = 0.;
}

fn effects(
    cmd: &mut Commands,
    root: Entity,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) {
    let circle = meshes.add(Torus::new(0.993, 1.));
    let bead = meshes.add(Sphere::new(0.036).mesh().ico(1).unwrap());
    for (i, color) in [
        LinearRgba::rgb(220., 86., 19.),
        LinearRgba::rgb(13., 113., 72.),
        LinearRgba::rgb(280., 68., 5.),
        LinearRgba::rgb(9., 220., 157.),
        LinearRgba::rgb(300., 100., 11.),
        LinearRgba::rgb(320., 24., 4.),
    ]
    .iter()
    .enumerate()
    {
        let mat = materials.add(StandardMaterial {
            emissive: *color,
            ..default()
        });
        for n in 0..if i < 2 { 1 } else { 14 } {
            cmd.spawn((
                ChildOf(root),
                Flare(i, n),
                Visibility::Hidden,
                Transform::IDENTITY,
                Mesh3d(if i < 2 { circle.clone() } else { bead.clone() }),
                MeshMaterial3d(mat.clone()),
            ));
        }
    }
    let glints = materials.add(StandardMaterial {
        emissive: LinearRgba::rgb(134., 85., 46.),
        ..default()
    });
    for n in 0..96 {
        cmd.spawn((
            ChildOf(root),
            Weather(n),
            Transform::IDENTITY,
            Visibility::Hidden,
            Mesh3d(bead.clone()),
            MeshMaterial3d(glints.clone()),
        ));
    }
}

#[expect(
    clippy::too_many_arguments,
    reason = "Bevy input, rendering and persistence systems"
)]
fn control(
    mut cmd: Commands,
    mut state: ResMut<Visit>,
    run: Res<Run>,
    mut set: Single<(Entity, &mut Encounter)>,
    mut view: ResMut<View>,
    keys: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
    assets: Res<AssetServer>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut exit: MessageWriter<AppExit>,
) {
    let (root, scene) = &mut *set;
    let s = &mut *state;
    if s.loaded.is_none() {
        effects(&mut cmd, *root, &mut meshes, &mut materials);
        cmd.spawn((
            ChildOf(*root),
            Teatime,
            WorldAssetRoot(assets.load(GltfAssetLabel::Scene(0).from_asset("arcade/cups.glb"))),
            Transform::from_xyz(6.25, 0.14, -4.50),
            Visibility::Hidden,
        ));
    }
    let before = s.camera;
    let action = std::mem::take(&mut s.command);
    if !s.ready || s.warm_frames < SETTLED {
        if !s.ready {
            s.loading_seconds += time.delta_secs();
            if s.loading_seconds >= RETRY_AFTER
                && !run.expedition_check
                && keys.just_pressed(KeyCode::Enter)
            {
                assets.reload(format!("arcade/boss{}.glb", s.trip.stage + 1));
                load_guard(&mut cmd, &assets, *root, s);
            }
        }
        if keys.just_pressed(KeyCode::Escape) && !run.expedition_check {
            exit.write(AppExit::Success);
        }
    } else if run.expedition_check {
        check::script(s);
    } else {
        if keys.just_pressed(KeyCode::Escape) {
            if s.journal {
                s.journal = false;
            } else {
                s.save();
                exit.write(AppExit::Success);
            }
        }
        let action = KEYS
            .iter()
            .find(|(key, _)| keys.just_pressed(*key))
            .map_or(action, |v| v.1);
        s.dispatch(action);
    }
    if s.loaded.is_none_or(|(n, _)| n != s.trip.stage) {
        load_guard(&mut cmd, &assets, *root, s);
    }
    if s.ready && s.warm_frames >= SETTLED {
        let dt = if run.expedition_check {
            1. / 60.
        } else {
            time.delta_secs_f64().min(0.25)
        };
        if s.trip.phase != HOLD {
            s.clock += dt as f32;
        }
        s.carry += dt * 60. * s.speed as f64;
        let old = (s.trip.phase, s.trip.bag, s.trip.ripples);
        while s.carry >= 1. {
            s.trip.tick();
            s.carry -= 1.;
        }
        if old != (s.trip.phase, s.trip.bag, s.trip.ripples) {
            s.save();
            if !run.expedition_check {
                let cue = if s.trip.bag > old.1 { "chime" } else { "rim" };
                cmd.spawn((
                    ChildOf(*root),
                    AudioPlayer::new(assets.load(super::path(&format!("{cue}.ogg")))),
                    PlaybackSettings::DESPAWN.with_volume(Volume::Linear(0.27)),
                ));
            }
        }
        s.frame += 1;
    }
    // A quiet standing interval of the existing hand-authored visit, retargeted below.
    scene.play.t = 46.4 + 0.48 * (s.clock * 1.32).sin();
    scene.play.age = s.clock;
    scene.play.rest = 1.;
    let (eye, aim, fov) = match s.camera {
        1 => (Vec3::new(3.99, 1.56, -5.75), BASE + Vec3::Y * 0.79, 1.08),
        2 => (
            Vec3::new(5.65, 7.6, -5.20),
            Vec3::new(5.65, 0.14, -5.25),
            0.98,
        ),
        _ => (Vec3::new(2.47, 2.03, -6.15), BASE + Vec3::Y * 0.75, 0.92),
    };
    let delta = aim - eye;
    view.orient(
        eye,
        delta.x.atan2(-delta.z),
        delta.y.atan2(delta.xz().length()),
    );
    view.cut = before != s.camera || s.frame < 2;
    view.aperture = 5.6;
    view.focus = delta.length();
    view.fov = fov;
}

fn ally(s: &Visit, i: usize) -> Vec3 {
    let t = &s.trip;
    let lunge = if t.last == i as u32 + 1 {
        (PI * t.pulse as f32 / 30.).sin() * 0.17
    } else {
        0.
    };
    let recoil = if t.target == i as u32 {
        (PI * t.burst as f32 / 38.).sin() * 0.13
    } else {
        0.
    };
    let mut p = HERO[i];
    if t.lead == i as u32 {
        p.x += 0.22;
    }
    p.x += lunge - recoil;
    if i == 2 {
        p.y += 0.13 * (s.clock * 3.8).sin();
        p.z += if s.camera == 1 {
            -0.45 + 0.044 * (s.clock * 1.7).cos()
        } else {
            0.36 + 0.23 * (s.clock * 1.7).cos()
        };
    }
    p
}

// Stage rewrites the local rig tracks each frame, so these offsets never accumulate.
#[expect(
    clippy::too_many_arguments,
    reason = "Independent queries on the Grove and guardian rigs"
)]
fn animate(
    s: Res<Visit>,
    set: Single<&Encounter>,
    mut poses: Query<(&mut Transform, &mut Visibility)>,
    guards: Query<Entity, With<Guard>>,
    cups: Query<Entity, With<Teatime>>,
    flares: Query<(Entity, &Flare)>,
    pivots: Query<(Entity, &Pivot)>,
    weather: Query<(Entity, &Weather)>,
) {
    let t = &s.trip;
    let time = s.clock;
    for e in &cups {
        if let Ok((_, mut show)) = poses.get_mut(e) {
            *show = if t.book.gifts & (1 << t.stage) != 0 {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            };
        }
    }
    let scale = if t.phase == CAMP {
        0.85
    } else {
        [0.40, 0.58, 0.85][t.wave as usize]
    };
    let fade = if t.foe == 0 && t.phase != CAMP {
        (1. - t.elapsed as f32 / 45.).max(0.)
    } else {
        1.
    };
    let kick = (PI * t.burst as f32 / 38.).sin();
    let hit = (PI * t.pulse as f32 / 30.).sin();
    let hover = if matches!(t.stage, 2 | 5) {
        0.34 + 0.095 * (time * 2.4).sin()
    } else {
        0.
    };
    for (e, Weather(n)) in &weather {
        if let Ok((mut pose, mut show)) = poses.get_mut(e) {
            let n = *n as f32;
            let (rate, stretch) = match t.stage {
                1 => (2.6, 7.0),
                2 | 6 => (-0.48, 1.2),
                3 => (0.48, 1.65),
                4 => (-1.25, 2.8),
                5 => (0.17, 1.0),
                _ => (-0.21, 1.0),
            };
            let y = (n * 1.893 - time * rate).rem_euclid(4.);
            let r = 1.55 + 1.8 * (n * 0.618).fract();
            let a = n * 2.39996 + time * 0.077;
            let size = (0.16 + 0.09 * (n + time * 3.).sin()) * (y * (4. - y)).min(1.);
            pose.translation = Vec3::new(6.72 + r * a.cos(), 0.16 + y, -5.75 + r * a.sin());
            pose.scale = Vec3::new(size, size * stretch, size);
            *show = Visibility::Inherited;
        }
    }
    for (n, e) in &set.rig.targets {
        let ch = &set.take.tracks[*n];
        let Ok((mut pose, mut show)) = poses.get_mut(*e) else {
            continue;
        };
        if ch.key == "@"
            && matches!(
                ch.id.as_str(),
                "Left" | "Right" | "Walker" | "Rose" | "Mint"
            )
        {
            *show = Visibility::Hidden;
        }
        if let Some(i) = PARTY.iter().position(|who| *who == ch.id) {
            if ch.key == "@" {
                let angle = FRAC_PI_2 + [-0.21, 0.21, 0.][i];
                pose.translation = ally(&s, i);
                pose.rotation = Quat::from_rotation_y(angle);
                if i == 2 {
                    pose.scale = Vec3::splat(if s.camera == 1 { 1.24 } else { 1.76 });
                }
                *show = if t.hp[i] == 0 && i == 2 {
                    Visibility::Hidden
                } else {
                    Visibility::Inherited
                };
            } else if i == 1 && ch.key == "Pink glass · a captured ripple" {
                // Keep the camera-facing rim clear of Nella’s jaw in her battle pose.
                pose.rotate_local_z(-0.14);
            } else if t.hp[i] == 0 && ch.key == "Head" {
                pose.rotate_local_x(0.55);
            } else if t.last == i as u32 + 1 {
                match ch.key.as_str() {
                    "Chest" => pose.rotate_local_x(0.14 * hit),
                    "ArmR" => pose.rotate_local_x(-0.66 * hit),
                    "ForearmR" => pose.rotate_local_z(-0.36 * hit),
                    _ => {}
                }
            }
        }
    }
    for e in &guards {
        if let Ok((mut pose, mut show)) = poses.get_mut(e) {
            *show = if s.ready && fade > 0. {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            };
            pose.translation = BASE + Vec3::Y * hover + Vec3::X * (0.09 * hit - 0.38 * kick);
            pose.rotation = Quat::from_rotation_y(-FRAC_PI_2 + 0.06 * (time * 1.3).sin())
                * Quat::from_rotation_x(0.15 * kick - 0.07 * hit);
            pose.scale = Vec3::new(1., 1. + 0.015 * (time * 2.71).sin(), 1.) * scale * fade;
        }
    }
    for (e, pivot) in &pivots {
        if let Ok((mut pose, _)) = poses.get_mut(e) {
            let side = if pivot.0.ends_with('L') { 1. } else { -1. };
            pose.rotation = match pivot.0.as_str() {
                "Head" => {
                    Quat::from_rotation_y(0.17 * (time * 1.6).sin())
                        * Quat::from_rotation_x(0.085 * (time * 2.1).sin() - 0.22 * kick)
                }
                "Tail" => Quat::from_rotation_y(0.21 * (time * 3.2).sin()),
                "Crown" => Quat::from_rotation_y((time * 1.3).sin() * 0.07),
                name if name.starts_with("Segment") => Quat::from_rotation_y(
                    0.045 * (2. * time - name.as_bytes()[7] as f32 * 0.6).sin(),
                ),
                name if name.starts_with("Wing") => {
                    Quat::from_rotation_z(side * 0.27 * (time * 4.1).sin())
                }
                _ => Quat::from_rotation_x(side * (kick * 0.32 + 0.018 * (time * 2.1).sin())),
            };
        }
    }
    for (e, Flare(i, n)) in &flares {
        let Ok((mut pose, mut show)) = poses.get_mut(e) else {
            continue;
        };
        let visible = match i {
            0 | 1 => {
                pose.translation = BASE + Vec3::Y * (0.072 + 0.023 * (*i as f32));
                pose.scale =
                    Vec3::splat((1.64 + *i as f32 * 0.16) * scale + 0.035 * (time * 2.).sin());
                s.ready && fade > 0.
            }
            _ => {
                let enemy = *i == 5;
                let source = if enemy { t.target as usize } else { *i - 2 };
                let start = ally(&s, source) + Vec3::Y * if source == 2 { 0. } else { 1.2 };
                let end = BASE + Vec3::Y * (hover + scale * 1.16);
                let progress = if enemy {
                    1. - t.burst as f32 / 38.
                } else {
                    1. - t.pulse as f32 / 30.
                };
                let trail = *n as f32 / 14.;
                let u = ((progress - 0.28 * trail) / 0.72).clamp(0., 1.);
                let k = if enemy { 1. - u } else { u };
                let a = *n as f32 * 2.4;
                pose.translation = start.lerp(end, k)
                    + Vec3::Y * (PI * k).sin() * 0.43
                    + Vec3::new(0., a.cos(), a.sin()) * trail * 0.064;
                let distance = pose.translation.distance(Vec3::new(3.99, 1.56, -5.75));
                let size = if s.camera == 1 {
                    (distance / 2.8).clamp(0.14, 0.82)
                } else {
                    0.8
                };
                pose.scale = Vec3::splat(size * (1. - trail) * (0.75 + 0.55 * (PI * u).sin()));
                t.phase != CLAIM
                    && u > 0.
                    && u < 1.
                    && if enemy {
                        t.burst > 0
                    } else {
                        t.pulse > 0 && t.last == source as u32 + 1
                    }
            }
        };
        *show = if visible {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
    }
}
