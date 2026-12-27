//! All sounds are local, independent takes. No network services at runtime.
use crate::{
    cards::Current,
    grove::fern::FernMotion,
    kit::Random,
    player::View,
    runtime::{Game, Page},
};
use anemoia::world::Scene;
use bevy::{
    audio::{SpatialScale, Volume},
    prelude::*,
};
use std::f32::consts::TAU;

/// Takes heard in the native grove. Other cards only need `room0` to `room3`.
pub const GROVE: [&str; 9] = [
    "canopy", "leaves", "bird", "drop", "fern", "step0", "step1", "step2", "step3",
];
pub fn path(name: &str) -> String {
    format!("sounds/{name}.ogg")
}

#[derive(Message)]
pub struct Brush(pub Vec3);

pub fn plugin(app: &mut App) {
    app.add_message::<Brush>()
        .add_systems(PostUpdate, foley.after(FernMotion));
}

fn spatial(settings: PlaybackSettings, gain: f32) -> PlaybackSettings {
    settings
        .with_spatial(true)
        .with_spatial_scale(SpatialScale::new(0.32))
        .with_volume(Volume::Linear(gain))
}

pub fn plant(world: &mut World, root: Entity) {
    let [canopy, leaves] = ["canopy", "leaves"].map(|name| {
        let take = world.resource::<AssetServer>().load(path(name));
        AudioPlayer::<AudioSource>(take)
    });
    let ambience = PlaybackSettings::LOOP.with_volume(Volume::Linear(0.40));
    world.spawn((ChildOf(root), canopy, ambience));
    for (i, (x, z)) in [
        (-4., -4.),
        (5., -7.),
        (-9., 7.),
        (8., 8.),
        (-7., -13.),
        (11., -13.),
    ]
    .into_iter()
    .enumerate()
    {
        world.spawn((
            ChildOf(root),
            leaves.clone(),
            spatial(PlaybackSettings::LOOP, 0.18).with_speed(0.79 + i as f32 * 0.071),
            Transform::from_xyz(x, 3., z),
        ));
    }
}

struct Mix {
    owner: Entity,
    last: Vec3,
    stride: f32,
    step: usize,
    next_call: f32,
    rng: Random,
}

#[expect(
    clippy::too_many_arguments,
    reason = "Bevy system parameters separate local mix state from shared assets and messages"
)]
fn foley(
    active: If<Res<Current>>,
    game: Res<Game>,
    mut commands: Commands,
    assets: Res<AssetServer>,
    view: Res<View>,
    time: Res<Time>,
    mut brushes: MessageReader<Brush>,
    mut mix: Local<Option<Mix>>,
) {
    let root = active.root;
    let grove = active.card.scene == Scene::Grove;
    if mix.as_ref().is_none_or(|mix| mix.owner != root) {
        *mix = Some(Mix {
            owner: root,
            last: view.position,
            stride: 0.,
            step: 0,
            next_call: 0.,
            rng: Random(0),
        });
    }
    let mix = mix.as_mut().unwrap();
    let last = std::mem::replace(&mut mix.last, view.position);
    if game.page != Page::Play {
        return;
    }
    let mut play = |name: &str, position: Vec3, gain: f32, speed: f32| {
        commands.spawn((
            ChildOf(root),
            AudioPlayer::new(assets.load(path(name))),
            spatial(PlaybackSettings::DESPAWN, gain).with_speed(speed),
            Transform::from_translation(position),
        ));
    };
    for Brush(position) in brushes.read() {
        play("fern", *position, 0.34, mix.rng.range(0.94, 1.06));
    }
    let distance = (view.position - last).xz().length();
    if distance < 0.5 {
        mix.stride += distance;
    }
    if mix.stride > 0.66 {
        mix.stride -= 0.66;
        let take = format!("{}{}", if grove { "step" } else { "room" }, mix.step % 4);
        let foot = view.position - Vec3::Y * 1.1;
        play(&take, foot, 0.42, mix.rng.range(0.90, 1.06));
        mix.step += 1;
    }
    if grove && time.elapsed_secs() > mix.next_call {
        mix.next_call = time.elapsed_secs() + mix.rng.range(4., 13.);
        let (sin, cos) = (mix.rng.unit() * TAU).sin_cos();
        let (name, reach, gain) = if mix.rng.unit() > 0.56 {
            ("bird", 6., 0.12)
        } else {
            ("drop", 2.2, 0.13)
        };
        let at = view.position + Vec3::new(cos, 0.35, sin) * reach;
        play(name, at, gain, mix.rng.range(0.85, 1.15));
    }
}
