//! Original pen-and-wash cartography. Rasterise the two sheets once per egui
//! context. Names, bearings, buildings, discovered routes and pins stay live.
use super::*;
use egui::{ColorImage, TextureHandle};
use std::f32::consts::TAU;

const W: usize = 1200;
const H: usize = 800;
type Dye = [u8; 3];
const SEPIA: Dye = [96, 62, 43];
const GREEN: Dye = [82, 106, 79];
const IVORY: Dye = [255, 232, 170];

pub(super) fn texture(u: &Pad, local: bool) -> TextureHandle {
    survey(u, local).0
}

pub(super) fn miniature(u: &Pad, local: bool) -> TextureHandle {
    survey(u, local).1
}

fn survey(u: &Pad, local: bool) -> (TextureHandle, TextureHandle) {
    let id = egui::Id::new(("city chart", local));
    if let Some(tex) = u
        .ctx
        .data(|data| data.get_temp::<(TextureHandle, TextureHandle)>(id))
    {
        return tex;
    }
    let image = Sheet::draw(local);
    // Average the fine pen strokes before drawing the pocket-sized sheet.
    // Direct bilinear sampling at 1/8 scale would miss most roof and tree ink.
    const D: usize = 200;
    let mut small = Vec::with_capacity(D * D);
    let (dx, dy) = (W / D, H / D);
    for y in 0..D {
        for x in 0..D {
            let mut ink = [0usize; 3];
            for row in y * dy..(y + 1) * dy {
                let start = row * W + x * dx;
                for pixel in &image.pixels[start..start + dx] {
                    for (k, c) in ink.iter_mut().zip(pixel.to_array()) {
                        *k += usize::from(c);
                    }
                }
            }
            let [a, b, c] = ink.map(|k| (k / (dx * dy)) as u8);
            small.push(Ink::from_rgb(a, b, c));
        }
    }
    let tex = u.ctx.load_texture(
        if local {
            "The nine clearings"
        } else {
            "The lantern roads"
        },
        image,
        egui::TextureOptions::LINEAR,
    );
    let pocket = u.ctx.load_texture(
        "Travelling compass",
        ColorImage::new([D, D], small),
        egui::TextureOptions::LINEAR,
    );
    let views = (tex, pocket);
    u.ctx.data_mut(|data| data.insert_temp(id, views.clone()));
    views
}

fn mix(a: Dye, b: Dye, t: f32) -> Dye {
    let t = t.clamp(0., 1.);
    std::array::from_fn(|k| (a[k] as f32 + (b[k] as f32 - a[k] as f32) * t) as u8)
}

struct Sheet {
    pixels: Vec<Ink>,
    seed: u32,
}

impl Sheet {
    fn draw(local: bool) -> ColorImage {
        let mut sheet = Sheet {
            pixels: vec![Ink::BLACK; W * H],
            seed: if local { 716 } else { 238 },
        };
        sheet.wash(local);
        sheet.ranges(local);
        sheet.woods(local);
        if local {
            // Match the Ward paths, which bend to the east of each house.
            for i in 0..3 {
                let x = (i as f32 - 1.) * plots::SIDE;
                let z = i as f32 * plots::SIDE + 5.;
                let points: Vec<_> = (0..99)
                    .map(|n| {
                        let z = 5. + n as f32 * 60. / 98.;
                        let dx = ((z + 3.) * std::f32::consts::PI / plots::SIDE)
                            .cos()
                            .powi(8)
                            * 4.6;
                        local_xy(Vec3::new(x + dx, 0., z))
                    })
                    .collect();
                sheet.track(&points);
                let points: Vec<_> = (-30..=30)
                    .map(|n| {
                        let wiggle = (n as f32 * 0.2).sin() * 0.35;
                        local_xy(Vec3::new(n as f32, 0., z + wiggle))
                    })
                    .collect();
                sheet.track(&points);
            }
            let (x, y) = local_xy(Vec3::new(0., 0., 0.6));
            sheet.pond(x, y, 19., 10.);
            for (i, tree, _) in plots::trees() {
                let (x, y) = local_xy(tree);
                for dx in [-6., 0., 5.] {
                    let ht = 11. + sheet.roll() * 8.;
                    sheet.tree(x + dx, y + dx.abs(), ht, i == 6);
                }
            }
        } else {
            sheet.pond(341., 177., 17., 8.);
            for (x, y, n) in [
                (275., 240., 13),
                (467., 254., 10),
                (113., 286., 8),
                (302., 346., 14),
            ] {
                let mut houses = Vec::new();
                for j in 0..n {
                    let dx = (sheet.roll() - 0.5) * 94.;
                    let dy = (sheet.roll() - 0.5) * 28.;
                    let h = 8. + sheet.roll() * 10.;
                    houses.push((x + dx, y + dy, h, j % 4 == 0));
                }
                houses.sort_by(|a, b| a.1.total_cmp(&b.1));
                for (x, y, height, turret) in houses {
                    sheet.roof(x, y, height, turret);
                }
            }
            for (x, y) in [
                (159., 192.),
                (413., 189.),
                (395., 310.),
                (232., 311.),
                (423., 245.),
            ] {
                sheet.roadside(x, y);
            }
        }
        // Woven fibres and speckled, darkened paper edges pass over the ink.
        for k in 0..W * H {
            let x = k % W;
            let y = k / W;
            let edge = x.min(W - 1 - x).min(y.min(H - 1 - y)) as f32;
            let grain = (sheet.roll() - 0.5) * 17. - (31. - edge).max(0.) * 1.78;
            let [r, g, b, _] = sheet.pixels[k].to_array();
            let channel = |v| (f32::from(v) + grain).clamp(0., 255.) as u8;
            sheet.pixels[k] = Ink::from_rgb(channel(r), channel(g), channel(b));
        }
        ColorImage::new([W, H], sheet.pixels)
    }

