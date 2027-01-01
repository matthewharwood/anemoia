//! An identifier in chapter.ron may point to a replacement PNG or one
//! of these small engravings. A designer can change the binding on reload.
use super::*;
use egui::{Shape, Stroke};
use std::f32::consts::TAU;
impl Pad<'_> {
    pub fn mark(&self, id: &str, x: f32, y: f32, n: f32, c: Ink) {
        // The dial's clock and blade disappear at seal size. Use its visor
        // and swept crest here, keeping the complete suit for larger plates.
        if let Some(img) = self.lib.images.get(id).filter(|_| id != "dial" || n > 36.) {
            let r = rect(x - n / 2., y - n / 2., n, n);
            self.painter.image(
                img.id(),
                self.area(r),
                rect(0., 0., 1., 1.),
                if c == GOLD { Ink::WHITE } else { c },
            );
            return;
        }
        let k = n / 24.;
        let pt = |a: f32, b: f32| self.p(x + a * k, y + b * k);
        let line = |a, b, d, e, w: f32| {
            self.painter
                .line_segment([pt(a, b), pt(d, e)], Stroke::new(w * k * self.scale, c));
        };
        let path = |points: &[(f32, f32)], w: f32| {
            self.painter.add(Shape::line(
                points.iter().map(|&(a, b)| pt(a, b)).collect(),
                Stroke::new(w * k * self.scale, c),
            ));
        };
        let fill = |points: &[(f32, f32)]| {
            self.painter.add(Shape::convex_polygon(
                points.iter().map(|&(a, b)| pt(a, b)).collect(),
                c,
                Stroke::NONE,
            ));
        };
        let sun = |r: f32| {
            self.ring(x, y, r * k, k * 2.1, c);
            for i in 0..8 {
                let (a, b) = (i as f32 * TAU / 8.).sin_cos();
                line(a * (r + 2.), b * (r + 2.), a * 11., b * 11., 1.75);
            }
        };
        match id {
            "dial" => {
                fill(&[(-2., -6.), (0., -11.), (5., -12.), (2., -6.)]);
                fill(&[(2., -11.), (5., -12.), (10., -8.), (3., -9.)]);
                fill(&[
                    (-10., -4.),
                    (-5., -7.),
                    (4., -7.),
                    (10., -4.),
                    (9., -1.),
                    (0., 2.),
                    (-9., -1.),
                ]);
                fill(&[(-9., 2.), (-2., 5.), (-2., 11.), (-8., 8.)]);
                fill(&[(9., 2.), (2., 5.), (2., 11.), (8., 8.)]);
                for s in [-1., 1.] {
                    line(s * 8., -1., s * 11., -6., 1.8);
                }
            }
            "repeat" => {
                path(&[(-9., 0.), (-9., -6.), (8., -6.)], 2.);
                path(&[(4., -10.), (8., -6.), (4., -2.)], 2.);
                path(&[(9., 0.), (9., 6.), (-8., 6.)], 2.);
                path(&[(-4., 10.), (-8., 6.), (-4., 2.)], 2.);
            }
            "oldkey" => {
                self.ring(x + 4.0 * k, y - 4.0 * k, 5.1 * k, k * 2.5, c);
                line(-9., 9., 1., -1., 2.9);
                line(-8., 8., -5., 11., 2.6);
                line(-5., 5., -2., 8., 2.4);
            }
            "skim" | "skip" | "loft" => {
                let lift = match id {
                    "skim" => 4.,
                    "skip" => 10.,
                    _ => 16.,
                };
                for i in 0..12 {
                    let t = i as f32 / 12.;
                    let z = t + 1. / 12.;
                    line(
                        t * 20. - 10.,
                        5. - lift * 4. * t * (1. - t),
                        z * 20. - 10.,
                        5. - lift * 4. * z * (1. - z),
                        2.,
                    );
                }
                line(-11., 9., 11., 9., 1.8);
                self.dot(x + 10. * k, y + 5. * k, 2.2 * k, c);
            }
            "scraps" => {
                path(
                    &[
                        (-10., -1.),
                        (-5., -8.),
                        (2., -8.),
                        (5., -1.),
                        (-2., 6.),
                        (-10., -1.),
                    ],
                    1.8,
                );
                line(-5., -8., -1., -1., 1.8);
                line(-10., -1., 5., -1., 1.7);
                fill(&[(4., 4.), (9., 0.), (11., 6.), (6., 9.), (0., 9.)]);
            }
            "signet" => {
                self.ring(x, y + 3. * k, 6.4 * k, 2.6 * k, c);
                fill(&[(-5., -7.), (-2., -11.), (2., -11.), (5., -7.), (0., -2.)]);
            }
            "boot" => {
                path(
                    &[
                        (-9., -10.),
                        (0., -10.),
                        (0., 0.),
                        (9., 4.),
                        (10., 8.),
                        (-9., 8.),
                        (-9., -10.),
                    ],
                    2.,
                );
                line(-9., -5., 0., -5., 2.);
                line(-9., 4., 8., 4., 2.);
                line(-4., -2., 0., -2., 1.6);
            }
            "hood" => {
                path(
                    &[
                        (-10., 9.),
                        (-8., -5.),
                        (0., -11.),
                        (8., -5.),
                        (10., 9.),
                        (0., 6.),
                        (-10., 9.),
                    ],
                    2.,
                );
                path(&[(-6., 5.), (-5., -1.), (0., -5.), (5., -1.), (6., 5.)], 2.);
            }
            "circlet" => {
                path(
                    &[
                        (-10., -6.),
                        (-6., -2.),
                        (0., -10.),
                        (6., -2.),
                        (10., -6.),
                        (8., 5.),
                        (0., 9.),
                        (-8., 5.),
                        (-10., -6.),
                    ],
                    1.9,
                );
                self.gem(x, y + 1. * k, 3.8 * k, c);
            }
            "vesper" => {
                path(
                    &[
                        (-6., 5.),
                        (-9., 0.),
                        (-7., -6.),
                        (0., -7.),
                        (7., -6.),
                        (9., 0.),
                        (6., 5.),
                        (6., 9.),
                        (-6., 9.),
                        (-6., 5.),
                    ],
                    1.8,
                );
                for a in [-1., 1.] {
                    path(&[(a * 5., -5.), (a * 10., -7.), (a * 10., -12.)], 2.2);
                    line(a * 2., 0., a * 5., -2., 2.5);
                    for b in [1.4, 4.2] {
                        line(a * b, 6., a * b, 10., 1.5);
                    }
                }
            }
            "fatal" | "marrow" => {
                path(
                    &[
                        (-6., 4.),
                        (-10., 0.),
                        (-10., -6.),
                        (-5., -10.),
                        (5., -10.),
                        (10., -6.),
                        (10., 0.),
                        (6., 4.),
                        (6., 9.),
                        (-6., 9.),
                        (-6., 4.),
                    ],
                    2.,
                );
                for a in [-4., 4.] {
                    self.dot(x + a * k, y - k, 2.51 * k, c);
                }
                for a in [-2., 2.] {
                    line(a, 5., a, 10., 1.6);
                }
            }
            "mint" => {
                fill(&[(-10., -6.), (-3., -4.), (0., 2.), (-5., 2.), (-9., -1.)]);
                fill(&[(1., 1.), (3., -6.), (11., -10.), (9., -3.), (6., 1.)]);
                fill(&[(0., 7.), (4., 4.), (10., 4.), (6., 8.), (2., 9.)]);
                line(-1., 11., 1., -4., 2.);
            }
            "ore" => {
                fill(&[
                    (-10., 5.),
                    (-5., -6.),
                    (1., -10.),
                    (7., -6.),
                    (10., 5.),
                    (2., 10.),
                    (-7., 9.),
                ]);
                self.line(
                    x - 9. * k,
                    y + 4. * k,
                    x + 2. * k,
                    y - 2. * k,
                    NIGHT,
                    1.5 * k,
                );
                self.line(
                    x + 2. * k,
                    y - 2. * k,
                    x + 6. * k,
                    y - 6. * k,
                    NIGHT,
                    1.5 * k,
                );
                self.line(
                    x + 2. * k,
                    y - 2. * k,
                    x + 2. * k,
                    y + 10. * k,
                    NIGHT,
                    1.5 * k,
                );
            }
            "ray" => {
                sun(4.8);
                self.gem(x, y, 2.4 * k, c);
            }
            "tempo" => {
                self.ring(x, y + 1.5 * k, 8.3 * k, 2. * k, c);
                line(-3., -10., 3., -10., 2.7);
                line(0., -10., 0., -7., 2.);
                line(0., 1.5, 5., -3., 2.1);
                self.dot(x, y + 1.5 * k, 2. * k, c);
            }
            "brace" | "warding" => {
                fill(&[
                    (-9., -6.),
                    (0., -10.),
                    (9., -6.),
                    (7., 4.),
                    (0., 11.),
                    (-7., 4.),
                ]);
                self.line(x, y - 6. * k, x, y + 6. * k, NIGHT, 1.8 * k);
                if id == "warding" {
                    self.line(x - 4. * k, y, x + 4. * k, y, NIGHT, k * 1.7);
                } else {
                    for s in [-1., 1.] {
                        self.line(x, y - 5. * k, x + s * 5. * k, y + 0.8 * k, NIGHT, 2. * k);
                    }
                }
            }
            "mend" => {
                line(0., -10., 0., 10., 6.);
                line(-10., 0., 10., 0., 6.);
                self.gem(x, y, 3. * k, WHITE);
            }
            "fire" => {
                fill(&[
                    (-9., 4.),
                    (-8., -5.),
                    (-4., -2.),
                    (1., -11.),
                    (9., 0.),
                    (6., 9.),
                    (-1., 11.),
                ]);
                self.gem(x, y + 4. * k, 4.1 * k, NIGHT);
            }
            "cleave" => {
                for (i, off) in [0., 5.].iter().enumerate() {
                    let points: Vec<_> = (0..=9)
                        .map(|j| {
                            let t = j as f32 / 9.;
                            (10. - 21. * t + off, -10. + t * t * 20.)
                        })
                        .collect();
                    path(&points, 3. - i as f32);
                }
            }
            "thrust" => {
                line(-11., 7., 6., -3., 2.8);
                fill(&[(0., -6.), (11., -8.), (5., 2.)]);
                line(-11., 0., -4., -4., 1.5);
                line(-4., 10., 3., 6., 1.5);
            }
            "finish" | "knives" => {
                for s in [-1., 1.] {
                    fill(&[(s * 10., -10.), (s * 6., -1.), (-s * 3., 6.), (-s * 5., 4.)]);
                    line(s, 7., 6. * s, 2., 2.);
                    line(s * 3., 5., 8. * s, 10., 2.);
                }
            }
            "sun-staff" | "wand" => {
                line(-8., 10., 4., -4., 2.7);
                self.ring(x + 4. * k, y - 5. * k, 4.6 * k, 1.8 * k, c);
                self.gem(x + 4. * k, y - 5. * k, 2.4 * k, c);
                self.gem(x - 6. * k, y - 6. * k, 2.3 * k, c);
                self.gem(x + 8. * k, y + 5. * k, 1.8 * k, c);
            }
            "bow" => {
                path(
                    &[
                        (-5., -10.),
                        (4., -5.),
                        (6., 0.),
                        (4., 5.),
                        (-5., 10.),
                        (-5., -10.),
                    ],
                    1.8,
                );
                line(-10., 0., 11., 0., 2.);
                fill(&[(6., -4.), (12., 0.), (6., 4.)]);
            }
            "lyre" => {
                path(
                    &[(-10., -9.), (-7., 6.), (0., 9.), (7., 6.), (10., -9.)],
                    3.,
                );
                line(-10., -4., 10., -4., 2.);
                for a in [-4., 0., 4.] {
                    line(a, -4., a, 7., 1.4);
                }
            }
            "note" => {
                line(-4., 6., -4., -7., 2.6);
                line(-4., -7., 7., -10., 3.7);
                line(7., -10., 7., 3., 2.);
                self.dot(x - 6. * k, y + 6. * k, 3.7 * k, c);
                self.dot(x + 4.5 * k, y + 3. * k, 3.7 * k, c);
            }
            "mace" => {
                line(-9., 10., 5., -4., 3.);
                self.gem(x + 4. * k, y - 4. * k, 7.5 * k, c);
                line(1., -10., 10., -1., 3.);
            }
            "shell" | "snail" => {
                self.ring(x - 1. * k, y - 1. * k, 7. * k, k * 2.55, c);
                self.dot(x - k, y - k, k * 2.2, c);
                line(-10., 7., 7., 7., 3.);
                line(6., 7., 9., -1., 2.);
                self.dot(x + 9. * k, y - k, 2.1 * k, c);
            }
            "louse" | "school" => {
                self.ring(x, y + 1. * k, 6. * k, k * 3., c);
                self.dot(x, y - 7. * k, 3.9 * k, c);
                for i in [-4., 0., 4.] {
                    for s in [-1., 1.] {
                        line(5. * s, i, 11. * s, i + 2., 1.8);
                    }
                }
            }
            "locked" => {
                self.ring(x, y - 4. * k, k * 5., k * 2.4, c);
                self.flat(rect(x - 8. * k, y - 2. * k, 16. * k, 12. * k), c);
                self.gem(x, y + 3. * k, 2.8 * k, NIGHT);
            }
            _ => {
                self.ring(x, y, 9. * k, 1.25 * k, c);
                self.gem(x, y, 5.4 * k, c);
            }
        }
    }
    /// Shape each line as one run. The old per-word switches between italic
    /// Crimson and condensed Barlow also changed the width of the spaces.
    pub fn rule_text(&self, area: egui::Rect, title: &str, explanation: &str, tone: Ink) {
        self.flat(area, NAVY);
        self.flat(rect(area.left(), area.top(), 2., area.height()), tone);
        let x = area.left() + 10.;
        let width = area.width() - 17.;
        self.text(x, area.center().y - 9., width, title, SANS, 15., tone, LEFT);
        self.text(
            x,
            area.center().y + 9.,
            width,
            explanation,
            SANS,
            14.,
            WHITE,
            LEFT,
        );
    }
    pub fn stat_row(&self, c: &Data, x: f32, y: f32, w: f32, values: &[String; 8]) {
        self.stats(c, rect(x, y - 14., w, 58.), 4, values);
    }
}
