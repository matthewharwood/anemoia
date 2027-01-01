//! The party, sight line, glints and foliage share an analytic trail.
//! Each trip stores its own turns. Travel and the battle share the same stage.
pub mod bough;
mod crossing;
use super::*;
pub use crossing::{junction, outcrop};
use first_light::{Expedition, ForestLeg, Phase};

pub(in crate::presentation) fn smooth(q: f32) -> f32 {
    let x = q.clamp(0., 1.);
    x * x * (3. - 2. * x)
}
pub const LENGTH: f32 = 24.;
const QUARTER: f32 = PI / 2.;
/// A junction occupies one column of the same grid as the survey. Two adjacent
/// junctions share one clearing halfway between them, including across stairs.
pub fn cell(e: &Expedition) -> Option<IVec2> {
    e.forest.get(e.step)?.turn?;
    let c = e.survey.as_ref()?.cells.get(e.step)?;
    Some(IVec2::new(i32::from(c.x()) - 127, i32::from(c.z()) - 127))
}
pub fn tile(at: IVec2) -> Vec3 {
    Vec3::new(at.x as f32, 0., at.y as f32) * LENGTH
}
pub(in crate::presentation) fn rotation(e: &Expedition) -> Quat {
    if cell(e).is_some() {
        let h = e.survey.as_ref().unwrap().heading(e.step);
        Quat::from_rotation_y(-f32::from(h) * QUARTER)
    } else {
        Quat::IDENTITY
    }
}
fn origin(e: &Expedition) -> Vec3 {
    if let Some(c) = cell(e) {
        tile(c) + rotation(e) * Vec3::NEG_Z * (LENGTH / 2.)
    } else if e.forest.is_empty() {
        Vec3::ZERO
    } else {
        -Vec3::Z * (e.leg_number() as f32 * LENGTH)
    }
}
pub fn world(e: &Expedition, local: Vec3) -> Vec3 {
    origin(e) + rotation(e) * local
}
pub fn place(e: &Expedition, pose: &mut Transform) {
    pose.translation = world(e, pose.translation);
    pose.rotation = rotation(e) * pose.rotation;
}
pub fn incoming(e: &Expedition) -> Transform {
    let leg = &e.forest[e.step];
    Transform::from_translation(tile(cell(e).unwrap()))
        .with_rotation(rotation(e) * Quat::from_rotation_y(leg.branch().delta() as f32 * QUARTER))
}
/// Local coordinates use the outgoing clearing as origin, facing north. This
/// keeps battle, camera, particles and six formation lanes in one basis.
pub fn position(leg: &ForestLeg, z: f32) -> Vec3 {
    if let Some(turn) = leg.turn {
        return Quat::from_rotation_y(turn.delta() as f32 * QUARTER)
            * (branch(turn, z) - branch(turn, 0.));
    }
    let side = if leg.left { -1. } else { 1. };
    let reach = 3.3 + (leg.seed % 11) as f32 * 0.095;
    let t = (z / LENGTH).clamp(0., 1.);
    let bend = (t * PI).sin().powi(2);
    Vec3::new(side * reach * bend, 0., z)
}
/// In the incoming frame, blend two perpendicular straight walks with
/// a tangent-continuous quadratic corner. The last possible player choice
/// occurs before the curve and before any change in the camera heading.
fn branch(turn: first_light::Turn, z: f32) -> Vec3 {
    let d = LENGTH / 2. - z;
    let side = turn.delta() as f32;
    if side == 0. || d <= -3. {
        return -Vec3::Z * d;
    }
    if d >= 3. {
        return Vec3::X * side * d;
    }
    let p = (d + 3.) / 6.;
    Vec3::new(side * 3. * p * p, 0., 3. * (1. - p).powi(2))
}
pub fn local_yaw(leg: &ForestLeg, z: f32) -> f32 {
    leg.turn.map_or(0., |t| {
        t.delta() as f32 * QUARTER * smooth((z - 6.4) / 11.2)
    })
}
pub fn clearing(e: &Expedition) -> Vec3 {
    world(
        e,
        progress(e).map_or(Vec3::ZERO, |(leg, t)| {
            position(leg, LENGTH * (1. - smooth(t)))
        }),
    )
}
pub fn progress(e: &Expedition) -> Option<(&ForestLeg, f32)> {
    if let Phase::Forage { .. } = e.phase {
        return Some((e.forest.get(e.step)?, 2. / 3.));
    }
    let Phase::Trail { remaining } = e.phase else {
        return None;
    };
    let l = e.forest.get(e.step)?;
    Some((l, 1. - remaining as f32 / l.ticks as f32))
}
/// A guiding spark travels just ahead of the foremost marcher. Its projected
/// world position is also the hit target for following the lantern.
pub fn waylight(e: &Expedition) -> Option<Vec3> {
    let (leg, t) = progress(e)?;
    let z = LENGTH * (1. - smooth(t));
    let lead = position(leg, z - 2.55);
    let ahead = Quat::from_rotation_y(local_yaw(leg, z - 2.55));
    Some(world(
        e,
        lead + ahead
            * Vec3::new(
                leg.branch().delta() as f32 * 0.95,
                1.74 + 0.10 * (t * 11.).sin(),
                0.,
            ),
    ))
}
/// Ground contact in the same curved coordinates as the walk and its camera.
pub fn obstacle(e: &Expedition) -> Option<Transform> {
    let (leg, _) = progress(e)?;
    let t = e.jump_contact()? as f32 / leg.ticks as f32;
    let z = LENGTH * (1. - smooth(t));
    let rot = Quat::from_rotation_y(local_yaw(leg, z));
    let at = position(leg, z) + rot * Vec3::new(0., 0.19, 0.35);
    Some(Transform::from_translation(at).with_rotation(rot))
}

