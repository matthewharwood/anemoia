//! First Catch · the live Grove. The browser exports metre-scale, local
//! bone motion. Picking, navigation, visibility, progress and lighting run
//! in Bevy. Each scene owns its own rig, voices and entry-volume latch.
mod expedition;
mod film;
mod gait;
mod hud;
mod play;
mod proof;
mod stage;
mod surface;
mod take;
mod trail;

use crate::{
    cards::Current,
    player::View,
    runtime::{self, Game},
    validation::Run,
};
use anemoia::{
    collection::Lesson,
    volumes::{Shape, Volume},
    world::{Card, CardId, Scene},
};
use bevy::prelude::*;
use bevy_egui::EguiPrimaryContextPass;
use std::sync::LazyLock;
pub(crate) use take::Take;

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
struct Site {
    card: CardId,
    origin: [f32; 3],
    yaw_degrees: f32,
    approach: Approach,
    relocate_trees: Vec<(usize, f32, f32)>,
    plus_ferns: Vec<(f32, f32, f32)>,
}
#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
struct Approach {
    center: [f32; 3],
    radius: f32,
    half_height: f32,
    margin: f32,
}
static SITE: LazyLock<Site> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../assets/encounters/grove.json"))
        .expect("Invalid Last Stop site")
});
static ENTRY: LazyLock<Volume> = LazyLock::new(|| {
    let a = &SITE.approach;
    let center = Vec3::from_array(SITE.origin)
        + Quat::from_rotation_y(SITE.yaw_degrees.to_radians()) * Vec3::from_array(a.center);
    Volume {
        center: center.to_array(),
        shape: Shape::Cylinder {
            radius: a.radius,
            half_height: a.half_height,
        },
        margin: a.margin,
    }
});
static TRUNKS: LazyLock<Vec<(f32, f32, f32)>> = LazyLock::new(|| {
    let mut t = crate::grove::trees::trunks().to_vec();
    for &(i, x, z) in &SITE.relocate_trees {
        t[i] = (x, z, t[i].2);
    }
    t
});
pub fn trunks() -> &'static [(f32, f32, f32)] {
    &TRUNKS
}
pub fn ferns() -> &'static [(f32, f32, f32)] {
    &SITE.plus_ferns
}
pub fn in_clearing(x: f32, z: f32) -> bool {
    x > 1.5 && x < 16.4 && (z - SITE.origin[2]).abs() < if x > 8.2 { 4. } else { 1.5 }
}
pub fn is_home(card: &Card) -> bool {
    card.scene == Scene::Grove && card.id == SITE.card
}
pub fn legacy(current: Option<Res<Current>>, run: Res<Run>) -> bool {
    !run.lesson() || current.is_none_or(|c| !is_home(&c.card))
}
pub const MODELS: [(&str, &str); 9] = [
    ("Cabin", "Carriage.glb"),
    ("Venn", "Venn.glb"),
    ("Nella", "Nella.glb"),
    ("Left", "Hand.glb"),
    ("Right", "Hand.glb"),
    ("Walker", "Walker.glb"),
    ("Rose", "Vessel.glb"),
    ("Mint", "Vessel.glb"),
    ("Copper", "Copper.glb"),
];
#[derive(Component)]
pub struct Member {
    pub root: Entity,
    pub id: &'static str,
}
pub fn path(name: &str) -> String {
    format!("encounters/first-catch/{name}")
}
pub fn sounds() -> impl Iterator<Item = String> {
    [
        "line1", "line2", "line3", "line4", "line5", "line6", "line7", "wing", "chime", "rim",
        "fold", "catch",
    ]
    .into_iter()
    .map(|n| path(&format!("{n}.ogg")))
}
pub const DETAIL: [&str; 5] = [
    "Venn-face.png",
    "Nella-face.png",
    "grain.png",
    "pores.png",
    "linen.png",
];
pub fn files() -> impl Iterator<Item = String> {
    [
        "FirstCatch.bin",
        "FirstCatch.json",
        "speech.json",
        "Grove.rgba",
    ]
    .into_iter()
    .map(path)
    .chain(MODELS.into_iter().map(|(_, p)| path(p)))
    .chain(sounds())
    .chain(DETAIL.into_iter().map(path))
    .chain([path("visitor.wesl")])
}

#[derive(Component)]
struct Encounter {
    take: Take,
    rig: stage::Rig,
    play: play::Player,
}
pub fn plant(world: &mut World, root: Entity, take: Take) {
    let mut cameras = world.query_filtered::<Entity, With<crate::camera::MainEye>>();
    let eye = cameras.single(world).unwrap();
    world
        .entity_mut(eye)
        .insert(bevy::pbr::ScreenSpaceTransmission::default());
    let rig = stage::Rig::bind(world, root, &take);
    let play = play::Player::new(
        world.resource::<View>(),
        world.resource::<Run>().lesson_check && !world.resource::<Run>().lesson_walk,
    );
    world.entity_mut(root).insert(Encounter { take, rig, play });
}
pub fn plugin(app: &mut App) {
    if !app.world().resource::<Run>().lesson() {
        return;
    }
    app.add_plugins(MaterialPlugin::<surface::Skin>::default())
        .add_systems(
            Update,
            surface::expressions
                .after(stage::pose)
                .run_if(any_with_component::<Encounter>),
        );
    app.add_systems(
        Update,
        stage::pose
            .before(runtime::interact)
            .run_if(any_with_component::<Encounter>),
    );
    if app.world().resource::<Run>().expedition {
        expedition::install(app);
        return;
    }
    app.add_systems(
        PreUpdate,
        play::control
            .after(runtime::Advance)
            .run_if(runtime::free)
            .run_if(any_with_component::<Encounter>),
    )
    .add_systems(
        EguiPrimaryContextPass,
        hud::draw
            .run_if(any_with_component::<Encounter>)
            .run_if(runtime::free),
    );
    if app.world().resource::<Run>().lesson_check {
        app.insert_resource(GlobalVolume::new(bevy::audio::Volume::Linear(0.)));
        if let Some(path) = app.world().resource::<Run>().lesson_film.clone() {
            film::install(app, path);
        } else if app.world().resource::<Run>().lesson_walk {
            play::visit::install(app);
        } else {
            app.add_systems(
                Last,
                proof::check
                    .run_if(runtime::free)
                    .run_if(any_with_component::<Encounter>),
            );
        }
    }
}
