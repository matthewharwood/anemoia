//! Presentation adapter. A card owns its scene hierarchy. No entity identifiers,
//! camera transforms, asset handles or shader decisions enter the save model.
mod actors;
mod arena;
mod dial;
mod familiar;
mod foley;
mod gate;
mod harvest;
pub mod land;
mod markers;
mod mesh;
pub mod output;
pub(crate) mod plate;
pub mod pond;
mod rig;
mod rig_motion;
mod road;
mod skeleton;
mod streets;
mod visitors;

use super::desktop::Play;
use bevy::{
    camera::Hdr,
    core_pipeline::tonemapping::Tonemapping,
    gltf::GltfLoaderSettings,
    light::{NotShadowCaster, NotShadowReceiver},
    post_process::bloom::Bloom,
    prelude::*,
    world_serialization::{WorldAsset, WorldInstanceReady},
};
use first_light::{Person, Phase, Project};
use mesh::*;

#[derive(Component)]
pub struct Eye;
#[derive(Component)]
struct Stage;
#[derive(Component)]
pub struct Body {
    pub actor: Option<Person>,
    pub(crate) rank: u8,
    origin: Vec3,
    hover: bool,
    hostile: bool,
    size: f32,
}
#[derive(Component)]
pub struct Wing(f32);
#[derive(Component)]
pub struct Speck {
    i: u32,
    trail: bool,
    rain: bool,
}
#[derive(Component)]
pub struct Streak;
#[derive(Component)]
struct Fallback(Entity);
#[derive(Resource, Default)]
struct Current(Option<Key>);

#[derive(PartialEq)]
struct Key {
    card: anemoia::world::CardId,
    buildings: Vec<Project>,
    cast: Vec<Person>,
    enemy: String,
    // Two profiles or review checkpoints can both be on outing one.
    trail: Option<(u64, u64)>,
    ranks: [Option<Person>; 6],
    pairings: Vec<(Person, u64)>,
    construction: Option<Project>,
    class: first_light::Class,
    practice: bool,
    site: bool,
    // The same building list can be empty or occupied across two visits.
    rescue_due: bool,
    solar: bool,
    memory: bool,
    visit: Option<(Person, first_light::Bond)>,
    revision: u32,
    offering: Option<Vec<String>>,
}
impl Key {
    fn read(s: &Play) -> Self {
        let g = &s.game;
        let enemy = if let Some(run) = &g.expedition {
            if run.forest.is_empty() {
                run.foe_key(&s.data).to_owned()
            } else {
                String::new()
            }
        } else if let Some(p) = &g.practice {
            if p.class == first_light::Class::Chimeguard {
                "dial".into()
            } else {
                "moth".into()
            }
        } else {
            String::new()
        };
        let dial = g.expedition.as_ref().filter(|t| t.walks_dial());
        Self {
            // The Grove and high dial remain distinct campaign addresses.
            // They share one physical stage for this entire expedition.
            card: if dial.is_some() {
                s.data.home()
            } else {
                g.here()
            },
            buildings: g.buildings.iter().copied().collect(),
            cast: g.group.clone(),
            enemy,
            trail: g
                .expedition
                .as_ref()
                .filter(|t| !t.forest.is_empty())
                .map(|t| (g.seed, t.id)),
            ranks: g.ranks(),
            construction: g.construction.map(|c| c.0),
            pairings: g
                .captures
                .values()
                .filter_map(|f| f.fitted.map(|w| (w, f.id)))
                .collect(),
            class: g.practice.as_ref().map_or(g.hero, |p| p.class),
            practice: g.practice.is_some(),
            site: g.foundation_ready(&s.data),
            rescue_due: g.rescue_due,
            solar: dial.is_some_and(|t| t.step == 0 && g.has("read_dial"))
                || g.has("sun_seen")
                || g.progress.visits(g.here()) > 1 && land::place(g, &s.data) == 2,
            memory: g.people[&Person::Venn].ending.is_some(),
            visit: match s.panel {
                crate::desktop::Panel::Visit(person, bond) => Some((person, bond)),
                _ => None,
            },
            revision: s.revision,
            offering: (s.panel == crate::desktop::Panel::Pond).then(|| pond::models(s)),
        }
    }
}
pub fn plugin(app: &mut App) {
    app.add_plugins((foley::plugin, road::plugin, gate::plugin))
        .init_resource::<Current>()
        .add_systems(Startup, setup)
        .add_systems(
            Update,
            (
                sync,
                road::stream,
                animate,
                rig::pose,
                familiar::pose,
                harvest::pose,
                skeleton::pose,
                dial::pose,
                pond::animate,
                markers::animate,
                markers::float,
                camera,
            )
                .chain()
                .after(crate::desktop::walk),
        );
}
fn setup(mut cmd: Commands, offscreen: Option<Res<output::Offscreen>>) {
    cmd.insert_resource(GlobalAmbientLight {
        color: Color::srgb(0.97, 0.91, 1.),
        brightness: 420.,
        ..default()
    });
    let mut eye = cmd.spawn((
        Eye,
        bevy::camera::ShadowLodOrigin,
        Camera3d::default(),
        Hdr,
        Tonemapping::TonyMcMapface,
        Projection::Perspective(PerspectiveProjection {
            fov: 59_f32.to_radians(),
            near: 0.055,
            far: 210.,
            ..default()
        }),
        Bloom {
            intensity: 0.14,
            ..Bloom::NATURAL
        },
        DistanceFog {
            color: color([190, 174, 204]),
            falloff: FogFalloff::Linear {
                start: 11.,
                end: 68.,
            },
            ..default()
        },
        Transform::from_xyz(0., 1.6, 10.),
    ));
    if let Some(target) = offscreen {
        eye.insert((
            bevy::camera::RenderTarget::Image(target.0.clone().into()),
            bevy_egui::PrimaryEguiContext,
            // The texture UI has no text editors or OS input method.
            bevy_egui::EguiContextSettings {
                enable_ime: false,
                ..default()
            },
        ));
    }
    cmd.spawn((
        DirectionalLight {
            illuminance: 10200.,
            shadow_maps_enabled: true,
            color: color([255, 235, 204]),
            ..default()
        },
        Transform::from_xyz(6., 8., 5.).looking_at(Vec3::ZERO, Vec3::Y),
    ));
}

