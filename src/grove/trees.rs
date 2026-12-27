//! Blender-authored forest kit. All positions are in meters, +Y up.
use super::terrain::height;
use crate::{
    kit::{self, Random},
    player::View,
};
use bevy::{
    image::{ImageAddressMode, ImageLoaderSettings, ImageSampler, ImageSamplerDescriptor},
    pbr::{ExtendedMaterial, MaterialExtension},
    prelude::*,
    render::render_resource::AsBindGroup,
    shader::ShaderRef,
};
use std::{
    collections::{BTreeMap, BTreeSet},
    f32::consts::TAU,
    sync::LazyLock,
};

pub fn plugin(app: &mut App) {
    app.add_plugins(MaterialPlugin::<Bark>::default())
        .add_systems(Update, sway.run_if(super::active));
}

// One authored layout feeds collision, placement, the scattering field and the Blender baker.
#[derive(serde::Deserialize)]
struct Layout {
    trunks: Vec<(f32, f32, f32)>,
    variants: BTreeMap<usize, String>,
    suspended: Vec<(f32, f32, f32, f32, f32)>,
}
static LAYOUT: LazyLock<Layout> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../../assets/cards/grove.json")).expect("grove layout")
});
pub fn trunks() -> &'static [(f32, f32, f32)] {
    &LAYOUT.trunks
}

pub const TEXTURES: [&str; 2] = ["textures/bark.png", "textures/moss.png"];
const PARTS: [&str; 2] = ["wood", "leaves"];
fn model(variant: &str, part: &str) -> String {
    format!("trees/{variant}_{part}.glb")
}
/// Every model that `plant` places.
pub fn models() -> impl Iterator<Item = String> {
    let variants = LAYOUT.variants.values().map(String::as_str);
    let unique = BTreeSet::from_iter(variants.chain(["cedar", "distant", "bough", "islet"]));
    let parts = |variant| PARTS.map(|part| model(variant, part));
    unique.into_iter().flat_map(parts)
}
pub fn mesh(server: &AssetServer, model: String) -> Handle<Mesh> {
    let only = GltfAssetLabel::Primitive {
        mesh: 0,
        primitive: 0,
    };
    server.load(only.from_asset(model))
}
pub fn tiling_image(server: &AssetServer, path: &'static str) -> Handle<Image> {
    server
        .load_builder()
        .with_settings(|s: &mut ImageLoaderSettings| {
            s.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
                address_mode_u: ImageAddressMode::Repeat,
                address_mode_v: ImageAddressMode::Repeat,
                ..default()
            });
        })
        .load(path)
}

type Bark = ExtendedMaterial<StandardMaterial, Bryophytes>;

#[derive(Asset, AsBindGroup, Reflect, Debug, Clone)]
struct Bryophytes {
    #[texture(100)]
    #[sampler(101)]
    moss: Handle<Image>,
    #[texture(102)]
    #[sampler(103)]
    bark: Handle<Image>,
}
impl MaterialExtension for Bryophytes {
    fn fragment_shader() -> ShaderRef {
        "trees/bark.wesl".into()
    }
}

#[derive(Component)]
struct Pendulous {
    phase: f32,
    rest: Quat,
}
fn sway(time: Res<Time>, view: Res<View>, mut leaves: Query<(&mut Transform, &Pendulous)>) {
    let t = view.clock(&time);
    for (mut tr, branch) in &mut leaves {
        let a = t * 0.83 + branch.phase;
        tr.rotation =
            branch.rest * Quat::from_rotation_z(0.0026 * a.sin() + 0.0011 * (2.7 * a).sin());
    }
}

pub fn plant(world: &mut World, root: Entity, lesson: bool) {
    let server = world.resource::<AssetServer>().clone();
    let [bark, moss] = TEXTURES.map(|path| tiling_image(&server, path));
    let wood = MeshMaterial3d(kit::add(
        world,
        Bark {
            base: StandardMaterial {
                perceptual_roughness: 0.88,
                reflectance: 0.28,
                ..default()
            },
            extension: Bryophytes { moss, bark },
        },
    ));
    let foliage = MeshMaterial3d(kit::add(
        world,
        StandardMaterial {
            double_sided: true,
            cull_mode: None,
            perceptual_roughness: 0.72,
            diffuse_transmission: 0.24,
            ..default()
        },
    ));
    let mut tree = |variant: &str, x: f32, y: f32, z: f32, yaw: f32, scale: Vec3| {
        let pose = Transform::from_xyz(x, y, z)
            .with_rotation(Quat::from_rotation_y(yaw))
            .with_scale(scale);
        let [timber, leaves] = PARTS.map(|part| Mesh3d(mesh(&server, model(variant, part))));
        world.spawn((ChildOf(root), timber, wood.clone(), pose));
        world.spawn((
            ChildOf(root),
            leaves,
            foliage.clone(),
            pose,
            Pendulous {
                phase: x + z,
                rest: pose.rotation,
            },
        ));
    };

    let layout = if lesson {
        crate::first_catch::trunks()
    } else {
        trunks()
    };
    for (i, &(x, z, r)) in layout.iter().enumerate() {
        let variant = LAYOUT.variants.get(&i).map_or("cedar", String::as_str);
        // The first two trunks frame the portrait shot.
        let (y, yaw) = if i < 2 {
            (0.045, 0.)
        } else {
            (height(x, z) - 0.02, i as f32 * 2.39996)
        };
        tree(variant, x, y, z, yaw, Vec3::new(r, r.max(0.85), r));
    }
    // Stratified jitter on a wide grid continues the forest past the walkable area.
    let mut rng = Random(0x7351_4227);
    for row in -7..=7 {
        for col in -7..=7 {
            let x = (col as f32 + 0.67 * rng.unit() - 0.335) * 4.95;
            let z = (row as f32 + 0.67 * rng.unit() - 0.335) * 4.95;
            if x.abs().max(z.abs()) < 17. || x.hypot(z) > 35. {
                continue;
            }
            let r = 0.32 + rng.unit() * 0.64;
            let yaw = rng.unit() * TAU;
            let scale = Vec3::new(r, 0.88 + 0.48 * rng.unit(), r);
            tree("distant", x, -0.35, z, yaw, scale);
        }
    }
    for &(x, y, z, r, yaw) in &LAYOUT.suspended {
        tree("islet", x, y, z, yaw, Vec3::splat(r));
    }
    tree("bough", 0., 0., 0., 0., Vec3::ONE);
}
