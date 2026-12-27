//! The CPU surface is shared by collision, tree and fern anchors, and the GPU grass groom.
use super::trees;
use crate::{
    kit::{self, Geometry, Random},
    player::View,
};
use bevy::{
    asset::AssetEventSystems,
    light::NotShadowCaster,
    mesh::MeshVertexBufferLayoutRef,
    pbr::{ExtendedMaterial, MaterialExtension, MaterialExtensionKey, MaterialExtensionPipeline},
    prelude::*,
    render::{
        render_resource::{
            AsBindGroup, CompareFunction, RenderPipelineDescriptor, SpecializedMeshPipelineError,
        },
        storage::ShaderBuffer,
    },
    shader::ShaderRef,
};
use std::{f32::consts::TAU, ops::Range};

pub fn plugin(app: &mut App) {
    app.add_plugins(MaterialPlugin::<GrassMaterial>::default())
        .add_systems(Update, press_leaves.run_if(any_with_component::<Sole>))
        .add_systems(
            PostUpdate,
            brush.before(AssetEventSystems).run_if(super::active),
        );
}

fn cubic(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}

fn path(z: f32) -> f32 {
    0.08 * (z * 2.25 - 1.35).sin() + 0.115 * (z * 0.86 + 2.4).sin() - 0.033
        + 0.25 * cubic((-z - 2.52) * 0.96)
        + 0.061 * (z * 5.1 + 1.16).sin()
        + 0.038 * (z * 3.8 - 2.32).cos()
}

fn road(x: f32, z: f32) -> f32 {
    (x - path(z)).abs() * (1. + 0.26 * cubic((-z - 1.9) * 1.35)) + 0.4 * cubic((z.abs() - 7.) / 4.)
}

fn grade(x: f32, z: f32) -> f32 {
    0.075 * (x * 1.42 + z * 0.48).sin() * (z * 0.54).cos()
        + 0.09 * (x * 0.69 - z * 0.34).sin() * cubic(road(x, z))
        + 0.88 * cubic((x.abs().max(z.abs()) - 11.) / 8.)
}

fn hash(mut v: u32) -> u32 {
    v ^= v >> 16;
    v = v.wrapping_mul(0x7feb352d);
    v ^= v >> 15;
    v = v.wrapping_mul(0x846ca68b);
    v ^ (v >> 16)
}

fn cell(i: i32, j: i32) -> u32 {
    hash((i as u32).wrapping_mul(0x910d_aaad) ^ (j as u32).wrapping_mul(0x718b_2a33))
}

