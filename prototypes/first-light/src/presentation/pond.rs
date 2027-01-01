//! The lit window is the target. Every splash is a pure function of a
//! committed throw and presentation time. Rendering never awards inventory.
use super::*;
use first_light::{Glint, ShoreCast, ThrowArc};
use std::f32::consts::{FRAC_PI_2, TAU};

pub const WATER: Vec3 = Vec3::new(0., -0.018, 0.6);
pub const HAND: Vec3 = Vec3::new(-0.14, 1.21, 3.82);
pub const FOV: f32 = 49.;
pub fn timing(arc: ThrowArc) -> (f32, f32) {
    match arc {
        ThrowArc::Low => (0.44, 0.64),
        ThrowArc::Skip => (0.64, 0.94),
        ThrowArc::Loft => (0.81, 1.14),
    }
}
pub const BURST: f32 = 1.44;
pub const BANK: f32 = 2.56;
/// Collision happens at the first ground contact. The picking action opens
/// when the nearby discs have bounced clear of the rim.
pub fn ready(b: &ShoreCast) -> f32 {
    if b.accepted() {
        BANK
    } else {
        timing(b.arc).0 + 0.74
    }
}
// Limit geometry only. The receipt always contains the exact full throw.
pub const VISIBLE: usize = 9;
pub const DISCS: usize = 12;
pub fn view() -> Transform {
    Transform::from_xyz(0.12, 4.04, 7.55).looking_at(Vec3::new(2., 0., 0.48), Vec3::Y)
}
/// Ease the camera to the actual recovery point on the grass. The HUD
/// projects through this same camera, including on a short ultrawide.
pub fn camera(s: &Play) -> Transform {
    let mut eye = view();
    if let Some(b) = s.game.pond.shore.as_ref() {
        let t = s.cast_age.unwrap_or(BANK);
        let (rest, start, duration) = if b.accepted() {
            (coins(point(b.landing()), 0, BANK + 1.), BURST + 0.29, 0.7)
        } else {
            (flight(b, BANK, 0), timing(b.arc).0 * 0.42, 0.76)
        };
        let local = Vec3::new(-0.235, -0.135, -1.).normalize();
        let aim = (rest - eye.translation).normalize();
        let correction = Quat::from_rotation_arc(eye.rotation * local, aim);
        let q = Quat::IDENTITY.slerp(correction, land::wood::smooth((t - start) / duration));
        let forward = q * (eye.rotation * Vec3::NEG_Z);
        eye = eye.looking_to(forward, Vec3::Y);
        // Keep the horizon level, then align the cursor and physical item.
        let residual = Quat::from_rotation_arc(eye.rotation * local, aim);
        eye.rotation = Quat::IDENTITY.slerp(residual, land::wood::smooth((t - start) / duration))
            * eye.rotation;
    }
    // The settled basket is already gone. Ease back from the last actual
    // framing so a pickup can't snap the view or move the next aim ray.
    if let Some((from, at)) = s.shore_return {
        let u = ((s.real_time - at) / 0.38).clamp(0., 1.);
        if u < 1. {
            eye.rotation = from.slerp(eye.rotation, land::wood::smooth(u));
        }
    }
    eye
}
pub fn point([x, z]: [i16; 2]) -> Vec3 {
    WATER + Vec3::new(x as f32 * 0.01, 0., z as f32 * 0.01)
}
pub fn models(s: &Play) -> Vec<String> {
    let mut selected = if let Some(batch) = &s.game.pond.shore {
        batch.items.clone()
    } else if let Some(r) = s.cast_age.and(s.game.pond.last.as_ref()) {
        if r.contents.is_empty() {
            first_light::Stacks::from([(r.item.clone(), r.count)])
        } else {
            r.contents.clone()
        }
    } else {
        s.wish_items()
    };
    let mut out = Vec::new();
    let mut order = selected.iter_mut().collect::<Vec<_>>();
    order.sort_by_key(|(k, _)| k.as_str() != "pebble");
    while out.len() < VISIBLE {
        let before = out.len();
        for (key, n) in &mut order {
            if **n != 0 && out.len() < VISIBLE {
                out.push((*key).clone());
                **n -= 1;
            }
        }
        if out.len() == before {
            break;
        }
    }
    out
}
fn skim(hit: Vec3, idx: u8, style: ThrowArc) -> Vec3 {
    // Use a convex combination of two points inside the pool. Even the
    // widest members of the fan keep both contacts within the ellipse.
    let side = if idx.is_multiple_of(2) { 1. } else { -1. };
    let x = f32::from(idx.div_ceil(2)) * side * 0.61;
    let z = (1. - (x / 2.98).powi(2)).max(0.).sqrt() * 1.95;
    hit.lerp(
        WATER + Vec3::new(x, 0., z),
        match style {
            ThrowArc::Low => 0.59,
            ThrowArc::Skip => 0.37,
            ThrowArc::Loft => 0.25,
        },
    )
}
/// Two flights at fixed gravity. Choose take-off velocities that reach the
/// intended surface point, then leave the water at a lower vertical speed.
pub fn arc(hit: Vec3, t: f32, style: ThrowArc, index: u8) -> Vec3 {
    let (skip, sink) = timing(style);
    let bounce = skim(hit, index, style);
    let (source, to, sec, dt) = if t < skip {
        (HAND, bounce, skip, t)
    } else {
        (bounce, hit, sink - skip, t - skip)
    };
    let acceleration = Vec3::NEG_Y * 15.6;
    let velocity = (to - source) / sec - 0.5 * acceleration * sec;
    source + velocity * dt + acceleration * (0.5 * dt * dt)
}

