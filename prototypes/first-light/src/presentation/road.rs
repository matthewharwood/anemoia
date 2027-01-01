//! Keep the party, lights and sky alive for a full walk. Stream a local
//! neighbourhood around each surveyed junction, or legacy parallel strips.
use super::*;
use bevy::{
    pbr::{ExtendedMaterial, MaterialExtension},
    render::render_resource::AsBindGroup,
    shader::ShaderRef,
};
use first_light::Expedition;
use land::wood;
use std::f32::consts::PI;

#[derive(Default, Component)]
pub(super) struct Road {
    next: Option<u32>,
    pieces: Vec<(i64, Entity)>,
    tiles: Vec<(IVec2, Entity)>,
    verge: Option<Entity>,
    landmark: Option<Entity>,
    timber: Option<Entity>,
    foe: Option<Entity>,
}
#[derive(Component)]
struct Sky;
#[derive(Component)]
struct Spark(u32);
#[derive(Asset, AsBindGroup, Reflect, Debug, Clone)]
pub(super) struct Ash {
    #[uniform(100)]
    state: Vec4,
    // CPU-only identity. Each opponent owns its shader instance.
    rank: u8,
}
impl MaterialExtension for Ash {
    fn fragment_shader() -> ShaderRef {
        "shaders/embers.wesl".into()
    }
}
pub(super) type Ember = ExtendedMaterial<StandardMaterial, Ash>;
pub(super) fn plugin(app: &mut App) {
    app.add_plugins(MaterialPlugin::<Ember>::default())
        .add_systems(Update, (scroll, embellish).chain().after(animate));
}
impl Painter<'_, '_> {
    pub(super) fn creature(&mut self, parent: Entity, model: Model, hostile: bool, rank: u8) {
        if !hostile {
            self.model(parent, model);
            return;
        }
        for (i, part) in [model.solid, model.glow, model.sky, model.water]
            .into_iter()
            .enumerate()
        {
            if part.empty() {
                continue;
            }
            let material = Ember {
                base: StandardMaterial {
                    cull_mode: None,
                    double_sided: true,
                    perceptual_roughness: 0.94,
                    base_color: if i == 1 {
                        Color::linear_rgb(2.3, 1.9, 1.4)
                    } else {
                        Color::WHITE
                    },
                    ..default()
                },
                extension: Ash {
                    rank,
                    state: Vec4::new(0., 0., f32::from(i > 0), 0.),
                },
            };
            self.cmd.spawn((
                ChildOf(parent),
                Mesh3d(self.meshes.add(part.mesh())),
                MeshMaterial3d(self.embers.add(material)),
            ));
        }
    }
    pub(super) fn foe(&mut self, root: Entity, key: &str, p: &Play) {
        let form = &p.data.look.forms[key];
        let count = p
            .game
            .expedition
            .as_ref()
            .map_or(1, |t| t.approach().bodies());
        for rank in 0..count {
            self.body(
                root,
                key,
                Body {
                    actor: None,
                    rank,
                    origin: ENEMY,
                    hostile: true,
                    hover: matches!(
                        form.shape.as_str(),
                        "louse" | "moth" | "orb" | "bell" | "knell" | "vesper" | "kite" | "wisp"
                    ),
                    size: match form.shape.as_str() {
                        "moth" => 1.1,
                        "knell" => 1.23,
                        "vesper" => 1.36,
                        "stag" | "wisp" => 0.85,
                        "hare" | "rook" => 0.92,
                        _ => 1.04,
                    },
                },
                p,
            );
        }
    }
    pub(super) fn sky(&mut self, parent: Entity) {
        self.cmd.entity(parent).insert(Road::default());
        let root = self
            .cmd
            .spawn((
                ChildOf(parent),
                Sky,
                Transform::default(),
                Visibility::default(),
            ))
            .id();
        self.model(root, wood::skyline());
    }
    pub(super) fn sparks(&mut self, root: Entity) {
        let mesh = self.meshes.add(Cuboid::new(0.067, 0.128, 0.046));
        let mats = [
            Color::linear_rgb(3.6, 1.84, 0.55),
            Color::linear_rgb(0.68, 3.2, 2.1),
        ]
        .map(|base_color| {
            self.mats.add(StandardMaterial {
                unlit: true,
                base_color,
                ..default()
            })
        });
        for i in 0..42 {
            self.cmd.spawn((
                ChildOf(root),
                Spark(i),
                Transform::default(),
                Visibility::Hidden,
                Mesh3d(mesh.clone()),
                MeshMaterial3d(mats[(i % 2) as usize].clone()),
                NotShadowCaster,
            ));
        }
    }
}
pub(super) fn stream(mut scene: Painter, play: Res<Play>, mut roads: Query<(Entity, &mut Road)>) {
    let Some(t) = play
        .game
        .expedition
        .as_ref()
        .filter(|e| !e.forest.is_empty())
    else {
        return;
    };
    let n = t.leg_number();
    for (root, mut road) in &mut roads {
        if road.next != Some(n)
            && let Some(id) = road.timber.take()
        {
            scene.cmd.entity(id).despawn();
        }
        if let Some(mut pose) = wood::obstacle(t)
            && let Phase::Trail { remaining } = t.phase
            && let Some(contact) = t.jump_contact()
            && t.trail.last().is_some_and(|s| s.committed)
        {
            let tree = wood::bough::present(t);
            let id = *road.timber.get_or_insert_with(|| {
                let id = scene
                    .cmd
                    .spawn((ChildOf(root), Visibility::default(), Transform::default()))
                    .id();
                scene.model(
                    id,
                    if tree {
                        wood::bough::tree()
                    } else {
                        wood::timber()
                    },
                );
                id
            });
            let span = t.forest[t.step].ticks;
            let elapsed = (span - remaining) as f32;
            if tree {
                // Unfold after the junction resolves, before the first
                // walker reaches the near root. Keep the base at soil level.
                let q = wood::smooth((elapsed - (span / 3) as f32) / 11.).max(0.001);
                pose.scale.y *= q;
                pose.translation.y *= q;
            } else if t.jump_start.is_none() {
                // On curves the pliant branch rolls flat under Auto.
                let flatten = wood::smooth((elapsed - contact as f32 + 14.) / 12.);
                pose.translation.y -= flatten * 0.44;
                pose.rotation *= Quat::from_rotation_x(-1.22 * flatten);
            }
            wood::place(t, &mut pose);
            scene.cmd.entity(id).insert(pose);
        }
        if road.next != Some(n)
            && let Some(mark) = road.landmark.take()
        {
            scene.cmd.entity(mark).despawn();
        }
        // Visible after the decision. Key the placement to the chosen
        // bank in the incoming frame, independent of camera interpolation.
        if let Some(story) = t.path()
            && story.benefit.is_some()
        {
            let side = t.forest[t.step].branch().delta();
            let newly = road.landmark.is_none();
            let mark = *road.landmark.get_or_insert_with(|| {
                let id = scene
                    .cmd
                    .spawn((ChildOf(root), Transform::default(), Visibility::default()))
                    .id();
                scene.model(
                    id,
                    streets::wayside(story.stop.street, story.stop.step, side != 0),
                );
                id
            });
            if newly || matches!(t.phase, first_light::Phase::Trail { .. }) {
                let (x, y, z, yaw, scale) = if side == 0 {
                    // The tall harp and roofs need extra sky below the canopy.
                    (
                        4.80,
                        0.,
                        -4.50,
                        -0.54,
                        if matches!(
                            story.stop.street,
                            first_light::Street::Harp
                                | first_light::Street::Theatre
                                | first_light::Street::Lighthouse
                                | first_light::Street::Window
                        ) {
                            0.96
                        } else {
                            1.08
                        },
                    )
                } else {
                    let sign = side as f32;
                    (sign * 3.30, 0.80, 2.81, -sign * 1.39, 0.52)
                };
                let view =
                    wood::progress(t).map_or(1., |(_, at)| wood::smooth((at - 0.294) / 0.116));
                let local = Transform::from_xyz(x, y * view, z)
                    .with_rotation(Quat::from_rotation_y(yaw))
                    .with_scale(Vec3::splat((scale * view).max(0.001)));
                scene
                    .cmd
                    .entity(mark)
                    .insert(wood::incoming(t).mul_transform(local));
            }
        }
        if road.next == Some(n) {
            continue;
        }
        road.next = Some(n);
        if let Some(enemy) = road.foe.take() {
            scene.cmd.entity(enemy).despawn();
        }
        let enemy = scene
            .cmd
            .spawn((ChildOf(root), Transform::default(), Visibility::default()))
            .id();
        scene.foe(enemy, t.foe_key(&play.data), &play);
        road.foe = Some(enemy);
        if t.walks_dial() {
            // Both rooms and the bridge are already visible from the trail.
            continue;
        }
        if let Some(center) = wood::cell(t) {
            // All exits are real, and steering never swaps tiles underfoot.
            // A second ring on-axis fills the horizon through each gate.
            let within = |at: IVec2| (at - center).abs().element_sum() <= 2;
            road.tiles.retain(|&(at, id)| {
                if within(at) {
                    true
                } else {
                    scene.cmd.entity(id).despawn();
                    false
                }
            });
            for x in -2..=2 {
                for z in -2..=2 {
                    let at = center + IVec2::new(x, z);
                    if !within(at) || road.tiles.iter().any(|(p, _)| *p == at) {
                        continue;
                    }
                    let root = scene
                        .cmd
                        .spawn((
                            ChildOf(root),
                            Transform::from_translation(wood::tile(at)),
                            Visibility::default(),
                        ))
                        .id();
                    let salt = play.game.seed ^ t.id.wrapping_mul(0x37abcd);
                    scene.model(root, wood::junction(at, salt as u32));
                    road.tiles.push((at, root));
                }
            }
            if let Some(id) = road.verge.take() {
                scene.cmd.entity(id).despawn();
            }
            if t.has_stop() {
                let id = scene
                    .cmd
                    .spawn((ChildOf(root), wood::incoming(t), Visibility::default()))
                    .id();
                harvest::nodes(&mut scene, id);
                road.verge = Some(id);
            }
            continue;
        }
        let index = i64::from(n);
        road.pieces.retain(|&(piece, entity)| {
            if piece >= index - 1 && piece <= index + 2 {
                true
            } else {
                scene.cmd.entity(entity).despawn();
                false
            }
        });
        for piece in index - 1..=index + 2 {
            if road.pieces.iter().any(|&(old, _)| old == piece) {
                continue;
            }
            let origin = Transform::from_xyz(0., 0., -wood::LENGTH * piece as f32);
            let entity = scene
                .cmd
                .spawn((ChildOf(root), origin, Visibility::default()))
                .id();
            let leg = t.scenery(&play.data, play.game.seed, piece.max(0) as u32);
            scene.model(entity, wood::scene(&leg, piece.rem_euclid(3) as usize));
            road.pieces.push((piece, entity));
        }
    }
}
fn scroll(play: Res<Play>, mut sky: Query<&mut Transform, With<Sky>>) {
    if let Some(e) = play.game.expedition.as_ref() {
        for mut t in &mut sky {
            t.translation = wood::clearing(e).with_y(0.);
        }
    }
}
/// The same clock animates the mesh and its rising or falling sparks. An
/// ambush closes sooner. During a forage stop the clearing remains empty.
pub(super) struct Arrival {
    pub offset: Vec3,
    pub bank: f32,
    pub ash: f32,
}
pub(super) fn arrival(t: &Expedition, progress: f32) -> Arrival {
    use first_light::ArrivalSide;
    let side = t.trail.last().map(|n| n.side);
    let ambush = side == Some(ArrivalSide::Surprise);
    let sign = if side == Some(ArrivalSide::Left) || ambush {
        -1.
    } else {
        1.
    };
    let start = if ambush { 0.805 } else { 0.68 };
    let f = ((progress - start) / (0.98 - start)).clamp(0., 1.);
    let tail = (1. - f).powi(2);
    let bounce = (f * PI).sin().max(0.);
    let foe = t.forest.get(t.step).map_or("", |leg| leg.foe.as_str());
    let (lateral, lift, tilt) = match (ambush, foe) {
        (true, _) | (_, "chime" | "burr" | "scoria" | "vesper") => {
            rig::canopy_drop(t.forest.get(t.step).map_or(0, |leg| leg.seed), f, ambush)
        }
        (false, "rime" | "skimmer" | "kite" | "wisp" | "pipit" | "rook") => (
            5.8 * tail,
            2.35 * tail + 0.27 * (f * PI * 2.).sin(),
            -0.66 * bounce,
        ),
        (false, "hopper" | "hare" | "frog" | "stag") => {
            (5.1 * (1. - f), 1.31 * bounce, 0.46 * bounce)
        }
        _ => (4.65 * tail, 0.36 * (f * PI * 2.).sin().abs(), -1.3 * bounce),
    };
    Arrival {
        offset: Vec3::new(sign * lateral, lift, -1.16 * tail),
        bank: sign * tilt,
        ash: (1.04 - f * 1.66).max(0.),
    }
}
pub(super) fn death(t: &Expedition, rank: u8) -> f32 {
    t.enemy_falls[rank as usize]
        .or(t.fell_at)
        .map_or(f32::from(!t.enemy_alive(rank)), |start| {
            (t.tick.saturating_sub(start) as f32 / if t.opponents.is_empty() { 56. } else { 33. })
                .min(1.)
        })
}
fn embellish(
    play: Res<Play>,
    mut materials: ResMut<Assets<Ember>>,
    mut sparks: Query<(&Spark, &mut Transform, &mut Visibility)>,
) {
    let Some(t) = play.game.expedition.as_ref() else {
        return;
    };
    let progress = wood::progress(t);
    let uniforms: [_; 6] = std::array::from_fn(|i| {
        let rank = i as u8;
        let age = progress.map_or_else(|| death(t, rank), |(_, f)| arena::entry(t, rank, f).ash);
        let dissolve = if progress.is_some() {
            age
        } else {
            ((age - 0.045) * 1.12).clamp(0., 1.05)
        };
        let glow = t.last_struck_at(rank).map_or(0., |at| {
            (1. - t.tick.saturating_sub(at) as f32 / 14.)
                .max(0.)
                .powi(2)
                * 0.85
        });
        let gold =
            f32::from(t.caught_here && (t.opponents.is_empty() || t.enemy_falls[i] == t.fell_at));
        (age, glow, dissolve, gold)
    });
    // Only touch the instances whose own state changed.
    let updates: Vec<_> = materials
        .iter()
        .filter_map(|(id, m)| {
            let v = m.extension.state;
            let (_, g, d, c) = uniforms[usize::from(m.extension.rank)];
            let next = Vec4::new(g, d, v.z, c);
            (next != v).then_some((id, next))
        })
        .collect();
    for (id, next) in updates {
        if let Some(mut m) = materials.get_mut(id) {
            m.extension.state = next;
        }
    }
    for (spark, mut tr, mut vis) in &mut sparks {
        let rank = (spark.0 % u32::from(t.approach().bodies())) as u8;
        let (age, _, _, caught) = uniforms[rank as usize];
        if !(0.001..0.999).contains(&age) {
            *vis = Visibility::Hidden;
            continue;
        }
        *vis = Visibility::Visible;
        let j = spark.0 as f32;
        let a = j * 2.39996 + age;
        let r = (0.21 + age * (1.63 + (j * 0.78).sin() * 0.85))
            * if caught > 0. { 1. - age } else { 1. };
        let h = 0.5 + 0.4 * (j * 0.73).sin() + age * (2.3 + (j * 0.4).sin()) - age * age;
        let offset = wood::progress(t).map_or(Vec3::ZERO, |(_, f)| arena::entry(t, rank, f).offset);
        tr.translation =
            wood::world(t, arena::home(t, rank) + offset) + Vec3::new(a.sin() * r, h, a.cos() * r);
        tr.rotation = Quat::from_euler(EulerRot::XYZ, a + age * 3., j + age * 4., j * 1.8);
        tr.scale = Vec3::splat((PI * age).sin() * (0.84 + 0.42 * j.sin()));
    }
}

