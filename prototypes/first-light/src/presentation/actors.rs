use super::mesh::*;
use bevy::prelude::*;
use first_light::content::Form;
use std::f32::consts::TAU;
const Y: Vec3 = Vec3::Y;
fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}
pub fn complexion(f: &Form) -> [u8; 3] {
    match f.shape.as_str() {
        "smith" => [119, 59, 38],
        "guard" | "lens" => [154, 167, 94],
        _ => [211, 148, 101],
    }
}
/// Three bright tines and a split red pennon read from behind the party
/// as well as from the front of the equipment plate.
fn gate_spear(b: &mut Batch, grip: Vec3, edge: Tint) {
    let h = |y: f32| grip + Y * y;
    b.along(h(-0.73), h(1.35), 0.078, WOOD);
    for y in [-0.69, 0.24, 0.88, 1.21] {
        b.cone(h(y), 0.072, 0.072, 0.076, 7, GOLD);
    }
    b.cone(h(1.28), 0.104, 0., 0.58, 6, edge);
    for s in [-1., 1.] {
        let joint = h(1.21) + Vec3::X * s * 0.21;
        b.along(h(1.14), joint, 0.086, GOLD);
        b.cone(joint, 0.066, 0., 0.32, 5, edge);
    }
    let flag = h(1.06) + v(0.55, -0.12, -0.25);
    b.tri(h(1.12), h(0.88), flag, [224, 49, 42]);
    b.tri(h(0.99), h(0.87), flag - v(0.06, 0.23, 0.), [191, 38, 48]);
    b.along(h(1.12), flag, 0.021, GOLD);
}
fn robe(m: &mut Model, f: &Form) {
    let b = &mut m.solid;
    b.cone(v(0., 0.31, 0.), 0.38, 0.22, 0.76, 9, f.tint);
    b.cone(v(0., 0.36, 0.), 0.383, 0.37, 0.05, 9, f.accent);
    b.cone(v(0., 0.78, 0.), 0.295, 0.29, 0.075, 9, WOOD);
}

fn shoulders(m: &mut Model, f: &Form) {
    let b = &mut m.solid;
    b.cone(
        v(0., 1.01, 0.),
        0.356,
        0.18,
        0.18,
        9,
        if f.shape == "lens" { GOLD } else { INK },
    );
    if f.shape == "smith" {
        b.cone(v(0., 0.83, 0.), 0.313, 0.255, 0.238, 9, [171, 91, 29]);
    }
    for side in [-1., 1.] {
        b.orb(
            v(0.29 * side, 1.04, 0.),
            Vec3::splat(0.139),
            if f.shape == "guard" { f.accent } else { f.tint },
        );
    }
}

fn head(m: &mut Model, f: &Form) {
    let c = f.tint;
    let a = f.accent;
    let drake = f.shape == "smith";
    let orc = matches!(f.shape.as_str(), "guard" | "lens");
    let lens = f.shape == "lens";
    let skin = complexion(f);
    let b = &mut m.solid;
    b.orb(v(0., 1.405, -0.066), v(0.36, 0.38, 0.345), INK);
    b.orb(v(0., 1.41, 0.064), v(0.332, 0.328, 0.33), skin);
    b.orb(
        v(0., 1.64, -0.012),
        v(0.341, 0.16, 0.315),
        if lens { [112, 54, 49] } else { INK },
    );
    if lens {
        b.orb(v(0., 1.8, -0.15), Vec3::splat(0.16), WOOD);
    }
    if drake {
        // Copper resonators carry the little bell and a malachite ear fin.
        b.orb(v(0., 1.85, -0.07), v(0.25, 0.24, 0.23), INK);
        b.cone(v(0., 1.70, -0.02), 0.30, 0.29, 0.09, 10, [196, 82, 42]);
        for s in [-1., 1.] {
            let base = v(s * 0.23, 1.65, 0.12);
            let joint = v(s * 0.5, 1.84, 0.);
            let tip = v(s * 0.35, 2.12, -0.04);
            b.along(base, joint, 0.124, [161, 76, 32]);
            b.along(joint, tip, 0.068, GOLD);
            b.tri(
                v(s * 0.30, 1.55, 0.1),
                v(s * 0.32, 1.31, 0.07),
                v(s * 0.48, 1.47, -0.02),
                [42, 160, 134],
            );
        }
        b.along(v(0.42, 1.79, 0.), v(0.42, 1.62, 0.), 0.012, GOLD);
        b.cone(v(0.42, 1.57, 0.), 0.055, 0.027, 0.09, 7, GOLD);
    } else if !orc {
        b.cone(v(0., 1.56, 0.), 0.44, 0.26, 0.19, 9, c);
        b.cone(v(0., 1.7, 0.), 0.29, 0.06, 0.27, 8, c);
        b.cone(v(0., 1.58, 0.), 0.43, 0.42, 0.05, 9, a);
    }
    for s in [-1., 1.] {
        let x = s * 0.145;
        if orc {
            b.tri(
                v(0.28 * s, 1.49, 0.08),
                v(0.29 * s, 1.30, 0.035),
                v(0.53 * s, 1.59, -0.057),
                skin,
            );
            b.cone(v(s * 0.111, 1.2, 0.326), 0.046, 0.006, 0.111, 6, PALE);
        }
        b.orb(v(x * 0.84, 1.44, 0.37), v(0.033, 0.047, 0.022), INK);
        if lens {
            b.ring(v(0.135 * s, 1.468, 0.384), 0.113, 0.02, GOLD, true);
        }
    }
}

