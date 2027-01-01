//! Nine adjacent clearings, each the size of the original ward. Local indices
//! never allocate card UUIDs or change the campaign's address or exit graph.
use super::*;

mod portals;
mod workshops;
pub use portals::{entered, portal};

pub const SIDE: f32 = 30.;
pub const CENTER: usize = 1;
pub const MIN: [f32; 2] = [-1.5 * SIDE, -0.5 * SIDE];

#[derive(Clone, Copy)]
pub struct Plot {
    pub name: &'static str,
    pub project: Option<Project>,
    pub ecology: &'static str,
    pub flower: Tint,
    foliage: Tint,
    roof: Tint,
}
pub const LOTS: [Plot; 9] = [
    Plot {
        name: "Prism grove",
        project: Some(Project::Glassworks),
        ecology: "Glassbells catch the western light. Mirror moths drift where Nella can grind her lenses.",
        flower: [146, 231, 247],
        foliage: [55, 145, 145],
        roof: TILE,
    },
    Plot {
        name: "Lantern Ward",
        project: Some(Project::Home),
        ecology: "Pale moths follow the pond lights. There’s room by the hearth for travellers and room for a bed upstairs.",
        flower: [250, 226, 154],
        foliage: [142, 184, 113],
        roof: [178, 66, 64],
    },
    Plot {
        name: "Copper field",
        project: Some(Project::Stall),
        ecology: "Under the sunhats, copper bees tap out a tune. A hammer answers from Lantern Wood.",
        flower: [255, 172, 62],
        foliage: [156, 166, 78],
        roof: [85, 143, 120],
    },
    Plot {
        name: "Clover lea",
        project: Some(Project::Apiary),
        ecology: "Cotton bees sleep in the clover. A hollow log sits in a patch of afternoon sun.",
        flower: [255, 158, 187],
        foliage: [76, 164, 122],
        roof: [183, 98, 57],
    },
    Plot {
        name: "Lumen hollow",
        project: Some(Project::Keeper),
        ecology: "Lantern flies gather above luminous reeds. A quiet place for the keeper to pair captured creatures.",
        flower: [204, 149, 255],
        foliage: [109, 117, 160],
        roof: [137, 71, 106],
    },
    Plot {
        name: "Rush beds",
        project: Some(Project::Weavery),
        ecology: "Green damselflies skim the silver rushes. The stems sing like harp strings when the wind picks up.",
        flower: [137, 236, 167],
        foliage: [63, 146, 120],
        roof: [32, 120, 117],
    },
    Plot {
        name: "Plum hill",
        project: Some(Project::Orchard),
        ecology: "Rose moths stir the plum blossom. The last orchard wall still catches the sun.",
        flower: [255, 119, 148],
        foliage: [153, 95, 132],
        roof: [171, 72, 98],
    },
    Plot {
        name: "Cloud pasture",
        project: Some(Project::Stable),
        ecology: "White skippers vanish in the seed heads. A line of hoofprints runs right up into the clouds.",
        flower: [245, 236, 216],
        foliage: [150, 186, 147],
        roof: [93, 111, 171],
    },
    Plot {
        name: "Bell garden",
        project: Some(Project::Herbary),
        ecology: "Blue bees visit the bellflowers before dawn. The little blue petals close at the first touch of light.",
        flower: [132, 162, 252],
        foliage: [97, 135, 148],
        roof: [98, 84, 140],
    },
];
pub fn index(p: Vec3) -> usize {
    let axis = |n: f32| n.floor().clamp(0., 2.) as usize;
    axis((p.x - MIN[0]) / SIDE) + 3 * axis((p.z - MIN[1]) / SIDE)
}
pub fn center(i: usize) -> Vec3 {
    Vec3::new((i % 3) as f32 - 1., 0., (i / 3) as f32) * SIDE
}
pub fn site(i: usize) -> Vec3 {
    if i == CENTER {
        HOUSE
    } else {
        center(i) - Vec3::Z * 1.65
    }
}
pub fn landing(i: usize) -> Vec3 {
    portal(i)
}
pub fn project(i: usize) -> Project {
    LOTS[i].project.expect("Every clearing has a plan")
}
pub fn lot_for(project: Project) -> usize {
    // The bedroom occupies an upper floor of the original house.
    LOTS.iter()
        .position(|p| p.project == Some(project))
        .unwrap_or(CENTER)
}
pub fn trees() -> impl Iterator<Item = (usize, Vec3, f32)> {
    (0..LOTS.len()).filter(|&i| i != CENTER).flat_map(|i| {
        [
            (-9., -10., 8.1),
            (7., -9., 7.),
            (-7.5, 8.8, 6.1),
            (10., 10.3, 9.),
            (5.6, -6.4, 4.),
        ]
        .into_iter()
        .map(move |(x, z, h)| (i, center(i) + Vec3::new(x, 0., z), h))
    })
}
// A soft wash between neighbouring palettes. Paths meet along x=0, ±30
// and z=5,35,65 and stay clear of every roof and the reflection.
fn grade(x: f32, z: f32) -> Tint {
    let a = (x / SIDE + 1.).clamp(0., 2.);
    let b = (z / SIDE).clamp(0., 2.);
    let ix = a as usize;
    let iz = b as usize;
    let row = |j: usize| {
        mix(
            LOTS[3 * j + ix].foliage,
            LOTS[3 * j + (ix + 1).min(2)].foliage,
            a.fract(),
        )
    };
    mix(row(iz), row((iz + 1).min(2)), b.fract())
}
pub(super) fn trail(x: f32, z: f32) -> f32 {
    let along = |a: f32| (a - (a / SIDE).round() * SIDE).abs();
    let across = if x.abs() < SIDE + 1. {
        along(z - 5.)
    } else {
        10.
    };
    let south = if (4.9..=65.).contains(&z) {
        // Bend by each clearing instead of drawing a path through a wall.
        let bend = ((z + 3.) * PI / SIDE).cos().abs().powi(8);
        along(x - 4.6 * bend)
    } else {
        10.
    };
    across.min(south)
}
pub(super) fn soil(x: f32, z: f32, base: Tint) -> Tint {
    let land = mix(base, grade(x, z), 0.42);
    mix(
        land,
        [215, 184, 128],
        (1.5 - trail(x, z)).clamp(0., 1.) * 0.73,
    )
}
pub(super) fn landscape(m: &mut Model, g: &Game) {
    let mut dice = Dice(418889);
    for (i, at, h) in trees() {
        let p = LOTS[i];
        canopy(
            m,
            at,
            h,
            mix(p.foliage, INK, 0.36),
            mix(p.flower, p.foliage, 0.27),
            &mut dice,
            2.25,
        );
    }
    for (i, plot) in LOTS.iter().enumerate() {
        portals::draw(m, i, plot.flower);
        if i == CENTER {
            continue;
        }
        let c = center(i);
        let p = site(i);
        if plot.project.is_some_and(|b| g.built(b)) {
            house(m, p, 1., plot.roof, false);
            lamp(m, p + Vec3::new(2.3, 0., 2.05), 1.2);
            match plot.project {
                Some(Project::Glassworks) => {
                    m.solid
                        .ring(p + Vec3::new(-1.27, 1.48, 1.78), 0.95, 0.15, GOLD, true);
                    m.glow.ring(
                        p + Vec3::new(-1.27, 1.48, 1.79),
                        0.72,
                        0.038,
                        plot.flower,
                        true,
                    );
                }
                Some(Project::Stall) => {
                    for k in -2..=2 {
                        m.solid.block(
                            p + Vec3::new(k as f32 * 0.68, 2.12, 1.91),
                            Vec3::new(0.68, 0.18, 1.06),
                            if k % 2 == 0 { PALE } else { plot.flower },
                        );
                    }
                }
                Some(workshop) if workshop.build_seconds() > 0 => {
                    portals::trade_sign(m, p, workshop, plot.flower);
                    workshops::at_window(m, p, workshop, plot.flower);
                }
                _ => {
                    workshops::at_window(m, p, Project::Keeper, plot.flower);
                    for side in [-1., 1.] {
                        m.solid.ring(
                            p + Vec3::new(1.25 * side, 1.28, 1.68),
                            0.39,
                            0.078,
                            plot.flower,
                            true,
                        );
                    }
                }
            }
        } else if g.construction.is_some_and(|(b, _)| plot.project == Some(b)) {
            workshops::frame(m, p, plot.flower);
        } else {
            // The glowing lintel frames the site behind the ground ring.
            for side in [-1., 1.] {
                let post = p + Vec3::new(side * 2.24, 0., 1.64);
                let other = post - Vec3::Z * 3.4;
                for a in [post, other] {
                    m.solid.cone(a, 0.095, 0.06, 1.13, 6, WOOD);
                    m.glow
                        .oval(a + Y * 1.16, Vec3::splat(0.076), 6, 3, plot.flower);
                }
                m.solid
                    .along(post + Y * 0.54, other + Y * 0.54, 0.043, PALE);
                m.solid.along(
                    other + Y * 0.54,
                    other + Y * 0.54 - Vec3::X * side * 2.24,
                    0.043,
                    PALE,
                );
                let mast = p + Vec3::X * 1.22 * side;
                m.solid.cone(mast, 0.14, 0.12, 2.5, 6, WOOD);
                m.solid.along(mast + Y * 2.43, p + Y * 3.27, 0.13, WOOD);
                m.glow.along(
                    mast + Y * 2.48 + Vec3::Z * 0.12,
                    p + Y * 3.32 + Vec3::Z * 0.12,
                    0.035,
                    plot.flower,
                );
            }
            let seed = p + Y * 1.56;
            m.solid.ring(seed, 0.62, 0.067, WOOD, true);
            m.glow.ring(seed, 0.54, 0.032, plot.flower, true);
            m.glow.cone(seed - Y * 0.33, 0., 0.17, 0.33, 4, plot.flower);
            m.glow.cone(seed, 0.17, 0., 0.33, 4, plot.flower);
        }
        // Loose petals and blades, then clusters of characteristic plants.
        for _ in 0..2900 {
            let base = c + dice.at(14.98);
            if trail(base.x, base.z) < 0.9
                || (base - p).xz().length() < 2.7
                || (base - portal(i)).xz().length() < 1.25
            {
                continue;
            }
            let tip = base + Vec3::new(0.05, dice.between(0.11, 0.39), 0.01);
            let tint = mix(plot.foliage, plot.flower, dice.f() * 0.49);
            m.solid.gradient(
                base - Vec3::X * 0.04,
                base + Vec3::X * 0.04,
                tip,
                [plot.foliage, plot.foliage, tint],
            );
        }
        for k in 0..94 {
            let base = if k < 44 {
                c + Vec3::new(if k % 2 == 0 { 3.25 } else { -3.25 }, 0., 1.) + dice.at(1.26)
            } else {
                c + dice.at(14.2)
            };
            if trail(base.x, base.z) < 0.98
                || (base - p).xz().length() < 2.24
                || (base - portal(i)).xz().length() < 1.25
            {
                continue;
            }
            let ht = dice.between(0.26, 0.73);
            let root = base + Y * ht;
            m.solid.along(base, root, 0.021, plot.foliage);
            match i {
                0 | 8 => {
                    m.solid.cone(root, 0.05, 0.132, 0.21, 6, plot.flower);
                    m.glow.cone(root + Y * 0.20, 0.081, 0.065, 0.044, 6, LIGHT);
                }
                4 | 5 => {
                    for j in 0..3 {
                        let point = base
                            + Vec3::new(
                                0.09 * (j as f32 - 1.),
                                ht * 1.56 + 0.22 * (j % 2) as f32,
                                0.,
                            );
                        m.solid.along(base, point, 0.031, plot.foliage);
                        m.glow
                            .oval(point, Vec3::new(0.049, 0.16, 0.049), 5, 3, plot.flower);
                    }
                }
                2 | 6 => {
                    for angle in 0..5 {
                        let r = angle as f32 * TAU / 5.;
                        let petal = root + Vec3::new(r.cos(), r.sin(), 0.) * 0.104;
                        m.solid.oval(petal, Vec3::splat(0.084), 5, 3, plot.flower);
                    }
                    m.glow
                        .oval(root + Vec3::Z * 0.046, Vec3::splat(0.083), 5, 3, LIGHT);
                }
                _ => {
                    m.solid
                        .oval(root, Vec3::new(0.12, 0.097, 0.12), 6, 3, plot.flower);
                    m.glow
                        .oval(root + Y * 0.065, Vec3::splat(0.045), 4, 2, PALE);
                }
            }
        }
        for side in [-1., 1.] {
            lamp(m, c + Vec3::new(1.94 * side, 0., 3.21), 0.77);
        }
    }
}