fn puff(x: f32, z: f32) -> f32 {
    // Smooth maximum of differently sized, asymmetric domes. Orient the first
    // two banks toward the cleft, so the dark channel stays visible between them.
    let dx = x - path(z);
    let q = cubic((dx.abs() - 0.36) * 1.6);
    let u = (dx + x * q) / (1. + q) * 1.105
        + 0.112 * (z * 2.3 + x * 1.6).sin()
        + 0.089 * (z * 4.1 - x * 3.6).cos();
    let v = z * 1.38
        + 0.19 * (x * 3.2).sin()
        + 0.071 * (x * 2.6 + z * 3.8).sin()
        + 0.104 * (z * 1.91 - x * 3.44).sin();
    let i = u.floor() as i32;
    let j = v.floor() as i32;
    let mut y: f32 = 0.;
    for a in i - 1..=i + 1 {
        for b in j - 1..=j + 1 {
            let h = cell(a, b);
            let jitter = |shift: u32| ((h >> shift) & 255) as f32 / 255.;
            let rx = (u - a as f32 - 0.235 - jitter(0) * 0.53) * (1.41 + jitter(16) * 0.57);
            let rz = (v - b as f32 - 0.25 - jitter(8) * 0.50) * (1.47 + jitter(24) * 0.49);
            let r = (1. - rx * rx - rz * rz).max(0.);
            let top = r * (1.5 - r * 0.5) * (0.194 + jitter(16) * 0.184);
            let overlap = (0.13 - (y - top).abs()).max(0.);
            y = y.max(top) + (overlap * overlap / 0.52).min(top * 0.5);
        }
    }
    // Fit the visible silhouettes along the camera track individually. Each
    // dome has a center, two horizontal radii and a height in metres.
    const BANK: &[[f32; 5]] = &[
        [-0.53, -1.36, 0.59, 0.54, 0.274],
        [0.61, -1.59, 0.60, 0.52, 0.264],
        [-0.41, -2.16, 0.53, 0.58, 0.375],
        [0.64, -2.44, 0.53, 0.57, 0.314],
        [-0.69, -2.95, 0.63, 0.58, 0.292],
        [0.48, -3.02, 0.51, 0.47, 0.262],
        [-0.41, -3.74, 0.47, 0.64, 0.364],
        [0.82, -3.69, 0.60, 0.58, 0.353],
        [-0.35, -4.49, 0.55, 0.48, 0.239],
        [0.70, -4.36, 0.51, 0.46, 0.291],
        [-0.44, -5.29, 0.63, 0.63, 0.317],
        [0.74, -5.02, 0.71, 0.48, 0.32],
        [-0.47, -6.11, 0.54, 0.54, 0.276],
        [0.89, -5.78, 0.64, 0.55, 0.376],
        [-0.27, -6.83, 0.67, 0.52, 0.216],
        [0.65, -6.56, 0.54, 0.62, 0.257],
    ];
    let blend = cubic((1.45 - x.abs()) * 2.) * cubic((-z - 0.5) * 2.) * cubic(z + 7.25);
    if blend > 0. {
        let mut bank = 0.06_f32;
        for [cx, cz, rx, rz, peak] in BANK {
            let dy = z - cz;
            let du = (x - cx + (x * 5.2 + cz).sin() * 0.21 * dy) / rx;
            let profile = 1. - du * du - (dy / rz).powi(2);
            if profile > 0. {
                let mound = peak * (0.64 * profile.sqrt() + 0.36 * profile);
                bank = bank.max(mound) + (0.065 - (bank - mound).abs()).max(0.).powi(2) / 0.26;
            }
        }
        y += blend * (bank - y);
    }
    let fern = cubic(1. - ((x - 1.65).powi(2) + (z + 4.1).powi(2)) * 2.);
    y * (1. - fern) + fern * 0.285
}

pub fn height(x: f32, z: f32) -> f32 {
    let cushion = cubic((road(x, z) - 0.039) * 3.8);
    let foreground = cubic((z + 2.8) * 0.83) * cubic(1.8 - x.abs());
    grade(x, z)
        + cushion * (0.045 + puff(x, z) * (1. - 0.19 * foreground))
        + 0.011 * (x * 13.3 + z * 7.1).sin() * (z * 13.6 - x * 4.).cos()
}

/// Average underfoot compression over a footprint instead of tracking every blade.
pub fn floor(x: f32, z: f32) -> f32 {
    let ground = grade(x, z);
    let mean =
        (height(x - 0.18, z) + height(x + 0.18, z) + height(x, z - 0.18) + height(x, z + 0.18))
            / 4.;
    ground + (mean - ground) * 0.66 * cubic((road(x, z) - 0.16) / 0.55)
}

// 1 metre grass instances, 2 metre terrain chunks. Both read precisely the
// same samples. The outer ring is stretched into the distant forest.
const HALF: i32 = 22;
const RES: i32 = 21;
const WIDTH: i32 = HALF * 2 * RES + 1;
pub const FIELD_BYTES: usize = (WIDTH * WIDTH * 4) as usize;

fn metres(sample: i32) -> f32 {
    sample as f32 / RES as f32 - HALF as f32
}

fn turf(x: f32, z: f32, h: f32) -> f32 {
    let crest = cubic((h - grade(x, z)) * 4.5);
    let edge = cubic((road(x, z) + 0.021) * 4.);
    let grain = (3.2 * x + 1.5 * z).cos() * (5.8 * z - 2.4 * x).sin();
    let shade = ((x * 1.75 - z).sin() + (z * 2.5 + x * 0.72).cos()) * 0.5;
    0.135 + edge * (0.27 + crest * 0.485 + 0.074 * grain + shade * 0.065)
}

pub fn bake() -> Vec<u8> {
    (0..WIDTH)
        .flat_map(|j| (0..WIDTH).map(move |i| height(metres(i), metres(j))))
        .flat_map(f32::to_le_bytes)
        .collect()
}

