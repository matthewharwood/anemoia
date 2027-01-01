//! Markers in world space. Every piece belongs to the active card root.
//! Reuse the ground motif for places the player can walk into.
use super::land::wood;
use super::*;

#[derive(Component)]
pub(super) struct Well;
fn pool(s: &mut Painter, root: Entity, centre: Vec3, col: Tint) {
    let id = s
        .cmd
        .spawn((
            ChildOf(root),
            Well,
            Transform::from_translation(centre),
            Visibility::default(),
        ))
        .id();
    let mut m = Model::default();
    let at = |a: f32, h: f32, r: f32| Vec3::new(a.cos() * r, h, a.sin() * r);
    m.glow.ring(Y * 0.055, land::WELL_RADIUS, 0.022, col, false);
    m.glow.ring(Y * 0.07, 0.56, 0.013, PALE, false);
    for i in 0..28 {
        let a = i as f32 * 2.39996;
        let d = (a * 3.9).sin().powi(4);
        let h = if i % 4 == 0 {
            0.35 + d * 0.31
        } else {
            0.10 + d * 0.15
        };
        let start = at(a, 0.045, 0.68);
        m.glow.cone(start, 0.018, 0.004, h, 4, col);
        m.glow.oval(
            at(a, h + 0.21 * d, 0.68),
            Vec3::new(0.018, 0.046, 0.018),
            4,
            3,
            PALE,
        );
        m.glow
            .orb(at(a, d * 1.47 + 0.09, 0.35), Vec3::splat(0.019), col);
    }
    s.model(id, m);
    s.cmd.spawn((
        ChildOf(root),
        PointLight {
            color: color(col),
            intensity: 37_000.,
            range: 2.13,
            radius: 0.36,
            ..default()
        },
        Transform::from_translation(centre + Y * 0.65),
    ));
}
const Y: Vec3 = Vec3::Y;
pub(super) fn spawn(s: &mut Painter, root: Entity, p: &Play) {
    if p.game.here() != p.data.home() {
        return;
    }
    for (i, pair) in [(8.5, -11.), (12.8, 9.), (17., -3.), (23., 16.), (35., -18.)]
        .into_iter()
        .enumerate()
    {
        let (h, x) = pair;
        let at = Vec3::new(x, h, -20.5 - i as f32 * 0.45);
        let mut m = Model::default();
        let mut rng = Dice(211834 + i as u32);
        for k in -5..=5 {
            let u = k as f32;
            let y = rng.between(0., 1.1);
            let base = Vec3::new(u * 1.1, y, rng.between(-0.5, 0.5));
            let mask = 1. - (u / 6.1).abs();
            m.solid.oval(
                base,
                Vec3::new(2.83, 0.23 + mask * 0.85, 0.76),
                8,
                4,
                [238, 214, 205],
            );
        }
        let id = s
            .cmd
            .spawn((
                ChildOf(root),
                Moving::Cloud(at),
                Transform::from_translation(at),
                Visibility::default(),
            ))
            .id();
        s.model(id, m);
    }
    for person in [Person::Nella, Person::Venn, Person::Sela, Person::Kiva] {
        if p.actor_at(person).is_none() {
            continue;
        }
        let mut m = Model::default();
        let points = [
            (-0.18, 0.14),
            (-0.14, 0.26),
            (-0.05, 0.30),
            (0.08, 0.30),
            (0.16, 0.23),
            (0.16, 0.12),
            (0.11, 0.04),
            (0., -0.025),
            (0., -0.12),
        ];
        for path in points.windows(2) {
            let at = |(x, y): (f32, f32)| Vec3::new(x, y, 0.);
            m.solid.along(at(path[0]), at(path[1]), 0.071, INK);
            for z in [-0.05, 0.05] {
                m.glow.along(
                    at(path[0]) + Vec3::Z * z,
                    at(path[1]) + Vec3::Z * z,
                    0.044,
                    LIGHT,
                );
            }
        }
        m.glow
            .orb(Vec3::new(0., -0.26, 0.), Vec3::splat(0.075), LIGHT);
        let id = s
            .cmd
            .spawn((
                ChildOf(root),
                Moving::Person(person),
                Transform::default(),
                Visibility::Hidden,
            ))
            .id();
        s.model(id, m);
    }
    if p.at_pond() {
        pollinators(s, root);
    }
    if p.game.foundation_ready(&p.data) {
        pool(s, root, land::SITE, LIGHT);
    } else if p.at_pond() && p.panel != crate::desktop::Panel::Pond {
        pool(s, root, land::SHORE, MINT);
    }
}
pub(super) fn animate(p: Res<Play>, mut wells: Query<&mut Transform, With<Well>>) {
    for mut tr in &mut wells {
        tr.rotation = Quat::from_rotation_y(p.real_time * 0.48);
        tr.scale.y = 1. + 0.16 * (p.real_time * 2.8).sin();
    }
}