    fn roll(&mut self) -> f32 {
        self.seed = self.seed.wrapping_mul(1664525).wrapping_add(1013904223);
        (self.seed >> 8) as f32 / 16777216.
    }

    fn wash(&mut self, local: bool) {
        // Sum several wave lengths rather than stretching a repeating tile.
        // Two dry channels divide the city, three wetter fields mark the ward.
        for j in 0..H {
            let y = j as f32 * 0.5;
            for i in 0..W {
                let x = i as f32 * 0.5;
                let w = (x * 0.041 + y * 0.072).sin()
                    + (x * 0.073 - y * 0.026).sin()
                    + (x * 0.024 + (y * 0.071).cos()).sin() * 0.9;
                let v = (x * 0.19 + y * 0.28).sin() + (x * 0.17 - y * 0.112).cos();
                let grain = (self.roll() - 0.5) * 2.4;
                let hill = ((x - 307.) / 315.).powi(2) + ((y - 193.) / 211.).powi(2);
                let shore = (hill - if local { 1.20 } else { 1.025 }) * 100. + w * 3.8 + v + grain;
                let river = (x - 370. - 43. * (y * 0.024).sin() - 6. * w).abs();
                let water = if local {
                    shore
                } else {
                    shore.max((3. + (y - 250.).max(0.) * 0.11 - river + grain * 0.48).min(y - 174.))
                };
                let tone = if water > 0. {
                    let deep = (water / 19.).clamp(0., 1.);
                    let ripple = (y * 1.45 + x * 0.052 + w + grain * 0.33).sin();
                    let blue = mix([126, 178, 169], [73, 134, 144], deep + w * 0.07);
                    if water < 1.36 {
                        [74, 98, 88]
                    } else if (water - 3.4).abs() < 0.6 || (water - 7.7).abs() < 0.45 {
                        [192, 212, 173]
                    } else {
                        mix(blue, IVORY, 0.075 + ripple * 0.10)
                    }
                } else {
                    let wet = (0.26 - w * 0.095 + v * 0.043 + hill * 0.24).clamp(0., 1.);
                    let paper = mix([247, 221, 163], [192, 152, 96], 0.21 + 0.12 * w);
                    let mut tone = mix(paper, [136, 163, 108], wet);
                    if local && x < 230. && y > 262. {
                        tone = mix(
                            tone,
                            [199, 125, 105],
                            ((y - 262.) / 120.).min((230. - x) / 140.) * 0.76,
                        );
                    }
                    if water > -6. {
                        tone = mix(tone, IVORY, 0.31);
                    }
                    if water > -1. {
                        tone = [153, 115, 72];
                    }
                    tone
                };
                self.pixels[j * W + i] = Ink::from_rgb(tone[0], tone[1], tone[2]);
            }
        }
    }

    fn brush(&mut self, x: f32, y: f32, radius: f32, dye: Dye, opacity: f32) {
        let (px, py, r) = (x * 2., y * 2., radius * 2.);
        let i0 = (px - r - 1.).max(0.) as usize;
        let j0 = (py - r - 1.).max(0.) as usize;
        for j in j0..((py + r + 2.) as usize).min(H) {
            for i in i0..((px + r + 2.) as usize).min(W) {
                let d = (i as f32 - px).powi(2) + (j as f32 - py).powi(2);
                if d > (r + 0.45).powi(2) {
                    continue;
                }
                let k = j * W + i;
                let [a, b, c, _] = self.pixels[k].to_array();
                let [a, b, c] = mix([a, b, c], dye, opacity * (r + 0.45 - d.sqrt()).min(1.));
                self.pixels[k] = Ink::from_rgb(a, b, c);
            }
        }
    }

