//! All GPU, audio and entity ownership for a card is bounded by its root.
//! Prepared scenes stay hidden and silent until every dependency has resolved.
use crate::{
    atmosphere,
    camera::{MainEye, NEAR},
    grove::{self, Grove},
    kit,
    player::{self, View},
    runtime::Game,
    sound,
    validation::Run,
};
use anemoia::{
    author,
    world::{Asset as Kind, Card, CardId, Entry, Prop, Scene, Source},
};
use bevy::{
    asset::{RecursiveDependencyLoadState as Loading, UntypedHandle},
    audio::{SpatialScale, Volume},
    camera::Exposure,
    gltf::GltfLoaderSettings,
    prelude::*,
    tasks::{Task, futures::check_ready},
    world_serialization::{WorldAsset, WorldInstanceReady},
};
use std::time::{Duration, Instant};

#[derive(Component)]
pub struct CardRoot;
#[derive(Component)]
struct Instantiated;
#[derive(Component)]
pub struct Layer {
    index: usize,
    active: bool,
    sound: Option<Entity>,
}

#[derive(Resource)]
pub struct Current {
    pub root: Entity,
    pub card: Card,
    /// Props spin and bob from the moment of arrival.
    pub origin: Duration,
}
pub fn validate_assets(source: &Source, strict: bool) -> Vec<String> {
    let root = author::assets_root();
    let mut errors = author::check_assets(source, &root, strict);
    let mut required = vec!["shaders/grade.wgsl".to_owned()];
    if source.cards.iter().any(|c| c.scene != Scene::Grove) {
        required.extend((0..4).map(|i| sound::path(&format!("room{i}"))));
    }
    if source.cards.iter().any(|c| c.scene == Scene::Grove) {
        errors.extend(grove::stale_bakes());
        required.extend(grove::files());
        if source.cards.iter().any(crate::first_catch::is_home) {
            required.extend(crate::first_catch::files());
        }
    }
    required.retain(|path| !root.join(path).is_file());
    errors.extend(required.into_iter().map(|path| format!("Missing {path}")));
    for card in &source.cards {
        for entry in card.entries.iter().filter(|e| !clear_of_trees(card, e)) {
            errors.push(format!(
                "{} · Tree obstructs arrival {}",
                card.name, entry.key
            ));
        }
    }
    errors
}
fn clear_of_trees(c: &Card, entry: &Entry) -> bool {
    let p = Vec3::from_array(entry.at).xz();
    c.scene != Scene::Grove || player::avoid_trees(p).distance(p) < 0.001
}
pub fn allow_spawn(c: &Card, entry: &Entry) -> bool {
    c.valid_spawn(entry.at) && clear_of_trees(c, entry)
}

fn transform(p: &Prop) -> Transform {
    let [x, y, z] = p.rotation.map(f32::to_radians);
    Transform::from_translation(Vec3::from_array(p.at))
        .with_scale(Vec3::from_array(p.scale))
        .with_rotation(Quat::from_euler(EulerRot::YXZ, y, x, z))
}

fn solid(
    world: &mut World,
    parent: Entity,
    shape: Mesh,
    material: StandardMaterial,
    pose: Transform,
) {
    let mesh = Mesh3d(kit::add(world, shape));
    let material = MeshMaterial3d(kit::add(world, material));
    world.spawn((ChildOf(parent), mesh, material, pose));
}

/// A small parametric plaster room for blocking out entirely new cards.
fn studio(world: &mut World, root: Entity, c: &Card) {
    let [x, z] = c.bounds.center();
    let [w, d] = c.bounds.size();
    let mut block = |at: Vec3, size: Vec3, tint: [f32; 3]| {
        let tint = Color::srgb_from_array(tint).into();
        let pose = Transform::from_translation(at);
        solid(world, root, Cuboid::from_size(size).into(), tint, pose);
    };
    block(
        Vec3::new(x, -0.055, z),
        Vec3::new(w + 0.8, 0.1, d + 0.8),
        [0.37, 0.39, 0.42],
    );
    for f in [-1., 1.] {
        block(
            Vec3::new(x + f * (w * 0.5 + 0.3), 2., z),
            Vec3::new(0.1, 4., d + 0.65),
            [0.61, 0.69, 0.72],
        );
        block(
            Vec3::new(x, 2., z + f * (d * 0.5 + 0.3)),
            Vec3::new(w + 0.65, 4., 0.1),
            [0.51, 0.58, 0.66],
        );
    }
    world.spawn((
        ChildOf(root),
        DirectionalLight {
            illuminance: 1800.,
            shadow_maps_enabled: true,
            ..default()
        },
        Transform::from_xyz(-1., 3., 1.4).looking_at(Vec3::ZERO, Vec3::Y),
    ));
}

