//! The original square paintings stay intact. In compact UI use a silhouette
//! for the four opaque legacy illustrations. New transparent pieces need no
//! hand-authored matte. Reference coordinates span the square from 0 to 300.
use super::*;
use image::RgbaImage;

fn outline(key: &str) -> Option<&'static [(u16, u16)]> {
    Some(match key {
        "art-venn" => &[
            (57, 300),
            (58, 114),
            (60, 77),
            (60, 51),
            (64, 34),
            (72, 21),
            (88, 10),
            (101, 4),
            (119, 5),
            (130, 9),
            (139, 18),
            (146, 33),
            (144, 46),
            (149, 66),
            (146, 83),
            (139, 97),
            (145, 103),
            (157, 109),
            (168, 114),
            (188, 121),
            (201, 137),
            (209, 154),
            (224, 165),
            (233, 183),
            (237, 211),
            (233, 226),
            (224, 237),
            (211, 241),
            (218, 256),
            (239, 300),
        ],
        "art-nella" => &[
            (70, 239),
            (63, 232),
            (58, 213),
            (60, 190),
            (67, 158),
            (74, 120),
            (72, 98),
            (73, 88),
            (87, 77),
            (104, 70),
            (108, 51),
            (119, 26),
            (130, 17),
            (144, 11),
            (159, 13),
            (166, 23),
            (186, 29),
            (200, 47),
            (205, 60),
            (211, 58),
            (208, 78),
            (215, 101),
            (220, 121),
            (249, 120),
            (264, 128),
            (273, 147),
            (272, 173),
            (274, 198),
            (268, 213),
            (275, 230),
            (300, 253),
            (300, 300),
            (261, 300),
            (258, 269),
            (244, 258),
            (183, 252),
            (136, 244),
            (98, 240),
            (119, 207),
            (132, 181),
            (141, 221),
            (154, 222),
            (124, 241),
        ],
        "art-hero" => &[
            (0, 300),
            (0, 259),
            (25, 216),
            (23, 198),
            (32, 166),
            (54, 149),
            (63, 127),
            (51, 104),
            (50, 78),
            (65, 44),
            (72, 35),
            (41, 28),
            (37, 20),
            (63, 18),
            (79, 9),
            (78, 29),
            (95, 37),
            (133, 63),
            (142, 58),
            (152, 83),
            (153, 107),
            (146, 132),
            (128, 120),
            (118, 116),
            (115, 134),
            (161, 155),
            (174, 163),
            (181, 186),
            (194, 171),
            (195, 157),
            (217, 109),
            (227, 80),
            (239, 61),
            (263, 55),
            (267, 64),
            (254, 82),
            (237, 117),
            (229, 184),
            (222, 214),
            (210, 229),
            (192, 232),
            (211, 300),
        ],
        "art-copper" => &[
            (151, 109),
            (137, 80),
            (118, 56),
            (102, 44),
            (91, 45),
            (84, 56),
            (87, 78),
            (97, 99),
            (108, 102),
            (96, 106),
            (88, 117),
            (96, 131),
            (109, 144),
            (122, 148),
            (138, 137),
            (135, 159),
            (158, 160),
            (175, 154),
            (181, 143),
            (180, 133),
            (192, 139),
            (218, 126),
            (233, 109),
            (229, 101),
            (214, 98),
            (162, 106),
            (160, 99),
            (153, 104),
        ],
        _ => return None,
    })
}