    fn stroke(&mut self, points: &[(f32, f32)], r: f32, dye: Dye, opacity: f32) {
        for pair in points.windows(2) {
            let (x, y) = pair[0];
            let (dx, dy) = (pair[1].0 - x, pair[1].1 - y);
            let n = (dx.hypot(dy) / r.max(0.55)).ceil().max(1.) as usize;
            for step in 0..=n {
                let t = step as f32 / n as f32;
                self.brush(x + dx * t, y + dy * t, r, dye, opacity);
            }
        }
    }

    fn track(&mut self, pts: &[(f32, f32)]) {
        self.stroke(pts, 2.5, SEPIA, 0.43);
        self.stroke(pts, 1.65, IVORY, 0.88);
    }

    // The silhouettes are concave here. Lay down translucent colour once
    // per scan line so overlapping layers keep the grain of the first wash.
    fn fill(&mut self, points: &[(f32, f32)], dye: Dye, opacity: f32) {
        let top = points.iter().map(|p| p.1).fold(400., f32::min);
        let base = points.iter().map(|p| p.1).fold(0., f32::max);
        let mut cross = Vec::new();
        for j in (top * 2.) as usize..((base * 2.).ceil() as usize).min(H) {
            let y = j as f32 * 0.5;
            cross.clear();
            let mut a = points[points.len() - 1];
            for &b in points {
                if (a.1 > y) != (b.1 > y) {
                    cross.push(a.0 + (b.0 - a.0) * (y - a.1) / (b.1 - a.1));
                }
                a = b;
            }
            cross.sort_by(f32::total_cmp);
            for &[left, right] in cross.as_chunks::<2>().0 {
                for x in (left * 2.) as usize..((right * 2.) as usize).min(W) {
                    let pixel = &mut self.pixels[j * W + x];
                    let [a, b, c, _] = pixel.to_array();
                    let [a, b, c] = mix([a, b, c], dye, opacity);
                    *pixel = Ink::from_rgb(a, b, c);
                }
            }
        }
    }

    fn ranges(&mut self, local: bool) {
        let peaks = if local {
            &[
                (30., 198., 46.),
                (52., 174., 31.),
                (48., 157., 98.),
                (66., 128., 52.),
                (266., 38., 53.),
                (317., 21., 36.),
                (553., 139., 63.),
                (564., 198., 39.),
                (554., 286., 54.),
                (370., 372., 43.),
            ][..]
        } else {
            &[
                (157., 127., 37.),
                (188., 118., 72.),
                (213., 132., 46.),
                (236., 111., 51.),
                (265., 85., 74.),
                (290., 110., 42.),
                (366., 98., 60.),
                (395., 107., 76.),
                (422., 114., 48.),
                (453., 106., 62.),
                (490., 149., 63.),
                (512., 152., 49.),
                (541., 187., 56.),
                (45., 206., 66.),
                (86., 206., 49.),
            ][..]
        };
        for &(x, y, h) in peaks {
            self.mountain(x, y, h);
        }
    }