#[derive(bevy::ecs::system::SystemParam)]
struct Painter<'w, 's> {
    cmd: Commands<'w, 's>,
    meshes: ResMut<'w, Assets<Mesh>>,
    mats: ResMut<'w, Assets<StandardMaterial>>,
    embers: ResMut<'w, Assets<road::Ember>>,
    server: Res<'w, AssetServer>,
}
impl Painter<'_, '_> {
    fn model(&mut self, parent: Entity, model: Model) {
        for (i, part) in [model.solid, model.glow, model.sky, model.water]
            .into_iter()
            .enumerate()
        {
            if part.empty() {
                continue;
            }
            let material = match i {
                0 => StandardMaterial {
                    cull_mode: None,
                    perceptual_roughness: 0.94,
                    double_sided: true,
                    ..default()
                },
                1 => StandardMaterial {
                    unlit: true,
                    base_color: Color::linear_rgb(2.3, 1.9, 1.4),
                    cull_mode: None,
                    fog_enabled: false,
                    ..default()
                },
                2 => StandardMaterial {
                    unlit: true,
                    cull_mode: None,
                    fog_enabled: false,
                    ..default()
                },
                _ => StandardMaterial {
                    base_color: Color::srgba(1., 1., 1., 0.31),
                    unlit: true,
                    alpha_mode: AlphaMode::Blend,
                    cull_mode: None,
                    ..default()
                },
            };
            let mut e = self.cmd.spawn((
                ChildOf(parent),
                Mesh3d(self.meshes.add(part.mesh())),
                MeshMaterial3d(self.mats.add(material)),
            ));
            if i > 0 {
                e.insert((NotShadowCaster, NotShadowReceiver));
            }
        }
    }
    fn body(&mut self, root: Entity, key: &str, body: Body, play: &Play) {
        let binding = &play.data.look.forms[key];
        let wearer = body.actor;
        let hostile = body.hostile;
        let rank = body.rank;
        let e = self
            .cmd
            .spawn((
                ChildOf(root),
                Transform::from_translation(body.origin),
                Visibility::default(),
                body,
            ))
            .id();
        let low = self
            .cmd
            .spawn((ChildOf(e), Transform::default(), Visibility::default()))
            .id();
        let armed = wearer.is_some_and(|a| a != Person::Copper)
            && (play.game.expedition.is_some() || play.game.practice.is_some());
        if hostile && binding.shape == "skeleton" {
            skeleton::raise(self, low, binding);
            return;
        }
        if hostile && binding.shape == "hoursmith" && binding.model.is_none() {
            self.cmd
                .entity(e)
                .insert(rig::Reach::measure(&dial::rest(binding)));
            dial::raise(self, low, binding, rank);
            return;
        }
        if !armed {
            let model = actors::model(binding);
            if hostile {
                self.cmd.entity(e).insert(rig::Reach::measure(&model));
            }
            self.creature(low, model, hostile, rank);
        }
        if let Some(actor) = wearer
            && (play.game.expedition.is_some() || play.game.practice.is_some())
        {
            rig::attach(self, e, low, binding, actor, play);
            if let Some(friend) = play
                .game
                .captures
                .values()
                .find(|spec| spec.fitted == Some(actor))
            {
                let form = &play.data.look.forms[&friend.species];
                let model = actors::model(form);
                let partner = familiar::Partner::measure(actor, &model, &form.shape);
                let companion = self
                    .cmd
                    .spawn((
                        ChildOf(root),
                        partner,
                        Transform::default(),
                        Visibility::default(),
                    ))
                    .id();
                self.model(companion, model);
                if matches!(form.shape.as_str(), "louse" | "moth") {
                    for side in [-1., 1.] {
                        let flier = self
                            .cmd
                            .spawn((
                                ChildOf(companion),
                                Wing(side),
                                Transform::from_xyz(
                                    0.,
                                    if form.shape == "moth" { 1.27 } else { 1.66 },
                                    0.,
                                ),
                                Visibility::default(),
                            ))
                            .id();
                        self.model(flier, actors::wing(form, side));
                    }
                }
            }
        }
        if matches!(binding.shape.as_str(), "louse" | "moth") {
            for side in [-1., 1.] {
                let f = self
                    .cmd
                    .spawn((
                        ChildOf(low),
                        Wing(side),
                        Transform::from_xyz(
                            0.,
                            if binding.shape == "moth" { 1.27 } else { 1.66 },
                            0.,
                        ),
                        Visibility::default(),
                    ))
                    .id();
                self.creature(f, actors::wing(binding, side), hostile, rank);
            }
        }
        if let Some(path) = &binding.model {
            // Keep the primitive until scene zero is really ready. Models are
            // local, metre-scale, +Z forward, with origin between the feet.
            let h: Handle<WorldAsset> = self
                .server
                .load_builder()
                .with_settings(|s: &mut GltfLoaderSettings| {
                    s.load_cameras = false;
                    s.load_lights = false;
                })
                .load(GltfAssetLabel::Scene(0).from_asset(path.clone()));
            self.cmd
                .spawn((
                    ChildOf(e),
                    Fallback(low),
                    WorldAssetRoot(h),
                    Transform::default(),
                    Visibility::Hidden,
                ))
                .observe(
                    |ready: On<WorldInstanceReady>,
                     models: Query<&Fallback>,
                     mut vis: Query<&mut Visibility>| {
                        if let Ok(low) = models.get(ready.entity) {
                            if let Ok(mut v) = vis.get_mut(low.0) {
                                *v = Visibility::Hidden;
                            }
                            if let Ok(mut v) = vis.get_mut(ready.entity) {
                                *v = Visibility::Visible;
                            }
                        }
                    },
                );
        }
    }
    fn specks(&mut self, root: Entity, field: bool, wet: bool) {
        let mesh = self.meshes.add(Sphere::new(0.022).mesh().ico(1).unwrap());
        let mat = self.mats.add(StandardMaterial {
            base_color: Color::linear_rgb(6., 3.1, 0.55),
            unlit: true,
            ..default()
        });
        let rain = wet.then(|| {
            self.mats.add(StandardMaterial {
                base_color: Color::srgba(0.57, 0.86, 0.95, 0.58),
                unlit: true,
                alpha_mode: AlphaMode::Blend,
                ..default()
            })
        });
        for i in 0..94 {
            let drop = wet && i % 5 != 0;
            self.cmd.spawn((
                ChildOf(root),
                Mesh3d(mesh.clone()),
                MeshMaterial3d(if drop {
                    rain.as_ref().unwrap().clone()
                } else {
                    mat.clone()
                }),
                NotShadowCaster,
                Speck {
                    i,
                    rain: drop,
                    trail: field && i < 32,
                },
                Transform::default(),
            ));
        }
        self.cmd.spawn((
            ChildOf(root),
            Mesh3d(self.meshes.add(Cuboid::new(0.026, 0.026, 1.))),
            MeshMaterial3d(mat),
            Streak,
            Visibility::Hidden,
            NotShadowCaster,
        ));
    }
}
fn ally_pos(i: usize) -> Vec3 {
    // Spread the silhouettes in projection, rather than lining two heads
    // up down the camera axis. The row leader still stands nearest the foe.
    let (x, z) = [
        (-0.46, 0.03),
        (-1.66, -1.87),
        (-2.13, 1.21),
        (-3.26, -0.24),
        (-4.34, -2.12),
        (-4.30, 1.40),
    ][i];
    Vec3::new(x, 0., z)
}
const ENEMY: Vec3 = Vec3::new(2.04, 0., -0.16);
fn sync(
    mut scene: Painter,
    p: Res<Play>,
    mut current: ResMut<Current>,
    roots: Query<Entity, With<Stage>>,
) {
    // On a live return, let the receipt float over the very last camera
    // frame. Dismiss moves to the meadow behind the same portal as entry.
    if frozen(&p, &current) {
        return;
    }
    let k = Key::read(&p);
    if current.0.as_ref() == Some(&k) {
        return;
    }
    for e in &roots {
        scene.cmd.entity(e).despawn();
    }
    let root = scene
        .cmd
        .spawn((Stage, Transform::default(), Visibility::default()))
        .id();
    let g = &p.game;
    let battling = g.expedition.is_some() || k.practice;
    if battling {
        if k.trail.is_some() {
            if let Some(t) = g.expedition.as_ref().filter(|t| t.walks_dial()) {
                scene.cmd.entity(root).insert(road::Road::default());
                scene.model(root, land::wood::scene(&t.forest[0], 0));
                let dial = scene
                    .cmd
                    .spawn((
                        ChildOf(root),
                        Transform::from_xyz(0., 0., -land::wood::LENGTH),
                        Visibility::default(),
                    ))
                    .id();
                scene.model(dial, land::orrery::bridge(&t.forest[1], k.solar));
                scene.model(dial, land::arena(2, false, k.solar, false, false));
            } else {
                scene.sky(root);
            }
            if g.rescue_due {
                markers::travellers(&mut scene, root, &p);
            }
            scene.cmd.spawn((
                ChildOf(root),
                DirectionalLight {
                    illuminance: 5300.,
                    color: color([252, 222, 207]),
                    shadow_maps_enabled: false,
                    ..default()
                },
                Transform::from_xyz(-1.5, 4.3, 7.5).looking_at(Vec3::ZERO, Vec3::Y),
            ));
        } else {
            scene.model(
                root,
                land::arena(
                    land::place(g, &p.data),
                    land::roof(g),
                    k.solar,
                    k.practice,
                    k.enemy == "tortoise",
                ),
            );
        }
        if k.trail.is_none() {
            scene.foe(root, &k.enemy, &p);
        }
        scene.sparks(root);
        let actors = if k.practice {
            &[Person::Hero][..]
        } else {
            &g.group
        };
        for (i, &person) in actors.iter().enumerate() {
            scene.body(
                root,
                person.key(),
                Body {
                    actor: Some(person),
                    origin: ally_pos(if k.practice {
                        i
                    } else {
                        g.position(person).unwrap_or(i)
                    }),
                    rank: 0,
                    hostile: false,
                    hover: person == Person::Copper,
                    size: 1.,
                },
                &p,
            );
        }
    } else if let Some((person, bond)) = k.visit {
        scene.model(
            root,
            land::conversation(person, bond == first_light::Bond::Date),
        );
        scene.body(
            root,
            person.key(),
            Body {
                actor: Some(person),
                origin: Vec3::ZERO,
                rank: 0,
                hostile: false,
                hover: false,
                size: 1.,
            },
            &p,
        );
    } else {
        scene.model(root, land::town(g, &p.data));
        markers::spawn(&mut scene, root, &p);
        if let Some(id) = &k.offering {
            pond::spawn(&mut scene, root, id);
        }
        if g.here() == p.data.home() && g.built(Project::Home) {
            scene.cmd.spawn((
                ChildOf(root),
                PointLight {
                    color: Color::srgb(1., 0.65, 0.33),
                    intensity: 255_000.,
                    range: 4.25,
                    radius: 0.24,
                    ..default()
                },
                Transform::from_translation(land::HOUSE + Vec3::new(0.91, 1.88, 0.2)),
            ));
        }
        if g.built(Project::Home) && g.here() == p.data.home() {
            scene.cmd.spawn((
                ChildOf(root),
                PointLight {
                    color: Color::srgb(1., 0.78, 0.52),
                    intensity: 137_000.,
                    range: 4.1,
                    radius: 0.48,
                    ..default()
                },
                Transform::from_translation(land::VENN + Vec3::new(0.23, 2.15, 1.43)),
            ));
        }
        for &person in p.data.people.keys() {
            if let Some(pos) = p.actor_at(person) {
                scene.body(
                    root,
                    person.key(),
                    Body {
                        actor: Some(person),
                        origin: pos,
                        rank: 0,
                        hostile: false,
                        hover: false,
                        size: 1.,
                    },
                    &p,
                );
            }
        }
        if g.here() == p.data.home() && g.built(Project::Glassworks) {
            scene.body(
                root,
                "Copper",
                Body {
                    actor: Some(Person::Copper),
                    origin: land::NELLA + Vec3::new(-0.96, 0.52, 0.15),
                    rank: 0,
                    hostile: false,
                    hover: true,
                    size: 0.63,
                },
                &p,
            );
        }
    }
    scene.specks(
        root,
        !battling && k.visit.is_none() && g.here() == p.data.home(),
        (battling && land::place(g, &p.data) == 3 && !land::roof(g))
            || k.visit == Some((Person::Nella, first_light::Bond::Date)),
    );
    current.0 = Some(k);
}