struct Surface(Vec<f32>);
impl Surface {
    fn elevation(&self, i: i32, j: i32) -> f32 {
        self.0[(j.clamp(0, WIDTH - 1) * WIDTH + i.clamp(0, WIDTH - 1)) as usize]
    }
    fn normal(&self, i: i32, j: i32) -> Vec3 {
        Vec3::new(
            self.elevation(i - 1, j) - self.elevation(i + 1, j),
            2. / RES as f32,
            self.elevation(i, j - 1) - self.elevation(i, j + 1),
        )
        .normalize()
    }
    /// Height, slope and turf density for the grass vertex shader.
    fn field(&self) -> Image {
        let mut data = Vec::with_capacity(FIELD_BYTES);
        for j in 0..WIDTH {
            for i in 0..WIDTH {
                let h = self.elevation(i, j);
                let n = self.normal(i, j);
                let texel = [
                    (h + 0.25) * 0.5,
                    n.x * 0.5 + 0.5,
                    n.z * 0.5 + 0.5,
                    turf(metres(i), metres(j), h),
                ];
                data.extend(texel.map(|x| (x.clamp(0., 1.) * 255. + 0.5) as u8));
            }
        }
        kit::texture([WIDTH as u32, WIDTH as u32, 1], data)
    }
    fn patch(&self, sx: i32, sz: i32) -> Mesh {
        let mut mesh = Geometry::default();
        let stretch = |v: i32| {
            let clamped = v.clamp(0, WIDTH - 1);
            (clamped as f32 + 14. * (v - clamped) as f32) / RES as f32 - HALF as f32
        };
        for row in 0..=2 * RES {
            for col in 0..=2 * RES {
                let i = sx * RES + col;
                let j = sz * RES + row;
                let (x, z) = (stretch(i), stretch(j));
                let (y, n) = if (0..WIDTH).contains(&i) && (0..WIDTH).contains(&j) {
                    (self.elevation(i, j), self.normal(i, j))
                } else {
                    (height(x, z), Vec3::Y)
                };
                let wet = cubic(road(x, z) * 5.);
                let crest = cubic((y - grade(x, z)) * 3.5);
                let tint = Vec3::new(2.10, 1.83, 0.75).lerp(
                    Vec3::new(0.66, 1.08, 0.76).lerp(Vec3::new(0.87, 1.64, 1.29), crest),
                    wet,
                );
                let uv = Vec2::new(x * 0.89 + z * 0.24, z * 0.87 - x * 0.24);
                mesh.push(Vec3::new(x, y, z), n, tint.extend(1.), uv);
            }
            if row > 0 {
                mesh.strip(2 * RES as u32 + 1);
            }
        }
        mesh.mesh()
    }
}

#[derive(Asset, AsBindGroup, Reflect, Clone, Debug)]
struct Grass {
    #[texture(100, visibility(vertex))]
    #[sampler(101, visibility(vertex))]
    field: Handle<Image>,
    // Rewritten in place. A uniform would mark every tuft as changed on every frame.
    #[storage(102, read_only, visibility(vertex))]
    motion: Handle<ShaderBuffer>,
}
type GrassMaterial = ExtendedMaterial<StandardMaterial, Grass>;
impl MaterialExtension for Grass {
    fn vertex_shader() -> ShaderRef {
        "shaders/grass.wesl".into()
    }
    fn prepass_vertex_shader() -> ShaderRef {
        Self::vertex_shader()
    }
    fn enable_shadows() -> bool {
        false
    }
    /// The prepass has already dithered every fade, so the main pass only has to match its
    /// depth. Without a discard, the GPU can skip the blades hidden behind others.
    fn specialize(
        _: &MaterialExtensionPipeline,
        pipeline: &mut RenderPipelineDescriptor,
        _: &MeshVertexBufferLayoutRef,
        _: MaterialExtensionKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        let vertex = &mut pipeline.vertex.shader_defs;
        if !vertex.contains(&"PREPASS_PIPELINE".into()) {
            let fragment = &mut pipeline.fragment.as_mut().unwrap().shader_defs;
            for defs in [vertex, fragment] {
                defs.retain(|def| *def != "VISIBILITY_RANGE_DITHER".into());
            }
            let depth = pipeline.depth_stencil.as_mut().unwrap();
            depth.depth_write_enabled = Some(false);
            depth.depth_compare = Some(CompareFunction::Equal);
        }
        Ok(())
    }
}

// Field origin, samples per metre and field width, as the shader addresses them.
const GROOM: Vec4 = Vec4::new(HALF as f32, HALF as f32, RES as f32, WIDTH as f32);

#[derive(Default)]
struct Drag {
    velocity: Vec3,
    position: Vec3,
    previous: Vec4,
}

