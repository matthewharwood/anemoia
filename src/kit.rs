//! Shared parts for procedural geometry. Everything but `add` runs off the main thread.
use bevy::{
    asset::RenderAssetUsages,
    camera::visibility::VisibilityRange,
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};
use std::{f32::consts::TAU, ops::Range};

/// Authored placement depends on this exact sequence. Changing it moves the forest.
pub struct Random(pub u32);
impl Random {
    pub fn unit(&mut self) -> f32 {
        self.0 = self.0.wrapping_mul(1664525).wrapping_add(1013904223);
        (self.0 >> 8) as f32 / 16_777_216.
    }
    pub fn range(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.unit()
    }
    pub fn radial(&mut self) -> Vec2 {
        Vec2::from_angle(self.unit() * TAU)
    }
}

#[derive(Default)]
pub struct Geometry {
    pub positions: Vec<[f32; 3]>,
    pub normals: Vec<[f32; 3]>,
    pub indices: Vec<u32>,
    colors: Vec<[f32; 4]>,
    uv: Vec<[f32; 2]>,
}
impl Geometry {
    /// Index of the next vertex.
    pub fn next(&self) -> u32 {
        self.positions.len() as u32
    }
    pub fn push(&mut self, p: Vec3, n: Vec3, color: Vec4, uv: Vec2) {
        self.positions.push(p.into());
        self.normals.push(n.into());
        self.colors.push(color.into());
        self.uv.push(uv.into());
    }
    /// Stitch the last two rows of a grid.
    pub fn strip(&mut self, columns: u32) {
        let start = self.next() - 2 * columns;
        for i in start..start + columns - 1 {
            let j = i + columns;
            self.indices.extend([i, j, i + 1, i + 1, j, j + 1]);
        }
    }
    pub fn mesh(self) -> Mesh {
        Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::RENDER_WORLD,
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.positions)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, self.normals)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, self.colors)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, self.uv)
        .with_inserted_indices(Indices::U32(self.indices))
    }
}

/// Linear RGBA8 data that only the GPU keeps.
pub fn texture([width, height, depth]: [u32; 3], data: Vec<u8>) -> Image {
    Image::new(
        Extent3d {
            width,
            height,
            depth_or_array_layers: depth,
        },
        if depth > 1 {
            TextureDimension::D3
        } else {
            TextureDimension::D2
        },
        data,
        TextureFormat::Rgba8Unorm,
        RenderAssetUsages::RENDER_WORLD,
    )
}

/// Dither an instance in and out by its distance from the eye.
pub fn fade(start_margin: Range<f32>, end_margin: Range<f32>) -> VisibilityRange {
    VisibilityRange {
        start_margin,
        end_margin,
        use_aabb: false,
    }
}

pub fn add<A: Asset>(world: &mut World, asset: A) -> Handle<A> {
    world.resource_mut::<Assets<A>>().add(asset)
}
