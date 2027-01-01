//! Static geometry is batched by material per card. Thousands of petals use one
//! draw, not thousands of ECS entities or individual mesh allocations.
use bevy::{asset::RenderAssetUsages, prelude::*, render::render_resource::PrimitiveTopology};
use std::f32::consts::{PI, TAU};
pub type Tint = [u8; 3];
pub fn color(c: Tint) -> Color {
    Color::srgb_u8(c[0], c[1], c[2])
}
pub fn mix(a: Tint, b: Tint, w: f32) -> Tint {
    std::array::from_fn(|i| (a[i] as f32 * (1. - w) + b[i] as f32 * w) as u8)
}
fn linear(c: Tint) -> [f32; 4] {
    color(c).to_linear().to_f32_array()
}
pub const GOLD: Tint = [241, 178, 74];
pub const PALE: Tint = [255, 226, 164];
pub const LIGHT: Tint = [255, 226, 127];
pub const WOOD: Tint = [111, 66, 53];
pub const INK: Tint = [39, 37, 64];
pub const MINT: Tint = [85, 212, 197];
pub const TILE: Tint = [57, 92, 111];

pub struct Dice(pub u32);
impl Dice {
    pub fn f(&mut self) -> f32 {
        self.0 = self.0.wrapping_mul(1664525).wrapping_add(1013904223);
        (self.0 >> 8) as f32 / 16777216.
    }
    pub fn between(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.f()
    }
    pub fn at(&mut self, r: f32) -> Vec3 {
        Vec3::new(self.between(-r, r), 0., self.between(-r, r))
    }
}
#[derive(Default)]
pub struct Batch {
    pub(super) p: Vec<[f32; 3]>,
    n: Vec<[f32; 3]>,
    pub(super) colors: Vec<[f32; 4]>,
}
impl Batch {
    pub fn mesh(self) -> Mesh {
        Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::RENDER_WORLD,
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.p)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, self.n)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, self.colors)
    }
    pub fn empty(&self) -> bool {
        self.p.is_empty()
    }
    pub fn gradient(&mut self, a: Vec3, b: Vec3, c: Vec3, tints: [Tint; 3]) {
        let n = (b - a).cross(c - a).normalize_or_zero();
        if n == Vec3::ZERO {
            return;
        }
        self.p.extend([a.to_array(), b.to_array(), c.to_array()]);
        self.n.extend([n.to_array(); 3]);
        self.colors.extend(tints.map(linear));
    }
    pub fn tri(&mut self, a: Vec3, b: Vec3, c: Vec3, col: Tint) {
        self.gradient(a, b, c, [col; 3]);
    }
    pub fn quad(&mut self, a: Vec3, b: Vec3, c: Vec3, d: Vec3, col: Tint) {
        self.tri(a, b, c, col);
        self.tri(a, c, d, col);
    }
    pub fn block(&mut self, origin: Vec3, size: Vec3, col: Tint) {
        self.rotated(origin, size, Quat::IDENTITY, col);
    }
    pub fn rotated(&mut self, p: Vec3, size: Vec3, rot: Quat, c: Tint) {
        let [x, y, z] = [Vec3::X, Vec3::Y, Vec3::Z].map(|a| rot * (a * size * 0.5));
        for (a, b, d) in [(x, y, z), (y, z, x), (z, x, y)] {
            self.quad(
                p + d - a - b,
                p + d + a - b,
                p + d + a + b,
                p + d - a + b,
                c,
            );
            self.quad(
                p - d - a - b,
                p - d - a + b,
                p - d + a + b,
                p - d + a - b,
                c,
            );
        }
    }
    pub fn along(&mut self, a: Vec3, b: Vec3, r: f32, c: Tint) {
        let dir = b - a;
        if dir.length_squared() < 0.000001 {
            return;
        }
        self.rotated(
            (a + b) * 0.5,
            Vec3::new(r, dir.length(), r),
            Quat::from_rotation_arc(Vec3::Y, dir.normalize()),
            c,
        );
    }
    pub fn cone(&mut self, p: Vec3, r: f32, top: f32, h: f32, n: usize, col: Tint) {
        let up = Vec3::Y * h;
        for i in 0..n {
            let pos = |j: usize| {
                let a = TAU * j as f32 / n as f32;
                Vec3::new(a.cos(), 0., a.sin())
            };
            let a = pos(i);
            let b = pos(i + 1);
            self.quad(
                p + a * r,
                p + up + a * top,
                p + up + b * top,
                p + b * r,
                col,
            );
            self.tri(p, p + a * r, p + b * r, col);
            self.tri(p + up, p + up + b * top, p + up + a * top, col);
        }
    }
    pub fn orb(&mut self, p: Vec3, r: Vec3, col: Tint) {
        self.oval(p, r, 10, 6, col);
    }
    pub fn oval(&mut self, p: Vec3, r: Vec3, n: usize, rings: usize, col: Tint) {
        let at = |i, j| {
            let a = TAU * i as f32 / n as f32;
            let b = PI * (j as f32 / rings as f32 - 0.5);
            p + r * Vec3::new(b.cos() * a.cos(), b.sin(), b.cos() * a.sin())
        };
        for j in 0..rings {
            for i in 0..n {
                self.quad(at(i, j), at(i, j + 1), at(i + 1, j + 1), at(i + 1, j), col);
            }
        }
    }
    pub fn ring(&mut self, p: Vec3, r: f32, width: f32, col: Tint, vertical: bool) {
        let at = |i| {
            let a = TAU * i as f32 / 36.;
            p + r * if vertical {
                Vec3::new(a.cos(), a.sin(), 0.)
            } else {
                Vec3::new(a.cos(), 0., a.sin())
            }
        };
        for i in 0..36 {
            self.along(at(i), at(i + 1), width, col);
        }
    }
    pub fn mirror_below(&mut self, y: f32) {
        for p in &mut self.p {
            p[1] = 2. * y - p[1];
        }
        for n in &mut self.n {
            n[1] *= -1.;
        }
        for f in self.p.as_chunks_mut::<3>().0 {
            f.swap(1, 2);
        }
        for f in self.colors.as_chunks_mut::<3>().0 {
            f.swap(1, 2);
        }
    }
    /// Flatten posed parts for a still bestiary model or a fitted familiar.
    pub fn posed(mut self, tr: Transform) -> Self {
        for p in &mut self.p {
            *p = tr.transform_point(Vec3::from(*p)).to_array();
        }
        for n in &mut self.n {
            *n = (tr.rotation * (Vec3::from(*n) / tr.scale))
                .normalize_or_zero()
                .to_array();
        }
        self
    }
    pub fn append(&mut self, other: Batch) {
        self.p.extend(other.p);
        self.n.extend(other.n);
        self.colors.extend(other.colors);
    }
}
#[derive(Default)]
pub struct Model {
    pub solid: Batch,
    pub glow: Batch,
    pub sky: Batch,
    pub water: Batch,
}
impl Model {
    pub fn sky(&mut self, high: Tint, haze: Tint, warm: Tint) {
        let dirs = |i: u32, a: f32| {
            let th = i as f32 * TAU / 64.;
            Vec3::new(th.cos() * a.cos(), a.sin(), th.sin() * a.cos())
        };
        let get = |a: Vec3| {
            let fade = ((a.y + 0.1) * 1.65).clamp(0., 1.);
            let day = (a.dot(Vec3::new(0.50, 0.25, -0.82).normalize()).max(0.)).powf(6.);
            mix(mix(haze, high, fade), warm, day * 0.72)
        };
        for i in 0..64 {
            for j in 0..24 {
                let at = |i: u32, j: u32| dirs(i, j as f32 * PI / 24. - PI / 2.);
                let [a, b, c, d] = [at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1)];
                self.sky
                    .gradient(a * 165., b * 165., c * 165., [get(a), get(b), get(c)]);
                self.sky
                    .gradient(a * 165., c * 165., d * 165., [get(a), get(c), get(d)]);
            }
        }
        self.sky
            .orb(Vec3::new(46., 24., -85.), Vec3::splat(6.), [255, 246, 201]);
    }
}
