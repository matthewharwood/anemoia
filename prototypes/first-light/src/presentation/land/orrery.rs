//! The star bridge is part of the high dial's coordinate frame. Its centre
//! line is the same curve the party walks. The dial can be seen from the fern
//! path and remains in place through the report and the second approach.
use super::*;
use first_light::ForestLeg;

pub fn bridge(leg: &ForestLeg, solar: bool) -> Model {
    let mut m = Model::default();
    let glow = if solar { LIGHT } else { MINT };
    let slate = if solar { [134, 93, 85] } else { [66, 62, 101] };
    let span = wood::LENGTH;
    // A rear apron keeps the very first ranks and their shadows on grass.
    m.solid.block(
        Vec3::new(0., -0.57, span * 2. + 5.),
        Vec3::new(75., 1., 10.25),
        [82, 131, 82],
    );
    let p = |z: f32, across: f32| {
        let v = wood::position(leg, z);
        let width = 3.3 + 3.6 * wood::smooth((z - 16.) / 7.) + 1.4 * wood::smooth((10. - z) / 4.);
        v + Vec3::X * (across * width)
    };
    // Broken girders and a bed of mist below the causeway. The party
    // crosses a clearing wide enough for all six before the bridge narrows.
    m.solid.block(
        Vec3::new(0., -5.4, 13.),
        Vec3::new(96., 0.6, 45.),
        mix(slate, TILE, 0.55),
    );
    for i in 0..36 {
        let z = span - (i + 1) as f32 * 0.5;
        let tint = mix(slate, PALE, if i % 4 == 0 { 0.29 } else { 0.19 });
        m.solid
            .quad(p(z, -1.), p(z + 0.5, -1.), p(z + 0.5, 1.), p(z, 1.), tint);
        for edge in [-1., 1.] {
            let a = p(z, edge);
            let b = p(z + 0.5, edge);
            m.solid.quad(a, b, b - Y * 0.76, a - Y * 0.76, slate);
            m.solid.along(a, b, 0.055, GOLD);
            let a = p(z, edge * 0.83) + Y * 0.02;
            let b = p(z + 0.5, edge * 0.83) + Y * 0.02;
            m.solid.along(a, b, 0.033, GOLD);
            if i % 2 == 0 {
                let tick = if i % 4 == 0 { 0.49 } else { 0.23 };
                m.glow.along(a, a - Vec3::X * edge * tick, 0.028, glow);
            }
            if (5..=29).contains(&i) && i % 8 == 5 {
                let post = p(z, edge) + Vec3::X * edge * 0.41;
                m.solid.cone(post - Y * 5.3, 0.59, 0.41, 5.55, 8, INK);
                m.solid.cone(post + Y * 0.25, 0.44, 0.31, 0.16, 8, GOLD);
                lamp(&mut m, post + Y * 0.41, 1.12);
            }
        }
        if i % 4 == 0 {
            let mark = p(z, 0.) + Y * 0.017;
            m.solid.rotated(
                mark,
                Vec3::new(0.38, 0.024, 0.38),
                Quat::from_rotation_y(PI * 0.25),
                GOLD,
            );
            m.glow.rotated(
                mark + Y * 0.017,
                Vec3::new(0.21, 0.018, 0.21),
                Quat::from_rotation_y(PI * 0.25),
                glow,
            );
        }
    }
    // A pair of planet scales. Leave enough headroom for the camera to
    // pass below both rings even as it swings out to the side of the bend.
    for z in [19., 11.] {
        let anchor = wood::position(leg, z);
        let rim = |j: i32| {
            let theta = PI * j as f32 / 24.;
            anchor + Vec3::new(theta.cos() * 5.8, theta.sin() * 5.8 + 0.1, 0.)
        };
        for j in 0..24 {
            m.solid.along(rim(j), rim(j + 1), 0.12, GOLD);
            if j % 3 == 0 {
                m.glow.oval(rim(j), Vec3::splat(0.19), 8, 5, glow);
            }
        }
        for foot in [0, 24] {
            let base = rim(foot);
            m.solid.cone(base - Y * 5.4, 0.74, 0.57, 5.65, 8, slate);
            m.solid.cone(base + Y * 0.19, 0.61, 0.63, 0.19, 8, GOLD);
        }
    }
    m
}
