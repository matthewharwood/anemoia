//! Decorative elevation for the forest and its archives. Windows convey
//! scale while the label and diorama track the exact journey, even on
//! the return sweep of the finite address lattice.
use super::*;
use egui::{Pos2, Rect, Shape, pos2, vec2};

fn face(u: &Pad, v: &[Pos2], c: Ink) {
    u.painter.add(Shape::convex_polygon(
        v.iter().map(|p| u.p(p.x, p.y)).collect(),
        c,
        egui::Stroke::NONE,
    ));
}

/// Full-height, tapering octagonal stair with a layer of wind-blown cloud.
/// No fixed number of storeys in this illustration limits the expedition.
pub fn elevation(u: &Pad, s: &Play, r: Rect, name: &str, floor: u32, depth: u32) {
    let scale = (r.width() / 228.).min(r.height() / 552.);
    let anchor = pos2(r.left() + r.width() * 0.35, r.bottom());
    let body = Ink::from_rgb(44, 64, 81);
    let rim = Ink::from_rgb(131, 141, 150);
    let tile = Ink::from_rgb(39, 110, 115);
    let copper = Ink::from_rgb(223, 156, 101);
    let dawn = Ink::from_rgb(239, 177, 125);
    let height = r.height() / scale;
    let at = |a: f32, h: f32| anchor + vec2(a, -h) * scale;
    let draw = |pts: &[(f32, f32)], tone| {
        face(
            u,
            &pts.iter().map(|&(x, h)| at(x, h)).collect::<Vec<_>>(),
            tone,
        )
    };
    let stroke = |x, y, a, b, c, w| {
        let p = at(x, y);
        let q = at(a, b);
        u.line(p.x, p.y, q.x, q.y, c, w * scale)
    };
    u.across(r, alpha(Ink::from_rgb(57, 86, 108), 205), CLEAR);
    let moon = at(18., height * 0.77);
    for (rad, opacity) in [(119., 12), (99., 22), (82., 32), (68., 218)] {
        u.dot(moon.x, moon.y, rad * scale, alpha(dawn, opacity));
    }
    let clouds = |offset: usize| {
        for j in 0..7 {
            let y = height * (0.09 + (j as f32 * 0.132)) + offset as f32 * 20.;
            let sway = (s.real_time * (0.07 + 0.004 * j as f32) + j as f32 * 4.7).sin() * 18.;
            let d = if (j + offset).is_multiple_of(2) {
                -67.
            } else {
                93.
            };
            for i in 0..6 {
                let w = 41. + (i * 21 % 27) as f32;
                let p = at(
                    d + sway + i as f32 * 6. - 20.,
                    y + ((i * 4 + j * 3) % 13) as f32,
                );
                let b = rect(
                    p.x - w * scale,
                    p.y,
                    w * scale * 2.,
                    (3. + (i * 7 % 5) as f32) * scale,
                );
                let col = alpha(
                    if j % 3 == 0 { GOLD } else { PALE },
                    if offset == 0 { 29 } else { 18 },
                );
                u.across(b, CLEAR, col);
                u.across(
                    rect(b.right(), b.top(), b.width() * 0.27, b.height()),
                    col,
                    CLEAR,
                );
            }
        }
    };
    clouds(0);
    let tower = |x: f32, h: f32, w: f32, base: f32, front: bool| {
        let facing = if front {
            body
        } else {
            Ink::from_rgb(25, 40, 61)
        };
        let wall = if front {
            Ink::from_rgb(22, 33, 50)
        } else {
            NAVY
        };
        let cap = |y: f32, v: f32| {
            draw(
                &[(x - v - 7., y + 4.), (x, y + v * 0.87 + 21.), (x, y - 8.)],
                tile,
            );
            draw(
                &[(x, y + v * 0.87 + 21.), (x + v + 7., y + 4.), (x, y - 8.)],
                Ink::from_rgb(26, 55, 73),
            );
            stroke(x - v - 7., y + 4., x, y - 8., rim, 1.1);
            stroke(x, y - 8., x + v + 7., y + 4., copper, 1.1);
            stroke(x, y + v * 0.87 + 18., x, y + v * 0.87 + 33., GOLD, 1.3);
            let p = at(x, y + v * 0.87 + 35.);
            u.gem(p.x, p.y, 3.1 * scale, GOLD);
        };
        let stories = (((h - base) / 29.) as i32).max(1);
        let rise = (h - base) / stories as f32;
        for i in 0..stories {
            let y = base + rise * i as f32;
            let f = i as f32 / stories as f32;
            let v = w * (1. - f * 0.43);
            let lip = if i % 4 == 0 { 9. } else { 3. };
            draw(
                &[
                    (x - v, y),
                    (x - v + 0.7, y + rise + 2.),
                    (x, y + rise - 3.),
                    (x, y - 5.),
                ],
                facing,
            );
            draw(
                &[
                    (x, y - 5.),
                    (x, y + rise - 3.),
                    (x + v, y + rise + 2.),
                    (x + v, y),
                ],
                wall,
            );
            for side in [-1., 1.] {
                for j in 1..=3 {
                    let dx = (j as f32 - 0.32) / 3.6;
                    let a = x + v * side * dx;
                    let z = y + 4. + 5. * dx;
                    let color = if (i * 7 + j * 3 + side as i32).rem_euclid(5) < 2 {
                        dawn
                    } else {
                        NIGHT
                    };
                    stroke(a, z, a, z + rise * 0.46, color, (v * 0.10).clamp(1.5, 4.));
                    stroke(
                        a + v * 0.11,
                        z - 3.,
                        a + v * 0.11,
                        z + rise * 0.64,
                        alpha(rim, 102),
                        0.9,
                    );
                }
                stroke(x, y - 5., x + side * (v + lip), y + 1., NIGHT, 3.8);
                stroke(
                    x,
                    y - 4.,
                    x + side * (v + lip),
                    y + 2.,
                    if i % 4 == 0 { copper } else { rim },
                    1.1,
                );
            }
            if i % 4 == 0 {
                for side in [-1., 1.] {
                    draw(
                        &[
                            (x + v * side, y - 11.),
                            (x + (v + lip) * side, y + 1.),
                            (x + v * side, y + 3.),
                        ],
                        tile,
                    );
                }
            }
        }
        cap(h, w * 0.62);
    };
    let gate = if floor > 0 { 119. } else { 0. };
    tower(-37., height * 0.69, 28., gate, false);
    tower(50., height * 0.56, 25., gate, false);
    tower(0., height * 0.91, 44., gate, true);
    tower(-31., height * 0.28, 20., gate * 0.87, true);
    tower(25., height * 0.37, 23., gate, true);
    clouds(1);
    // The first three marks cross open ground. On the switchbacks the
    // party climbs towards the doorway and only then takes the stairs.
    const TRAIL: [(f32, f32); 10] = [
        (101., 38.),
        (78., 40.),
        (51., 39.),
        (38., 47.),
        (57., 54.),
        (31., 64.),
        (9., 76.),
        (26., 88.),
        (8., 100.),
        (0., 119.),
    ];
    if floor > 0 {
        let shale = Ink::from_rgb(19, 43, 54);
        let turf = Ink::from_rgb(32, 91, 85);
        let leaf = Ink::from_rgb(76, 144, 120);
        draw(
            &[
                (-71., 79.),
                (-51., 119.),
                (-6., 135.),
                (63., 109.),
                (130., 46.),
                (108., 16.),
                (62., 5.),
                (-19., 12.),
                (-68., 47.),
            ],
            shale,
        );
        for (x, h, tint) in [
            (-66., 54., 1),
            (-46., 48., 0),
            (-19., 29., 1),
            (6., 31., 0),
            (39., 22., 1),
            (73., 29., 0),
            (111., 36., 1),
        ] {
            draw(
                &[(x - 13., h + 12.), (x + 14., h + 8.), (x - 2., h - 20.)],
                if tint == 0 { body } else { shale },
            );
        }
        draw(
            &[
                (-70., 81.),
                (-54., 116.),
                (-12., 133.),
                (53., 112.),
                (70., 90.),
                (33., 65.),
                (-17., 62.),
            ],
            turf,
        );
        draw(
            &[
                (-61., 67.),
                (6., 122.),
                (56., 115.),
                (93., 81.),
                (128., 44.),
                (101., 22.),
                (48., 20.),
                (-13., 32.),
            ],
            Ink::from_rgb(27, 70, 73),
        );
        draw(
            &[
                (-15., 48.),
                (15., 70.),
                (73., 65.),
                (129., 45.),
                (91., 24.),
                (49., 25.),
            ],
            turf,
        );
        draw(
            &[(33., 33.), (45., 49.), (68., 56.), (115., 46.), (92., 31.)],
            alpha(leaf, 91),
        );
        // Door with a sharp amber lintel and a retaining wall at the crest.
        draw(
            &[
                (-13., 110.),
                (-13., 138.),
                (0., 149.),
                (13., 138.),
                (13., 110.),
            ],
            NIGHT,
        );
        for d in [-1., 1.] {
            stroke(d * 12., 113., d * 12., 138., rim, 2.);
            stroke(d * 12., 138., 0., 149., copper, 2.);
            stroke(d * 5., 116., d * 5., 133., GOLD, 1.9);
        }
        for (i, (x, y)) in [
            (-53., 90.),
            (-46., 105.),
            (-31., 94.),
            (-18., 100.),
            (44., 104.),
            (56., 94.),
            (-42., 73.),
            (-27., 76.),
            (-14., 63.),
            (62., 78.),
            (73., 75.),
            (89., 63.),
            (-16., 47.),
            (0., 43.),
            (19., 37.),
            (22., 51.),
            (111., 44.),
            (123., 46.),
        ]
        .into_iter()
        .enumerate()
        {
            let size = 8. + (i * 7 % 13) as f32;
            stroke(x, y - 4., x, y + size * 0.8, shale, 1.8);
            for j in 0..3 {
                let a = size * (0.42 - j as f32 * 0.088);
                let b = y + j as f32 * size * 0.25;
                draw(
                    &[(x - a, b), (x, b + size * 0.64), (x + a, b)],
                    if j == 2 {
                        leaf
                    } else if j == 1 {
                        turf
                    } else {
                        shale
                    },
                );
            }
        }
        for (index, slice) in TRAIL.windows(2).enumerate() {
            let ((a, b), (d, e)) = (slice[0], slice[1]);
            stroke(a, b, d, e, NIGHT, 4.8);
            stroke(
                a,
                b,
                d,
                e,
                if index as u32 + 1 < floor {
                    GOLD
                } else {
                    alpha(PALE, 167)
                },
                1.6,
            );
            let dot = at(a, b);
            u.dot(dot.x, dot.y, 2.5 * scale, WHITE);
        }
    }
    let outside = floor > 0 && floor < Floor::TOWER_ENTRANCE;
    let rise = floor.saturating_sub(Floor::TOWER_ENTRANCE) as f32
        / (depth.max(20) - Floor::TOWER_ENTRANCE) as f32;
    let target = if outside {
        let (x, y) = TRAIL[floor as usize - 1];
        at(x, y)
    } else if floor > 0 {
        at(1., gate + rise * (height * 0.8 - gate))
    } else {
        at(1., height * 0.17)
    };
    // Sweep the beacon down once when opening the elevation. Leave the
    // floor number and itinerary stationary throughout.
    let age = (s.panel_age / 0.75).clamp(0., 1.);
    let p = if floor > 0 {
        at(0., height * 0.9).lerp(target, 1. - (1. - age).powi(3))
    } else {
        target
    };
    let x = r.left() + r.width() * 0.56;
    let y = (target.y - if outside { 85. * scale } else { 49. * scale })
        .clamp(r.top() + 50., r.bottom() - 51.);
    let w = (r.right() - x + 14.).max(97.);
    u.dot(p.x, p.y, 13., alpha(GOLD, 50));
    u.gem(p.x, p.y, 7., NIGHT);
    u.gem(p.x, p.y, 5., GOLD);
    u.line(p.x, p.y, x, y, GOLD, 1.7);
    u.across(
        rect(x - 1., y - 31., w, 66.),
        alpha(NIGHT, 238),
        alpha(NIGHT, 132),
    );
    u.line(x, y, x + w - 6., y, GOLD, 1.5);
    u.gem(x + w - 6., y, 3., GOLD);
    u.label(
        x + 4.,
        y - 14.,
        w - 9.,
        if floor > 0 {
            Floor::terrain(floor)
        } else {
            name
        },
        GOLD,
    );
    let text = if floor > 0 {
        format!("Level {floor}")
    } else {
        "Tower door".into()
    };
    u.text(x + 4., y + 17., w - 7., &text, BODY, 21., WHITE, LEFT);
}
