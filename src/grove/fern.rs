//! Compound fern leaves. All positions and bending distances are in metres.
use super::{terrain::height, trees::trunks};
use crate::{
    kit::{self, Geometry, Random},
    player::View,
    sound::Brush,
};
use bevy::{
    image::{ImageSampler, ImageSamplerDescriptor},
    light::NotShadowCaster,
    mesh::morph::{MeshMorphWeights, MorphAttributes},
    prelude::*,
};
use std::f32::consts::{PI, TAU};

pub const HERO: Vec3 = Vec3::new(0.79, 0.97, -3.66);

#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub struct FernMotion;

pub fn plugin(app: &mut App) {
    app.add_systems(
        PostUpdate,
        sway.in_set(FernMotion)
            .before(TransformSystems::Propagate)
            .run_if(super::active),
    );
}

fn vein_phase(u: f32, v: f32) -> f32 {
    10.0 * (u - v.abs() * 0.16 + v * v * 0.049 + 0.014 * v) + 0.08 * (u * 25. + v).sin()
}

// UV runs from the petiole to the apex, with the central vein at v = .5.
// Bake venation once and supply a complete mip chain for the grazing views.
fn venation(transmission: bool) -> Image {
    let mut seed = Random(4592);
    let mut pixels = Vec::new();
    let (mut w, mut h) = (512usize, 128usize);
    for j in 0..h {
        for i in 0..w {
            let u = (i as f32 + 0.5) / w as f32;
            let v = (j as f32 + 0.5) / h as f32 * 2.0 - 1.0;
            let d = v.abs();
            // Curved primary veins fork into finer secondaries near the edge.
            let phase = vein_phase(u, v);
            let vein = (phase * TAU).cos().max(0.0).powi(6);
            let branch = ((phase * 2. + d * 0.7) * TAU).cos().max(0.).powi(7) * d;
            let mid = (-d * d * 480.).exp();
            let edge = d.powi(12);
            let cell = (TAU * phase * 3.0 + d * 17.0).sin();
            let blotch = (23. * u + v * 7.).cos() * (21. * v - u * 33.).sin();
            let fleck = seed.range(-0.066, 0.066) + blotch * 0.07 + cell * 0.034;
            let value = 0.66 + vein * 0.18 + mid * 0.19 + edge * 0.2 + fleck + branch * 0.07;
            let channels = if transmission {
                let tissue = 0.18 + 0.18 * u + fleck * 0.54;
                let lines = vein * 0.16 + branch * 0.13 + mid * 0.53 + edge * 0.4;
                [
                    tissue * 0.65 + lines * 1.46,
                    tissue + lines,
                    tissue + vein * 0.2 + edge * 0.36,
                ]
            } else {
                [
                    value + mid * 0.38 + vein * 0.13,
                    value,
                    value - mid * 0.22 + vein * 0.06,
                ]
            };
            for channel in channels {
                pixels.push((channel.clamp(0., 1.) * 255.) as u8);
            }
            pixels.push(255);
        }
    }
    let mut image = kit::texture([w as u32, h as u32, 1], pixels);
    let data = image.data.as_mut().unwrap();
    while w > 1 || h > 1 {
        let start = data.len() - w * h * 4;
        for y in 0..(h / 2).max(1) {
            for x in 0..(w / 2).max(1) {
                let a = start + 4 * (2 * y * w + 2 * x);
                let dx = 4 * (w - 1).min(1);
                let dy = 4 * w * (h - 1).min(1);
                for i in 0..4 {
                    let total: u16 = [0, dx, dy, dx + dy]
                        .map(|k| data[a + i + k] as u16)
                        .into_iter()
                        .sum();
                    data.push((total / 4) as u8);
                }
            }
        }
        image.texture_descriptor.mip_level_count += 1;
        w = (w / 2).max(1);
        h = (h / 2).max(1);
    }
    let mut sampler = ImageSamplerDescriptor::linear();
    sampler.set_anisotropic_filter(4);
    image.sampler = ImageSampler::Descriptor(sampler);
    image
}

