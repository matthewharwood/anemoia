//! The grove's key light and its baked indirect light. Rebuild the volume with tools/bounce.py.
use crate::kit;
use bevy::{
    light::{CascadeShadowConfigBuilder, IrradianceVolume},
    prelude::*,
};

// Probes are 1 m apart, covering x,z = -20..20, y = -1..15. Bevy packs
// +/- Y offsets for signs and three Z slabs for the X, Y and Z axes.
const WIDTH: usize = 40;
const HEIGHT: usize = 16;
const DEPTH: usize = 40;
const RANGE: f32 = 3072.;
const ATLAS: &[u8; WIDTH * HEIGHT * DEPTH * 6 * 4] =
    include_bytes!("../../assets/textures/bounce.bin");

pub fn plant(world: &mut World, root: Entity) {
    let size = [WIDTH, 2 * HEIGHT, 3 * DEPTH].map(|n| n as u32);
    let voxels = kit::add(world, kit::texture(size, ATLAS.to_vec()));
    world.spawn((
        ChildOf(root),
        Transform::from_xyz(0., 7., 0.).with_scale(Vec3::new(
            WIDTH as f32,
            HEIGHT as f32,
            DEPTH as f32,
        )),
        IrradianceVolume {
            voxels,
            intensity: RANGE,
            affects_lightmapped_meshes: false,
        },
    ));
    world.spawn((
        ChildOf(root),
        DirectionalLight {
            illuminance: 10200.,
            color: Color::srgb(1., 0.95, 0.87),
            shadow_maps_enabled: true,
            shadow_depth_bias: 0.025,
            shadow_normal_bias: 0.75,
            ..default()
        },
        Transform::from_xyz(6., 8., -4.).looking_at(Vec3::ZERO, Vec3::Y),
        CascadeShadowConfigBuilder {
            num_cascades: 3,
            first_cascade_far_bound: 4.,
            maximum_distance: 26.,
            ..default()
        }
        .build(),
    ));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn interior_bounce_is_spatial_and_directional() {
        let luma = |face: usize, x: usize, y: usize, z: usize| {
            let row = ((face % 3) * DEPTH + z) * HEIGHT * 2 + (face / 3) * HEIGHT + y;
            let texel = &ATLAS[(row * WIDTH + x) * 4..][..3];
            let rgb = Vec3::from_array(std::array::from_fn(|i| texel[i] as f32));
            rgb.dot(Vec3::new(0.2126, 0.7152, 0.0722)) * RANGE / 255.
        };
        let (mut lo, mut hi) = (RANGE, 0f32);
        let means: [f32; 6] = std::array::from_fn(|face| {
            let mut total = 0.;
            for z in 5..DEPTH - 5 {
                for y in 1..5 {
                    for x in 5..WIDTH - 5 {
                        let value = luma(face, x, y, z);
                        total += value;
                        lo = lo.min(value);
                        hi = hi.max(value);
                    }
                }
            }
            total / ((DEPTH - 10) * 4 * (WIDTH - 10)) as f32
        });
        assert!((800.0..1050.0).contains(&(means.iter().sum::<f32>() / 6.)));
        assert!(hi - lo > 400.);
        assert!(means[1] > means[4]); // Upper hemisphere is brighter than the moss floor.
    }
}