pub fn timber() -> Model {
    let mut m = Model::default();
    let a = Vec3::new(-2., 0., 0.);
    let b = Vec3::new(2., 0., 0.);
    let rim = |x: f32, r: f32, k: i32| {
        let theta = k as f32 * TAU / 12.;
        Vec3::new(x, r * theta.cos(), r * theta.sin())
    };
    for k in 0..12 {
        let side = |x, s| rim(x, 0.185, k + s);
        let shade = if k % 3 == 1 {
            [146, 85, 56]
        } else {
            [109, 54, 40]
        };
        m.solid
            .quad(side(-2., 0), side(2., 0), side(2., 1), side(-2., 1), shade);
        for end in [a, b] {
            for (r, amount, tone) in [
                (0.185, 0.138, [105, 59, 37]),
                (0.138, 0.084, [247, 173, 85]),
                (0.084, 0.001, [155, 86, 40]),
            ] {
                m.solid.quad(
                    rim(end.x, r, k),
                    rim(end.x, r, k + 1),
                    rim(end.x, amount, k + 1),
                    rim(end.x, amount, k),
                    tone,
                );
            }
        }
    }
    for (end, sign) in [(a, -1.), (b, 1.)] {
        for i in 0..2 {
            let stem = end * 0.85 + Vec3::X * 0.24 * i as f32;
            let point = stem + Vec3::new(0.11 * sign, 0.41, 0.18 * (i as f32 - 0.5));
            m.solid.along(stem, point, 0.047, [104, 59, 42]);
            m.solid
                .orb(point, Vec3::new(0.18, 0.067, 0.095), [102, 162, 77]);
        }
    }
    for i in 0..17 {
        let x = i as f32 * 0.218 - 1.77;
        let p = Vec3::new(x, 0.174, (x * 7.).sin() * 0.039);
        m.solid.orb(
            p,
            Vec3::new(0.142, 0.036, 0.083),
            if i % 3 == 0 {
                [137, 173, 96]
            } else {
                [67, 119, 62]
            },
        );
        if i % 4 == 0 {
            m.glow.orb(
                p + Y * 0.049,
                Vec3::new(0.045, 0.037, 0.045),
                [255, 197, 72],
            );
        }
    }
    m
}
const ARENA_EYE: Vec3 = Vec3::new(0.1, 3.74, 8.59);
const AIM: f32 = 0.66;
pub fn arena_view() -> Transform {
    Transform::from_translation(ARENA_EYE).looking_at(Y * AIM, Y)
}
pub fn view(leg: &ForestLeg, t: f32) -> Transform {
    let z = LENGTH * (1. - smooth(t));
    let step = (PI * t).sin().powi(2);
    // Only widen the ends of the walk. The junction, gathering tools and
    // waylight retain their close framing in the middle of the route.
    let wide = 1. - smooth(t.min(1. - t) / 0.33);
    let dist = 7.65 - 2.6 * step + (ARENA_EYE.z - 7.65) * wide;
    let rise = 2.32 - 0.32 * step + 0.033 * step * (t * 42.).sin() + (ARENA_EYE.y - 2.32) * wide;
    let aim = 0.87 + 0.14 * step + (AIM - 0.87) * wide;
    if leg.turn.is_some() {
        let heading = Quat::from_rotation_y(local_yaw(leg, z));
        let p = position(leg, z);
        let eye = p + heading * Vec3::new(0.1, rise, dist);
        let target = p + heading * Vec3::new(0., aim, -step * 1.4);
        return Transform::from_translation(eye).looking_at(target, Y);
    }
    let p =
        position(leg, z).lerp(position(leg, z + dist), step * 0.90) + Vec3::new(0.10, rise, dist);
    let target = position(leg, z - step * 1.4) + Y * aim;
    Transform::from_translation(p).looking_at(target, Vec3::Y)
}
/// Drive both feet, the weapon and the torso from travelled distance.
pub fn gait(i: usize, t: f32) -> (f32, f32) {
    let weight = smooth(t / 0.24) * smooth((1. - t) / 0.30);
    (smooth(t) * LENGTH * PI / 1.27 + i as f32 * 1.75, weight)
}
pub fn marcher(leg: &ForestLeg, i: usize, t: f32, end: Vec3) -> (Vec3, f32) {
    let z = LENGTH * (1. - smooth(t));
    let (stride, march) = gait(i, t);
    let lane = match i % 3 {
        0 => 0.,
        1 => -0.92,
        _ => 0.92,
    };
    let path = position(leg, z);
    if leg.turn.is_some() {
        let yaw = local_yaw(leg, z);
        let file = Vec3::new(lane, 0., if i >= 3 { 1.3 } else { 0. });
        let feet = Y * (stride.sin().powi(2) * 0.037 * march);
        return (
            path + Quat::from_rotation_y(yaw) * end.lerp(file, march) + feet,
            yaw + 0.91 + (PI - 0.91) * march,
        );
    }
    let file = position(leg, z + if i >= 3 { 1.3 } else { 0. }) + Vec3::new(lane, 0., 0.);
    let mut p = (path + end).lerp(file, march);
    p.y += stride.sin().powi(2) * 0.037 * march;
    let f = position(leg, z - 0.70) - position(leg, z + 0.70);
    let facing = PI + (-f.x).atan2(-f.z);
    let turn = facing - 0.91;
    (p, 0.91 + turn.sin().atan2(turn.cos()) * march)
}
pub fn skyline() -> Model {
    let mut sky = Model::default();
    sky.sky([86, 152, 187], [253, 193, 177], [253, 213, 149]);
    horizon(&mut sky, &mut Dice(0x5251));
    sky
}