    fn mountain(&mut self, x: f32, y: f32, h: f32) {
        let lean = self.roll() * 0.24 - 0.12;
        let w = h * (0.91 + self.roll() * 0.31);
        let p = |a: f32, b: f32| (x + (a - b * lean) * w, y + b * h);
        let peak = p(-0.07, -0.68);
        let crag = 0.13 + 0.09 * self.roll();
        let lip = p(crag, -0.29);
        let crest = [
            p(-0.69, 0.26),
            p(-0.49, 0.04),
            p(-0.35, -0.19),
            p(-0.31, -0.18),
            p(-0.185, -0.39),
            p(-0.13, -0.55),
            peak,
            p(0.04, -0.46),
            p(0.08, -0.43),
            lip,
            p(0.28, -0.21),
            p(0.46, 0.08),
            p(0.64, 0.22),
        ];
        let mut foothills = crest.to_vec();
        foothills.extend([
            p(0.42, 0.183),
            p(0.34, 0.218),
            p(0.22, 0.134),
            p(0.03, 0.083),
            p(-0.16, 0.101),
            p(-0.38, 0.198),
            p(-0.46, 0.185),
        ]);
        self.fill(&foothills, [227, 187, 134], 0.81);
        let mut lee = crest[6..].to_vec();
        lee.extend([
            p(0.42, 0.178),
            p(0.34, 0.197),
            p(0.16, 0.17),
            p(0.09, 0.04),
            p(0.05, -0.09),
            p(0.07, -0.16),
            p(-0.04, -0.29),
            p(-0.015, -0.36),
        ]);
        self.fill(&lee, [117, 100, 88], 0.78);
        // Broken lines describe the rock strata and fade into the foothills.
        for j in 0..18 {
            let t = j as f32 / 18.;
            let start = -0.40 + t * 0.48 + self.roll() * 0.1;
            let end = 0.08 + self.roll() * 0.14;
            let a = 0.015 + 0.42 * t;
            let b = 0.14 + t * 0.4;
            let middle = p((a + b) * 0.5 - self.roll() * 0.045, (start + end) * 0.5);
            self.stroke(&[p(a, start), middle, p(b, end)], 0.42, SEPIA, 0.63);
        }
        for _ in 0..14 {
            let t = self.roll() * 0.37;
            let a = -0.09 - t;
            let b = -0.3 + t + self.roll() * 0.10;
            self.stroke(&[p(a, b), p(a - 0.13, b + 0.15)], 0.32, SEPIA, 0.68);
        }
        let snow = [
            peak,
            p(0.04, -0.46),
            p(0.08, -0.43),
            p(0.125, -0.37),
            p(0.021, -0.41),
            p(0.034, -0.31),
            p(-0.095, -0.452),
            p(-0.154, -0.386),
            p(-0.15, -0.435),
            p(-0.21, -0.35),
            p(-0.13, -0.55),
        ];
        self.fill(&snow, [255, 239, 193], 0.95);
        self.stroke(&crest, 0.71, SEPIA, 0.90);
        self.stroke(
            &[
                peak,
                p(-0.015, -0.36),
                p(-0.04, -0.29),
                p(0.07, -0.16),
                p(0.08, -0.07),
            ],
            0.63,
            SEPIA,
            0.82,
        );
        self.stroke(
            &[
                p(-0.36, 0.11),
                p(-0.23, -0.02),
                p(-0.216, -0.01),
                p(-0.078, -0.22),
            ],
            0.61,
            SEPIA,
            0.73,
        );
    }