fn person(m: &mut Model, f: &Form, armed: bool) {
    robe(m, f);
    shoulders(m, f);
    head(m, f);
    let a = f.accent;
    let guard = f.shape == "guard";
    let lens = f.shape == "lens";
    let skin = complexion(f);
    let b = &mut m.solid;
    for s in [-1., 1.] {
        if !armed {
            b.orb(v(s * 0.145, 0.16, 0.03), v(0.124, 0.219, 0.163), WOOD);
        }
        let shoulder = v(0.29 * s, 1.04, 0.);
        let hand = v(s * 0.42, 0.78, 0.22);
        b.along(shoulder, hand, 0.181, f.tint);
        if f.shape == "smith" && s < 0. {
            b.orb(hand, Vec3::splat(0.135), [20, 114, 93]);
            for i in -2..=2 {
                let x = i as f32 * 0.049;
                b.cone(
                    hand + v(x, 0.02, 0.1 - x.abs() * 0.28),
                    0.027,
                    0.,
                    0.108,
                    5,
                    GOLD,
                );
            }
        } else {
            b.orb(hand, Vec3::splat(0.105), skin);
        }
    }
    if armed {
        return;
    }
    if guard {
        b.rotated(
            v(-0.38, 0.79, 0.32),
            v(0.49, 0.63, 0.12),
            Quat::from_rotation_z(0.17),
            a,
        );
        b.orb(v(-0.38, 0.79, 0.39), v(0.2, 0.23, 0.06), TILE);
        gate_spear(b, v(0.42, 0.78, 0.22), PALE);
    } else if f.shape == "smith" {
        b.along(v(0.43, 0.62, 0.24), v(0.56, 1.22, 0.24), 0.052, WOOD);
        b.block(v(0.56, 1.23, 0.24), v(0.29, 0.16, 0.15), TILE);
    } else {
        b.along(v(0.42, 0.15, 0.21), v(0.5, 1.23, 0.32), 0.055, WOOD);
        b.ring(v(0.5, 1.39, 0.31), 0.16, 0.03, GOLD, true);
        m.glow.orb(
            v(0.5, 1.39, 0.31),
            Vec3::splat(0.09),
            if lens { MINT } else { LIGHT },
        );
    }
}
/// Separate equipment pieces keep scene-zero upgrades an independent choice.
/// These fittings use the primitive rig's anchors and are hidden with that rig.
pub fn kit(p: first_light::Person, g: &first_light::Game, c: &first_light::Data) -> Model {
    let mut m = clothing(p, g);
    if p != first_light::Person::Copper {
        for side in [-1., 1.] {
            wrist(&mut m, p, g, side, v(side * 0.42, 0.78, 0.22));
        }
    }
    fittings(&mut m, p, g, c);
    m
}

pub fn clothing(p: first_light::Person, g: &first_light::Game) -> Model {
    use first_light::{Person, Slot};
    let mut m = Model::default();
    let kit = &g.members[&p].kit;
    if p == Person::Copper {
        if !kit.is_empty() {
            m.glow.ring(v(0., 1.25, 0.), 0.57, 0.018, MINT, true);
        }
        return m;
    }
    if let Some(id) = kit.get(&Slot::Head) {
        headgear(&mut m, id);
    }
    if let Some(coat) = kit.get(&Slot::Coat) {
        jacket(&mut m, coat, None);
    }
    m
}

fn headgear(m: &mut Model, id: &str) {
    let b = &mut m.solid;
    let bright = id == "bellcap";
    let band = if bright { GOLD } else { [57, 135, 107] };
    if !bright {
        b.cone(v(0., 1.56, 0.), 0.42, 0.32, 0.213, 10, band);
    }
    b.ring(v(0., 1.56, 0.), 0.43, 0.038, band, false);
    b.ring(v(0., 1.54, 0.), 0.43, 0.012, GOLD, false);
    for n in -1..=1 {
        let x = n as f32;
        let pos = v(x * 0.172, 1.615, 0.428 - x.abs() * 0.037);
        b.rotated(
            pos,
            v(0.087, 0.087, 0.043),
            Quat::from_rotation_z(std::f32::consts::FRAC_PI_4),
            GOLD,
        );
        if n == 0 {
            m.glow.orb(
                pos + Vec3::Z * 0.026,
                Vec3::splat(0.041),
                if bright { MINT } else { [162, 214, 87] },
            );
        }
    }
}

fn jacket(m: &mut Model, coat: &str, cape: Option<&mut Model>) {
    let b = &mut m.solid;
    let gold = coat == "mantle";
    let tint = if gold {
        [230, 152, 46]
    } else if coat == "twilight" {
        [113, 76, 147]
    } else {
        [64, 154, 169]
    };
    b.cone(v(0., 0.89, 0.), 0.409, 0.235, 0.299, 10, tint);
    b.cone(v(0., 0.88, 0.), 0.423, 0.417, 0.041, 10, GOLD);
    for s in [-1., 1.] {
        b.orb(v(0.305 * s, 1.08, 0.), v(0.199, 0.137, 0.176), tint);
        if !gold {
            b.orb(v(s * 0.4, 0.83, 0.2), v(0.145, 0.11, 0.13), TILE);
        }
    }
    cape.unwrap_or(m).solid.rotated(
        v(0., 0.66, -0.34),
        v(0.68, 1., 0.09),
        Quat::from_rotation_x(0.19),
        tint,
    );
}

