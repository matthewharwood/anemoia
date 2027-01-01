//! Small pieces of the drowned town, seen from the incoming road (+Z).
//! A stop rebuilds just its own two batches. Poses follow the authored step,
//! so a resumed trip sees the same wheel, flock or window without a clock.
mod heights;
mod letters;
mod music;
mod trades;
mod voices;
mod water;

use super::mesh::*;
use bevy::math::{Quat, Vec3, vec3 as v};
use first_light::Street;
use std::f32::consts::{PI, TAU};

const X: Vec3 = Vec3::X;
const Y: Vec3 = Vec3::Y;
const Z: Vec3 = Vec3::Z;
const RED: Tint = [201, 68, 62];
const OAK: Tint = [175, 105, 65];
const LEAF: Tint = [50, 131, 95];
const GLASS: Tint = [129, 205, 224];
const CREAM: Tint = [247, 218, 177];
const STONE: Tint = [146, 147, 166];
const PLUM: Tint = [107, 60, 96];
const COPPER: Tint = [212, 120, 60];

/// The inside bank of a bend sits below the incoming camera. Put the
/// model on a little island there, away from the gathering prompt.
pub(super) fn wayside(street: Street, step: u8, bend: bool) -> Model {
    let mut m = landmark(street, step);
    if bend {
        m.solid
            .cone(-Y * 1.65, 1.74, 1.43, 1.67, 12, mix(STONE, INK, 0.46));
        m.solid
            .cone(-Y * 0.35, 1.47, 1.51, 0.38, 12, mix(LEAF, INK, 0.29));
    }
    m
}
pub(super) fn landmark(street: Street, step: u8) -> Model {
    use Street::*;
    let mut model = Model::default();
    let shore = match street {
        Mill | Ferry | Bridge | Canal | Harbor | Lock | Aqueduct | Lighthouse | Window => TILE,
        Kiln | Train | Quarry | Crane | Foundry | Clock | Tower | Theatre => STONE,
        _ => LEAF,
    };
    let b = &mut model.solid;
    b.oval(
        v(0., 0.015, 0.),
        v(1.58, 0.19, 0.99),
        12,
        4,
        mix(shore, INK, 0.24),
    );
    if shore == TILE {
        // Flat glints read even in the shade and need no translucent surface.
        b.oval(v(0., 0.12, 0.), v(1.47, 0.13, 0.91), 12, 4, [52, 142, 162]);
        for (x, y, z) in [(-0.75, 0.206, 0.48), (0.4, 0.192, 0.69), (0.92, 0.19, 0.52)] {
            b.oval(v(x, y, z), v(0.34, 0.019, 0.064), 6, 2, GLASS);
        }
    } else {
        for (x, z) in [(-1.15, 0.28), (0.98, 0.45), (0.74, -0.44)] {
            b.oval(v(x, 0.12, z), v(0.4, 0.17, 0.33), 7, 3, shore);
        }
    }
    let draw = match street {
        Post => letters::post,
        Mill => letters::mill,
        Apiary => letters::apiary,
        Ferry => letters::ferry,
        Orchard => letters::orchard,
        Inn => letters::inn,
        Laundry => trades::laundry,
        Kiln => trades::kiln,
        Train => trades::train,
        Weaver => trades::weaver,
        Bridge => trades::bridge,
        Bakery => trades::bakery,
        Tower => voices::tower,
        Chime => voices::chime,
        Canal => voices::canal,
        Stage => voices::stage,
        Archive => voices::archive,
        Hothouse => voices::hothouse,
        Crane => heights::crane,
        Quarry => heights::quarry,
        Clock => heights::clock,
        Rookery => heights::rookery,
        Clinic => heights::clinic,
        Harbor => heights::harbor,
        Observatory => music::observatory,
        Harp => music::harp,
        Lock => music::lock,
        Windmill => music::windmill,
        Foundry => music::foundry,
        Theatre => music::theatre,
        Aqueduct => water::aqueduct,
        Carousel => water::carousel,
        Mirror => water::mirror,
        Lighthouse => water::lighthouse,
        School => water::school,
        Window => water::window,
    };
    draw(&mut model, f32::from(step.min(11)));
    model
}

fn radial(a: f32) -> Vec3 {
    v(a.cos(), a.sin(), 0.)
}

// The small, front-facing wheels and arched lintels only need 16 facets.
fn arc(b: &mut Batch, p: Vec3, radius: f32, width: f32, span: f32, tint: Tint) {
    let n = (span * 16. / TAU).ceil() as usize;
    let at = |i| p + radial(i as f32 * span / n as f32) * radius;
    for i in 0..n {
        b.along(at(i), at(i + 1), width, tint);
    }
}

