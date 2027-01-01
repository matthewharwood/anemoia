//! Creatures seen along the lost streets. The guide, miniature and full
//! field body all consume these same meshes and the palette in visuals.ron.
use super::mesh::*;
use bevy::prelude::*;
use first_light::content::Form;
use std::f32::consts::TAU;
const X: Vec3 = Vec3::X;
const Y: Vec3 = Vec3::Y;
const Z: Vec3 = Vec3::Z;
const BOTH: [f32; 2] = [-1., 1.];
const CREAM: Tint = [249, 230, 186];
const AXLE: Tint = [62, 46, 56];
fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}
fn eyes(b: &mut Batch, p: Vec3, spacing: f32, size: f32) {
    for s in BOTH {
        let at = p + X * s * spacing;
        b.orb(at, v(size, size * 1.15, size * 0.78), INK);
        b.orb(at + v(-0.02, 0.032, 0.056), Vec3::splat(size * 0.35), CREAM);
    }
}
fn perch(b: &mut Batch, w: f32, h: f32, leg: Tint) {
    for s in BOTH {
        b.along(X * s * w, X * s * w + Y * h, 0.098, leg);
        b.orb(v(s * w, 0.093, 0.12), v(0.165, 0.094, 0.24), leg);
    }
}
pub(super) fn model(f: &Form) -> Model {
    let mut m = Model::default();
    let b = &mut m.solid;
    let (c, a) = (f.tint, f.accent);
    match f.shape.as_str() {
        "pipit" | "rook" => {
            let tall = f.shape == "rook";
            let h = if tall { 1.37 } else { 1.06 };
            perch(b, 0.19, 0.6, GOLD);
            b.oval(v(0., h - 0.32, -0.05), v(0.59, 0.54, 0.67), 12, 8, c);
            b.orb(
                v(0., h - 0.36, 0.34),
                v(0.45, 0.45, 0.34),
                if tall { AXLE } else { CREAM },
            );
            b.orb(v(0., h + 0.09, 0.23), v(0.465, 0.42, 0.44), c);
            let tip = v(0., h - 0.005, if tall { 1.1 } else { 0.897 });
            let top = v(0., h + 0.127, 0.51);
            for s in BOTH {
                let angle = Quat::from_rotation_z(0.52 * s);
                let limb = v(0.59 * s, h - 0.13, -0.075);
                b.orb(limb, v(0.2, 0.34, 0.486), mix(c, INK, 0.37));
                for j in 0..3 {
                    let t = j as f32;
                    b.rotated(
                        limb + v(s * (0.17 - 0.056 * t), 0.11 - 0.093 * t, -0.2),
                        v(0.108, 0.11, 0.75),
                        angle,
                        if j == 0 { a } else { c },
                    );
                }
                b.tri(top, v(s * 0.23, h, 0.55), tip, GOLD);
                b.tri(
                    v(s * 0.23, h, 0.55),
                    v(0., h - 0.09, 0.59),
                    tip,
                    [230, 116, 39],
                );
            }
            eyes(b, v(0., h + 0.145, 0.588), 0.227, 0.098);
            if tall {
                b.cone(Y * (h + 0.4) + Z * 0.23, 0.561, 0.56, 0.055, 12, INK);
                b.cone(Y * (h + 0.451) + Z * 0.23, 0.339, 0.371, 0.303, 10, AXLE);
                b.cone(Y * (h + 0.47) + Z * 0.23, 0.36, 0.365, 0.066, 10, a);
                m.glow
                    .ring(v(-0.227, h + 0.145, 0.66), 0.145, 0.029, LIGHT, true);
                b.block(v(0., h - 0.26, 0.669), v(0.38, 0.10, 0.14), a);
            } else {
                b.along(v(0., h + 0.425, 0.15), v(-0.19, h + 0.65, -0.09), 0.087, a);
                b.block(v(0., h - 0.255, 0.749), v(0.648, 0.394, 0.058), CREAM);
                for s in BOTH {
                    b.along(
                        v(0.31 * s, h - 0.08, 0.781),
                        v(0., h - 0.277, 0.781),
                        0.025,
                        WOOD,
                    );
                }
                b.orb(
                    v(0., h - 0.276, 0.796),
                    v(0.079, 0.079, 0.031),
                    [172, 49, 54],
                );
            }
        }
        "otter" | "hare" => {
            let hare = f.shape == "hare";
            perch(b, 0.29, 0.34, c);
            let p = Y * 1.21 + Z * 0.07;
            b.orb(Y * 0.645, v(0.51, 0.59, 0.518), c);
            b.orb(v(0., 0.65, 0.32), v(0.344, 0.491, 0.239), CREAM);
            b.orb(p, v(0.566, 0.475, 0.472), c);
            for s in BOTH {
                if hare {
                    let ear = v(0.2 * s, 1.47, 0.);
                    b.along(ear, ear + v(0.205 * s, 0.83, -0.135), 0.192, c);
                    b.along(ear + Z * 0.07, ear + v(0.19 * s, 0.73, -0.055), 0.106, a);
                    b.orb(-Z * 0.498 + Y * 0.539, Vec3::splat(0.251), CREAM);
                } else {
                    b.orb(p + v(s * 0.442, 0.25, 0.), Vec3::splat(0.161), c);
                    b.orb(p + v(s * 0.442, 0.25, 0.1), Vec3::splat(0.094), WOOD);
                }
                b.orb(
                    p + v(s * 0.119, -0.082, 0.407),
                    v(0.156, 0.14, 0.141),
                    CREAM,
                );
                for j in 0..2 {
                    b.along(
                        p + v(0.19 * s, -0.09, 0.54),
                        p + v(0.64 * s, -0.11 + j as f32 * 0.103, 0.56),
                        0.014,
                        AXLE,
                    );
                }
                b.orb(v(0.413 * s, 0.726, 0.37), v(0.15, 0.176, 0.22), c);
            }
            if hare {
                let bob = Y * 0.69 + Z * 0.654;
                b.cone(bob - Y * 0.2, 0.197, 0.197, 0.39, 9, WOOD);
                for j in 0..6 {
                    b.cone(
                        bob + Y * (j as f32 * 0.048 - 0.133),
                        0.206,
                        0.213,
                        0.044,
                        9,
                        a,
                    );
                }
            } else {
                b.along(v(0., 0.36, -0.34), v(0., 0.137, -1.27), 0.277, c);
                b.along(v(-0.536, 0.46, 0.63), v(0.499, 0.86, 0.63), 0.094, GOLD);
                m.glow.ring(v(-0.525, 0.46, 0.63), 0.141, 0.059, a, true);
            }
            b.orb(p + v(0., -0.025, 0.544), v(0.094, 0.065, 0.045), INK);
            eyes(b, p + v(0., 0.088, 0.39), 0.246, 0.085);
        }
        "kettle" => {
            let p = Y * 0.82;
            b.orb(p, v(0.76, 0.657, 0.683), c);
            b.cone(Y * 1.304, 0.634, 0.356, 0.193, 12, a);
            b.ring(Y * 1.317, 0.657, 0.068, GOLD, false);
            b.orb(Y * 1.59, Vec3::splat(0.14), WOOD);
            b.ring(p + Y * 0.36, 0.913, 0.113, INK, true);
            b.along(p + Z * 0.424, v(0., 0.886, 1.0), 0.236, c);
            b.along(v(0., 0.86, 1.), v(0., 1.367, 1.33), 0.184, c);
            b.cone(v(0., 1.335, 1.321), 0.13, 0.228, 0.12, 9, GOLD);
            eyes(b, p + v(0., 0.196, 0.561), 0.33, 0.115);
            for s in BOTH {
                for j in BOTH {
                    b.orb(v(0.371 * s, 0.168, j * 0.321), v(0.183, 0.167, 0.183), a);
                }
            }
            for i in 0..3 {
                m.glow.oval(
                    v(0.125 * (i % 2) as f32, 1.55 + i as f32 * 0.191, 1.271),
                    Vec3::splat(0.115 - i as f32 * 0.024),
                    7,
                    4,
                    CREAM,
                );
            }
        }
        "frog" => {
            b.orb(Y * 0.613, v(0.781, 0.599, 0.827), c);
            b.orb(v(0., 0.52, 0.65), v(0.57, 0.429, 0.407), a);
            for s in BOTH {
                let leg = v(0.7 * s, 0.53, -0.397);
                b.orb(leg, v(0.315, 0.424, 0.452), c);
                b.orb(v(0.695 * s, 0.15, 0.263), v(0.185, 0.15, 0.456), c);
                b.orb(v(0.39 * s, 1.1, 0.425), Vec3::splat(0.281), c);
                b.orb(v(0.39 * s, 1.112, 0.562), Vec3::splat(0.221), CREAM);
                b.along(v(0.64 * s, 0.91, 0.473), v(0., 0.894, 0.929), 0.05, INK);
                for j in -1..=1 {
                    b.along(
                        v(0.656 * s, 0.11, 0.50),
                        v(0.656 * s + 0.122 * j as f32, 0.068, 0.831),
                        0.083,
                        a,
                    );
                }
            }
            eyes(b, v(0., 1.12, 0.737), 0.39, 0.124);
            b.oval(
                v(0., 0.29, -0.55),
                v(1.09, 0.082, 0.638),
                10,
                4,
                [62, 110, 50],
            );
        }

        "crab" => {
            let p = Y * 0.579;
            b.oval(p, v(0.773, 0.425, 0.646), 10, 6, c);
            for s in BOTH {
                for j in -1..=1 {
                    let q = v(0.922 * s, 0.401, 0.419 * j as f32);
                    b.along(p, q, 0.101, c);
                    b.along(q, q + v(0.18 * s, -0.36, 0.1), 0.086, a);
                }
                b.along(p, v(0.788 * s, 0.896, 0.603), 0.127, c);
                let claw = v(0.94 * s, 0.964, 0.712);
                b.orb(claw, Vec3::splat(0.273), c);
                for j in BOTH {
                    b.along(claw, claw + v(j * 0.18, 0.387, 0.172), 0.145, c);
                }
                b.along(p + Z * 0.41, v(0.22 * s, 1.01, 0.622), 0.093, c);
            }
            eyes(b, v(0., 1.037, 0.663), 0.215, 0.101);
            for i in 0..3 {
                let center = v(0., 1.024 + i as f32 * 0.199, -0.163);
                let spin = Quat::from_rotation_y(0.31 * (i as f32 - 1.));
                b.rotated(center, v(1.13, 0.16, 0.674), spin, CREAM);
                for s in BOTH {
                    b.rotated(
                        center + s * Y * 0.081,
                        v(1.17, 0.038, 0.722),
                        spin,
                        if i == 1 { WOOD } else { TILE },
                    );
                }
            }
        }
        "ram" | "stag" => {
            let stag = f.shape == "stag";
            let h = if stag { 0.902 } else { 0.666 };
            for s in BOTH {
                for t in BOTH {
                    let foot = v(s * 0.337, 0., t * 0.392);
                    b.cone(foot, 0.077, 0.12, h, 7, c);
                    b.cone(foot, 0.113, 0.119, 0.124, 7, AXLE);
                }
            }
            let p = v(0., h + if stag { 0.847 } else { 0.432 }, 0.57);
            b.orb(Y * h, v(0.549, 0.471, 0.712), c);
            b.along(Y * h, p, 0.37, c);
            b.orb(p, v(0.493, 0.447, 0.435), if stag { c } else { AXLE });
            b.orb(
                p + v(0., -0.176, 0.226),
                v(0.282, 0.261, 0.296),
                if stag { TILE } else { WOOD },
            );
            b.orb(p + v(0., -0.147, 0.51), v(0.158, 0.091, 0.088), INK);
            eyes(b, p + v(0., 0.099, 0.335), 0.253, 0.096);
            for s in BOTH {
                if stag {
                    let start = p + v(0.187 * s, 0.29, -0.18);
                    b.along(start, start + v(0.37 * s, 0.405, 0.), 0.112, a);
                    b.along(
                        start + v(0.37 * s, 0.4, 0.),
                        start + v(0.501 * s, 0.831, -0.057),
                        0.092,
                        GOLD,
                    );
                    for j in 0..2 {
                        let fork =
                            start + v(s * (0.334 + 0.08 * j as f32), 0.384 + 0.143 * j as f32, 0.);
                        let tip = fork + v(s * (0.575 * j as f32 - 0.225), 0.23, 0.);
                        b.along(fork, tip, 0.073, a);
                        m.glow.orb(tip, Vec3::splat(0.066), LIGHT);
                    }
                    b.along(p + X * s * 0.23, p + v(s * 0.733, 0.212, 0.), 0.137, c);
                } else {
                    for j in 0..16 {
                        let h = j as f32 / 16.;
                        let (dy, dz) = (h * TAU * 1.2).sin_cos();
                        b.orb(
                            p + v(
                                s * (0.45 + 0.293 * h),
                                dy * (0.391 - 0.197 * h),
                                dz * (0.39 - 0.207 * h),
                            ),
                            Vec3::splat(0.18 - 0.108 * h),
                            mix(a, WOOD, h * 0.5),
                        );
                    }
                    for j in -1..=1 {
                        b.orb(
                            v(s * 0.363, h + 0.212, 0.287 * j as f32),
                            Vec3::splat(0.319),
                            c,
                        );
                    }
                }
            }
        }
        "kite" => {
            let p = Y * 1.20;
            let high = p + Y * 0.749;
            let low = p - Y * 0.831;
            for s in BOTH {
                let far = p + v(s * 1.147, 0.237, -0.314);
                b.tri(high, far, p, c);
                b.tri(low, far, p, a);
                for x in [high, low, p] {
                    b.along(x, far, 0.049, INK);
                }
                b.along(
                    p + v(s * 0.36, -0.477, 0.),
                    p + v(s * 0.7, -0.589, -0.418),
                    0.055,
                    WOOD,
                );
            }
            b.along(low, v(0., 0.208, -0.682), 0.084, c);
            b.along(v(0., 0.208, -0.682), v(0.57, 0.131, -1.14), 0.076, a);
            b.orb(p, v(0.41, 0.282, 0.16), CREAM);
            eyes(b, p + Z * 0.14, 0.156, 0.083);
        }
        "idol" => {
            b.cone(Y * 0.29, 0.551, 0.392, 0.983, 7, c);
            b.cone(Y * 0.26, 0.579, 0.588, 0.105, 7, a);
            b.block(v(0., 1.55, 0.), v(0.92, 0.556, 0.673), mix(c, INK, 0.27));
            b.cone(Y * 1.827, 0.73, 0.511, 0.125, 8, c);
            b.cone(Y * 1.95, 0.424, 0.14, 0.174, 8, GOLD);
            m.glow
                .block(v(0., 1.546, 0.348), v(0.783, 0.09, 0.036), LIGHT);
            perch(b, 0.293, 0.41, INK);
            for s in BOTH {
                b.orb(v(0.554 * s, 1.188, 0.), Vec3::splat(0.232), GOLD);
                b.along(v(0.548 * s, 1.235, 0.), v(0.818 * s, 0.869, 0.266), 0.19, c);
                b.along(
                    v(0.812 * s, 0.869, 0.266),
                    v(0.58 * s, 0.988, 0.667),
                    0.146,
                    INK,
                );
            }
            b.orb(v(0., 0.996, 0.682), v(0.56, 0.56, 0.133), a);
            b.orb(v(0., 0.996, 0.728), Vec3::splat(0.222), GOLD);
            b.ring(v(0., 0.996, 0.77), 0.399, 0.041, AXLE, true);
        }
        "wisp" => {
            let p = v(0., 1.094, 0.);
            b.cone(Y * 0.174, 0.717, 0.349, 1.133, 10, c);
            for i in 0..8 {
                let (sn, cs) = (TAU * i as f32 / 8.).sin_cos();
                b.along(
                    v(sn * 0.707, 0.184, cs * 0.707),
                    p + v(sn * 0.378, 0., cs * 0.378),
                    0.068,
                    INK,
                );
            }
            b.orb(p + Y * 0.303, v(0.574, 0.619, 0.479), c);
            b.orb(p + v(0., 0.275, 0.199), v(0.484, 0.477, 0.376), INK);
            for s in BOTH {
                m.glow
                    .orb(p + v(s * 0.165, 0.29, 0.55), v(0.048, 0.098, 0.06), a);
                b.along(
                    p + v(0.357 * s, -0.287, 0.),
                    p + v(0.799 * s, 0., 0.419),
                    0.209,
                    c,
                );
                let candle = p + v(0.79 * s, 0., 0.419);
                b.cone(candle, 0.146, 0.146, 0.41, 9, CREAM);
                m.glow.orb(candle + Y * 0.545, v(0.085, 0.156, 0.085), a);
            }
            m.glow
                .ring(p + Y * 0.561 - Z * 0.33, 0.71, 0.046, GOLD, true);
        }
        _ => unreachable!("visitor key checked by actors::model"),
    }
    m
}