#[derive(Component)]
pub struct Sole(pub usize);
#[derive(Component)]
struct Underfoot(Transform);
const AWAY: Vec4 = Vec4::new(50., 50., 50., 0.);
fn footprints(feet: &Query<(&Sole, &GlobalTransform)>) -> [Vec4; 6] {
    let mut out = [AWAY; 6];
    for (index, bone) in feet.iter() {
        let v = bone.forward().as_vec3();
        let point = bone.translation() - Vec3::Y * if index.0 < 2 { 0.074 } else { 0.086 };
        out[index.0] = point.extend(v.x.atan2(-v.z));
    }
    out
}
/// Compress small, broad leaves under a planted sole. Restore their
/// authored transforms on lift. Static foliage elsewhere stays batched.
fn press_leaves(
    feet: Query<(&Sole, &GlobalTransform)>,
    mut leaves: Query<(&Underfoot, &mut Transform)>,
) {
    let soles = footprints(&feet);
    for (rest, mut current) in &mut leaves {
        let mut pose = rest.0;
        let point = pose.translation.xz();
        let mut load = 0f32;
        for (i, sole) in soles.iter().enumerate() {
            let r = point - sole.xz();
            if r.length_squared() > 0.34 {
                continue;
            }
            let dir = Vec2::new(sole.w.sin(), -sole.w.cos());
            let d = r - dir * dir.dot(r).clamp(-0.033, 0.158);
            let width = if i < 2 { 0.10 } else { 0.143 };
            let contact = 1. - cubic((d.length() - width) / 0.084);
            load = load.max(contact * (1. - cubic((sole.y - pose.translation.y - 0.08) / 0.123)));
        }
        if load > 0. {
            pose.translation.y -= load * 0.067;
            pose.scale.y *= 1. - 0.70 * load;
        }
        if *current != pose {
            *current = pose;
        }
    }
}
/// The undergrowth trails each footfall.
fn brush(
    view: Res<View>,
    time: Res<Time>,
    mut drag: Local<Drag>,
    grass: Res<Assets<GrassMaterial>>,
    mut buffers: ResMut<Assets<ShaderBuffer>>,
    feet: Query<(&Sole, &GlobalTransform)>,
) {
    // Reset on seeks, so a replay jump or a return to the initial position
    // never sends a sweep across the scene.
    if view.cut || drag.position.distance_squared(view.position) > 1. {
        drag.position = view.position;
        drag.velocity = Vec3::ZERO;
    }
    let dt = time.delta_secs().min(1. / 24.);
    let acceleration = 225. * (view.position - drag.position) - 20. * drag.velocity;
    drag.velocity += acceleration * dt;
    let movement = drag.velocity * dt;
    drag.position += movement;
    let current = drag.position.extend(view.clock(&time));
    let soles = footprints(&feet);
    for (_, material) in grass.iter() {
        if let Some(mut motion) = buffers.get_mut(&material.extension.motion) {
            let mut data = Vec::with_capacity(9);
            data.extend([current, drag.previous, GROOM]);
            data.extend(soles);
            *motion = data.into();
        }
    }
    drag.previous = current;
}