/// The spine, lamina, beads and caustics all follow the same deformation field.
/// Transform normals by the inverse transpose of its Jacobian.
fn bending(part: Geometry) -> Mesh {
    let bend = |(p, n): (&[f32; 3], &[f32; 3])| {
        let flex = (-p[0]).max(0.);
        let normal = Vec3::from(*n);
        let bent = (normal - Vec3::X * (0.274 * flex * normal.y)).normalize_or_zero();
        MorphAttributes::new(
            Vec3::NEG_Y * (0.137 * flex * flex),
            bent - normal,
            Vec3::ZERO,
        )
    };
    let morph = part.positions.iter().zip(&part.normals).map(bend).collect();
    let mut mesh = part.mesh();
    mesh.set_morph_targets(morph);
    mesh
}

#[derive(Default)]
struct Fronds {
    tissue: Geometry,
    water: Geometry,
    glints: Geometry,
}

#[derive(Clone, Copy)]
struct Arc([Vec3; 4]);
impl Arc {
    fn point(self, t: f32) -> Vec3 {
        let [a, b, c, d] = self.0;
        let s = 1. - t;
        a * (s * s * s) + b * (3. * s * s * t) + c * (3. * s * t * t) + d * (t * t * t)
    }
    fn tangent(self, t: f32) -> Vec3 {
        let [a, b, c, d] = self.0;
        ((b - a) * (1. - t).powi(2) + (c - b) * (2. * t * (1. - t)) + (d - c) * t * t).normalize()
    }
}

// The close frond passes through the exact focus point at t = .85.
fn focal_arc(root: Vec3) -> Arc {
    let mut arc = Arc([
        Vec3::ZERO,
        Vec3::new(1.57, 0.73, -3.925) - root,
        Vec3::new(0.9, 1.15, -3.69) - root,
        Vec3::new(0.625, 0.832, -3.622) - root,
    ]);
    let t = 0.85;
    arc.0[2] += (HERO - root - arc.point(t)) / (3. * t * t * (1. - t));
    arc
}

#[derive(Clone, Copy)]
struct Pinna {
    origin: Vec3,
    axis: Vec3,
    across: Vec3,
    normal: Vec3,
    length: f32,
    width: f32,
    twist: f32,
    phase: f32,
}