/// The bind pose is shared with the town and equipment models. The field
/// renderer can move the coat, neck and hip independently of one another.
#[derive(Default)]
pub(super) struct Layers {
    pub waist: Model,
    pub chest: Model,
    pub head: Model,
    pub cape: Model,
    pub plume: Model,
}

// Mesh-specific dimensions live here. A replacement bind pose only needs
// matching rest points and segment lengths to use the field controls.
pub(super) const BIND: super::rig_motion::Bind = super::rig_motion::Bind {
    hip: Vec3::new(0.145, 0.72, 0.),
    ankle: Vec3::new(0.145, 0.15, 0.),
    shoulder: Vec3::new(0.29, 1.04, 0.),
    palm: Vec3::new(0.42, 0.78, 0.22),
    waist: Vec3::new(0., 0.82, 0.),
    neck: Vec3::new(0., 1.11, 0.),
    cape: Vec3::new(0., 1.10, -0.25),
    plume: Vec3::new(0.19, 1.61, -0.267),
    leg: Vec2::new(0.36, 0.35),
    arm: Vec2::new(0.33, 0.32),
};
pub(super) const PALM_RADIUS: f32 = 0.115;

pub(super) fn layers(f: &Form, who: first_light::Person, g: &first_light::Game) -> Layers {
    use first_light::Slot;
    let mut parts = Layers::default();
    robe(&mut parts.waist, f);
    shoulders(&mut parts.chest, f);
    head(&mut parts.head, f);
    let kit = &g.members[&who].kit;
    if let Some(id) = kit.get(&Slot::Head) {
        headgear(&mut parts.head, id);
    }
    if let Some(coat) = kit.get(&Slot::Coat) {
        jacket(&mut parts.chest, coat, Some(&mut parts.cape));
    } else {
        // Two tapered ends on the scarf make the delayed follow-through
        // visible on the opening walk, before the first coat is earned.
        let b = &mut parts.cape.solid;
        for side in [-1., 1.] {
            let root = v(0.058 * side, 1.10, -0.274);
            let tip = v(0.135 * side, 0.59 + side * 0.058, -0.46);
            let edge = Vec3::X * 0.057;
            let seam = Vec3::NEG_Z * 0.046;
            let end = tip - Y * 0.07 + seam;
            for sign in [-1., 1.] {
                let hem = edge * sign;
                b.quad(root + hem, root + seam, tip + seam, tip + hem, f.accent);
                b.tri(tip + hem, tip + seam, end, GOLD);
            }
        }
    }
    // A short tied lock for the residents and a feather on a travelling hat.
    let root = BIND.plume;
    let b = &mut parts.plume.solid;
    b.orb(root, Vec3::splat(0.061), GOLD);
    if f.shape == "warden" {
        let mid = root + v(0.116, 0.155, -0.1);
        let tip = root + v(0.185, 0.279, -0.24);
        let vane = v(0.063, -0.039, 0.);
        b.quad(root, mid - vane, tip, mid + vane, f.accent);
        b.along(root, mid, 0.021, PALE);
    } else {
        b.along(root, root - v(0., 0.29, 0.18), 0.103, INK);
        b.orb(root - v(0., 0.255, 0.155), Vec3::splat(0.067), f.accent);
    }
    parts
}
pub fn accessories(p: first_light::Person, g: &first_light::Game, c: &first_light::Data) -> Model {
    let mut m = Model::default();
    fittings(&mut m, p, g, c);
    m
}
/// A field wrist moves with its palm. The equipment plate uses a fixed pose.
pub(super) fn wrist(
    m: &mut Model,
    p: first_light::Person,
    g: &first_light::Game,
    side: f32,
    palm: Vec3,
) {
    use first_light::Slot;
    let slot = if side > 0. { Slot::Ring } else { Slot::Band };
    if let Some(key) = g.members[&p].kit.get(&slot) {
        let col = match key.as_str() {
            "brook" => [44, 199, 246],
            "ember" => [242, 97, 35],
            _ => [81, 202, 134],
        };
        m.solid.ring(
            palm + v(side * 0.005, 0.02, 0.001),
            0.116,
            0.021,
            GOLD,
            false,
        );
        m.glow
            .orb(palm + v(side * 0.018, 0.03, 0.112), Vec3::splat(0.046), col);
    }
}
fn fittings(m: &mut Model, p: first_light::Person, g: &first_light::Game, c: &first_light::Data) {
    use first_light::{Class, Person, Slot};
    if p == Person::Copper {
        return;
    }
    let job = armament(p, g, c);
    let b = &mut m.solid;
    let kit = &g.members[&p].kit;
    let tool = kit.get(&Slot::Tool).map(String::as_str);
    if tool == Some("lens") {
        b.ring(v(-0.36, 1.05, 0.37), 0.14, 0.03, GOLD, true);
        m.glow
            .orb(v(-0.36, 1.05, 0.37), v(0.093, 0.093, 0.048), MINT);
    }
    if matches!(job, Class::Guard | Class::Chimeguard) {
        b.orb(v(-0.38, 0.79, 0.40), v(0.38, 0.50, 0.121), TILE);
        b.ring(v(-0.38, 0.79, 0.48), 0.339, 0.055, GOLD, true);
        m.glow.orb(v(-0.38, 0.79, 0.527), Vec3::splat(0.092), MINT);
    }
    if job == Class::Rogue {
        let mut second = Batch::default();
        second.along(-Y * 0.19, Y * 0.26, 0.066, WOOD);
        second.orb(-Y * 0.16, Vec3::splat(0.074), GOLD);
        blade(&mut second, if tool.is_some() { MINT } else { PALE }, true);
        b.append(
            second.posed(
                Transform::from_xyz(-0.42, 0.79, 0.26)
                    .with_rotation(Quat::from_rotation_x(0.31) * Quat::from_rotation_z(0.43)),
            ),
        );
    }
}