#[test]
fn entrances_are_distinct_mirrored_and_settle_before_combat() {
    use first_light::{ArrivalSide, Command, Data, Game};
    let data = Data::bundled().unwrap();
    let mut g = Game::new(&data, 7, 100);
    g.apply(&data, Command::Delve(false)).unwrap();
    let mut run = g.expedition.unwrap();
    let mut signatures = Vec::new();
    for creature in ["chime", "skimmer", "hopper", "snail"] {
        run.forest[run.step].foe = creature.into();
        let mut right = Vec::new();
        for side in [ArrivalSide::Right, ArrivalSide::Left, ArrivalSide::Surprise] {
            run.trail.last_mut().unwrap().side = side;
            let mut ash = f32::MAX;
            for frame in 0..=100 {
                let pose = arrival(&run, frame as f32 / 100.);
                assert!(pose.offset.is_finite() && pose.bank.is_finite());
                assert!((0.0..=ash).contains(&pose.ash));
                ash = pose.ash;
                if frame >= 98 {
                    assert!(pose.offset.length() < 0.001 && pose.bank.abs() < 0.001 && ash == 0.);
                }
                match side {
                    ArrivalSide::Right => right.push(pose),
                    ArrivalSide::Left => {
                        let other = &right[frame];
                        assert_eq!(pose.offset, other.offset * Vec3::new(-1., 1., 1.));
                        assert_eq!(pose.bank, -other.bank);
                    }
                    ArrivalSide::Surprise if frame <= 80 => assert!(pose.offset.y > 4.),
                    ArrivalSide::Surprise => {}
                    _ => unreachable!("this test samples the three original entrances"),
                }
            }
        }
        let height = |i: usize| right[i].offset.y;
        match creature {
            "chime" => assert!(height(68) > 4. && height(89) < height(93)),
            "skimmer" => assert!((2.0..3.0).contains(&height(68)) && right[83].bank < 0.),
            "hopper" => assert!(height(68) < 0.01 && height(83) > 1.),
            _ => assert!(height(83) < 0.01 && right[83].bank < -1.),
        }
        signatures.push((creature, height(68), height(83), right[83].bank));
    }
    eprintln!(
        "Four entrances over 101 samples on each of three approaches (start Y, mid Y, bank): {signatures:?}"
    );
}