/// Build a patch of tufts. Positions keep the common blade root and height,
/// UVs encode the horizontal deflection, alpha is distance along each blade.
fn blades(seed: u32, count: usize, segments: usize, width: f32) -> Mesh {
    let mut mesh = Geometry::default();
    let mut rng = Random(seed);
    for _ in 0..count {
        let center = Vec2::new(rng.unit() - 0.5, rng.unit() - 0.5);
        let curl = rng.radial();
        let length = 0.163 + rng.unit() * 0.055;
        let hue = rng.unit();
        for _ in 0..13 {
            let ray = rng.radial();
            let base = center + ray * (0.005 + 0.029 * rng.unit());
            let bend = ray * (0.012 + 0.081 * rng.unit()) + curl * 0.045;
            let dir = (ray + rng.radial() * 0.58).normalize();
            let side = Vec2::new(-dir.y, dir.x) * width * (0.72 + 0.5 * rng.unit());
            let h = length * (0.70 + 0.37 * rng.unit());
            let tint = Vec3::new(0.074, 0.521, 0.173).lerp(Vec3::new(0.134, 0.582, 0.098), hue)
                * (0.73 + 0.47 * rng.unit());
            let idx = mesh.next();
            for k in 0..=segments {
                let t = k as f32 / segments as f32;
                let p = Vec3::new(base.x, -0.021 + h * (1.54 * t - 0.63 * t * t), base.y);
                let cross = side * (1. - 0.39 * t - 0.61 * t * t);
                let offset = bend * (t * t * 1.19);
                let pigment = tint * (0.12 + t * 1.28);
                mesh.push(p, Vec3::Y, pigment.extend(t), offset - cross);
                if k == segments {
                    break;
                }
                mesh.push(p, Vec3::Y, pigment.extend(t), offset + cross);
                let a = idx + k as u32 * 2;
                mesh.indices.extend([a, a + 1, a + 2]);
                if k + 1 < segments {
                    mesh.indices.extend([a + 1, a + 3, a + 2]);
                }
            }
            // Arc-length placement shares the blade's wind deformation. A few
            // low-poly beads interrupt the silhouette and catch rose light.
            if segments > 1 && rng.unit() < 0.0082 {
                let p = Vec3::new(base.x, 0.91 * h - 0.021, base.y);
                let frost = Vec3::new(9.4, 3.7, 5.65).lerp(Vec3::new(7.5, 5.6, 3.2), rng.unit());
                let k = mesh.next();
                let r = 0.0015 + 0.0018 * rng.unit();
                for w in [Vec3::X, Vec3::Z, -Vec3::X, -Vec3::Z, Vec3::Y, -Vec3::Y] {
                    let value = 0.52 + 0.28 * w.y + 0.12 * w.x;
                    mesh.push(
                        p + Vec3::Y * w.y * r,
                        Vec3::Y,
                        (frost * value).extend(1.0),
                        bend * 1.19 + w.xz() * r,
                    );
                }
                for corner in 0..4 {
                    let a = k + corner;
                    let b = k + (corner + 1) % 4;
                    mesh.indices.extend([a, b, k + 4, b, a, k + 5]);
                }
            }
        }
    }
    // Include the displaced patch in the renderer's mesh-local culling bounds.
    for p in [Vec3::new(-0.95, -0.35, -0.95), Vec3::new(0.95, 2.2, 0.95)] {
        mesh.push(p, Vec3::Y, Vec4::ONE, Vec2::ZERO);
    }
    mesh.mesh()
}

fn leaf_texture() -> Image {
    let mut pixels = Vec::with_capacity(96 * 96 * 4);
    let mut grain = Random(461);
    for row in 0..96 {
        for col in 0..96 {
            let t = col as f32 / 95.;
            let s = (row as f32 / 47.5 - 1.).abs();
            let vein = (TAU * (6.5 * t - 1.8 * s + 0.7 * s * s))
                .cos()
                .max(0.)
                .powi(9);
            let heart = (-215. * (t - 0.61 + s * 0.19).powi(2)).exp();
            let value = 0.68 + 0.11 * vein + 0.16 * heart + 0.09 * grain.unit() - 0.07 * s;
            pixels.extend([
                (value * 255.) as u8,
                (value * 253.) as u8,
                ((value + 0.115 * heart) * 255.) as u8,
                255,
            ]);
        }
    }
    kit::texture([96, 96, 1], pixels)
}