impl Pinna {
    fn sample(self, u: f32, v: f32) -> (Vec3, Vec3) {
        let (wave, slope) = (u * PI * 2.0 + self.phase).sin_cos();
        let phase = vein_phase(u, v);
        let (ridge, slope_across) = (phase * TAU).sin_cos();
        let d = v.abs();
        // Serrations follow the vein endings. These asymmetric notches deepen
        // toward the blade margin and flatten at the central rachis.
        let teeth = (phase + self.phase * 0.07).rem_euclid(1.);
        let notch = (1. - ((teeth - 0.52) * 2.1).abs()).max(0.).powf(1.85);
        let width = self.width
            * (0.012 + (1.0 - u).powf(0.46) * (0.40 + 1.06 * (u * PI).sin().max(0.).sqrt()))
            * (1. + 0.09 * wave * v - 0.24 * notch * d * d);
        let twist = self.twist * u + 0.10 * wave + 0.052 * ridge;
        let (s, c) = twist.sin_cos();
        let across = c * self.across + s * self.normal;
        let normal = c * self.normal - s * self.across;
        let camber = 0.21 - 0.38 * v * v + 0.076 * (1. - d).powi(9) + 0.047 * ridge * d;
        let curl = 0.066 * u - 0.305 * u * u + wave * u * 0.035;
        let p = self.origin
            + self.length * (self.axis * u + self.normal * curl)
            + self.across * (self.length * u * u * (0.087 + 0.04 * wave))
            + width * (across * v + normal * camber);
        let dc = 0.066 - 0.61 * u + 0.035 * (wave + TAU * u * slope);
        let n = (normal - self.axis * (dc + 0.16 * slope_across * d)
            + across * (0.76 * v + 0.17 * ridge * d + 0.08 * (v * PI).sin()))
        .normalize();
        (p, n)
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Detail {
    Focal,
    Close,
    Near,
    Far,
}

impl Fronds {
    fn add(&mut self, arc: Arc, size: f32, tint: Vec3, detail: Detail, seed: &mut Random) {
        let (pairs, rows, half, sides) = match detail {
            Detail::Focal => (47, 70, 5, 10),
            Detail::Close => (29, 22, 3, 7),
            Detail::Near => (19, 10, 2, 5),
            Detail::Far => (19, 4, 1, 3),
        };
        for i in 0..=pairs * 2 {
            let t = i as f32 / (pairs * 2) as f32;
            let axis = arc.tangent(t);
            let b = Vec3::Y.cross(axis).normalize();
            let n = axis.cross(b);
            let radius = size * (0.00062 + 0.005 * (1. - t).powf(1.36));
            for j in 0..=sides {
                let (s, c) = (TAU * j as f32 / sides as f32).sin_cos();
                let normal = c * b - s * n;
                let color = Vec3::new(0.039, 0.054, 0.014).lerp(Vec3::new(0.68, 0.78, 0.17), t);
                let p = arc.point(t) + radius * normal;
                self.tissue
                    .push(p, normal, color.extend(1.), Vec2::splat(0.5));
            }
            if i > 0 {
                self.tissue.strip(sides + 1);
            }
        }

        let mut droplets = Random(seed.0 ^ 173496);
        for i in 0..pairs {
            for side in [-1.0, 1.0] {
                let fraction =
                    (i as f32 + 0.52 + side * 0.13 + seed.range(-0.115, 0.115)) / pairs as f32;
                let t = 0.255 + 0.745 * fraction;
                let axis = arc.tangent(t);
                let lateral = Vec3::Y.cross(axis).normalize();
                let up = axis.cross(lateral);
                let dir = (lateral * side
                    + axis * (0.14 + fraction * 0.53 + seed.range(-0.09, 0.09))
                    + up * seed.range(-0.13, 0.145))
                .normalize();
                let across = up.cross(dir).normalize();
                let normal = dir.cross(across);
                let profile = (PI * (0.14 + 0.86 * fraction)).sin().powf(0.59);
                let length = size * seed.range(0.106, 0.142) * profile;
                let spacing = arc
                    .point(t + 0.37 / pairs as f32)
                    .distance(arc.point(t - 0.37 / pairs as f32));
                let blade = Pinna {
                    origin: arc.point(t),
                    axis: dir,
                    across,
                    normal,
                    length,
                    width: spacing * seed.range(0.493, 0.591) * (0.48 + 0.52 * profile),
                    twist: seed.range(-0.39, 0.31),
                    phase: seed.unit() * TAU,
                };
                let leaf_color = tint * seed.range(0.79, 1.18) * (0.64 + 0.51 * fraction)
                    + Vec3::new(0.082, 0.028, 0.015) * (blade.phase.cos() + 0.2);
                for j in 0..=rows {
                    let u = j as f32 / rows as f32;
                    for k in -half..=half {
                        let v = k as f32 / half as f32;
                        let (p, n) = blade.sample(u, v);
                        let color = leaf_color * (0.78 + u * 0.32 + 0.065 * v.abs())
                            + Vec3::new(0.135, 0.089, 0.026) * v.abs().powi(5);
                        let color = color.max(Vec3::splat(0.004)).extend(1.);
                        self.tissue.push(p, n, color, Vec2::new(u, 0.5 + v * 0.5));
                    }
                    if j > 0 {
                        self.tissue.strip((half * 2 + 1) as u32);
                    }
                }

                let count = match detail {
                    Detail::Focal => (droplets.unit() * 6.0) as u32,
                    Detail::Close if droplets.unit() < 0.68 => 2,
                    _ => 0,
                };
                for _ in 0..count {
                    let (p, n) =
                        blade.sample(droplets.range(0.12, 0.93), droplets.range(-0.78, 0.78));
                    let radius = if detail == Detail::Focal {
                        droplets.range(0.00072, 0.00305)
                    } else {
                        droplets.range(0.0019, 0.0051)
                    };
                    self.bead(p, n, radius * profile.sqrt(), &mut droplets);
                }
            }
        }
    }

    fn bead(&mut self, p: Vec3, normal: Vec3, radius: f32, seed: &mut Random) {
        let x = normal.any_orthonormal_vector();
        let y = normal.cross(x);
        let center = p + normal * (0.27 * radius);
        let spectrum = match seed.0 % 7 {
            0 => Vec3::new(0.47, 0.84, 1.0),
            1 => Vec3::new(1.0, 0.49, 0.42),
            _ => Vec3::new(1.0, seed.range(0.05, 0.34), 0.58),
        };
        for i in 0..=4 {
            let (a, b) = (1.87 * i as f32 / 4.).sin_cos();
            for j in 0..=8 {
                let (s, c) = (TAU * j as f32 / 8.).sin_cos();
                let n = normal * b + (c * x + s * y) * a;
                let color = Vec3::new(0.031, 0.125, 0.066).lerp(spectrum, 0.13 + 0.54 * b.max(0.));
                self.water
                    .push(center + radius * n, n, color.extend(1.), Vec2::ZERO);
            }
            if i > 0 {
                self.water.strip(9);
            }
        }
        // A tiny prismatic caustic rides the apex of each reflective water cap.
        let center = center + normal * radius * 0.79;
        let size = radius * seed.range(0.53, 0.81);
        let rgb = spectrum * seed.range(3.5, 9.8);
        for i in 0..=3 {
            let (a, b) = (PI * i as f32 / 3.).sin_cos();
            for j in 0..=5 {
                let (s, c) = (TAU * j as f32 / 5.).sin_cos();
                let n = normal * b + (c * x + s * y) * a;
                let color = rgb * (0.55 + 0.72 * b.max(0.));
                self.glints
                    .push(center + size * n, n, color.extend(1.), Vec2::ZERO);
            }
            if i > 0 {
                self.glints.strip(6);
            }
        }
    }
}

fn rosette(key: u32, detail: Detail) -> Mesh {
    let mut patch = Fronds::default();
    let mut seed = Random(key);
    for i in 0..12 {
        let angle = i as f32 * 2.4 + seed.range(-0.16, 0.16);
        let reach = Vec3::new(angle.cos(), 0., angle.sin()) * seed.range(0.4, 0.78);
        let arch = seed.range(0.38, 0.67) + i as f32 * 0.045;
        let color = Vec3::new(
            seed.range(0.025, 0.103),
            seed.range(0.25, 0.50),
            seed.range(0.034, 0.097),
        );
        let arc = Arc([
            Vec3::ZERO,
            reach * 0.14 + Vec3::Y * arch * 0.68,
            reach * 0.64 + Vec3::Y * arch * 1.28,
            reach + Vec3::Y * arch * seed.range(0.32, 0.83),
        ]);
        patch.add(arc, 0.75, color, detail, &mut seed);
    }
    patch.tissue.mesh()
}

#[derive(Component)]
struct DewFrond;

#[derive(Component, Default)]
struct Plant {
    hero: bool,
    anchor: Vec3,
    scale: f32,
    yaw: f32,
    flex: f32,
    velocity: f32,
    contact: bool,
}

pub struct Ferns {
    lamina: Image,
    transmission: Image,
    root: Vec3,
    /// The focal frond, then the fan behind it.
    fronds: [Fronds; 2],
    /// Near and far detail for each rosette.
    rosettes: Vec<[Mesh; 2]>,
    /// Ground position, scale and yaw.
    sites: Vec<(Vec3, f32, f32)>,
}

pub fn prepare() -> Ferns {
    prepare_for(false)
}
pub fn prepare_for(lesson: bool) -> Ferns {
    let mut seed = Random(2893058);
    let root = Vec3::new(1.65, height(1.65, -3.965) - 0.065, -3.965);
    let mut head = Fronds::default();
    head.add(
        focal_arc(root),
        1.,
        Vec3::new(0.072, 0.366, 0.096),
        Detail::Focal,
        &mut seed,
    );
    let mut crown = Fronds::default();
    // Explicit end points preserve the fan silhouette in the portrait shot,
    // while keeping the focal frond clear at the end of the camera move.
    for (x, y, z, arch) in [
        (0.88, 0.90, -4.22, 0.89),
        (0.98, 1.01, -4.12, 1.00),
        (0.895, 1.092, -4.17, 1.09),
        (1.19, 1.32, -4.27, 1.38),
        (1.92, 1.21, -4.42, 1.62),
        (2.52, 0.96, -4.21, 1.43),
        (2.48, 0.63, -3.57, 1.13),
        (1.98, 0.56, -3.0, 1.14),
        (1.43, 0.44, -3.12, 0.94),
        (1.22, 0.40, -3.44, 0.78),
        (0.92, 0.53, -4.61, 0.92),
        (1.98, 0.62, -4.86, 1.20),
        (1.66, 1.51, -3.72, 1.65),
        (1.93, 1.20, -3.37, 1.54),
        (1.74, 0.74, -3.25, 1.08),
        (1.16, 1.13, -4.11, 1.25),
        (0.802, 0.955, -4.65, 1.13),
        (0.598, 0.953, -4.71, 1.08),
        (0.63, 0.823, -4.375, 0.88),
        (0.778, 1.036, -4.34, 1.18),
        (1.18, 1.39, -4.21, 1.48),
        (1.044, 0.74, -3.345, 0.89),
        (1.09, 0.46, -3.43, 0.65),
        (1.023, 1.23, -4.59, 1.47),
        (1.075, 0.65, -3.74, 0.81),
        (0.98, 0.51, -3.405, 0.73),
        (1.077, 0.79, -3.71, 0.94),
    ] {
        let tip = Vec3::new(x, y, z) - root;
        let a = arch - root.y;
        let lateral = tip.with_y(0.);
        let arc = Arc([
            Vec3::ZERO,
            lateral * 0.15 + Vec3::Y * (a * 0.62),
            lateral * 0.69 + Vec3::Y * (a * 1.27),
            tip,
        ]);
        let color = Vec3::new(
            seed.range(0.04, 0.135),
            seed.range(0.34, 0.57),
            seed.range(0.034, 0.13),
        );
        crown.add(arc, seed.range(1.10, 1.56), color, Detail::Close, &mut seed);
    }
    let mut spots = vec![
        (-1.44, -4.12, 1.23),
        (-1.05, -2.55, 0.74),
        (1.06, -3.48, 0.57),
        (1.18, -3.12, 0.54),
        (0.922, -3.91, 0.39),
        (-2.02, -7.34, 1.04),
        (1.76, -6.43, 0.92),
        (-0.86, -8.72, 0.46),
        (2.37, -3.57, 0.73),
    ];
    for _ in 0..112 {
        let (x, z) = (seed.range(-15.7, 15.7), seed.range(-15.7, 15.7));
        let clear = |px: f32, pz: f32, r: f32| (px - x).hypot(pz - z) >= r;
        if (x.abs() >= 2.9 || !(-10.0..1.0).contains(&z))
            && trunks().iter().all(|&(px, pz, r)| clear(px, pz, r + 0.28))
            && spots.iter().all(|&(px, pz, _)| clear(px, pz, 0.9))
        {
            spots.push((x, z, seed.range(0.52, 1.26)));
        }
    }
    if lesson {
        spots.retain(|&(x, z, _)| !crate::first_catch::in_clearing(x, z));
        spots.extend_from_slice(crate::first_catch::ferns());
    }
    Ferns {
        lamina: venation(false),
        transmission: venation(true),
        root,
        fronds: [head, crown],
        rosettes: (0..4)
            .map(|i| [Detail::Near, Detail::Far].map(|d| rosette(0x74b5ee9 + 65521 * i, d)))
            .collect(),
        sites: spots
            .into_iter()
            .map(|(x, z, scale)| {
                let ground = Vec3::new(x, height(x, z) - 0.063, z);
                (ground, scale, seed.unit() * TAU)
            })
            .collect(),
    }
}

pub fn plant(world: &mut World, owner: Entity, ferns: Ferns) {
    let lamina = kit::add(world, ferns.lamina);
    let transmission = kit::add(world, ferns.transmission);
    let foliage = StandardMaterial {
        base_color_texture: Some(lamina),
        double_sided: true,
        cull_mode: None,
        diffuse_transmission: 0.17,
        perceptual_roughness: 0.41,
        reflectance: 0.43,
        emissive: LinearRgba::rgb(0.004, 0.021, 0.005),
        ..default()
    };
    let wet = StandardMaterial {
        perceptual_roughness: 0.46,
        clearcoat: 0.11,
        clearcoat_perceptual_roughness: 0.235,
        emissive: LinearRgba::rgb(0.039, 0.123, 0.045),
        emissive_texture: Some(transmission),
        ..foliage.clone()
    };
    let water = StandardMaterial {
        perceptual_roughness: 0.095,
        metallic: 0.27,
        reflectance: 0.75,
        ..default()
    };
    let sparkle = StandardMaterial {
        unlit: true,
        ..default()
    };
    let green = MeshMaterial3d(kit::add(world, foliage));
    let finish = [wet, water, sparkle].map(|m| MeshMaterial3d(kit::add(world, m)));

    for (fronds, hero) in ferns.fronds.into_iter().zip([true, false]) {
        let plant = world
            .spawn((
                ChildOf(owner),
                Transform::from_translation(ferns.root),
                Visibility::default(),
                Plant {
                    hero,
                    anchor: if hero {
                        HERO
                    } else {
                        ferns.root + Vec3::Y * 0.82
                    },
                    scale: 1.,
                    ..default()
                },
            ))
            .id();
        let parts = [fronds.tissue, fronds.water, fronds.glints];
        for (index, (part, finish)) in parts.into_iter().zip(&finish).enumerate() {
            let mesh = if hero { bending(part) } else { part.mesh() };
            let mesh = Mesh3d(kit::add(world, mesh));
            let mut part = world.spawn((ChildOf(plant), mesh, finish.clone()));
            if index > 0 {
                part.insert(NotShadowCaster);
            }
            if hero {
                part.insert((DewFrond, MeshMorphWeights::Value { weights: vec![0.] }));
            }
        }
    }

    let rosettes: Vec<_> = ferns
        .rosettes
        .into_iter()
        .map(|pair| pair.map(|mesh| Mesh3d(kit::add(world, mesh))))
        .collect();
    let detail = [
        kit::fade(0.0..0.0, 4.6..6.3),
        kit::fade(4.6..6.3, 20.0..23.0),
    ];
    for ((ground, scale, yaw), pair) in ferns.sites.into_iter().zip(rosettes.iter().cycle()) {
        world
            .spawn((
                ChildOf(owner),
                Transform::from_translation(ground)
                    .with_scale(Vec3::splat(scale))
                    .with_rotation(Quat::from_rotation_y(yaw)),
                Visibility::default(),
                Plant {
                    anchor: ground + Vec3::Y * scale * 0.43,
                    scale,
                    yaw,
                    ..default()
                },
            ))
            .with_children(|parent| {
                for (mesh, range) in pair.iter().zip(&detail) {
                    parent.spawn((mesh.clone(), green.clone(), range.clone()));
                }
            });
    }
}

// Analytic damped oscillator. Its closed-form update keeps the same spring
// frequency at interactive rates and during fixed-rate frame capture.
fn spring(plant: &mut Plant, target: f32, dt: f32) {
    let (s, c) = (dt * 12.).sin_cos();
    let decay = (-5.5 * dt).exp();
    let a = plant.flex - target;
    let b = (plant.velocity + 5.5 * a) / 12.;
    let offset = decay * (a * c + b * s);
    plant.flex = target + offset;
    plant.velocity = decay * 12. * (b * c - a * s) - 5.5 * offset;
}

fn sway(
    view: Res<View>,
    time: Res<Time>,
    mut events: MessageWriter<Brush>,
    mut plants: Query<(&mut Plant, &mut Transform)>,
    mut morphs: Query<&mut MeshMorphWeights, With<DewFrond>>,
) {
    let t = view.clock(&time);
    for (mut plant, mut tr) in &mut plants {
        let offset = plant.anchor - view.position;
        let proximity = (1. - offset.xz().length() / (0.54 * plant.scale)).clamp(0., 1.);
        let ray = offset.dot(view.forward);
        let touch = view.touch
            && (0.0..1.85).contains(&ray)
            && (offset - view.forward * ray).length()
                < if plant.hero { 0.24 } else { 0.39 * plant.scale };
        let brush = if view.replay.is_some() {
            plant.hero && (7.75..11.9).contains(&t)
        } else {
            touch || proximity > 0.20
        };
        if brush && !plant.contact {
            events.write(Brush(plant.anchor));
            if view.replay.is_none() {
                plant.velocity += if touch { 19. } else { 6. };
            }
        }
        plant.contact = brush;
        if view.replay.is_some() {
            plant.flex = if !plant.hero || t < 7.75 {
                0.
            } else if t < 11.9 {
                (1. - (-5. * (t - 7.75)).exp()) * (0.55 + 0.15 * (t * 3.4).cos())
            } else {
                0.416 * (-4. * (t - 11.9)).exp() * (12. * (t - 11.9)).cos()
            };
            plant.velocity = 0.;
        } else {
            spring(&mut plant, proximity, time.delta_secs());
        }
        let phase = plant.anchor.x * 1.6 - plant.anchor.z;
        let breeze = (1.53 * t + phase).sin() + 0.32 * (3.17 * t + phase * 2.3).sin();
        if plant.hero {
            for mut weights in &mut morphs {
                if let MeshMorphWeights::Value { weights } = &mut *weights {
                    weights[0] = plant.flex + breeze * 0.051;
                }
            }
        } else {
            let away = offset.with_y(0.).normalize_or_zero();
            let tilt = (Vec3::Y.cross(away)) * plant.flex * 0.24;
            tr.rotation = Quat::from_scaled_axis(tilt + Vec3::Z * breeze * 0.013)
                * Quat::from_rotation_y(plant.yaw);
        }
    }
}

pub fn export(out: &crate::web_bake::Bake) -> std::io::Result<()> {
    let plants = prepare();
    out.image("lamina.rgba", &plants.lamina)?;
    out.image("transmission.rgba", &plants.transmission)?;
    for (i, frond) in plants.fronds.into_iter().enumerate() {
        for (name, part) in [
            ("tissue", frond.tissue),
            ("water", frond.water),
            ("glints", frond.glints),
        ] {
            if !part.indices.is_empty() {
                out.mesh(&format!("fern-{i}-{name}"), &part.mesh())?;
            }
        }
    }
    for (kind, pair) in plants.rosettes.iter().enumerate() {
        for (tier, m) in pair.iter().enumerate() {
            out.mesh(&format!("rosette-{kind}-{tier}"), m)?;
        }
    }
    let sites = plants
        .sites
        .iter()
        .map(|(p, s, y)| (p.to_array(), s, y))
        .collect::<Vec<_>>();
    out.json(
        "ferns.json",
        serde_json::json!({"root":plants.root.to_array(),"anchor":HERO.to_array(),"sites":sites}),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frond_tracks_focus_at_different_terrain_heights() {
        for h in [0., 0.3, 0.5] {
            let root = Vec3::new(1.65, h, -3.965);
            assert!((root + focal_arc(root).point(0.85)).distance(HERO) < 1e-5);
        }
    }

    #[test]
    fn contact_recovers_at_matching_rate() {
        let response = |hz: u32| {
            let mut fern = Plant {
                velocity: 19.,
                ..default()
            };
            for _ in 0..hz / 2 {
                spring(&mut fern, 0., 1. / hz as f32);
            }
            fern.flex
        };
        assert!((response(24) - response(60)).abs() < 1e-5);
        assert!(response(30).abs() < 0.05);
    }

    #[test]
    fn full_mip_chain_reaches_one_texel() {
        let image = venation(false);
        assert_eq!(image.texture_descriptor.mip_level_count, 10);
        let expected: usize = (0..10)
            .map(|i| 4 * (512usize >> i) * (128usize >> i).max(1))
            .sum();
        assert_eq!(image.data.unwrap().len(), expected);
    }
}