/// During a walk these are separate children of the same rig. A zero
/// stride is also the standing pose used on the equipment page.
pub fn boot(p: first_light::Person, g: &first_light::Game) -> Model {
    let mut model = Model::default();
    model
        .solid
        .orb(v(0., 0.16, 0.03), v(0.124, 0.19, 0.163), WOOD);
    model
        .solid
        .orb(v(0., 0.087, 0.093), v(0.13, 0.095, 0.163), WOOD);
    if let Some(id) = g.members[&p].kit.get(&first_light::Slot::Boots) {
        let metal = id == "greaves";
        let col = if metal { TILE } else { [191, 94, 43] };
        model
            .solid
            .orb(v(0., 0.112, 0.168), v(0.159, 0.117, 0.229), col);
        model
            .solid
            .orb(v(0., 0.044, 0.153), v(0.167, 0.036, 0.244), GOLD);
        model
            .solid
            .ring(v(0., 0.19, 0.066), 0.178, 0.017, GOLD, false);
        if !metal {
            model.glow.orb(v(0., 0.179, 0.32), Vec3::splat(0.042), MINT);
        }
    }
    model
}
pub fn step(side: f32, phase: f32, weight: f32) -> Transform {
    let rise = (side * phase.sin()).max(0.) * weight;
    Transform::from_xyz(
        side * 0.145,
        rise * 0.11,
        -side * phase.cos() * weight * 0.21,
    )
    .with_rotation(Quat::from_rotation_x(rise * 0.29 * phase.cos()))
}
pub fn fighter(f: &Form) -> Model {
    let mut m = Model::default();
    person(&mut m, f, true);
    m
}

pub(super) fn armament(
    p: first_light::Person,
    g: &first_light::Game,
    c: &first_light::Data,
) -> first_light::Class {
    // A fitted item changes combat numbers and weapon trim. Even a Rain
    // blade fitted to a knight must not silently replace Thrust with Slash.
    if p == first_light::Person::Hero
        && let Some(lesson) = &g.practice
    {
        return lesson.class;
    }
    g.role(c, p)
}
fn bow_axis() -> Vec3 {
    v(0.75, 0., -0.66).normalize()
}
fn nock() -> Vec3 {
    Y * 0.126 + bow_axis() * 0.68
}
const HARP_LEFT: Vec3 = Vec3::new(-0.28, 0.74, 0.36);
const HARP_RIGHT: Vec3 = Vec3::new(0.4, 0.89, 0.18);
fn harp_string(i: f32) -> (Vec3, Vec3) {
    let end = HARP_LEFT.lerp(HARP_RIGHT, i / 6.);
    let rail = if end.x < 0. { HARP_LEFT } else { HARP_RIGHT };
    ((Y * 0.13).lerp(rail, end.x / rail.x), end)
}