pub struct Prepared {
    pub id: CardId,
    pub root: Entity,
    dependencies: Vec<UntypedHandle>,
    instances: Vec<Entity>,
    growing: Option<Task<Result<Grove, String>>>,
    grove: Option<Box<Grove>>,
    started: Instant,
}
impl Prepared {
    fn instance(&mut self, world: &mut World, parent: Entity, path: &str) {
        let server = world.resource::<AssetServer>();
        let scene: Handle<WorldAsset> = server
            .load_builder()
            .with_settings(|s: &mut GltfLoaderSettings| {
                s.load_cameras = false;
                s.load_lights = false;
            })
            .load(GltfAssetLabel::Scene(0).from_asset(path.to_owned()));
        self.dependencies.push(scene.clone().untyped());
        let instance = world
            .spawn((ChildOf(parent), WorldAssetRoot(scene)))
            .observe(|ready: On<WorldInstanceReady>, mut cmd: Commands| {
                cmd.entity(ready.entity).try_insert(Instantiated);
            })
            .id();
        self.instances.push(instance);
    }

    pub fn load(world: &mut World, c: &Card) -> Self {
        let name = Name::new(c.name.clone());
        let root = world
            .spawn((CardRoot, name, Visibility::Hidden, Transform::IDENTITY))
            .id();
        let mut this = Self {
            id: c.id,
            root,
            dependencies: vec![],
            instances: vec![],
            growing: None,
            grove: None,
            started: Instant::now(),
        };
        let server = world.resource::<AssetServer>().clone();
        let sound = |path: String| server.load::<AudioSource>(path).untyped();
        match &c.scene {
            Scene::Glb(path) => this.instance(world, root, path),
            Scene::Grove => {
                let lesson = world.resource::<Run>().lesson() && crate::first_catch::is_home(c);
                this.growing = Some(Grove::prepare(lesson));
                if lesson {
                    for (id, model) in crate::first_catch::MODELS {
                        this.instance(world, root, &crate::first_catch::path(model));
                        let actor = *this.instances.last().unwrap();
                        world
                            .entity_mut(actor)
                            .insert(crate::first_catch::Member { id, root });
                    }
                    this.dependencies
                        .extend(crate::first_catch::sounds().map(sound));
                    this.dependencies.extend(
                        crate::first_catch::DETAIL
                            .into_iter()
                            .map(|n| server.load::<Image>(crate::first_catch::path(n)).untyped()),
                    );
                }
                this.dependencies.extend(grove::load(&server));
            }
            Scene::Studio => {}
        }
        for (index, p) in c.props.iter().enumerate() {
            let state = Layer {
                index,
                active: false,
                sound: None,
            };
            let name = Name::new(p.name.clone());
            let layer = world
                .spawn((ChildOf(root), name, state, transform(p), Visibility::Hidden))
                .id();
            let tint = Color::srgb_from_array(p.tint);
            match &p.asset {
                Kind::Glb(path) => this.instance(world, layer, path),
                Kind::Sound { path, .. } => this.dependencies.push(sound(path.clone())),
                Kind::PointLight { lumens, reach } => {
                    world.entity_mut(layer).insert(PointLight {
                        color: tint,
                        intensity: *lumens,
                        range: *reach,
                        radius: 0.12,
                        shadow_maps_enabled: p.shadows,
                        ..default()
                    });
                }
                Kind::Orb | Kind::Block => {
                    let shape = if p.asset == Kind::Block {
                        Cuboid::default().into()
                    } else {
                        Sphere::new(0.5).mesh().uv(36, 20)
                    };
                    let material = StandardMaterial {
                        base_color: tint,
                        perceptual_roughness: 0.4,
                        emissive: tint.to_linear() * p.glow,
                        ..default()
                    };
                    solid(world, layer, shape, material, Transform::IDENTITY);
                }
            }
        }
        this
    }

    pub fn ready(&mut self, world: &World) -> Result<bool, String> {
        if let Some(grove) = self.growing.as_mut().and_then(check_ready) {
            self.grove = Some(Box::new(grove?));
            self.growing = None;
        }
        let server = world.resource::<AssetServer>();
        let mut ok = self.growing.is_none();
        for h in &self.dependencies {
            match server.recursive_dependency_load_state(h) {
                Loading::Failed(e) => return Err(format!("Asset failed · {e}")),
                state => ok &= state.is_loaded(),
            }
        }
        ok &= self
            .instances
            .iter()
            .all(|e| world.get::<Instantiated>(*e).is_some());
        if !ok && self.started.elapsed().as_secs() > 30 {
            return Err("Scene loading timed out".into());
        }
        Ok(ok)
    }