// A patch of woodland sorrel with folded leaves and small, five-petal blossoms.
fn sorrel(seed: u32, flowering: bool) -> Mesh {
    let mut rng = Random(seed);
    let mut mesh = Geometry::default();
    for i in 0..24 {
        let radial = rng.radial() * rng.unit().sqrt();
        let root = Vec3::new(radial.x * 0.15, -0.055, radial.y * 0.15);
        let bloom = flowering && i % 4 == 0;
        let tip = root
            + Vec3::new(
                radial.x * 0.045,
                0.178 + rng.unit() * 0.067 + if bloom { 0.06 } else { 0. },
                radial.y * 0.045,
            );
        let start = mesh.next();
        for p in [root, tip] {
            for offset in [Vec3::X, Vec3::Z, -Vec3::X] {
                mesh.push(
                    p + offset * 0.0012,
                    Vec3::Y,
                    Vec4::new(0.052, 0.17, 0.029, 1.),
                    Vec2::ZERO,
                );
            }
        }
        for j in 0..3 {
            let a = start + j;
            let b = start + (j + 1) % 3;
            mesh.indices.extend([a, b, a + 3, a + 3, b, b + 3]);
        }
        let count = if bloom { 5 } else { 3 };
        let phase = rng.unit() * TAU;
        let hue = rng.unit();
        let color = if bloom {
            Vec3::new(1., 0.19, 0.39).lerp(Vec3::new(0.78, 0.68, 1.), hue)
        } else {
            Vec3::new(0.054, 0.274, 0.083).lerp(Vec3::new(0.163, 0.51, 0.125), hue)
        };
        for k in 0..count {
            let angle = phase + TAU * (k as f32 / count as f32);
            let axis = Vec3::new(angle.sin(), 0., angle.cos());
            let side = axis.cross(Vec3::Y);
            let size = if bloom {
                0.011
            } else {
                0.023 + 0.014 * rng.unit()
            };
            let rise = rng.unit() * 0.96 - 0.48;
            let twist = rng.unit() * 0.85 - 0.42;
            let base = mesh.next();
            for row in 0..=6 {
                let t = row as f32 / 6.;
                let width = [0.035, 0.22, 0.365, 0.49, 0.51, 0.45, 0.19][row];
                for j in -1..=1 {
                    let s = j as f32;
                    let lift =
                        t * (rise + 0.49 - 0.51 * t) + s.abs() * width * 0.33 + s * twist * width;
                    let p = tip + (axis * t + side * s * width + Vec3::Y * lift) * size;
                    let normal =
                        (Vec3::Y - axis * (rise + 0.41 - 0.72 * t) - side * s * 0.36).normalize();
                    let streak = if j == 0 { 1.18 } else { 0.83 };
                    mesh.push(
                        p,
                        normal,
                        (color * (0.52 + 0.6 * t) * streak).extend(1.),
                        Vec2::new(t, 0.5 + 0.5 * s),
                    );
                    if row < 6 && j < 1 {
                        let a = base + row as u32 * 3 + (j + 1) as u32;
                        mesh.indices.extend([a, a + 3, a + 1, a + 1, a + 3, a + 4]);
                    }
                }
            }
        }
    }
    mesh.mesh()
}

/// Blades get fewer, wider and simpler with distance. Tiers dither across shared margins.
struct Tier {
    count: usize,
    segments: usize,
    width: f32,
    from: Range<f32>,
    to: Range<f32>,
    radius: i32,
}
const TIERS: [Tier; 3] = [
    Tier {
        count: 706,
        segments: 4,
        width: 0.0028,
        from: 0.0..0.0,
        to: 3.6..4.55,
        radius: 19,
    },
    Tier {
        count: 204,
        segments: 2,
        width: 0.0048,
        from: 3.6..4.55,
        to: 7.0..8.5,
        radius: 21,
    },
    Tier {
        count: 25,
        segments: 1,
        width: 0.011,
        from: 7.0..8.5,
        to: 13.0..17.0,
        radius: 22,
    },
];

struct Sprig {
    kind: usize,
    pose: Transform,
    reach: Range<f32>,
}

fn sprigs(surface: &Surface) -> Vec<Sprig> {
    let mut sprigs = vec![];
    let mut rng = Random(92733);
    let mut put = |kind, p: Vec2, sink: f32, scale: Vec3, turn: Quat, reach| {
        sprigs.push(Sprig {
            kind,
            pose: Transform::from_xyz(p.x, height(p.x, p.y) - sink, p.y)
                .with_scale(scale)
                .with_rotation(turn),
            reach,
        });
    };
    // Broad-leaf banks frame the opening. Roots sit below the canopy edge;
    // leaves at different distances give a layered, out-of-focus foreground.
    for (x, z, size) in [
        (-0.58, -1.38, 1.87),
        (-0.72, -1.86, 1.52),
        (-0.81, -2.27, 1.46),
        (0.66, -1.33, 1.86),
        (0.83, -1.81, 1.44),
        (1.17, -2.82, 1.41),
        (1.44, -3.25, 1.16),
    ] {
        for kind in [1, 5] {
            let p = Vec2::new(x, z) + rng.radial() * (rng.unit() * 0.079);
            let scale = Vec3::splat(size * (0.87 + rng.unit() * 0.25));
            let turn = Quat::from_rotation_y(rng.unit() * TAU);
            put(kind, p, 0.04, scale, turn, 9.0..11.0);
        }
    }
    for i in 0..1200 {
        let center = match i {
            0 => Vec2::new(-0.84, -2.91),
            1 => Vec2::new(0.77, -1.47),
            2 => Vec2::new(-0.59, -1.43),
            3 => Vec2::new(1.19, -4.52),
            _ => Vec2::new(rng.unit() * 38. - 19., rng.unit() * 38. - 19.),
        };
        for _ in 0..3 {
            let p = center + rng.radial() * rng.unit() * 0.28;
            let scale = Vec3::splat(0.44 + rng.unit() * 0.82);
            let kind = (rng.unit() * SORRELS as f32) as usize;
            let [i, j] = [p.x, p.y].map(|v| ((v + HALF as f32) * RES as f32).round() as i32);
            let slant = Quat::from_rotation_arc(Vec3::Y, surface.normal(i, j));
            let turn = slant * Quat::from_rotation_y(rng.unit() * TAU);
            put(kind, p, 0.018, scale, turn, 6.0..8.5);
        }
    }
    // Tiny, isolated ground-cover rosettes in the channel, where the
    // larger grass tufts give way to moist soil and moss.
    for i in 0..108 {
        let z = -7.5 + (i as f32 + rng.unit()) * 0.115;
        let x = path(z) + (rng.unit() - 0.5) * 0.22;
        let scale = (0.16 + rng.unit() * 0.24) * Vec3::new(1.3, 1., 1.3);
        let turn = Quat::from_rotation_y(rng.unit() * TAU);
        put(1 + i % 2, Vec2::new(x, z), 0.009, scale, turn, 3.5..4.25);
    }
    sprigs
}

