//! The first native scene. One authored layout feeds its plants, collision and baked fields.
pub mod fern;
mod light;
pub mod terrain;
pub mod trees;

use crate::{atmosphere, cards::Current, sound};
use anemoia::{author, world::Scene};
use bevy::{
    asset::UntypedHandle,
    prelude::*,
    tasks::{AsyncComputeTaskPool, Task},
};

pub fn plugin(app: &mut App) {
    app.add_plugins((terrain::plugin, trees::plugin, fern::plugin));
}

/// Run condition for systems that animate the scene.
fn active(current: Option<Res<Current>>) -> bool {
    current.is_some_and(|c| c.card.scene == Scene::Grove)
}

/// A field in the assets folder, its size in bytes, and the function that bakes it.
type Bake = (&'static str, usize, fn() -> Vec<u8>);
const BAKES: [Bake; 2] = [
    ("cards/terrain.bin", terrain::FIELD_BYTES, terrain::bake),
    ("cards/air.bin", atmosphere::FIELD_BYTES, atmosphere::bake),
];
pub fn bake() {
    for (path, _, field) in BAKES {
        let bytes = field();
        author::atomic(&author::assets_root().join(path), &bytes).expect("Baking failed");
        println!("Baked {path} ({} bytes)", bytes.len());
    }
}
pub fn stale_bakes() -> impl Iterator<Item = String> {
    let fresh = |path, size| {
        let file = std::fs::metadata(author::assets_root().join(path));
        file.is_ok_and(|f| f.len() == size as u64)
    };
    BAKES
        .into_iter()
        .filter(move |&(path, size, _)| !fresh(path, size))
        .map(|(path, ..)| format!("Grove · Rebuild {path} with --bake-grove and relaunch"))
}

/// Everything the scene reads from the assets folder, apart from its bakes.
pub fn files() -> impl Iterator<Item = String> {
    let shaders = ["shaders/air.wgsl", "shaders/grass.wesl", "trees/bark.wesl"];
    let fixed = shaders.into_iter().chain(trees::TEXTURES);
    let sounds = sound::GROVE.into_iter().map(sound::path);
    fixed.map(String::from).chain(sounds).chain(trees::models())
}
/// Assets to have in memory before the player arrives.
pub fn load(server: &AssetServer) -> impl Iterator<Item = UntypedHandle> {
    let models = trees::models().map(|path| trees::mesh(server, path).untyped());
    let textures = trees::TEXTURES.map(|path| trees::tiling_image(server, path).untyped());
    let sounds = sound::GROVE.map(|name| server.load::<AudioSource>(sound::path(name)).untyped());
    models.chain(textures).chain(sounds)
}

/// Generated meshes and textures.
pub struct Grove {
    lesson: Option<crate::first_catch::Take>,
    ground: terrain::Ground,
    ferns: fern::Ferns,
}
impl Grove {
    /// Grow off the main thread while the player approaches.
    pub fn prepare(lesson: bool) -> Task<Result<Self, String>> {
        let pool = AsyncComputeTaskPool::get();
        let ferns = pool.spawn(async move { fern::prepare_for(lesson) });
        pool.spawn(async move {
            if let Some(error) = stale_bakes().next() {
                return Err(error);
            }
            let ground = terrain::prepare(lesson)?;
            let ferns = ferns.await;
            let lesson = lesson.then(crate::first_catch::Take::load).transpose()?;
            Ok(Self {
                ground,
                ferns,
                lesson,
            })
        })
    }

    pub fn plant(self, world: &mut World, root: Entity) {
        terrain::plant(world, root, self.ground);
        fern::plant(world, root, self.ferns);
        trees::plant(world, root, self.lesson.is_some());
        if let Some(take) = self.lesson {
            crate::first_catch::plant(world, root, take);
        }
        light::plant(world, root);
        sound::plant(world, root);
    }
}