fn disc(b: &mut Batch, p: Vec3, radius: f32, depth: f32, tint: Tint) {
    let front = p + Z * depth * 0.5;
    let back = p - Z * depth * 0.5;
    for i in 0..16 {
        let a = radial(i as f32 * TAU / 16.) * radius;
        let d = radial((i + 1) as f32 * TAU / 16.) * radius;
        b.tri(front, front + a, front + d, tint);
        b.tri(back, back + d, back + a, tint);
        b.quad(back + a, back + d, front + d, front + a, tint);
    }
}

fn pane(m: &mut Model, p: Vec3, w: f32, h: f32, light: Tint) {
    m.solid.block(p, v(w + 0.12, h + 0.12, 0.1), WOOD);
    m.glow.block(p + Z * 0.055, v(w, h, 0.04), light);
    m.solid.block(p + Z * 0.082, v(0.055, h, 0.05), WOOD);
    m.solid.block(p + Z * 0.082, v(w, 0.055, 0.05), WOOD);
}

fn gable(b: &mut Batch, p: Vec3, half: f32, rise: f32, depth: f32, roof: Tint) {
    let peak = p + Y * rise;
    for s in [-1., 1.] {
        let d = Z * depth * 0.45 * s;
        b.tri(p + d - X * half * s, p + d + X * half * s, peak + d, CREAM);
        let edge = p + X * half * s;
        b.rotated(
            (peak + edge) * 0.5,
            v(half.hypot(rise) + 0.2, 0.14, depth),
            Quat::from_rotation_z(-s * rise.atan2(half)),
            roof,
        );
    }
    b.block(peak, v(0.17, 0.17, depth + 0.08), GOLD);
}

fn pennant(b: &mut Batch, p: Vec3, length: f32, tint: Tint) {
    let tip = p + X * length - Y * 0.2;
    let fold = p + X * length * 0.49 + Z * 0.13;
    b.quad(p, p - Y * 0.36, fold - Y * 0.39, fold, tint);
    b.tri(fold, fold - Y * 0.39, tip, mix(tint, PALE, 0.23));
    b.oval(p + Y * 0.04, Vec3::splat(0.085), 6, 3, GOLD);
}

fn bell(b: &mut Batch, p: Vec3, r: f32, tint: Tint) {
    b.cone(p, r, 0.68 * r, 0.42 * r, 10, tint);
    b.cone(p + Y * 0.4 * r, 0.68 * r, 0.53 * r, 0.88 * r, 10, tint);
    b.cone(p + Y * 1.28 * r, 0.53 * r, 0.21 * r, 0.3 * r, 10, tint);
    b.cone(p - Y * 0.04 * r, 1.03 * r, r, 0.14 * r, 10, PALE);
    b.oval(p - Y * 0.13 * r, Vec3::splat(0.28 * r), 6, 3, INK);
}

fn bird(b: &mut Batch, p: Vec3, size: f32, side: f32, tint: Tint) {
    let head = p + v(0.5 * side, 0.89, 0.) * size;
    b.oval(p, v(1., 0.76, 0.58) * size, 7, 4, tint);
    b.oval(head, Vec3::splat(0.59 * size), 6, 3, tint);
    b.oval(head + Z * size * 0.54, Vec3::splat(0.13 * size), 5, 2, PALE);
    b.tri(
        head + Y * size * 0.22,
        head - Y * size * 0.22,
        head + X * 1.58 * side * size,
        GOLD,
    );
    b.tri(
        p + Y * size * 0.3,
        p - Y * size * 0.64,
        p - v(1.83 * side, -0.42, 0.) * size,
        tint,
    );
    b.oval(
        p + Z * size * 0.42,
        v(0.84, 0.42, 0.25) * size,
        6,
        3,
        mix(tint, GLASS, 0.36),
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_street_fits_the_verge_and_changes_during_the_walk() {
        for &street in Street::ALL {
            let mut previous = Model::default();
            for step in 0..12 {
                let m = landmark(street, step);
                assert!(
                    m.sky.empty() && m.water.empty() && !m.glow.empty(),
                    "{street:?}"
                );
                let points = m.solid.p.iter().chain(&m.glow.p);
                let mut top = 0.0_f32;
                let mut count = 0;
                for &[x, y, z] in points {
                    assert!(
                        x.abs() <= 1.68 && z.abs() <= 1.05 && (-0.2..=3.56).contains(&y),
                        "{street:?} {step} out of bounds at {x}, {y}, {z}"
                    );
                    top = top.max(y);
                    count += 1;
                }
                assert!(
                    top >= 2.45 && count <= 7200,
                    "{street:?} {step}: {top} m, {count} verts"
                );
                assert!(
                    m.solid.p != previous.solid.p || m.glow.p != previous.glow.p,
                    "{street:?} repeats at step {step}"
                );
                previous = m;
            }
        }
    }
}