    fn woods(&mut self, local: bool) {
        let groves = if local {
            &[
                (119., 43.),
                (214., 69.),
                (439., 59.),
                (509., 92.),
                (79., 203.),
                (210., 228.),
                (394., 227.),
                (513., 156.),
                (110., 326.),
                (240., 366.),
                (446., 319.),
            ][..]
        } else {
            &[
                (102., 152.),
                (93., 192.),
                (183., 190.),
                (219., 251.),
                (155., 319.),
                (262., 293.),
                (331., 137.),
                (405., 206.),
                (496., 203.),
                (469., 303.),
                (514., 264.),
            ][..]
        };
        for &(x, y) in groves {
            for _ in 0..28 {
                let a = self.roll() * TAU;
                let r = self.roll().sqrt();
                self.brush(
                    x + a.cos() * r * 52.,
                    y + a.sin() * r * 26.,
                    9.,
                    GREEN,
                    0.081,
                );
            }
            let mut trees: Vec<_> = (0..36)
                .map(|_| {
                    let a = self.roll() * TAU;
                    let r = self.roll().sqrt();
                    (x + a.cos() * r * 48., y + a.sin() * r * 23.)
                })
                .collect();
            trees.sort_by(|a, b| a.1.total_cmp(&b.1));
            for (x, y) in trees {
                let h = 8. + self.roll() * 13.;
                self.tree(x, y, h, local && x < 235. && y > 255.);
            }
        }
    }
    fn tree(&mut self, x: f32, y: f32, h: f32, plum: bool) {
        let foliage = if plum {
            mix([165, 71, 76], [216, 121, 106], self.roll())
        } else {
            mix([49, 97, 86], [122, 128, 68], self.roll())
        };
        self.stroke(&[(x - 1.4, y), (x + h * 0.31, y + 0.9)], 0.62, SEPIA, 0.59);
        if plum || self.roll() > 0.67 {
            let crown = [
                (0.23, -0.40),
                (0.21, -0.62),
                (-0.16, -0.42),
                (-0.23, -0.62),
                (-0.02, -0.81),
            ];
            for (dx, dy) in crown {
                self.brush(x + h * dx, y + h * dy, h * 0.226 + 0.36, SEPIA, 0.92);
            }
            for (dx, dy) in crown {
                self.brush(x + h * dx, y + h * dy, h * 0.22, foliage, 0.97);
                let lit = mix(foliage, IVORY, if plum { 0.6 } else { 0.46 });
                self.brush(
                    x + h * (dx - 0.06),
                    y + h * (dy - 0.08),
                    h * 0.127,
                    lit,
                    0.92,
                );
            }
            self.stroke(
                &[(x, y), (x, y - h * 0.47), (x - h * 0.13, y - h * 0.63)],
                0.58,
                SEPIA,
                0.91,
            );
            self.stroke(
                &[(x, y - h * 0.35), (x + h * 0.16, y - h * 0.53)],
                0.49,
                SEPIA,
                0.86,
            );
            return;
        }
        self.stroke(&[(x, y), (x, y - h)], 0.65, SEPIA, 0.91);
        for j in 0..6 {
            let z = y - h * (0.9 - j as f32 * 0.116);
            let w = h * (0.08 + j as f32 * 0.029);
            self.stroke(
                &[(x - w, z + h * 0.157), (x, z), (x + w, z + h * 0.157)],
                h * 0.067,
                foliage,
                0.89,
            );
            self.stroke(&[(x - w, z + h * 0.126), (x, z)], 0.45, IVORY, 0.48);
        }
    }
    fn roof(&mut self, x: f32, y: f32, h: f32, tower: bool) {
        let r = h * 0.37;
        let top = y - h * if tower { 1.44 } else { 1.0 };
        self.fill(
            &[(x - r, top), (x + r, top), (x + r, y), (x - r, y)],
            [244, 216, 164],
            1.,
        );
        self.fill(
            &[
                (x + r * 0.31, top),
                (x + r, top),
                (x + r, y),
                (x + r * 0.31, y),
            ],
            [188, 137, 97],
            1.,
        );
        self.stroke(&[(x - r, top + 1.), (x + r, top + 1.)], 0.62, SEPIA, 0.81);
        self.stroke(
            &[(x - r, top), (x - r, y), (x + r, y), (x + r, top)],
            0.79,
            SEPIA,
            1.,
        );
        let apex = (x, top - (if tower { 0.74 } else { 0.47 }) * h);
        let eaves = [
            (x - r * 1.23, top),
            apex,
            (x + r * 1.23, top),
            (x - r * 1.23, top),
        ];
        let tile = if tower { [67, 122, 121] } else { [175, 74, 48] };
        self.fill(&eaves, tile, 1.);
        self.fill(&[apex, (x - r * 0.3, top), eaves[2]], SEPIA, 0.49);
        self.stroke(&eaves, 0.56, SEPIA, 1.);
        if tower {
            self.stroke(&[apex, (x, apex.1 - 5.)], 0.49, SEPIA, 1.);
            self.fill(
                &[(x, apex.1 - 5.), (x + 6., apex.1 - 4.), (x, apex.1 - 2.)],
                [168, 59, 43],
                1.,
            );
            self.stroke(&[(x, y - 0.86 * h), (x, y - 1.16 * h)], 0.84, SEPIA, 1.);
            self.stroke(
                &[(x - r, y - 0.6 * h), (x + r, y - 0.6 * h)],
                0.56,
                SEPIA,
                0.84,
            );
        } else {
            for dx in [-0.54, 0.52] {
                self.brush(x + r * dx, top + 0.36 * h, 0.94, SEPIA, 1.);
            }
        }
        self.stroke(&[(x, y), (x, y - 0.27 * h)], r * 0.25, SEPIA, 1.);
    }
    fn roadside(&mut self, x: f32, y: f32) {
        for dx in [-5., 0., 5.] {
            self.stroke(&[(x + dx, y), (x + dx + 2., y - 5.)], 0.4, GREEN, 0.8);
        }
    }
    fn pond(&mut self, x: f32, y: f32, w: f32, h: f32) {
        for (size, dye) in [
            (1., [71, 120, 110]),
            (0.88, [160, 195, 158]),
            (0.75, [79, 150, 154]),
        ] {
            let edge: Vec<_> = (0..70)
                .map(|i| {
                    let a = TAU * i as f32 / 70.;
                    let r = size * (1. + 0.13 * (a * 3.).cos() + 0.085 * (a * 5.).sin());
                    (x + a.cos() * r * w, y + a.sin() * r * h)
                })
                .collect();
            self.fill(&edge, dye, 1.);
        }
        for (dx, dy) in [(-6., -3.), (5., 0.), (-3., 3.)] {
            self.stroke(
                &[(x + dx - 4., y + dy), (x + dx + 2., y + dy)],
                0.53,
                IVORY,
                0.79,
            );
        }
    }
}