const SORRELS: u32 = 8;
pub struct Ground {
    patches: Vec<Mesh>,
    field: Image,
    tufts: [[Mesh; 4]; 3],
    sorrels: Vec<Mesh>,
    leaf: Image,
    sprigs: Vec<Sprig>,
}

/// Run off the main thread while approaching a grove threshold.
pub fn prepare(lesson: bool) -> Result<Ground, String> {
    let path = if lesson {
        "encounters/first-catch/Grove.rgba"
    } else {
        "cards/terrain.bin"
    };
    let bytes = std::fs::read(anemoia::author::assets_root().join(path))
        .map_err(|e| format!("Missing grove terrain · {e}"))?;
    if bytes.len() != FIELD_BYTES {
        return Err(format!("Invalid grove field · {path}"));
    }
    let surface = Surface(
        bytes
            .as_chunks()
            .0
            .iter()
            .copied()
            .map(|v: [u8; 4]| {
                if lesson {
                    v[0] as f32 / 127.5 - 0.25
                } else {
                    f32::from_le_bytes(v)
                }
            })
            .collect(),
    );
    let mut plants = sprigs(&surface);
    if lesson {
        plants.retain_mut(|s| {
            let x = s.pose.translation.x;
            let z = s.pose.translation.z;
            if crate::first_catch::in_clearing(x, z) && (z + 5.75).abs() < 1.22 {
                return false;
            }
            let i = ((x + HALF as f32) * RES as f32).round() as i32;
            let j = ((z + HALF as f32) * RES as f32).round() as i32;
            s.pose.translation.y += surface.elevation(i, j) - height(x, z);
            true
        });
    }
    let corners = || (-2..=HALF * 2).step_by(2);
    Ok(Ground {
        patches: corners()
            .flat_map(|i| corners().map(move |j| (i, j)))
            .map(|(i, j)| surface.patch(i, j))
            .collect(),
        field: if lesson {
            kit::texture([WIDTH as u32, WIDTH as u32, 1], bytes)
        } else {
            surface.field()
        },
        tufts: TIERS.map(|t| [1, 2, 3, 4].map(|i| blades(hash(i), t.count, t.segments, t.width))),
        sorrels: (0..SORRELS)
            .map(|i| sorrel(hash(i + 30), i % 3 == 0))
            .collect(),
        leaf: leaf_texture(),
        sprigs: plants,
    })
}