/// In the field both hands follow the instrument in actor space. Use the
/// same nock and string endpoints as the mesh, including on a left approach.
pub(super) fn strings(
    class: first_light::Class,
    side: f32,
    attack: f32,
    pace: f32,
    front: f32,
) -> Option<(Transform, [Vec3; 2])> {
    use first_light::Class;
    let h = attack.clamp(0., 1.);
    let (grip, touch) = match class {
        Class::Ranger => {
            let back = v(-side * 0.98, 0., -0.2).normalize();
            let carry = v(
                side * (0.38 + 0.11 * h),
                0.84 + 0.24 * h,
                0.49 + 0.07 * h + 0.04 * pace,
            );
            // For a foe up the trail, lift the shaft beside the shoulder
            // and cant the limbs around it without deflecting the arrow.
            let high = v(0.22 + 0.07 * h, 1.00 + 0.17 * h, 0.67 + 0.04 * h);
            let slope = (-0.22 + 0.25 * h) + front * (0.10 - 0.07 * h);
            let rotation = Quat::from_rotation_z(side * slope)
                * Quat::from_axis_angle(-back, front * 0.42)
                * Quat::from_rotation_arc(bow_axis(), back);
            let hold = Transform::from_translation(carry.lerp(high, front)).with_rotation(rotation);
            (hold, nock())
        }
        Class::Bellweaver => {
            // Leave the near corner outside the hat brim when viewed
            // from behind. The plucking hand stays on the nearer strings.
            let rotation = Quat::from_rotation_x(0.10 + 0.06 * h - front * 0.05)
                * Quat::from_rotation_z(side * (0.12 + 0.12 * h - front * (0.07 + 0.02 * h)))
                * Quat::from_rotation_y(side * (-0.40 + 0.09 * h));
            let carry = v(0.26 * side, 0.72 + 0.08 * h, 0.35 + 0.03 * pace);
            let high = v(0.33, 0.71 + 0.09 * h, 0.43);
            let hold = Transform::from_translation(carry.lerp(high, front)).with_rotation(rotation);
            let (a, b) = harp_string(3. - side * (2. * (1. - h) + front * 0.8 * h));
            (hold, a.lerp(b, 0.43))
        }
        _ => return None,
    };
    let mut palms = [grip.transform_point(touch), grip.translation];
    if side < 0. {
        palms.swap(0, 1);
    }
    Some((grip, palms))
}
pub fn grip(
    p: first_light::Person,
    g: &first_light::Game,
    c: &first_light::Data,
    attack: f32,
    pace: f32,
) -> Transform {
    use first_light::Class;
    let style = armament(p, g, c);
    let (pitch, roll) = match style {
        Class::Bellweaver => (0.09 + 0.28 * attack, -0.29 + 0.20 * attack),
        Class::Guard => (0.13 + 1.29 * attack, -0.26 + 0.21 * attack),
        Class::Lensmaker => (-0.20 + 0.56 * attack, -0.23),
        Class::Ranger => (0.02 + 0.19 * attack, 0.12 - 0.06 * attack),
        _ => (0.20 + attack, -0.14),
    };
    Transform::from_xyz(
        0.42,
        0.79 + 0.12 * attack,
        0.26 + 0.16 * attack + 0.052 * pace,
    )
    .with_rotation(Quat::from_rotation_x(pitch + pace * 0.064) * Quat::from_rotation_z(roll))
}
fn blade(b: &mut Batch, accent: Tint, short: bool) {
    let len = if short { 0.77 } else { 1.34 };
    b.block(
        Y * 0.19,
        v(if short { 0.29 } else { 0.58 }, 0.094, 0.18),
        GOLD,
    );
    b.cone(Y * 0.235, 0.148, 0.088, len - 0.39, 4, accent);
    b.cone(Y * (len - 0.155), 0.09, 0., 0.235, 4, accent);
    b.along(
        Y * 0.25 + Vec3::Z * 0.135,
        Y * (len - 0.15) + Vec3::Z * 0.08,
        0.025,
        TILE,
    );
}
/// Local hand coordinates. The actor keeps their silhouette when the
/// equipment scene rotates independently through a swing or cast.
pub fn weapon(p: first_light::Person, g: &first_light::Game, c: &first_light::Data) -> Model {
    use first_light::{Class::*, Slot};
    let mut m = Model::default();
    let b = &mut m.solid;
    let tool = g.members[&p].kit.get(&Slot::Tool).map(String::as_str);
    let style = armament(p, g, c);
    let accent = if tool == Some("coil") {
        for i in 0..3 {
            let y = 0.38 + 0.19 * i as f32;
            m.glow.tri(
                v(0., y, 0.085),
                v(0., y + 0.16, 0.27),
                v(0., y + 0.13, 0.065),
                [237, 80, 17],
            );
        }
        [242, 148, 46]
    } else if tool.is_some() {
        MINT
    } else {
        PALE
    };
    b.along(-Y * 0.19, Y * 0.26, 0.066, WOOD);
    b.orb(-Y * 0.16, Vec3::splat(0.074), GOLD);
    match style {
        Warden | Rogue => blade(b, accent, style == Rogue),
        Guard => gate_spear(b, Vec3::ZERO, accent),
        Lensmaker => {
            b.along(-Y * 0.77, Y * 0.96, 0.065, [187, 117, 61]);
            b.ring(Y * 1.06, 0.315, 0.047, GOLD, true);
            for i in 0..8 {
                let (a, h) = (i as f32 * TAU / 8.).sin_cos();
                let n = v(a, h, 0.);
                b.along(Y * 1.06 + n * 0.31, Y * 1.06 + n * 0.44, 0.051, GOLD);
            }
            m.glow.orb(Y * 1.06, Vec3::splat(0.183), MINT);
        }
        Chimeguard => {
            b.along(Vec3::ZERO, Y * 0.94, 0.075, TILE);
            b.orb(Y * 0.92, Vec3::splat(0.23), GOLD);
            for i in 0..6 {
                let (a, h) = (i as f32 * TAU / 6.).sin_cos();
                b.block(v(a * 0.206, 0.92, h * 0.206), v(0.095, 0.38, 0.095), PALE);
            }
        }
        Bellweaver => {
            b.along(Y * 0.13, HARP_RIGHT, 0.071, GOLD);
            b.along(Y * 0.13, HARP_LEFT, 0.071, GOLD);
            b.along(HARP_LEFT, HARP_RIGHT, 0.065, WOOD);
            for i in 1..=5 {
                let (a, b) = harp_string(i as f32);
                m.glow.along(a, b, 0.017, PALE);
            }
        }
        Ranger => {
            // The nock, grip and point lie on one shaft. A separate flight
            // at the bent string keeps it legible from the rear as well.
            let axis = bow_axis();
            let point = |i: f32| axis * (0.48 * (i / 8.).powi(2)) + Y * (i * 0.09);
            for i in -8..8 {
                b.along(point(i as f32), point((i + 1) as f32), 0.047, GOLD);
            }
            let rest = Y * 0.126;
            let nock = nock();
            for side in [-1., 1.] {
                m.glow.along(point(side * 8.), nock, 0.012, PALE);
                b.tri(
                    nock,
                    nock - axis * 0.18,
                    nock - axis * 0.067 + Y * side * 0.073,
                    [185, 65, 49],
                );
            }
            b.along(nock, rest - axis * 0.55, 0.032, WOOD);
            b.orb(nock, Vec3::splat(0.044), GOLD);
            for width in [Y, axis.cross(Y)] {
                b.tri(
                    rest - axis * 0.44 + width * 0.102,
                    rest - axis * 0.44 - width * 0.102,
                    rest - axis * 0.72,
                    accent,
                );
            }
        }
        Mage => {
            b.along(Vec3::ZERO, Y * 0.72, 0.048, INK);
            b.cone(Y * 0.57, 0.072, 0.18, 0.17, 5, GOLD);
            m.glow.cone(Y * 0.73, 0.174, 0., 0.42, 5, [255, 92, 55]);
        }
    }
    m
}