/// Intersect each scan line with a closed contour at load time. Edge pixels
/// get fractional coverage and are premultiplied only when uploaded to egui.
pub(super) fn matte(key: &str, original: &RgbaImage) -> Option<RgbaImage> {
    let path = outline(key)?;
    let (w, h) = original.dimensions();
    let mut out = original.clone();
    let mut crosses = Vec::new();
    for y in 0..h {
        let ordinate = (y as f32 + 0.5) * 300. / h as f32;
        crosses.clear();
        for (&(x1, y1), &(x2, y2)) in path.iter().zip(path.iter().cycle().skip(1)) {
            let (x1, y1, x2, y2) = (x1 as f32, y1 as f32, x2 as f32, y2 as f32);
            if (y1 <= ordinate) != (y2 <= ordinate) {
                let x = x1 + (x2 - x1) * (ordinate - y1) / (y2 - y1);
                crosses.push(x * w as f32 / 300.);
            }
        }
        crosses.sort_by(f32::total_cmp);
        for x in 0..w {
            let a = x as f32;
            let fraction = crosses
                .as_chunks::<2>()
                .0
                .iter()
                .map(|pair| (pair[1].min(a + 1.) - pair[0].max(a)).max(0.))
                .sum::<f32>();
            let px = out.get_pixel_mut(x, y);
            px[3] = (px[3] as f32 * fraction).round() as u8;
        }
    }
    Some(out)
}

pub(super) fn asset(id: &str) -> &str {
    if id == "sela" { "sela-rain" } else { id }
}
pub(super) fn grid<'a>(library: &'a Library, id: &str) -> Option<&'a TextureHandle> {
    let key = asset(id);
    library
        .images
        .get(&format!("silhouette-{key}"))
        .or_else(|| library.images.get(&format!("art-{key}")))
}
/// Keep the top edge, both horns and the raised hand even on an ultrawide
/// profile. Extra width belongs to the backdrop. Narrow cards sit on the rail.
pub(super) fn rain_frame(r: Rect, aspect: f32) -> (Rect, Rect) {
    let width = r.width().min(r.height() * 0.98);
    let height = r.height().min(width / aspect);
    let dst = rect(
        r.center().x - width / 2.,
        r.bottom() - height,
        width,
        height,
    );
    (dst, rect(0., 0., 1., (height * aspect / width).min(1.)))
}

/// Fixed circular apertures, center and radius in the original portrait.
pub(super) fn crop(id: &str, aspect: f32) -> (Pos2, egui::Vec2) {
    let (x, y, r) = match asset(id) {
        "sela-rain" => (0.533, 0.282, 0.325),
        "kiva" => (0.445, 0.205, 0.19),
        "asha" => (0.535, 0.212, 0.225),
        "nella" => (0.512, 0.332, 0.312),
        "venn" => (0.394, 0.301, 0.297),
        "hero" => (0.372, 0.328, 0.326),
        "copper" => (0.518, 0.394, 0.372),
        _ => (0.5, 0.45, 0.42),
    };
    (
        pos2(x, y),
        vec2((1. / aspect).min(1.) * r, aspect.min(1.) * r),
    )
}

/// Quiet 5–6 second rib motion. The lower ribs arrive after the clavicles.
/// The face and outer hands remain rigid, with no global scaling.
pub(super) fn ribs(id: &str, uv: Pos2, time: f32) -> egui::Vec2 {
    let (cx, cy, period, phase) = match id {
        "sela" => (0.535, 0.55, 5.65, 0.14),
        "nella" => (0.576, 0.50, 5.2, 0.52),
        "venn" => (0.484, 0.438, 5.95, 0.28),
        _ => return egui::Vec2::ZERO,
    };
    let x = (uv.x - cx) / 0.34;
    let y = (uv.y - cy) / 0.20;
    let collar = ((uv.y - 0.37) / 0.06).clamp(0., 1.);
    let weight = collar
        * collar
        * (3. - 2. * collar)
        * (1. - x * x).max(0.).powi(2)
        * (1. - y * y).max(0.).powi(2);
    let t = ((time - 0.12 * y) / period + phase).rem_euclid(1.);
    let cycle = if t < 0.41 { t / 0.41 } else { (1. - t) / 0.59 };
    let breath = 0.5 - 0.5 * (cycle * std::f32::consts::PI).cos();
    vec2(x * 1.9, -1.85 + 0.62 * y) * weight * breath
}