pub fn plant(world: &mut World, root: Entity, ground: Ground) {
    let moss = trees::tiling_image(world.resource(), "textures/moss.png");
    let earth = kit::add(
        world,
        StandardMaterial {
            base_color_texture: Some(moss),
            perceptual_roughness: 0.88,
            reflectance: 0.24,
            ..default()
        },
    );
    for patch in ground.patches {
        let mesh = Mesh3d(kit::add(world, patch));
        world.spawn((ChildOf(root), mesh, MeshMaterial3d(earth.clone())));
    }

    let field = kit::add(world, ground.field);
    let motion = kit::add(world, ShaderBuffer::from(vec![Vec4::ZERO; 9]));
    let grass = kit::add(
        world,
        GrassMaterial {
            base: StandardMaterial {
                cull_mode: None,
                reflectance: 0.24,
                perceptual_roughness: 0.69,
                emissive: LinearRgba::new(0.001, 0.009, 0.002, 1.),
                ..default()
            },
            extension: Grass { field, motion },
        },
    );
    for (tier, tufts) in TIERS.into_iter().zip(ground.tufts) {
        let tufts = tufts.map(|mesh| Mesh3d(kit::add(world, mesh)));
        let span = move || -tier.radius..tier.radius;
        world.spawn_batch(
            span()
                .flat_map(move |i| span().map(move |j| (i, j)))
                .map(|(i, j)| {
                    (
                        ChildOf(root),
                        tufts[cell(i, j) as usize % tufts.len()].clone(),
                        MeshMaterial3d(grass.clone()),
                        Transform::from_xyz(i as f32 + 0.5, 0., j as f32 + 0.5),
                        kit::fade(tier.from.clone(), tier.to.clone()),
                        NotShadowCaster,
                    )
                })
                .collect::<Vec<_>>(),
        );
    }

    let leaf = kit::add(world, ground.leaf);
    let foliage = kit::add(
        world,
        StandardMaterial {
            cull_mode: None,
            base_color_texture: Some(leaf),
            perceptual_roughness: 0.48,
            reflectance: 0.32,
            ..default()
        },
    );
    let sorrels: Vec<_> = ground
        .sorrels
        .into_iter()
        .map(|mesh| Mesh3d(kit::add(world, mesh)))
        .collect();
    world.spawn_batch(
        ground
            .sprigs
            .into_iter()
            .map(|Sprig { kind, pose, reach }| {
                (
                    ChildOf(root),
                    sorrels[kind].clone(),
                    MeshMaterial3d(foliage.clone()),
                    Underfoot(pose),
                    pose,
                    kit::fade(0.0..0.0, reach),
                    NotShadowCaster,
                )
            })
            .collect::<Vec<_>>(),
    );
}

/// Export the exact source height, slope and turf texture plus instancing data.
pub fn export(out: &crate::web_bake::Bake) -> std::io::Result<()> {
    let ground = prepare(false).map_err(std::io::Error::other)?;
    out.image("terrain.rgba", &ground.field)?;
    out.image("leaf.rgba", &ground.leaf)?;
    for (i, m) in ground.sorrels.iter().enumerate() {
        out.mesh(&format!("sorrel-{i}"), m)?;
    }
    for (tier, tufts) in ground.tufts.iter().enumerate() {
        for (i, m) in tufts.iter().enumerate() {
            out.mesh(&format!("grass-{tier}-{i}"), m)?;
        }
    }
    let sprigs = ground
        .sprigs
        .iter()
        .map(|s| {
            (
                s.kind,
                s.pose.translation.to_array(),
                s.pose.rotation.to_array(),
                s.pose.scale.to_array(),
                s.reach.end,
            )
        })
        .collect::<Vec<_>>();
    out.json("sprigs.json", sprigs)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn path_has_a_visible_cleft_and_a_stable_fern_anchor() {
        assert!((height(1.65, -4.1) - 0.36).abs() < 0.015);
        for i in 0..=120 {
            let z = -(i as f32) * 0.05;
            let center = path(z);
            assert!((height(center, z) - floor(center, z)).abs() <= 0.012);
            for dx in [-0.5, 0.5] {
                let x = center + dx;
                assert!(height(x, z) - grade(x, z) > 0.03);
            }
        }
    }

    #[test]
    fn height_field_encoding_covers_the_playable_grove() {
        for j in -80..=80 {
            for i in -80..=80 {
                let (x, z) = (i as f32 / 4., j as f32 / 4.);
                assert!((-0.25..=1.75).contains(&height(x, z)));
                assert!((floor(x, z) - height(x, z)).abs() < 0.55);
            }
        }
    }

    #[test]
    fn ribbon_lods_are_indexed_correctly() {
        for segments in 1..=4 {
            let ribbons = blades(1774, 8, segments, 0.0028);
            let indices = ribbons.indices().unwrap();
            let count = 8 * 13;
            let vertices = ribbons.count_vertices() - 2; // two culling bounds
            let beads = (vertices - count * (2 * segments + 1)) / 6;
            assert_eq!(indices.len(), count * (2 * segments - 1) * 3 + beads * 24);
            assert!(indices.iter().all(|idx| idx < vertices));
        }
    }
}