pub fn model(f: &Form) -> Model {
    let mut m = Model::default();
    let c = f.tint;
    let a = f.accent;
    let b = &mut m.solid;
    match f.shape.as_str() {
        "skeleton" => return super::skeleton::rest(f),
        "hoursmith" => return super::dial::rest(f),
        "pipit" | "otter" | "hare" | "kettle" | "frog" | "crab" | "ram" | "rook" | "kite"
        | "idol" | "stag" | "wisp" => return super::visitors::model(f),
        "knell" | "vesper" => {
            // A pair of hollow lantern bells. The second has a crown of
            // old ivory and four distinct clappers below the mask.
            let tall = f.shape == "vesper";
            let core = Y * 1.06;
            b.oval(core, v(0.89, 0.94, 0.89), 16, 10, c);
            b.ring(core - Y * 0.29, 0.86, 0.036, GOLD, false);
            m.glow.ring(core - Y * 0.36, 0.81, 0.022, a, false);
            let bone = [249, 216, 158];
            b.orb(core + v(0., 0.03, 0.75), v(0.55, 0.49, 0.22), bone);
            b.orb(core + v(0., -0.30, 0.87), v(0.32, 0.14, 0.11), INK);
            for side in [-1., 1.] {
                let eye = core + v(side * 0.231, 0.045, 0.948);
                b.orb(eye, v(0.148, 0.161, 0.066), INK);
                m.glow.orb(eye + v(0., 0., 0.06), Vec3::splat(0.046), a);
                if tall {
                    b.rotated(
                        eye + v(0., 0.124, 0.06),
                        v(0.4, 0.097, 0.07),
                        Quat::from_rotation_z(side * 0.52),
                        bone,
                    );
                    let root = core + v(0.55 * side, 0.49, 0.23);
                    let knuckle = core + v(0.98 * side, 0.65, 0.18);
                    b.along(root, knuckle, 0.22, GOLD);
                    b.cone(knuckle - v(0., 0.12, 0.), 0.19, 0., 0.69, 6, bone);
                    b.orb(knuckle, Vec3::splat(0.193), bone);
                } else {
                    b.cone(core + Y * 0.87, 0.27, 0.22, 0.14, 8, GOLD);
                }
            }
            let teeth = if tall { 4 } else { 3 };
            for j in 0..teeth {
                b.block(
                    core + v((j as f32 - (teeth - 1) as f32 * 0.5) * 0.142, -0.38, 0.97),
                    v(0.11, 0.195, 0.11),
                    bone,
                );
            }
            b.orb(core + v(0., -0.123, 0.963), v(0.06, 0.07, 0.04), INK);
            if !tall {
                b.ring(core + Y * 1.13, 0.15, 0.044, GOLD, true);
            }
        }
        "snail" => {
            b.orb(v(0., 0.33, 0.07), v(0.6, 0.32, 0.99), c);
            b.orb(v(0., 0.94, -0.14), Vec3::splat(0.74), a);
            for s in [-1., 1.] {
                for j in 0..36 {
                    let p = |n: f32| {
                        let t = n * 0.25;
                        let r = n * 0.017;
                        v(
                            (0.74 * 0.74 - r * r).max(0.01).sqrt() * s,
                            0.94 + t.sin() * r,
                            -0.14 + t.cos() * r,
                        )
                    };
                    b.along(p(j as f32), p((j + 1) as f32), 0.064, WOOD);
                }
                let tip = v(s * 0.28, 0.93, 1.1);
                b.along(v(s * 0.13, 0.38, 0.77), tip, 0.074, c);
                b.orb(tip, Vec3::splat(0.115), INK);
                m.glow
                    .orb(tip + v(0., 0.03, 0.086), Vec3::splat(0.042), PALE);
            }
        }
        "moth" | "louse" => {
            let l = f.shape == "louse";
            let y = if l { 1.66 } else { 1.27 };
            let size = if l { 1.0 } else { 0.61 };
            let p = v(0., y, 0.);
            b.orb(p, v(0.37, 0.35, 0.7) * size, c);
            m.glow
                .orb(p - v(0., 0., 0.53) * size, Vec3::splat(0.46 * size), a);
            b.orb(p + v(0., 0., 0.51) * size, Vec3::splat(0.34 * size), WOOD);
            for s in [-1., 1.] {
                let at = |x: f32, y, z| p + v(x * s, y, z) * size;
                b.orb(at(0.19, 0.12, 0.732), Vec3::splat(0.115 * size), INK);
                b.along(
                    at(0.13, 0.24, 0.63),
                    at(0.36, 0.59, 0.77),
                    0.027 * size,
                    INK,
                );
                for j in 0..3 {
                    let z = -0.34 + j as f32 * 0.31;
                    b.along(
                        at(0.24, -0.12, z),
                        at(0.61, -0.32, z + 0.15),
                        0.042 * size,
                        INK,
                    );
                    b.along(
                        at(0.61, -0.32, z + 0.15),
                        at(0.65, -0.62, z),
                        0.038 * size,
                        INK,
                    );
                }
            }
        }
        "tortoise" => {
            b.orb(v(0., 0.83, 0.), v(1.41, 0.87, 1.49), c);
            b.ring(v(0., 0.79, 0.), 1.45, 0.16, GOLD, false);
            b.oval(v(0., 1.49, 0.), v(0.93, 0.48, 0.99), 8, 4, TILE);
            m.glow.cone(v(0., 1.85, 0.), 0.21, 0.125, 0.54, 7, a);
            for i in 0..8 {
                let theta = i as f32 * TAU / 8.;
                b.cone(v(theta.cos(), 1.21, theta.sin()), 0.24, 0.045, 0.4, 6, a);
            }
            b.orb(v(0., 0.81, 1.42), v(0.61, 0.63, 0.57), [114, 156, 106]);
            for s in [-1., 1.] {
                b.orb(v(0.29 * s, 0.99, 1.89), Vec3::splat(0.105), INK);
                for t in [-1., 1.] {
                    b.cone(v(s * 0.9, 0.02, t * 0.82), 0.39, 0.31, 0.65, 7, TILE);
                }
            }
        }
        "orb" => {
            // A blue absence under an empty cap, with a ring of loose pages.
            let p = Y * 1.21;
            b.orb(p, v(0.65, 0.75, 0.65), c);
            b.orb(p + v(0., 0.08, 0.46), v(0.55, 0.39, 0.26), INK);
            for s in [-1., 1.] {
                m.glow
                    .orb(p + v(0.19 * s, 0.07, 0.69), v(0.047, 0.117, 0.036), a);
            }
            b.cone(Y * 1.71, 0.52, 0.52, 0.27, 8, INK);
            b.rotated(
                Y * 1.98,
                v(1.37, 0.08, 1.37),
                Quat::from_rotation_y(0.62),
                INK,
            );
            b.along(Y * 2.06, v(-0.78, 2.04, -0.08), 0.024, GOLD);
            b.along(v(-0.78, 2.04, -0.08), v(-0.86, 1.6, -0.06), 0.021, GOLD);
            b.cone(v(-0.86, 1.34, -0.06), 0.084, 0.035, 0.28, 7, GOLD);
            m.glow.ring(Y * 0.64, 0.89, 0.018, a, false);
            for i in 0..7 {
                let angle = i as f32 * TAU / 7.;
                let delta = v(angle.cos(), 0.56 + 0.21 * (angle * 2.).sin(), angle.sin());
                let rot = Quat::from_rotation_y(-angle) * Quat::from_rotation_z(angle * 0.34);
                b.rotated(delta, v(0.029, 0.32, 0.24), rot, PALE);
                b.rotated(
                    delta + rot * v(0.018, 0.054, 0.),
                    v(0.01, 0.021, 0.16),
                    rot,
                    WOOD,
                );
            }
        }
        "bell" => {
            b.cone(Y * 0.66, 0.86, 0.48, 1.02, 12, c);
            b.orb(Y * 1.65, Vec3::splat(0.48), c);
            b.cone(Y * 0.55, 1., 0.93, 0.19, 12, GOLD);
            m.glow.orb(Y * 0.43, Vec3::splat(0.25), a);
            m.glow.ring(Y * 1.38, 0.92, 0.045, a, true);
            b.ring(Y * 2.12, 0.22, 0.075, GOLD, true);
        }
        _ => person(&mut m, f, false),
    }
    m
}
pub fn wing(f: &Form, side: f32) -> Model {
    let mut m = Model::default();
    if f.shape == "moth" {
        for (y, z, r) in [(0.29, 0.01, 1.), (-0.27, -0.15, 0.66)] {
            let hub = v(side * 0.48, y, z);
            let tip = hub + v(side * 0.36 * r, 0.09 * r, -0.36 * r);
            m.solid.orb(hub, v(0.44, 0.41, 0.29) * r, f.tint);
            m.solid.orb(tip, v(0.29, 0.41, 0.27) * r, f.tint);
            m.solid.along(hub, tip, 0.13 * r, f.accent);
            let edge = tip + v(side * 0.195, 0., 0.15) * r;
            m.solid.orb(edge, Vec3::splat(0.185 * r), INK);
            m.solid.orb(
                edge + v(side * 0.06, 0., 0.06) * r,
                Vec3::splat(0.138 * r),
                GOLD,
            );
            m.glow.orb(
                edge + v(side * 0.114, 0., 0.10) * r,
                Vec3::splat(0.078 * r),
                MINT,
            );
            for j in 0..4 {
                let dot = tip
                    + v(
                        side * 0.14,
                        (0.21 + j as f32 * 0.039) * y.signum(),
                        -0.17 + j as f32 * 0.066,
                    ) * r;
                m.solid.oval(dot, Vec3::splat(0.038 * r), 5, 3, PALE);
            }
        }
        return m;
    }
    let size = 1.;
    for (y, z, r) in [(0.36, 0.01, 1.), (0.15, -0.53, 0.67)] {
        let p = v(side * 0.85 * r, y, z) * size;
        m.solid
            .orb(p, v(0.87, 0.105, 0.54) * size * r, [231, 192, 117]);
        m.solid.orb(
            p + Y * 0.06 * size,
            v(0.7, 0.088, 0.4) * size * r,
            [255, 239, 202],
        );
        for j in 0..4 {
            let q = v(
                side * (1.02 + j as f32 * 0.1) * r,
                y + 0.133,
                z + 0.12 - j as f32 * 0.08,
            ) * size;
            m.solid.oval(q, Vec3::splat(0.043 * size), 6, 3, WOOD);
        }
    }
    m
}