/// Ballistic legs share one acceleration. Contact changes the velocity
/// and dissipates energy. Evaluating by time gives identical trajectories at
/// 30, 60 and 144 Hz and when a saved pool is opened on a second machine.
fn ballistic(a: Vec3, b: Vec3, elapsed: f32, duration: f32) -> Vec3 {
    let t = elapsed.clamp(0., duration);
    a.lerp(b, t / duration) + Vec3::Y * (7.8 * t * (duration - t))
}
pub fn flight(b: &ShoreCast, t: f32, index: u8) -> Vec3 {
    let first = point(b.aim);
    let (skip, sink) = timing(b.arc);
    let aiming_at_water = ShoreCast::water(b.aim);
    if !b.drop && aiming_at_water {
        return arc(first, t.clamp(0., sink), b.arc, index);
    }
    let dry = 0.155 + 0.018;
    let spread = if index == 0 {
        Vec3::ZERO
    } else {
        direction(index as usize) * (0.11 + 0.021 * index as f32)
    };
    let hit = first
        + if aiming_at_water {
            Vec3::ZERO
        } else {
            Vec3::Y * dry + spread
        };
    let t = t.max(0.);
    if b.drop {
        // Move the held piece over the selected spot before opening the hand.
        let release = Vec3::new(hit.x, 1.24, hit.z);
        let fall = ((release.y - hit.y) / 7.8).sqrt();
        let above = if aiming_at_water { sink } else { skip };
        let lift = (above - fall).max(0.02);
        if t < lift {
            return HAND.lerp(release, land::wood::smooth(t / lift));
        }
        if t < above || aiming_at_water {
            return release - Vec3::Y * (7.8 * (t - lift).min(fall).powi(2));
        }
    } else if t < skip {
        return ballistic(HAND, hit, t, skip);
    }
    let bounced = point(b.bounce())
        + if b.accepted() {
            Vec3::ZERO
        } else {
            Vec3::Y * dry + spread
        };
    if t <= sink || b.accepted() {
        return ballistic(hit, bounced, t - skip, sink - skip);
    }
    let end = bounced + (bounced - hit) * 0.12;
    ballistic(bounced, end, t - sink, 0.155)
}
pub fn coins(hit: Vec3, i: usize, age: f32) -> Vec3 {
    let dt = (age - BURST - i as f32 * 0.016).max(0.);
    let offset = if i == 0 {
        Vec3::ZERO
    } else {
        direction(i) * (0.24 + 0.036 * i as f32)
    };
    let mut rest = WATER + Vec3::new(0., 0.053, 2.92) + offset * Vec3::new(1.52, 0., 0.34);
    let step = (rest - hit) * 0.083;
    let seconds = 0.72 + 0.046 * (i % 4) as f32;
    rest -= step * 1.32;
    if dt < seconds {
        return ballistic(hit, rest, dt, seconds);
    }
    let dt = dt - seconds;
    if dt < 0.218 {
        return ballistic(rest, rest + step, dt, 0.218);
    }
    ballistic(rest + step, rest + step * 1.32, dt - 0.218, 0.115)
}
#[derive(Component)]
pub(super) enum DropPart {
    Offering(u8),
    Window,
    Ring(usize),
    Drop(usize),
    Coin(usize),
    Star(usize),
}
fn add(scene: &mut Painter, parent: Entity, kind: DropPart, model: Model) {
    let node = scene
        .cmd
        .spawn((
            ChildOf(parent),
            Transform::default(),
            Visibility::Hidden,
            kind,
        ))
        .id();
    scene.model(node, model);
}
fn parcel(item: &str) -> Model {
    let mut m = Model::default();
    let b = &mut m.solid;
    let at = Vec3::ZERO;
    match item {
        "oldkey" => {
            b.ring(Vec3::Y * 0.125, 0.101, 0.035, GOLD, true);
            b.along(Vec3::Y * 0.05, Vec3::Y * (-0.226), 0.04, GOLD);
            b.block(
                Vec3::new(0.042, -0.20, 0.),
                Vec3::new(0.12, 0.07, 0.05),
                GOLD,
            );
            m.glow.orb(Vec3::Y * 0.125, Vec3::splat(0.043), PALE);
        }
        "chip" => {
            b.cone(Vec3::ZERO, 0.194, 0.092, 0.224, 7, [93, 157, 171]);
            m.glow.ring(Vec3::Y * (-0.11), 0.183, 0.022, GOLD, false);
            b.ring(Vec3::Y * 0.147, 0.067, 0.024, GOLD, true);
            b.orb(Vec3::Y * (-0.127), Vec3::splat(0.047), GOLD);
        }
        "pebble" | "rock" => {
            b.oval(
                at,
                Vec3::new(0.218, 0.155, 0.170),
                8,
                4,
                if item == "rock" {
                    [145, 142, 159]
                } else {
                    [40, 77, 105]
                },
            );
            if item == "pebble" {
                // The same four panes as the light under the water.
                for i in [-1., 1.] {
                    for j in [-1., 1.] {
                        m.glow.block(
                            Vec3::new(i * 0.043, 0.06 + j * 0.036, 0.144),
                            Vec3::new(0.063, 0.054, 0.044),
                            LIGHT,
                        );
                    }
                }
                m.glow.ring(at, 0.211, 0.013, GOLD, true);
            }
        }
        "wood" => {
            for (x, y) in [(-0.09, 0.), (0.09, 0.), (0., 0.14)] {
                let p = Vec3::new(x, y, -0.18);
                b.along(p, p + Vec3::Z * 0.36, 0.077, WOOD);
            }
            m.glow.ring(Vec3::Y * 0.06, 0.188, 0.021, GOLD, true);
        }
        "pike" | "blade" => {
            b.along(-Vec3::Y * 0.35, Vec3::Y * 0.28, 0.045, WOOD);
            b.cone(Vec3::Y * 0.10, 0.10, 0., 0.39, 5, [176, 217, 242]);
            m.glow
                .block(Vec3::Y * 0.1, Vec3::new(0.34, 0.055, 0.07), GOLD);
        }
        "wrap" | "mantle" | "tracing" => {
            b.block(
                at,
                Vec3::new(0.42, 0.23, 0.27),
                if item == "wrap" {
                    [121, 163, 121]
                } else {
                    [147, 73, 62]
                },
            );
            b.block(Vec3::Y * 0.078, Vec3::new(0.43, 0.035, 0.274), PALE);
            m.glow.block(at, Vec3::new(0.048, 0.24, 0.28), GOLD);
        }
        _ => {
            b.cone(
                -Vec3::Y * 0.15,
                0.142,
                0.142,
                0.26,
                9,
                if item == "wax" {
                    [250, 196, 84]
                } else {
                    [61, 151, 153]
                },
            );
            m.glow.ring(Vec3::Y * 0.12, 0.144, 0.03, PALE, false);
            m.glow.ring(-Vec3::Y * 0.14, 0.145, 0.03, GOLD, false);
            b.cone(Vec3::Y * 0.11, 0.134, 0.084, 0.061, 9, WOOD);
        }
    }
    m
}
pub(super) fn spawn(scene: &mut Painter, root: Entity, models: &[String]) {
    for (i, id) in models.iter().enumerate() {
        add(scene, root, DropPart::Offering(i as u8), parcel(id));
    }
    let mut m = Model::default();
    m.glow.ring(Vec3::ZERO, 0.52, 0.023, PALE, false);
    m.glow.ring(Vec3::ZERO, 0.44, 0.008, GOLD, false);
    for x in [-0.084, 0.084] {
        for z in [-0.116, 0.116] {
            m.glow.block(
                Vec3::new(x, 0.014, z),
                Vec3::new(0.140, 0.008, 0.201),
                LIGHT,
            );
        }
    }
    for i in 0..8 {
        let a = TAU * i as f32 / 8.;
        m.glow.orb(
            Vec3::new(a.sin() * 0.58, 0., a.cos() * 0.58),
            Vec3::splat(0.025),
            PALE,
        );
    }
    add(scene, root, DropPart::Window, m);
    for i in 0..7 {
        let mut m = Model::default();
        m.glow.ring(
            Vec3::ZERO,
            1.,
            0.017,
            if i < 5 { [113, 225, 219] } else { LIGHT },
            false,
        );
        add(scene, root, DropPart::Ring(i), m);
    }
    for i in 0..21 {
        let mut m = Model::default();
        m.glow.orb(
            Vec3::ZERO,
            Vec3::new(0.036, 0.078, 0.036),
            if i % 3 == 0 { PALE } else { [126, 240, 248] },
        );
        add(scene, root, DropPart::Drop(i), m);
    }
    for i in 0..DISCS {
        let mut m = Model::default();
        m.solid
            .cone(-Vec3::Y * 0.024, 0.14, 0.14, 0.048, 12, [255, 165, 51]);
        for y in [-0.026, 0.026] {
            m.glow.ring(Vec3::Y * y, 0.134, 0.018, LIGHT, false);
            m.glow
                .block(Vec3::Y * y, Vec3::new(0.046, 0.007, 0.115), PALE);
        }
        add(scene, root, DropPart::Coin(i), m);
        let mut m = Model::default();
        m.glow.block(Vec3::ZERO, Vec3::new(0.04, 0.31, 0.042), PALE);
        m.glow
            .block(Vec3::ZERO, Vec3::new(0.22, 0.038, 0.04), LIGHT);
        add(scene, root, DropPart::Star(i), m);
    }
}
fn direction(i: usize) -> Vec3 {
    let a = i as f32 * 2.399963;
    Vec3::new(a.cos(), 0., a.sin())
}
pub(super) fn animate(
    play: Res<Play>,
    mut bodies: Query<(&DropPart, &mut Transform, &mut Visibility)>,
) {
    use DropPart::*;
    if play.panel != crate::desktop::Panel::Pond {
        return;
    }
    let age = play.cast_age;
    let receipt = play.game.pond.last.as_ref();
    let shore = play.game.pond.shore.as_ref();
    for (part, mut tr, mut vis) in &mut bodies {
        *vis = Visibility::Hidden;
        *tr = Transform::default();
        if let Some((t, batch)) = age.zip(shore)
            && (!batch.accepted() || matches!(*part, Offering(_)))
        {
            match *part {
                Window if !batch.accepted() => tr.translation = WATER,
                Offering(k) => {
                    let dt = t - 0.028 * k as f32;
                    let end = timing(batch.arc).1;
                    if dt < 0. || batch.accepted() && dt > end + 0.09 {
                        continue;
                    }
                    let f = dt.min(end + 0.16);
                    tr.translation = flight(batch, dt, k);
                    let twist = if batch.drop { 1.7 } else { 7.2 };
                    let spin =
                        Quat::from_euler(EulerRot::XYZ, twist * f - 0.5, twist * f * 1.5, f * 4.);
                    tr.rotation = if batch.accepted() {
                        spin
                    } else {
                        spin.slerp(
                            Quat::from_rotation_y(f * 6.),
                            ((dt - end) / 0.16).clamp(0., 1.),
                        )
                    };
                    if batch.accepted() {
                        tr.scale = Vec3::splat(1. - ((dt - end) / 0.09).clamp(0., 1.));
                    }
                }
                _ => continue,
            }
            *vis = Visibility::Visible;
            continue;
        }
        let Some((t, r)) = age.zip(receipt) else {
            match part {
                Offering(0) => {
                    tr.translation = HAND + Vec3::Y * (play.panel_age * 2.7).sin() * 0.044;
                    tr.rotation = Quat::from_rotation_x(-0.5)
                        * Quat::from_rotation_y((play.panel_age * 1.8).sin() * 0.5);
                }
                Window => tr.translation = WATER,
                _ => continue,
            }
            *vis = Visibility::Visible;
            continue;
        };
        if t > BANK + 0.14 && shore.is_none() {
            continue;
        }
        let hit = point(r.landing);
        let (skip, sink) = timing(r.arc);
        let contact = shore
            .filter(|s| !ShoreCast::water(s.aim) || s.drop)
            .is_none();
        if !contact && matches!(part, Ring(0..=1) | Drop(0..=5)) {
            continue;
        }
        match *part {
            Window => {
                if t > skip {
                    continue;
                }
                tr.translation = WATER;
            }
            Offering(i) => {
                let dt = t - f32::from(i) * 0.028;
                if !(0.0..=sink + 0.07).contains(&dt) {
                    continue;
                }
                tr.translation = arc(hit, dt, r.arc, i);
                tr.rotation = Quat::from_euler(EulerRot::XYZ, 9. * dt - 0.5, 11. * dt, 5. * dt);
                tr.scale = Vec3::splat(1. - ((dt - sink) / 0.07).clamp(0., 1.));
            }
            Ring(i) => {
                let (p, start, width) = match i {
                    0 | 1 => (skim(hit, 0, r.arc), skip, 0.78),
                    2..=4 => (hit, sink - 0.19, 1.42),
                    _ => (hit, BURST - 0.50, 1.72),
                };
                let f = (t - start - i as f32 * 0.10) / 0.86;
                if !(0.0..1.).contains(&f) {
                    continue;
                }
                tr.translation = p + Vec3::Y * (0.018 - 0.054 * f * f);
                tr.scale = Vec3::splat((0.033 + width * (1. - (1. - f).powi(2))).max(0.01));
            }
            Drop(i) => {
                let (p, start, speed) = if i < 6 {
                    (skim(hit, 0, r.arc), skip, 2.4)
                } else if i < 16 {
                    (hit, sink, 4.2)
                } else {
                    (hit, BURST, 3.8)
                };
                let dt = t - start;
                let up = speed * (0.8 + 0.097 * (i % 5) as f32);
                let h = dt * (up - 6.9 * dt);
                if h < 0. {
                    continue;
                }
                let out = direction(i) * (1.15 + (i % 4) as f32 * 0.39);
                tr.translation = p + out * dt + Vec3::Y * h;
                tr.rotation = Quat::from_rotation_arc(
                    Vec3::Y,
                    (out + Vec3::Y * (up - 13.8 * dt)).normalize(),
                );
            }
            Coin(i) => {
                if i >= r.brass as usize || t < BURST + i as f32 * 0.016 {
                    continue;
                }
                let dt = t - BURST - i as f32 * 0.016;
                let settle = ((dt - 0.88) / 0.18).clamp(0., 1.);
                tr.translation = coins(hit, i, t);
                tr.rotation = Quat::from_rotation_y(i as f32 * 0.43 + dt.min(1.) * 3.)
                    * Quat::from_rotation_x((FRAC_PI_2 + dt * 11.) * (1. - settle));
                // The old gallery replays still use an instant transaction.
                if shore.is_none() {
                    tr.scale = Vec3::splat(((BANK + 0.14 - t) / 0.23).clamp(0., 1.));
                }
            }
            Star(i) => {
                let strength = match r.glint {
                    Glint::Gold => 12,
                    Glint::Silver => 6,
                    Glint::Brass => 3,
                };
                if i >= strength {
                    continue;
                }
                let f = (t - BURST - (i % 4) as f32 * 0.064) / 0.89;
                if !(0.0..1.).contains(&f) {
                    continue;
                }
                tr.translation = hit
                    + direction(i) * 1.8 * f
                    + Vec3::Y * (0.16 + (i % 5) as f32 * 0.67) * f.sqrt();
                tr.rotation = Quat::from_rotation_z(f * 1.6);
                tr.scale = Vec3::splat((std::f32::consts::PI * f).sin());
            }
        }
        *vis = Visibility::Visible;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn styles_conserve_landing_and_gravity_across_the_fan() {
        let mut heights = vec![];
        for style in [ThrowArc::Low, ThrowArc::Skip, ThrowArc::Loft] {
            let (skip, sink) = timing(style);
            heights.push(arc(WATER, 0.32, style, 0).y);
            for aim in [[0, 0], [-298, 0], [298, 0], [0, -211], [0, 211]] {
                let hit = point(aim);
                for idx in 0..VISIBLE as u8 {
                    let sample = |t| arc(hit, t, style, idx);
                    assert!(sample(0.).distance(HAND) < 0.001);
                    let d = sample(skip) - WATER;
                    assert!(d.y.abs() < 0.001 && (d.x / 2.98).powi(2) + (d.z / 2.11).powi(2) < 1.);
                    assert!(sample(sink).distance(hit) < 0.001);
                    assert!(sink + f32::from(idx) * 0.028 < BURST);
                    for start in [0., skip] {
                        let a = sample(start);
                        let b = sample(start + 0.05);
                        let c = sample(start + 0.1);
                        assert!(((c - 2. * b + a) / 0.0025 - Vec3::NEG_Y * 15.6).length() < 0.002);
                    }
                }
            }
        }
        assert!(heights[0] < heights[1] && heights[1] < heights[2]);
        eprintln!(
            "135 arcs at 3 angles and 5 targets, heights at t=.32 {heights:?}, all contacts in the pool"
        );
    }
}
