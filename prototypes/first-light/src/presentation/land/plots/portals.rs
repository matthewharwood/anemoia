//! A path leads to the front of each plot. The visible rim, on-foot trigger
//! and guided destination all share one centre, including the old house.
use super::*;

const RADIUS: f32 = 1.05;

pub fn portal(i: usize) -> Vec3 {
    if i == CENTER {
        // West bank, clear of the arrival, the shoreline trigger and the door.
        Vec3::new(-5.5, 0., 4.5)
    } else {
        center(i) + Vec3::Z * 3.5
    }
}

pub fn entered(from: [f32; 2], to: [f32; 2]) -> Option<usize> {
    let i = index(Vec3::new(to[0], 0., to[1]));
    let at = portal(i).xz();
    let within = |p| at.distance_squared(Vec2::from_array(p)) <= RADIUS * RADIUS;
    (!within(from) && within(to)).then_some(i)
}

/// Compass petals in brass, with the local flower colour inlaid between
/// them. Keep the centre clear so the path carries through the ring.
pub(super) fn draw(m: &mut Model, i: usize, colour: Tint) {
    let p = portal(i) + Y * 0.033;
    let rim = |step: usize| {
        let angle = TAU * step as f32 / 48.;
        Vec3::new(angle.cos(), 0., angle.sin())
    };
    for j in 0..48 {
        let a = rim(j);
        let b = rim(j + 1);
        let band = |batch: &mut Batch, r: f32, width: f32, tone| {
            batch.quad(
                p + a * r,
                p + b * r,
                p + b * (r + width),
                p + a * (r + width),
                tone,
            );
        };
        band(&mut m.solid, RADIUS + 0.048, 0.069, INK);
        band(&mut m.glow, RADIUS, 0.048, LIGHT);
        band(&mut m.glow, RADIUS - 0.074, 0.074, colour);
        band(&mut m.solid, RADIUS - 0.106, 0.032, INK);
        if j % 6 != 0 {
            band(&mut m.glow, 0.79, 0.029, LIGHT);
        } else {
            let left = a.cross(Y);
            let end = p + a * if j % 12 == 0 { 0.2 } else { 0.52 };
            m.glow.quad(
                p + a * 0.94,
                p + a * 0.71 - left * 0.083,
                end,
                p + a * 0.71 + left * 0.083,
                colour,
            );
            m.glow.tri(
                p + a * 0.94 + Y * 0.003,
                p + a * 0.71 - left * 0.083 + Y * 0.003,
                end + Y * 0.003,
                LIGHT,
            );
            let spark = p + a * RADIUS + Y * (0.09 + 0.18 * (j as f32 * 0.78).sin().abs());
            m.glow.cone(spark, 0.047, 0., 0.11, 4, LIGHT);
            m.glow.cone(spark - Y * 0.11, 0., 0.047, 0.11, 4, colour);
        }
    }
}

/// Each trade has a different silhouette over the door, built in the same
/// batched materials as the original glassworks. Keep the approach clear.
pub(super) fn trade_sign(m: &mut Model, at: Vec3, trade: Project, colour: Tint) {
    let x = Vec3::X;
    let z = Vec3::Z;
    let p = at + z * 1.88 + Y * 3.22;
    m.solid.oval(p, Vec3::new(0.58, 0.58, 0.06), 16, 5, INK);
    m.solid.ring(p, 0.58, 0.052, GOLD, true);
    let p = p + z * 0.085;
    match trade {
        Project::Apiary => {
            for (dx, dy) in [(-0.18, -0.13), (0.18, -0.13), (0., 0.18)] {
                let hive = p + x * dx + Y * dy;
                for j in 0..6 {
                    let edge = |j| {
                        let a = PI * j as f32 / 3.;
                        hive + x * a.sin() * 0.185 + Y * a.cos() * 0.185
                    };
                    m.glow.along(edge(j), edge(j + 1), 0.032, LIGHT);
                }
            }
        }
        Project::Weavery => {
            for j in -2..=2 {
                let mid = p + x * j as f32 * 0.119;
                m.solid.along(mid - Y * 0.34, mid + Y * 0.34, 0.041, GOLD);
            }
            for j in -1..=1 {
                let mid = p + Y * j as f32 * 0.16 + z * 0.04;
                m.glow.along(mid - x * 0.36, mid + x * 0.36, 0.067, colour);
            }
        }
        Project::Orchard => {
            m.glow
                .oval(p - Y * 0.09, Vec3::new(0.245, 0.27, 0.12), 9, 4, colour);
            m.solid
                .along(p + Y * 0.09, p + Y * 0.34 - x * 0.05, 0.046, GOLD);
            m.glow.oval(
                p + Y * 0.285 + x * 0.12,
                Vec3::new(0.155, 0.077, 0.05),
                7,
                3,
                MINT,
            );
        }
        Project::Stable => {
            for j in 0..12 {
                let edge = |k| {
                    let a = PI * k as f32 / 12.;
                    p + x * a.cos() * 0.29 - Y * a.sin() * 0.29
                };
                m.glow.along(edge(j), edge(j + 1), 0.094, LIGHT);
            }
            for s in [-1., 1.] {
                let at = p + x * s * 0.29;
                m.glow.along(at, at + Y * 0.29, 0.094, LIGHT);
                m.solid
                    .block(at + Y * 0.31, Vec3::new(0.195, 0.08, 0.1), GOLD);
            }
        }
        Project::Herbary => {
            for j in 0..6 {
                let a = PI * j as f32 / 3.;
                let tip = p + (x * a.sin() + Y * a.cos()) * 0.39;
                m.glow.along(p, tip, 0.062, colour);
                m.glow.oval(tip, Vec3::splat(0.069), 6, 3, MINT);
            }
            m.glow.oval(p + z * 0.05, Vec3::splat(0.111), 8, 3, LIGHT);
        }
        _ => unreachable!("specialist workshops only"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_portal_matches_its_landing_and_rearms_only_after_leaving() {
        for (i, lot) in LOTS.iter().enumerate() {
            let p = portal(i);
            let out = (p + Vec3::Z * (RADIUS + 0.15)).xz().to_array();
            let centre = p.xz().to_array();
            assert_eq!(index(p), i);
            assert_eq!(landing(i), p);
            assert_eq!(entered(out, centre), Some(i));
            assert_eq!(entered(centre, centre), None);
            assert_eq!(entered(centre, out), None);
            assert_eq!(lot_for(project(i)), i);
            let mut model = Model::default();
            draw(&mut model, i, lot.flower);
            assert!(!model.solid.empty() && !model.glow.empty());
        }
        assert_eq!(lot_for(Project::Bedroom), CENTER);
    }
}