pub(super) fn blink(time: f32) -> f32 {
    let offset = (time.rem_euclid(4.43) - 3.7).abs();
    let q = (1. - (offset - 0.026) / 0.094).clamp(0., 1.);
    q * q * (3. - 2. * q)
}

pub(super) fn draw_rain(u: &Pad, tex: &TextureHandle, r: Rect, tint: Ink, time: f32) {
    let mut mesh = Mesh::with_texture(tex.id());
    let pitch = 19;
    for j in 0..=32 {
        for i in 0..pitch {
            let uv = pos2(i as f32 / (pitch - 1) as f32, j as f32 / 32.);
            let p = r.min + r.size() * uv.to_vec2() + ribs("sela", uv, time);
            let index = mesh.vertices.len() as u32;
            mesh.vertices.push(Vertex {
                pos: u.p(p.x, p.y),
                uv,
                color: tint,
            });
            if i > 0 && j > 0 {
                mesh.add_triangle(index - pitch - 1, index - pitch, index);
                mesh.add_triangle(index - pitch - 1, index, index - 1);
            }
        }
    }
    u.painter.add(Shape::mesh(mesh));
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rain_frame_shows_the_full_crown_and_hand_without_stretching() {
        let aspect = 864. / 1181.;
        for (w, h) in [
            (108., 176.),
            (344., 425.),
            (386., 425.),
            (529., 425.),
            (384., 205.),
        ] {
            let area = rect(12., 55., w, h);
            let (dst, uv) = rain_frame(area, aspect);
            assert!(area.expand(0.001).contains_rect(dst));
            assert!((dst.bottom() - area.bottom()).abs() < 0.001);
            assert!((dst.aspect_ratio() - uv.aspect_ratio() * aspect).abs() < 0.0001);
            assert!(uv.contains_rect(rect(0., 0., 1., 0.65)));
            assert!(rect(0., 0., 1., 1.).contains_rect(uv));
        }
    }

    #[test]
    fn cast_apertures_keep_pixels_square_and_eyes_fixed() {
        for id in ["hero", "copper", "nella", "venn", "sela", "asha", "future"] {
            let ratio = if matches!(id, "sela" | "asha") {
                864. / 1181.
            } else {
                1.
            };
            let (focus, r) = crop(id, ratio);
            assert!((r.x * ratio - r.y).abs() < 0.0001);
            assert!(focus.x >= r.x && focus.y >= r.y && focus.x + r.x <= 1. && focus.y + r.y <= 1.);
            if id == "sela" {
                for (x, y) in [(415., 340.), (515., 351.), (441., 502.), (545., 304.)] {
                    assert!(((pos2(x / 864., y / 1181.) - focus) / r).length() < 1.);
                }
            }
            if id == "asha" {
                for (x, y) in [(448.5, 236.0), (512.0, 244.0), (477.0, 315.0)] {
                    assert!(((pos2(x / 864., y / 1181.) - focus) / r).length() < 1.);
                }
            }
            if let Some(im) = matte(
                &format!("art-{id}"),
                &RgbaImage::from_pixel(300, 300, image::Rgba([255; 4])),
            ) {
                assert_eq!(im.get_pixel(0, 0)[3], 0);
                assert_eq!(
                    im.get_pixel((300. * focus.x) as u32, (300. * focus.y) as u32)[3],
                    255
                );
            }
        }
        for tick in 0..1000 {
            let sec = tick as f32 / 60.;
            assert_eq!(ribs("hero", pos2(0.5, 0.5), sec), egui::Vec2::ZERO);
            for id in ["sela", "venn", "nella"] {
                assert_eq!(ribs(id, pos2(0.5, 0.29), sec), egui::Vec2::ZERO);
                let p = ribs(id, pos2(0.5, 0.51), sec);
                assert!(p.length() < 2.2);
            }
        }
        assert_eq!(blink(3.7), 1.);
        assert_eq!(blink(3.7 + 4.43), 1.);
        assert_eq!(blink(3.53), 0.);
    }
}