pub fn scene(leg: &ForestLeg, step: usize) -> Model {
    let mut m = Model::default();
    let mut rng = Dice(leg.seed);
    let leaves = match step {
        0 => ([28, 93, 85], [164, 213, 103]),
        1 => ([56, 63, 105], [170, 140, 194]),
        _ => ([100, 72, 95], [240, 152, 80]),
    };
    let trail = |z: f32| position(leg, z);
    let width = |z: f32| 1.45 + 3.9 * (1. - smooth((z.min(LENGTH - z) - 1.7) / 5.4));
    // Low-poly ribbon with broad sunlit clearings, cooler grass on the verge.
    m.solid.block(
        Vec3::new(0., -0.55, LENGTH / 2.),
        Vec3::new(78., 1., LENGTH),
        [82, 131, 82],
    );
    for i in 0..48 {
        let z = i as f32 * 0.5;
        let p = |a: f32, b: f32| trail(a) + Vec3::X * b * width(a);
        let road = mix(
            [160, 128, 93],
            [213, 177, 116],
            0.54 + 0.22 * (z * 0.6).sin(),
        );
        let bank = mix([82, 138, 83], leaves.1, 0.3);
        for side in [-1., 1.] {
            let a = p(z, 0.);
            let b = p(z + 0.5, 0.);
            let c = p(z + 0.5, side);
            let d = p(z, side);
            m.solid.gradient(a, b, c, [road, road, bank]);
            m.solid.gradient(a, c, d, [road, bank, bank]);
            let e = c + Vec3::X * side * 7.;
            let f = d + Vec3::X * side * 7.;
            m.solid.gradient(c, d, e, [bank, bank, leaves.0]);
            m.solid.gradient(d, e, f, [bank, leaves.0, leaves.0]);
        }
        if (3.0..21.).contains(&z) && i % 2 == 0 {
            let p = trail(z) + Vec3::new(rng.between(-0.32, 0.32), 0.014, 0.);
            m.solid
                .oval(p, Vec3::new(0.39, 0.034, 0.28), 7, 3, [161, 148, 134]);
            m.glow.rotated(
                p + Y * 0.04,
                Vec3::new(0.12, 0.023, 0.12),
                Quat::from_rotation_y(0.78),
                LIGHT,
            );
        }
    }
    for side in [-1., 1.] {
        for k in 0..14 {
            let z = k as f32 * (LENGTH / 14.) + rng.f() * 0.88;
            // Keep the near side of the final battle camera clear, even on
            // sharp turns where a lantern would otherwise mask the enemy.
            let verge = if (2.0..9.0).contains(&z) {
                width(z).max(4.55)
            } else {
                width(z).max(2.15)
            };

            let mut p = trail(z) + Vec3::X * side * (verge + rng.between(2.14, 3.70));
            let h = rng.between(6.1, 10.4);
            if k % 3 == 2 {
                fir(&mut m.solid, p + Vec3::X * side * 0.65, h * 0.84, leaves.0);
            } else {
                canopy(&mut m, p, h, leaves.0, leaves.1, &mut rng, 3.05);
            }
            if step == 1 {
                m.solid.cone(p, 0.32, 0.17, h * 0.59, 7, [215, 179, 154]);
                for j in 1..7 {
                    m.solid.cone(
                        p + Y * j as f32 * 0.55,
                        0.34 - j as f32 * 0.015,
                        0.34 - j as f32 * 0.015,
                        0.07,
                        7,
                        INK,
                    );
                }
            }
            p.x += side * 3.9;
            fir(&mut m.solid, p, h * 1.42, [43, 84, 99]);
            if k % 3 == 1 {
                let pp = trail(z) + Vec3::X * side * (verge + 0.28);
                lamp(&mut m, pp, 0.86);
                for n in 0..4 {
                    let berry = pp + Vec3::new(side * rng.between(0., 0.8), 0.09, 0.15 * n as f32);
                    m.solid.orb(berry, Vec3::splat(0.133), [225, 98, 62]);
                }
            }
        }
    }
    for _ in 0..2400 {
        let z = rng.between(0., LENGTH);
        let x = rng.between(-8.6, 8.6);
        if x.abs() < width(z) * 0.81 {
            continue;
        }
        let p = trail(z) + Vec3::X * x;
        let t = p + Vec3::new(0.1, rng.between(0.14, 0.62), 0.12);
        m.solid.gradient(
            p - Vec3::X * 0.09,
            p + Vec3::X * 0.09,
            t,
            [leaves.0, leaves.0, leaves.1],
        );
        if rng.f() < 0.13 {
            m.glow.oval(
                t,
                Vec3::splat(0.052),
                5,
                3,
                if step == 1 { MINT } else { [243, 184, 112] },
            );
        }
    }
    // The camera passes *through* these story markers on the next walk.
    // Keep the whole centre lane clear even at the widest field of view.
    let arch = trail(15.);
    for side in [-1., 1.] {
        let p = arch + Vec3::X * side * 2.68;
        if step == 1 {
            for j in 0..3 {
                let post = p + Vec3::X * side * j as f32 * 0.46;
                m.solid.rotated(
                    post + Y * 2.,
                    Vec3::new(0.28, 4.7, 0.32),
                    Quat::from_rotation_z(-side * 0.17),
                    [222, 198, 178],
                );
                m.glow.orb(
                    post + Y * 3.9 + Vec3::X * side * 0.29,
                    Vec3::splat(0.17),
                    MINT,
                );
            }
        } else {
            m.solid.cone(p, 0.22, 0.14, 4.55, 7, WOOD);
            m.solid.cone(p + Y * 2.93, 0.24, 0.24, 0.1, 8, GOLD);
            lamp(&mut m, p + Y * 1.74, 0.92);
        }
    }
    if step != 1 {
        m.solid
            .block(arch + Y * 4.46, Vec3::new(6.4, 0.24, 0.45), WOOD);
        m.solid.along(arch + Y * 4.4, arch + Y * 4.0, 0.05, GOLD);
        m.glow.cone(
            arch + Y * 3.41,
            0.41,
            0.36,
            0.63,
            8,
            if step == 2 { MINT } else { LIGHT },
        );
        m.solid.cone(arch + Y * 3.27, 0.46, 0.48, 0.13, 8, INK);
        m.solid.cone(arch + Y * 4.03, 0.52, 0.18, 0.18, 8, INK);
        m.glow.ring(arch + Y * 3.71, 0.82, 0.037, LIGHT, true);
    }
    m
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn quarter_turns_match_addresses_and_survive_a_stair_reload() {
        use first_light::{Command, Data, Game, Turn};
        let c = Data::bundled().unwrap();
        let g0 = Game::new(&c, 7, 100);
        let mut starts = vec![];
        for way in Turn::ALL {
            let mut g = g0.clone();
            g.apply(&c, Command::Delve(false)).unwrap();
            let mut last: Option<(Transform, Vec<Vec3>)> = None;
            let mut steps = 0;
            for i in 0..4 {
                let choice = if i == 0 { way } else { Turn::ALL[i % 3] };
                g.apply(&c, Command::Steer(choice)).unwrap();
                let t = g.expedition.as_ref().unwrap();
                let leg = &t.forest[t.step];
                let camera = |f| {
                    let mut tr = view(leg, f);
                    place(t, &mut tr);
                    tr
                };
                let party = |f| {
                    (0..6)
                        .map(|n| {
                            world(
                                t,
                                marcher(
                                    leg,
                                    n,
                                    f,
                                    Vec3::new(n as f32 * -0.57, 0., n as f32 * 0.31),
                                )
                                .0,
                            )
                        })
                        .collect::<Vec<_>>()
                };
                let (a, b) = (camera(0.), camera(1.));
                if let Some((prev, lanes)) = last {
                    assert!(prev.translation.distance(a.translation) < 0.002);
                    assert!(prev.forward().dot(*a.forward()) > 0.99999);
                    for (p, q) in lanes.iter().zip(party(0.)) {
                        assert!(p.distance(q) < 0.002);
                    }
                } else {
                    starts.push(camera(1. / 3.));
                }
                let horizontal = |tr: Transform| tr.forward().with_y(0.).normalize();
                let yaw = horizontal(a).angle_between(horizontal(b)).to_degrees();
                assert!((yaw - choice.delta().abs() as f32 * 90.).abs() < 0.03);
                let f = t.survey.as_ref().unwrap();
                assert_eq!(
                    f.heading(t.step),
                    (i32::from(if t.step == 0 {
                        f.entry_heading
                    } else {
                        f.heading(t.step - 1)
                    }) + choice.delta())
                    .rem_euclid(4) as u8
                );
                eprintln!(
                    "camera floor {} leg {} {:?} yaw {yaw:.2}°",
                    t.depth(),
                    t.step + 1,
                    choice
                );
                for j in 1..=180 {
                    let v = camera((j - 1) as f32 / 180.);
                    let u = camera(j as f32 / 180.);
                    assert!(v.translation.distance(u.translation) < 0.58);
                    assert!(v.forward().dot(*u.forward()) > 0.997);
                }
                last = Some((b, party(1.)));
                steps += 1;
                if i == 3 {
                    break;
                }
                let n = t.leg_number();
                for _ in 0..4200 {
                    g.advance(&c, 1).unwrap();
                    if g.expedition.as_ref().unwrap().leg_number() > n {
                        break;
                    }
                }
                g = ron::from_str(&ron::to_string(&g).unwrap()).unwrap();
                g.validate(&c).unwrap();
            }
            assert_eq!(steps, 4);
        }
        for a in &starts {
            assert!(a.translation.distance(starts[0].translation) < 0.002);
            assert!(a.forward().dot(*starts[0].forward()) > 0.99999);
        }
    }
    #[test]
    fn every_turn_joins_the_previous_camera_and_all_six_lanes() {
        let leg = |seed| ForestLeg {
            foe: "rime".into(),
            turn: None,
            left: seed % 2 == 0,
            seed,
            ticks: 180,
        };
        for i in 0..22 {
            for j in 0..22 {
                let (out, next) = (leg(i), leg(j));
                let before = view(&out, 1.);
                let after = view(&next, 0.);
                let shift = Vec3::Z * LENGTH;
                assert!(before.translation.distance(after.translation - shift) < 1e-5);
                assert!(before.rotation.abs_diff_eq(after.rotation, 1e-5));
                for slot in 0..6 {
                    let lane = Vec3::new(slot as f32 * -0.8, 0., slot as f32 * 0.65);
                    let (one, yaw) = marcher(&out, slot, 1., lane);
                    let (two, next_yaw) = marcher(&next, slot, 0., lane);
                    assert!(one.distance(two - shift) < 1e-5);
                    assert!((yaw - next_yaw).abs() < 1e-5);
                }
            }
        }
    }
}