    pub fn cancel(self, world: &mut World) {
        world.despawn(self.root);
    }

    pub fn activate(self, world: &mut World, c: &Card, entry: &Entry) {
        if let Some(old) = world.remove_resource::<Current>() {
            world.despawn(old.root);
        }
        let root = self.root;
        let look = &c.look;
        let [r, g, b] = look.sky;
        world.insert_resource(ClearColor(Color::linear_rgb(r, g, b)));
        world.insert_resource(GlobalAmbientLight {
            color: Color::srgb_from_array(look.ambient),
            brightness: look.brightness,
            ..default()
        });
        world.insert_resource(View::enter(c, entry));
        let mut eyes = world.query_filtered::<Entity, With<MainEye>>();
        let eye = eyes.single(world).unwrap();
        let mut camera = world.entity_mut(eye);
        camera.remove::<bevy::pbr::ScreenSpaceTransmission>();
        let [width, depth] = c.bounds.size();
        camera.insert((
            Exposure { ev100: look.ev },
            Projection::Perspective(PerspectiveProjection {
                fov: look.fov,
                near: NEAR,
                far: if c.scene == Scene::Grove {
                    65.
                } else {
                    (width.hypot(depth) * 1.2).max(100.)
                },
                ..default()
            }),
        ));
        // Skip the whole pass for a card without a grade.
        if look.grade > 0. && std::env::var_os("ANEMOIA_NEUTRAL").is_none() {
            camera.insert(atmosphere::Grade {
                intensity: look.grade,
            });
        } else {
            camera.remove::<atmosphere::Grade>();
        }
        if c.scene == Scene::Grove {
            camera
                .remove::<DistanceFog>()
                .insert(atmosphere::Air::default());
            let grove = self.grove.expect("Native grove preparation is required");
            grove.plant(world, root);
        } else {
            camera.remove::<atmosphere::Air>().insert(DistanceFog {
                color: Color::linear_rgba(r * 4., g * 4., b * 4., 0.43),
                falloff: FogFalloff::Linear {
                    start: look.fog[0],
                    end: look.fog[1],
                },
                ..default()
            });
            if c.scene == Scene::Studio {
                studio(world, root, c);
            }
        }
        world.entity_mut(root).insert(Visibility::Inherited);
        world.insert_resource(Current {
            root,
            card: c.clone(),
            origin: world.resource::<Time>().elapsed(),
        });
    }
}

/// Only committed props can emit sound or change visibility. A replay never adds
/// gameplay objects to the original grove.
#[expect(
    clippy::too_many_arguments,
    reason = "Bevy queries and simulation resources stay explicit for scheduling"
)]
pub fn layers(
    time: Res<Time>,
    mut cmd: Commands,
    active: If<Res<Current>>,
    game: Res<Game>,
    view: Res<View>,
    run: Res<Run>,
    server: Res<AssetServer>,
    mut layers: Query<(
        Entity,
        &ChildOf,
        &mut Layer,
        &mut Visibility,
        &mut Transform,
    )>,
) {
    let clean = run.lesson_only || view.replay.is_some() || (run.automatic() && !run.equipped);
    for (id, parent, mut layer, mut visibility, mut pose) in &mut layers {
        let Some(prop) = active.card.props.get(layer.index) else {
            continue;
        };
        if parent.parent() != active.root {
            continue;
        }
        let show = !clean && game.state.allows(active.card.id, &prop.when);
        if show && (prop.spin != [0.; 3] || prop.bob != 0.) {
            let t = time.elapsed().saturating_sub(active.origin).as_secs_f32();
            let [x, y, z] = prop.spin.map(|d| (d * t).to_radians());
            *pose = transform(prop);
            pose.rotation *= Quat::from_euler(EulerRot::YXZ, y, x, z);
            pose.translation.y += prop.bob * (t * 0.88).sin();
        } else if active.is_changed() {
            *pose = transform(prop);
        }
        if show == layer.active {
            continue;
        }
        layer.active = show;
        *visibility = if show {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        if let Some(sound) = layer.sound.take() {
            cmd.entity(sound).try_despawn();
        }
        if show && let Kind::Sound { path, volume } = &prop.asset {
            let settings = PlaybackSettings::LOOP
                .with_spatial(true)
                .with_spatial_scale(SpatialScale::new(0.4))
                .with_volume(Volume::Linear(*volume));
            let player = AudioPlayer::new(server.load(path.clone()));
            let sound = cmd.spawn((ChildOf(id), Transform::IDENTITY, player, settings));
            layer.sound = Some(sound.id());
        }
    }
}