type AnimatedParts<'w, 's> = Query<
    'w,
    's,
    (
        &'static mut Transform,
        Option<&'static Body>,
        Option<&'static rig::Reach>,
        Option<&'static Wing>,
        Option<&'static Speck>,
        Option<&'static Streak>,
        Option<&'static mut Visibility>,
    ),
    Or<(With<Body>, With<Wing>, With<Speck>, With<Streak>)>,
>;
// Stable eyelines keep the portrait and command columns out of the speaker's
// silhouette even when the player approached from behind a lamp or wall.
fn conversation_axis(companion: Person) -> Vec3 {
    match companion {
        Person::Nella => Vec3::new(0.23, 0., 1.),
        Person::Venn => Vec3::new(-0.26, 0., 1.),
        _ => Vec3::Z,
    }
    .normalize()
}
fn frozen(play: &Play, current: &Current) -> bool {
    play.game.reading
        && !play.proof
        && current
            .0
            .as_ref()
            .is_some_and(|k| k.trail.is_some() || !k.enemy.is_empty())
}
/// Rotate around the feet, then lift the shoulder clear of the ground.
/// A late renderer attachment must settle directly into the resting pose.
pub(crate) fn fallen_pose(tr: &mut Transform, age: u32) {
    let progress = (age as f32 / 32.).min(1.);
    let ease = progress * progress * (3. - 2. * progress);
    tr.translation.y += ease * 0.30 * tr.scale.y;
    tr.rotation *= Quat::from_rotation_x(-ease * 1.48);
}
fn animate(play: Res<Play>, current: Res<Current>, mut entities: AnimatedParts) {
    if frozen(&play, &current) {
        return;
    }
    let trip = play.game.expedition.as_ref();
    let fighting = trip.is_some() || play.game.practice.is_some();
    let t = if play.proof { 2.15 } else { play.real_time };
    for (mut tr, body, reach, wing, dust, streak, vis) in &mut entities {
        if let Some(body) = body {
            if fighting && body.actor.is_some() {
                // The field rig owns each party root and its limb targets.
                continue;
            }
            let mut origin = body.origin;
            let mut angle = if body.hostile { -1.08 } else { 0.91 };
            let mut alive = true;
            let mut size = body.size;
            if matches!(play.panel, crate::desktop::Panel::Visit(..)) {
                angle = 0.;
            } else if !fighting {
                if let Some(actor) = body.actor.and_then(|a| play.actor_at(a)) {
                    origin = actor;
                }
                if body.actor == Some(Person::Copper) && play.portrait() == Some(Person::Nella) {
                    origin = land::NELLA + Vec3::new(-2.06, 0.99, -0.92);
                }
                let d = if play.portrait() == body.actor
                    && let Some(person) = body.actor
                {
                    conversation_axis(person)
                } else {
                    play.walker.eye - origin
                };
                angle = d.x.atan2(d.z);
            } else if let Some(e) = trip {
                if body.hostile {
                    let (mark, yaw, relative) =
                        arena::hostile(e, body.rank, e.landmark(&play.data, e.step).is_some());
                    origin = mark;
                    angle = yaw;
                    size *= relative;
                    alive = road::death(e, body.rank) < 1.;
                }
            } else if let Some(lesson) = &play.game.practice {
                let period = play.data.rules.beat_seconds * first_light::HZ;
                let since = period.saturating_sub(lesson.next);
                let swing = |t: u32| ((t as f32 / 30.).min(1.) * std::f32::consts::PI).sin();
                if body.hostile {
                    origin.x -= swing(lesson.next) * 1.47;
                    origin.y += swing(since) * 0.19;
                }
            }
            let mut nod = 0.;
            if !fighting
                && body.actor.is_some()
                && body.actor == play.portrait()
                && body.actor == play.trust_recipient
                && play.warmth > 0.
            {
                let h = 1. - play.warmth / 1.8;
                origin.y += (h * std::f32::consts::PI * 2.6).sin().max(0.) * (1. - h) * 0.16;
                nod = (h * std::f32::consts::PI * 3.).sin() * (1. - h) * 0.19;
            }
            let offset = (t * 2.65 + origin.x).sin();
            if body.hover {
                origin.y += 0.22 + 0.14 * offset;
            }
            let scale = if alive {
                Vec3::new(1., 1. + offset * 0.012, 1.)
            } else {
                Vec3::ONE
            };
            tr.translation = origin;
            tr.rotation = Quat::from_rotation_y(angle) * Quat::from_rotation_x(nod);
            tr.scale = scale * size;
            if body.hostile
                && let Some(run) = trip
            {
                if !alive {
                    tr.scale = Vec3::splat(0.001);
                } else if let Some((_, f)) = land::wood::progress(run) {
                    let entry = arena::entry(run, body.rank, f);
                    tr.translation += entry.offset;
                    tr.rotation *= Quat::from_rotation_z(entry.bank);
                    // Entire body travels into the scene. A hidden shadow
                    // caster shrinks only before the first visible ember.
                    if entry.ash >= 1. {
                        tr.scale = Vec3::splat(0.001);
                    }
                } else {
                    let lift = road::death(run, body.rank);
                    let radius = reach.map_or(0.52, |shape| shape.radius(size));
                    let motion = arena::blow(run, &play.data, body.rank, origin, radius);
                    tr.rotation = motion.rotation * tr.rotation;
                    tr.translation += motion.translation;
                    tr.scale *= motion.scale;
                    tr.translation.y += lift * 0.3;
                    tr.scale *= 1. - lift * lift * 0.53;
                }
            }
            if let Some(e) = trip {
                land::wood::place(e, &mut tr);
            }
        } else if let Some(w) = wing {
            tr.rotation = Quat::from_rotation_y(w.0 * 0.4 * (t * 11.).sin());
        } else if let Some(s) = dust {
            let i = s.i as f32;
            if s.rain {
                let h = (i * 0.781 - t * 6.2).rem_euclid(5.4);
                tr.translation = Vec3::new(
                    (i * 2.214).sin() * 6. + h * 0.13,
                    h,
                    -2.9 + (i * 0.934).cos() * 2.35,
                );
                tr.scale = Vec3::new(0.22, 4.1, 0.22);
                tr.rotation = Quat::from_rotation_z(-0.13);
                continue;
            }
            if s.trail {
                let w = (i / 32. + t * 0.097).fract();
                tr.translation = Vec3::new(
                    4.85 * (w * std::f32::consts::PI).sin() + 0.14 * (i * 4.2).sin(),
                    0.1 + 0.22 * (t * 2.5 + i).sin().abs(),
                    6.35 - w * 17.5,
                );
            } else {
                let a = i * 0.83812 + t * 0.083;
                let r = if fighting { 4.9 } else { 11.8 };
                tr.translation = Vec3::new(
                    (i * 2.2).sin() * r + a.cos(),
                    (t * 0.28 + i * 0.741).rem_euclid(5.),
                    r * (-0.17 + (i * 3.03).cos()) + a.sin(),
                );
            }
            if let Some(e) = trip {
                tr.translation += land::wood::clearing(e);
            }
            tr.scale = Vec3::splat(0.87 + 0.41 * (t * 3. + i).sin());
        } else if streak.is_some()
            && let Some(mut visibility) = vis
        {
            *visibility = Visibility::Hidden;
            if let Some(e) = trip
                && let Some((actor, start)) = e.action
                && e.tick.saturating_sub(start) < 15
                && let Some(i) = play.game.position(actor)
            {
                let from = land::wood::world(e, arena::ally(e, i)) + Vec3::Y * 1.31;
                let to =
                    land::wood::world(e, arena::home(e, e.hit_rank(Some(actor)))) + Vec3::Y * 1.41;
                let q = e.tick.saturating_sub(start) as f32 / 15.;
                *tr = Transform::from_translation(from.lerp(to, 0.15 + q * 0.7))
                    .looking_at(to, Vec3::Y)
                    .with_scale(Vec3::new(1.0, 1.0, to.distance(from) * 0.29));
                *visibility = Visibility::Visible;
            }
        }
    }
}