// These two travellers are witnesses, not combatants. Their getaway is
// computed from the expedition clock so a held report or reload is stable.
pub(super) fn travellers(s: &mut Painter, root: Entity, p: &Play) {
    for person in [Person::Venn, Person::Nella] {
        let id = s
            .cmd
            .spawn((
                ChildOf(root),
                Transform::default(),
                Visibility::Hidden,
                Moving::Traveller(person),
            ))
            .id();
        s.model(id, actors::model(&p.data.look.forms[person.key()]));
    }
}
#[derive(Component)]
pub(super) enum Moving {
    Traveller(Person),
    Cloud(Vec3),
    Visitor(Vec3, f32),
    Person(Person),
}
pub(super) fn float(p: Res<Play>, mut markers: Query<(&Moving, &mut Transform, &mut Visibility)>) {
    for (piece, mut tr, mut vis) in &mut markers {
        let time = p.real_time;
        match *piece {
            Moving::Traveller(who) => {
                *vis = Visibility::Hidden;
                let Some(t) = p.game.expedition.as_ref() else {
                    continue;
                };
                if t.depth() != 1 || t.step != 0 || wood::progress(t).is_some_and(|(_, f)| f < 0.68)
                {
                    continue;
                }
                let elapsed = t.fell_at.map_or(0., |tick| {
                    t.tick.saturating_sub(tick) as f32 / first_light::HZ as f32
                });
                let side = if who == Person::Nella { -1. } else { 1. };
                let run = ((elapsed - 0.25) / 1.9).clamp(0., 1.);
                if run >= 1. {
                    continue;
                }
                let phase = t.tick as f32 * 0.28 + side;
                let pos = Vec3::new(
                    -2.65 + side * 0.60 - run * 1.25,
                    0.03 + if run > 0. {
                        0.11 * phase.sin().abs()
                    } else {
                        0.
                    },
                    -2.34 - side * 0.25 + run * 7.,
                );
                let lean = if run > 0. {
                    0.14
                } else {
                    0.25 + 0.035 * phase.cos()
                };
                *tr = Transform::from_translation(pos).with_rotation(
                    Quat::from_rotation_y(if run > 0. { -0.28 } else { 0.86 })
                        * Quat::from_rotation_x(lean),
                );
                wood::place(t, &mut tr);
                *vis = Visibility::Inherited;
            }
            Moving::Visitor(origin, phase) => {
                let a = time * 0.73 + phase;
                tr.translation =
                    origin + Vec3::new(1.22 * a.cos(), 0.28 * (3.1 * a).sin(), 0.95 * a.sin());
                tr.rotation = Quat::from_rotation_y(-a + std::f32::consts::PI)
                    * Quat::from_rotation_z((a * 17.).sin() * 0.35);
                tr.scale.x = 1.13 + 0.45 * (a * 31.).cos();
            }
            Moving::Cloud(at) => {
                tr.translation = at + Vec3::X * (time * 0.046 + at.y * 0.33).sin() * 9.2;
            }
            Moving::Person(who) => {
                let pos = p.actor_at(who);
                let mut show = p.panel == crate::desktop::Panel::World && !p.game.joined(who);
                if let Some(anchor) = pos {
                    let over_door = who == Person::Nella && !p.inside();
                    let floor = if over_door {
                        land::HOUSE + Vec3::Z * 1.99
                    } else {
                        anchor
                    };
                    show &= (who == Person::Nella || !p.inside())
                        && (p.walker.eye - floor).with_y(0.).length() > 3.9;
                    tr.translation = floor
                        + Y * ((if over_door { 2.86 } else { 2.45 }) + 0.065 * (time * 1.6).sin());
                    let gazer = (p.walker.eye - tr.translation).with_y(0.);
                    tr.rotation =
                        Quat::from_rotation_y(gazer.x.atan2(gazer.z) + 0.55 * (time * 0.85).sin());
                }
                *vis = if show && pos.is_some() {
                    Visibility::Inherited
                } else {
                    Visibility::Hidden
                };
            }
        }
    }
}

fn pollinators(s: &mut Painter, root: Entity) {
    use land::plots::{CENTER, LOTS, center};
    for (i, plot) in LOTS.iter().enumerate() {
        let bee = matches!(i, 2 | 3 | 8);
        let fly = matches!(i, 4 | 5);
        let mut m = Model::default();
        let (long, wide) = if fly {
            (0.16, 0.026)
        } else if bee {
            (0.093, 0.057)
        } else {
            (0.121, 0.029)
        };
        m.solid
            .oval(Vec3::ZERO, Vec3::new(wide, wide, long), 6, 4, INK);
        m.glow.oval(
            Vec3::Z * long * 0.55,
            Vec3::new(wide, wide, long * 0.53),
            6,
            4,
            plot.flower,
        );
        if bee {
            m.solid
                .oval(-Vec3::Z * 0.03, Vec3::new(0.059, 0.059, 0.018), 7, 4, LIGHT);
        }
        for side in [-1., 1.] {
            let dx = Vec3::X * side;
            if bee || fly {
                m.solid.oval(
                    dx * 0.077 + Y * 0.042,
                    Vec3::new(0.094, 0.018, 0.037),
                    6,
                    3,
                    PALE,
                );
            } else {
                for j in [-1., 1.] {
                    let end = dx * (0.19 - 0.04 * j) + Y * 0.088 + Vec3::Z * j * 0.102;
                    m.solid.tri(
                        Vec3::ZERO,
                        end,
                        end * 0.75 - Vec3::Z * j * 0.121,
                        plot.flower,
                    );
                    m.glow.oval(end * 0.75, Vec3::splat(0.021), 4, 3, LIGHT);
                }
            }
        }
        let a = if i == CENTER {
            Vec3::new(-2.4, 0.83, 2.4)
        } else {
            center(i) + Vec3::new(2.6, 1.01, 1.1)
        };
        let id = s
            .cmd
            .spawn((
                ChildOf(root),
                Moving::Visitor(a, i as f32 * 2.4),
                Transform::from_translation(a),
                Visibility::default(),
            ))
            .id();
        s.model(id, m);
    }
}
