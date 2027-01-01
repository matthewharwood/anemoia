//! Field-book illustrations for objects with no dedicated painting. Drawn at
//! the UI's logical size so inventory and recipe details show the same object.
use super::*;
use egui::{Rect, Shape, Stroke};
use std::f32::consts::TAU;
impl Pad<'_> {
    pub fn vignette(&self, id: &str, r: Rect) {
        let cx = r.center().x;
        let icon = r.aspect_ratio() < 1.65;
        let cy = r.top() + r.height() * if icon { 0.45 } else { 0.40 };
        let k = (r.width() / if icon { 193. } else { 426. })
            .min(r.height() / if icon { 190. } else { 235. });
        let pt = |x: f32, y: f32| self.p(cx + x * k, cy + y * k);
        let ink = Ink::from_rgb;
        let navy = ink(26, 38, 55);
        let blue = ink(73, 114, 130);
        self.grad(r, [navy, ink(33, 53, 66), NIGHT, NIGHT], 0.);
        for i in (1..=10).rev() {
            self.dot(cx, cy, (69. + i as f32 * 2.1) * k, alpha(blue, 12));
        }
        for (radius, strength) in [(61., 65), (78., 138), (83., 74)] {
            self.ring(cx, cy, radius * k, 0.8, alpha(GOLD, strength));
        }
        let segment = |x, y, a, b, tone, w: f32| {
            self.painter
                .line_segment([pt(x, y), pt(a, b)], Stroke::new(w * k * self.scale, tone));
        };
        for i in 0..48 {
            let a = i as f32 * TAU / 48.;
            let dist = if i % 6 == 0 { 86. } else { 80. };
            segment(
                73. * a.cos(),
                73. * a.sin(),
                dist * a.cos(),
                dist * a.sin(),
                alpha(GOLD, 138),
                0.7,
            );
        }
        for side in [-1., 1.] {
            if icon {
                break;
            }
            segment(90. * side, 0., 187. * side, 0., alpha(GOLD, 120), 0.88);
            for (dx, size) in [(100., 3.2), (111., 1.5), (116., 0.9), (178., 2.1)] {
                self.gem(cx + dx * k * side, cy, k * size, GOLD);
            }
        }
        // Leave a sliver of sky above the point of the setting, including
        // on the smallest square stock tile.
        let y = if icon && matches!(id, "basalt" | "brook" | "ember") {
            cy + 7. * k
        } else {
            cy
        };
        self.object(id, cx, y, k);
    }

    // A price or receipt names a particular item. Keep the building and
    // workshop emblems for navigation, even when they share an icon in data.
    pub fn item_mark(&self, key: &str, icon: &str, x: f32, y: f32, size: f32) {
        match key {
            "wood" | "rock" => self.object(key, x, y, size / 116.),
            "basalt" | "brook" | "ember" => self.object(key, x, y + size * 0.04, size / 149.),
            _ => self.icon(icon, x, y, size),
        }
    }

    fn object(&self, id: &str, cx: f32, cy: f32, k: f32) {
        let pt = |x: f32, y: f32| self.p(cx + x * k, cy + y * k);
        let ink = Ink::from_rgb;
        let navy = ink(26, 38, 55);
        let blue = ink(73, 114, 130);
        let slate = ink(108, 145, 164);
        let ice = ink(198, 232, 227);
        let russet = ink(178, 87, 46);
        let ochre = ink(225, 150, 72);
        let segment = |x, y, a, b, tone, w: f32| {
            self.painter
                .line_segment([pt(x, y), pt(a, b)], Stroke::new(w * k * self.scale, tone));
        };
        let face = |pts: &[(f32, f32)], color: Ink| {
            self.painter.add(Shape::convex_polygon(
                pts.iter().map(|&(x, y)| pt(x, y)).collect(),
                color,
                Stroke::NONE,
            ));
        };
        match id {
            "herb" => {
                let stem = ink(97, 179, 132);
                segment(-25., 58., 12., -42., stem, 5.);
                for (x, y, dx, dy) in [
                    (-18., 38., -32., -51.),
                    (-14., 30., 67., -17.),
                    (-6., 6., -28., -52.),
                    (4., -18., 55., -25.),
                    (9., -33., 12., -29.),
                ] {
                    let a = (x + dx * 0.4 - dy * 0.235, y + dy * 0.4 + dx * 0.235);
                    let b = (x + dx * 0.5 + dy * 0.225, y + dy * 0.5 - dx * 0.225);
                    face(&[(x, y), a, (x + dx, y + dy)], MINT);
                    face(&[(x, y), b, (x + dx, y + dy)], stem);
                    segment(x, y, x + dx * 0.84, y + dy * 0.84, ice, 1.4);
                }
                for (x, y) in [(31., -56.), (40., -62.), (45., -51.)] {
                    self.gem(cx + x * k, cy + y * k, 5. * k, GOLD);
                }
            }
            "chip" => {
                self.ring(cx, cy - 47. * k, 14. * k, 6. * k, GOLD);
                face(&[(-23., -37.), (23., -37.), (54., 27.), (-54., 27.)], slate);
                face(&[(-23., -37.), (0., -37.), (-2., 27.), (-54., 27.)], blue);
                self.dot(cx, cy + 32. * k, 15. * k, ochre);
                segment(-53., 29., 53., 29., GOLD, 11.);
                segment(-19., -9., 18., -9., ice, 4.);
                self.gem(cx + 13. * k, cy + 6. * k, 8. * k, GOLD);
            }
            "oldkey" => {
                self.ring(cx + 21. * k, cy - 24. * k, 29. * k, 12. * k, ochre);
                self.ring(cx + 21. * k, cy - 24. * k, 32. * k, 3. * k, GOLD);
                self.gem(cx + 21. * k, cy - 24. * k, 14. * k, MINT);
                segment(3., -4., -51., 46., ochre, 13.);
                segment(-2., -8., -54., 41., GOLD, 2.);
                segment(-42., 38., -24., 56., GOLD, 9.);
                segment(-30., 26., -17., 39., ochre, 8.);
            }
            "hood" => {
                face(
                    &[
                        (-61., 28.),
                        (-37., -35.),
                        (10., -65.),
                        (47., -22.),
                        (60., 34.),
                        (-6., 56.),
                    ],
                    ink(81, 149, 124),
                );
                face(
                    &[(-48., 10.), (-37., -35.), (10., -65.), (-12., -19.)],
                    MINT,
                );
                face(
                    &[
                        (-34., 26.),
                        (-18., -10.),
                        (2., -29.),
                        (32., -10.),
                        (37., 30.),
                        (-3., 43.),
                    ],
                    navy,
                );
                for (a, b, d, e) in [
                    (-54., 31., -5., 53.),
                    (-5., 53., 60., 33.),
                    (-34., 26., -18., -10.),
                    (-18., -10., 2., -29.),
                    (2., -29., 31., -10.),
                    (31., -10., 39., 30.),
                ] {
                    segment(a, b, d, e, GOLD, 3.);
                }
                self.gem(cx + 2. * k, cy - 32. * k, k * 12., GOLD);
                self.gem(cx + 2. * k, cy - 32. * k, k * 7., MINT);
            }
            "bellcap" => {
                face(
                    &[
                        (-58., -31.),
                        (0., -5.),
                        (58., -31.),
                        (46., 26.),
                        (0., 55.),
                        (-46., 26.),
                    ],
                    ochre,
                );
                face(&[(-58., -31.), (0., -16.), (58., -31.), (0., 5.)], navy);
                for sign in [-1., 1.] {
                    segment(0., 49., sign * 46., 23., GOLD, 6.);
                    segment(sign * 44., -32., sign * 24., -5., GOLD, 3.);
                    self.gem(cx + sign * 46. * k, cy - 29. * k, 12. * k, ice);
                }
                self.gem(cx, cy - 8. * k, 40. * k, GOLD);
                self.gem(cx, cy - 8. * k, 29. * k, slate);
                self.gem(cx, cy - 12. * k, 17. * k, ice);
            }
            "stride" | "greaves" => {
                let steel = id == "greaves";
                for (x, y) in [(9., -15.), (-19., 14.)] {
                    face(
                        &[
                            (x - 34., y - 41.),
                            (x + 7., y - 41.),
                            (x + 2., y + 14.),
                            (x - 26., y + 30.),
                        ],
                        if steel { slate } else { russet },
                    );
                    face(
                        &[
                            (x - 26., y + 5.),
                            (x + 4., y + 2.),
                            (x + 40., y + 20.),
                            (x + 42., y + 37.),
                            (x - 26., y + 37.),
                        ],
                        if steel { blue } else { ochre },
                    );
                    segment(x - 34., y - 41., x + 9., y - 41., GOLD, 7.);
                    segment(x - 27., y + 36., x + 42., y + 36., navy, 9.);
                    segment(x - 25., y + 32., x + 42., y + 32., GOLD, 3.);
                    for j in 0..3 {
                        let y = y - 26. + j as f32 * 11.;
                        segment(x - 18., y - 3., x + 5., y, ice, 4.);
                    }
                    if !steel {
                        face(
                            &[(x - 22., y + 8.), (x - 55., y - 34.), (x - 21., y - 19.)],
                            MINT,
                        );
                    }
                }
            }
            "brook" | "basalt" | "ember" => {
                self.ring(cx, cy + 18. * k, 44. * k, 14. * k, ochre);
                self.ring(cx, cy + 18. * k, 49. * k, 4. * k, GOLD);
                self.ring(cx, cy + 18. * k, 38. * k, 3. * k, GOLD);
                let rim = |outline: &[(f32, f32)]| {
                    self.painter.add(Shape::closed_line(
                        outline.iter().map(|&(x, y)| pt(x, y)).collect(),
                        Stroke::new(5. * k * self.scale, GOLD),
                    ));
                };
                match id {
                    "basalt" => {
                        let leaf = [
                            (-29., -4.),
                            (-35., -22.),
                            (-33., -37.),
                            (-25., -48.),
                            (-11., -56.),
                            (30., -74.),
                            (34., -50.),
                            (32., -32.),
                            (24., -17.),
                            (11., -7.),
                            (-6., -3.),
                        ];
                        face(&leaf, ink(62, 81, 75));
                        rim(&leaf);
                        segment(-14., -21., 12., -47., GOLD, 5.);
                        segment(-4., -31., -4., -45., GOLD, 4.);
                        segment(-4., -31., 12., -31., GOLD, 4.);
                    }
                    "brook" => {
                        let drop = [
                            (0., -81.),
                            (26., -44.),
                            (31., -33.),
                            (31., -21.),
                            (26., -10.),
                            (15., -2.),
                            (0., 2.),
                            (-15., -2.),
                            (-26., -10.),
                            (-31., -21.),
                            (-31., -33.),
                            (-26., -44.),
                        ];
                        face(&drop, ink(80, 196, 247));
                        rim(&drop);
                        self.painter.add(Shape::line(
                            vec![
                                pt(-18., -27.),
                                pt(-12., -34.),
                                pt(-6., -35.),
                                pt(7., -30.),
                                pt(13., -31.),
                                pt(19., -38.),
                            ],
                            Stroke::new(5.5 * k * self.scale, NIGHT),
                        ));
                    }
                    _ => {
                        let flame = ink(255, 137, 75);
                        // Fill the three tongues separately. The outer edge
                        // is concave and cannot be a single convex face.
                        let bowl = [
                            (-35., -27.),
                            (-32., -40.),
                            (32., -40.),
                            (35., -27.),
                            (32., -16.),
                            (24., -6.),
                            (12., 0.),
                            (0., 2.),
                            (-12., 0.),
                            (-24., -6.),
                            (-32., -16.),
                        ];
                        face(&bowl, flame);
                        face(
                            &[(-35., -27.), (-32., -43.), (-23., -59.), (-15., -24.)],
                            flame,
                        );
                        face(&[(-9., -81.), (8., -66.), (18., -48.), (-7., -48.)], flame);
                        face(
                            &[(-21., -27.), (-6., -52.), (15., -52.), (23., -24.)],
                            flame,
                        );
                        face(&[(11., -27.), (29., -49.), (35., -27.)], flame);
                        rim(&[
                            (-35., -27.),
                            (-32., -43.),
                            (-23., -59.),
                            (-17., -33.),
                            (-9., -47.),
                            (-6., -60.),
                            (-9., -81.),
                            (8., -66.),
                            (18., -48.),
                            (20., -36.),
                            (29., -49.),
                            (35., -27.),
                            (32., -16.),
                            (24., -6.),
                            (12., 0.),
                            (0., 2.),
                            (-12., 0.),
                            (-24., -6.),
                            (-32., -16.),
                        ]);
                        for sign in [-1., 1.] {
                            face(&[(-7., -32.), (0., -32. + sign * 20.), (7., -32.)], NIGHT);
                            face(&[(0., -39.), (sign * 18., -32.), (0., -25.)], NIGHT);
                        }
                    }
                }
            }
            "twilight" => {
                face(
                    &[
                        (-36., -52.),
                        (36., -52.),
                        (63., 41.),
                        (0., 62.),
                        (-63., 41.),
                    ],
                    ink(113, 76, 147),
                );
                face(&[(-36., -52.), (0., -32.), (-27., 49.), (-63., 41.)], slate);
                face(&[(36., -52.), (0., -32.), (19., 50.), (57., 41.)], blue);
                segment(-46., -44., 0., -19., GOLD, 8.);
                segment(46., -44., 0., -19., GOLD, 8.);
                self.gem(cx, cy - 23. * k, 17. * k, GOLD);
                self.gem(cx, cy - 23. * k, 10. * k, ice);
                for i in -2..=2 {
                    self.gem(cx + 19. * k * i as f32, cy + 34. * k, 4. * k, GOLD);
                }
            }
            "blade" | "coil" => {
                if id == "coil" {
                    for j in 0..4 {
                        let d = 19. * (j as f32 - 1.);
                        face(
                            &[(d, -d - 9.), (d + 9., -d - 39.), (d + 16., -d - 23.)],
                            ink(244, 101, 43),
                        );
                    }
                }
                face(&[(-46., 18.), (37., -58.), (66., -59.), (-30., 32.)], WHITE);
                face(&[(-30., 32.), (66., -59.), (60., -35.), (-17., 39.)], slate);
                segment(
                    -32.,
                    28.,
                    51.,
                    -46.,
                    if id == "coil" { russet } else { ice },
                    if id == "coil" { 6. } else { 2. },
                );
                segment(-33., 29., -66., 57., russet, 10.);
                for i in 0..4 {
                    let d = 6. * i as f32;
                    segment(-46. - d, 35. + d, -41. - d, 41. + d, GOLD, 1.6);
                }
                face(
                    &[
                        (-60., 7.),
                        (-43., 14.),
                        (-16., 42.),
                        (-9., 59.),
                        (-35., 34.),
                    ],
                    ochre,
                );
                segment(-55., 9., -10., 56., GOLD, 3.);
                for (x, y, a) in [(-34., 29., 10.), (-66., 58., 8.)] {
                    self.gem(cx + x * k, cy + y * k, a * k, GOLD);
                    self.gem(cx + x * k, cy + y * k, (a - 3.) * k, blue);
                }
            }
            "wood" => {
                for (x, y) in [(-12., 23.), (22., 24.), (5., -10.)] {
                    segment(x - 42., y - 15., x + 36., y + 10., ink(115, 61, 47), 29.);
                    segment(x - 42., y - 21., x + 36., y + 4., russet, 10.);
                    segment(x - 42., y - 25., x + 36., y, ochre, 2.);
                    self.dot(cx + (x + 36.) * k, cy + (y + 10.) * k, 15. * k, GOLD);
                    self.ring(cx + (x + 36.) * k, cy + (y + 10.) * k, 10. * k, 1.8, russet);
                    self.ring(cx + (x + 36.) * k, cy + (y + 10.) * k, 5. * k, 1.4, ochre);
                }
            }
            "wrap" => {
                face(
                    &[(-53., -34.), (20., -49.), (57., -26.), (-18., -11.)],
                    ink(165, 193, 145),
                );
                for i in 0..3 {
                    let y = -34. + 18. * i as f32;
                    face(
                        &[(-53., y), (-18., y + 23.), (-18., y + 40.), (-53., y + 16.)],
                        ink(65, 107, 92),
                    );
                    face(
                        &[
                            (-18., y + 23.),
                            (57., y + 8.),
                            (57., y + 24.),
                            (-18., y + 40.),
                        ],
                        ink(107, 161, 105),
                    );
                    segment(-18., y + 36., 57., y + 21., GOLD, 2.);
                }
                face(
                    &[(-22., -40.), (-12., -42.), (26., -20.), (16., -18.)],
                    GOLD,
                );
                face(&[(16., -18.), (26., -20.), (26., 34.), (16., 36.)], ochre);
                self.gem(cx + 21. * k, cy + 10. * k, 11. * k, GOLD);
                self.gem(cx + 21. * k, cy + 10. * k, 7. * k, navy);
            }
            "cuff" => {
                face(&[(-46., -31.), (46., -31.), (33., 37.), (-33., 37.)], slate);
                face(&[(-46., -31.), (3., -21.), (2., 42.), (-33., 37.)], blue);
                for (y, a) in [(-31., 46.), (35., 33.)] {
                    segment(-a, y, 0., y + 9., ochre, 8.);
                    segment(a, y, 0., y + 9., GOLD, 8.);
                }
                face(&[(-49., -34.), (0., -47.), (49., -34.), (0., -24.)], GOLD);
                face(&[(-37., -34.), (0., -43.), (37., -34.), (0., -28.)], NIGHT);
                for (d, c) in [(24., navy), (20., GOLD), (15., russet), (8., WHITE)] {
                    self.gem(cx, cy + 6. * k, d * k, c);
                }
            }
            _ => {
                let light = id == "pebble";
                let ore = id == "ore";
                let a = if ore { ink(155, 125, 130) } else { slate };
                let b = if ore { ink(209, 180, 171) } else { ice };
                let c = if ore { ink(90, 81, 100) } else { blue };
                face(
                    &[
                        (-61., 12.),
                        (-45., -27.),
                        (6., -47.),
                        (51., -27.),
                        (62., 10.),
                        (29., 44.),
                        (-26., 43.),
                    ],
                    c,
                );
                face(&[(-61., 12.), (-45., -27.), (-27., -13.), (-35., 24.)], a);
                face(&[(-45., -27.), (6., -47.), (34., -27.), (-27., -13.)], b);
                face(
                    &[(-27., -13.), (34., -27.), (26., 29.), (-35., 24.)],
                    if light { navy } else { a },
                );
                face(&[(34., -27.), (51., -27.), (62., 10.), (26., 29.)], b);
                face(
                    &[(-35., 24.), (26., 29.), (29., 44.), (-26., 43.)],
                    alpha(NIGHT, 98),
                );
                if light {
                    for x in [-17., 0.] {
                        for y in [-11., 7.] {
                            face(
                                &[(x, y), (x + 13., y - 2.), (x + 13., y + 12.), (x, y + 14.)],
                                GOLD,
                            );
                        }
                    }
                    self.ring(cx, cy, 68. * k, 1.5, GOLD);
                } else if ore {
                    for (x, y) in [(-18., 12.), (11., -2.), (29., 14.)] {
                        face(
                            &[
                                (x - 9., y),
                                (x - 4., y - 14.),
                                (x + 6., y - 8.),
                                (x + 4., y + 7.),
                            ],
                            ochre,
                        );
                        face(&[(x - 9., y), (x - 4., y - 14.), (x + 1., y - 7.)], GOLD);
                    }
                }
            }
        }
        for (x, y, d) in [(66., -43., 9.), (-69., -14., 4.), (49., 43., 5.)] {
            segment(x - d, y, x + d, y, WHITE, 1.1);
            segment(x, y - d * 1.3, x, y + d * 1.3, WHITE, 1.1);
            self.gem(cx + x * k, cy + y * k, d * 0.42 * k, GOLD);
        }
    }
}