fn camera(
    play: Res<Play>,
    current: Res<Current>,
    mut eye: Single<(&mut Transform, &mut Projection, &mut DistanceFog), With<Eye>>,
) {
    if frozen(&play, &current) {
        return;
    }
    let arena = play.game.expedition.is_some() || play.game.practice.is_some();
    let (tr, projection, fog) = &mut *eye;
    let fov = if play.panel == crate::desktop::Panel::Pond {
        **tr = pond::camera(&play);
        fog.falloff = FogFalloff::Linear {
            start: 11.,
            end: 68.,
        };
        fog.color = color([190, 174, 204]);
        pond::FOV
    } else if let Some((leg, t)) = play.game.expedition.as_ref().and_then(land::wood::progress) {
        **tr = land::wood::view(leg, t);
        let run = play.game.expedition.as_ref().unwrap();
        arena::camera(run, tr);
        land::wood::place(run, tr);
        let ease = (std::f32::consts::PI * t).sin().powi(2);
        fog.falloff = FogFalloff::Linear {
            start: 9.3 - 3.3 * ease,
            end: 46. - 18. * ease,
        };
        fog.color = color([137, 135, 181]);
        43. + ease * 13.
    } else if arena {
        **tr = land::wood::arena_view();
        if let Some(e) = &play.game.expedition {
            arena::camera(e, tr);
            land::wood::place(e, tr);
        }
        fog.falloff = FogFalloff::Linear {
            start: 9.3,
            end: 46.,
        };
        fog.color = color([137, 135, 181]);
        43.
    } else if matches!(play.panel, crate::desktop::Panel::Visit(..)) {
        let span = ((play.real_time - play.visit_at) / 6.2).clamp(0., 1.);
        let arc = span * span * (3. - 2. * span);
        **tr = Transform::from_xyz(-0.29 + 0.53 * arc, 1.52 - 0.13 * arc, 3.44 - 0.44 * arc)
            .looking_at(Vec3::new(0.22, 0.98, 0.), Vec3::Y);
        fog.falloff = FogFalloff::Linear {
            start: 6.,
            end: 29.,
        };
        fog.color = color([126, 128, 173]);
        47.
    } else if let Some(person) = play.portrait()
        && let Some(p) = play.actor_at(person)
    {
        let d = conversation_axis(person);
        let right = Vec3::Y.cross(d);
        let inside = person == Person::Nella;
        let distance = if inside { 2.32 } else { 3.05 };
        **tr = Transform::from_translation(p + d * distance + Vec3::Y * 1.44)
            .looking_at(p + right * 0.105 + Vec3::Y * 1.1, Vec3::Y);
        if inside { 55. } else { 47. }
    } else {
        let w = &play.walker;
        **tr = Transform::from_translation(w.eye + Vec3::Y * 0.023 * (w.stride * 2.1).sin())
            .with_rotation(w.orient());
        if play.opening() || play.panel == crate::desktop::Panel::Title {
            // Arc down around a point on the water. Ease into the exact
            // walk camera in the final third, before the ornament leaves.
            let t = if play.opening() {
                (play.intro / crate::desktop::LAND_AT).clamp(0., 1.)
            } else {
                0.72
            };
            let eased = t * t * (3. - 2. * t);
            let lake = Vec3::new(-0.49, -0.035, 0.48);
            let angle = 1.444 * (1. - eased);
            let radius = 9.1 + (w.eye.distance(lake) - 9.1) * eased;
            let azimuth = -0.46 * (1. - eased) + 0.16 * eased;
            let (yaw, z) = azimuth.sin_cos();
            let (height, flat) = angle.sin_cos();
            let orbit = lake + Vec3::new(yaw * flat, height, z * flat) * radius;
            let join = ((t - 0.48) / 0.52).clamp(0., 1.);
            let join = join * join * (3. - 2. * join);
            let at = orbit.lerp(tr.translation, join);
            tr.translation = at;
            tr.rotation = Transform::from_translation(at)
                .looking_at(lake, Vec3::Y)
                .rotation
                .slerp(tr.rotation, join);
            if play.panel == crate::desktop::Panel::Title {
                // Keep the stair lettering out of the wordmark.
                tr.rotate_local_x(0.135);
            }
        } else if play.arrivals < 3.6
            && play.game.built(Project::Home)
            && play.game.here() == play.data.home()
            && play.panel == crate::desktop::Panel::World
        {
            // Return to precisely the walking transform. A step, look or
            // menu cancels the camera move without delaying the player.
            let t = (play.arrivals / 3.6).clamp(0., 1.);
            let pulse = (std::f32::consts::PI * t).sin().powi(2);
            tr.translation += Vec3::new(-0.85, 0.57, -2.4) * pulse;
            let towards = Transform::from_translation(tr.translation)
                .looking_at(land::HOUSE + Vec3::Y * 1.52, Vec3::Y);
            tr.rotation = tr.rotation.slerp(towards.rotation, pulse);
        }
        fog.falloff = FogFalloff::Linear {
            start: 11.,
            end: 68.,
        };
        fog.color = color([190, 174, 204]);
        59.
    };
    if let Projection::Perspective(p) = &mut **projection {
        p.fov = f32::to_radians(fov);
    }
}

#[test]
fn rescue_changes_scene_key_even_when_party_and_buildings_are_identical() {
    let data = first_light::Data::bundled().unwrap();
    let mut walk = first_light::scenario::Walk::start(&data, 7);
    walk.opening().unwrap();
    let mut game = walk.stops["empty-house"].clone();
    assert!(game.rescue_due);
    let home = game.clone();
    // Isolate cast visibility from the trip id, camera, loot and building list.
    game.rescue_due = false;
    let mut p = Play::new(data, home, std::path::PathBuf::new(), None);
    let before = Key::read(&p);
    assert!(p.actor_at(Person::Nella).is_none() && p.actor_at(Person::Venn).is_none());
    p.game = game;
    assert!(p.actor_at(Person::Nella).is_some() && p.actor_at(Person::Venn).is_some());
    assert!(before != Key::read(&p), "stale house and stair occupants");
}