#[cfg(test)]
mod weapon_tests {
    use super::*;
    use first_light::{Class, Command::Delve, Data, Game, Person};
    #[test]
    fn stringed_weapons_keep_width_and_both_hands_through_the_cast() {
        use super::super::arena;
        use first_light::ArrivalSide::{Left, Right};
        for approach in [Left, Right] {
            let side = arena::flank(approach, 0);
            for class in [Class::Ranger, Class::Bellweaver] {
                let yaw = Quat::from_rotation_y(arena::stance(class, approach, 0, side * 0.99));
                for tick in 0..=22 {
                    let h = (tick as f32 * TAU / 44.).sin().max(0.);
                    let (pose, palms) = strings(class, side, h, 0., 0.).unwrap();
                    assert_eq!(palms[usize::from(side > 0.)], pose.translation);
                    let free = palms[usize::from(side < 0.)];
                    if class == Class::Ranger {
                        let arrow = yaw * (pose.rotation * -bow_axis());
                        assert!(side * arrow.x > 0.90);
                        assert!(free.distance(pose.transform_point(nock())) < 0.001);
                    } else {
                        let span = yaw * (pose.rotation * (HARP_RIGHT - HARP_LEFT));
                        assert!(span.x.abs() > 0.60);
                        let near = (1..=5).any(|i| {
                            let (a, b) = harp_string(i as f32);
                            let hand = pose.rotation.inverse() * (free - pose.translation);
                            let t =
                                ((hand - a).dot(b - a) / (b - a).length_squared()).clamp(0., 1.);
                            hand.distance(a.lerp(b, t)) < 0.115
                        });
                        assert!(near, "offhand misses the harp at tick {tick}");
                    }
                }
            }
        }
    }
    #[test]
    fn front_draw_points_up_the_lane_and_harp_clears_the_hat() {
        use super::super::arena;
        use first_light::ArrivalSide::Front;
        let c = Data::bundled().unwrap();
        let mut g = Game::new(&c, 7, 0);
        g.apply(&c, Delve(false)).unwrap();
        let run = g.expedition.as_mut().unwrap();
        run.trail.last_mut().unwrap().side = Front;
        run.phase = first_light::Phase::Fight;
        let blend = arena::front_weight(run);
        assert_eq!(blend, 1.);
        for tick in 0..=22 {
            let h = (tick as f32 * TAU / 44.).sin().max(0.);
            for class in [Class::Ranger, Class::Bellweaver] {
                let (grip, palms) = strings(class, 1., h, 0., blend).unwrap();
                assert_eq!(palms[1], grip.translation);
                for (hand, s) in palms.into_iter().zip([-1., 1.]) {
                    assert!(hand.distance(v(0.29 * s, 1.04, 0.)) < 0.81);
                }
                for slot in 0..6 {
                    let (_, yaw) = arena::stand(run, slot, Vec3::ZERO, 0.91, h, class);
                    let root = Quat::from_rotation_y(yaw);
                    let posed = |p| root * grip.transform_point(p);
                    if class == Class::Ranger {
                        assert!(palms[0].distance(grip.transform_point(nock())) < 0.001);
                        let arrow = root * (grip.rotation * -bow_axis());
                        let target = arena::home(run, 0) - arena::lane(run, slot) - posed(nock());
                        assert!(arrow.xz().normalize().dot(target.xz().normalize()) > 0.99);
                        if slot == 0 {
                            assert!(posed(Vec3::ZERO).x > 0.48);
                            assert!(posed(bow_axis() * 0.48 + Y * 0.72).x > 0.85);
                        }
                    } else {
                        let a = posed(HARP_LEFT);
                        let b = posed(HARP_RIGHT);
                        assert!(a.x < -0.43 && b.x < -0.90 && a.x - b.x > 0.48);
                    }
                }
            }
        }
    }
    #[test]
    fn bow_and_string_clear_the_ground_through_the_swing() {
        let c = Data::bundled().unwrap();
        let mut g = Game::new(&c, 7, 0);
        g.hero = Class::Ranger;
        let mut min = f32::MAX;
        for fight in [false, true] {
            if fight {
                g.apply(&c, Delve(false)).unwrap();
            }
            let bow = weapon(Person::Hero, &g, &c);
            for step in 0..=20 {
                for stride in -10..=10 {
                    let h = step as f32 / 20.;
                    let pace = stride as f32 / 10.;
                    let pose = if fight {
                        strings(g.hero, 1., h, pace, 0.).unwrap().0
                    } else {
                        grip(Person::Hero, &g, &c, h, pace)
                    };
                    for point in bow.solid.p.iter().chain(&bow.glow.p) {
                        min = min.min(pose.transform_point(Vec3::from(*point)).y);
                    }
                }
            }
        }
        println!("Ranger lower clearance at hand origin in 882 sampled poses: {min:.4} m");
        assert!(min > 0.025);
    }
}
