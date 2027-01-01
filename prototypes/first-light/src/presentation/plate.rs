//! Small transparent plates for the guide and the equipment page. Project
//! the very same triangles as the battle into an orthographic depth buffer
//! once per selection. This also works in the compatibility renderer without
//! changing the play camera, spawning a second scene or needing art exports.
use super::*;
use bevy::math::Affine3A;
use bevy_egui::egui::{self, Color32, ColorImage, TextureHandle};
use first_light::Stop;
const SIZE: usize = 512;
type Face = ([Vec3; 3], Color32);

fn draw(batch: &Batch, motion: Affine3A, glow: bool, out: &mut Vec<Face>) {
    let sun = Vec3::new(-0.48, 0.74, 0.47).normalize();
    for (tri, col) in batch
        .p
        .as_chunks::<3>()
        .0
        .iter()
        .zip(batch.colors.as_chunks::<3>().0)
    {
        let abc = std::array::from_fn(|i| motion.transform_point3(Vec3::from_array(tri[i])));
        let [a, b, c] = abc;
        let n = (b - a).cross(c - a).normalize_or_zero();
        let n = if n.z < 0. { -n } else { n };
        let key = n.dot(sun).max(0.);
        let rim = (1. - n.z).powi(3);
        let lit = if glow {
            Vec3::splat(1.55)
        } else {
            Vec3::new(0.43, 0.47, 0.62) + Vec3::new(0.91, 0.82, 0.68) * key
        };
        let rgb =
            Vec3::new(col[0][0], col[0][1], col[0][2]) * lit + Vec3::new(0.096, 0.058, 0.046) * rim;
        let srgb = Color::linear_rgb(rgb.x, rgb.y, rgb.z)
            .to_srgba()
            .to_u8_array();
        out.push((abc, Color32::from_rgb(srgb[0], srgb[1], srgb[2])));
    }
}
fn raster(faces: Vec<Face>) -> ColorImage {
    let (mut min, mut max) = (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN));
    for (tri, _) in &faces {
        for &p in tri {
            min = min.min(p);
            max = max.max(p);
        }
    }
    let center = (min + max) * 0.5;
    let scale = (SIZE - 12) as f32 / (max - min).truncate().max_element().max(0.01);
    let mut pixels = vec![Color32::TRANSPARENT; SIZE * SIZE];
    let mut depth = vec![f32::NEG_INFINITY; SIZE * SIZE];
    for (tri, color) in faces {
        let [a, b, c] = tri.map(|p| {
            let p = (p - center) * scale;
            Vec3::new(0.5 * SIZE as f32 + p.x, 0.5 * SIZE as f32 - p.y, p.z)
        });
        let low = a.min(b).min(c).as_uvec3();
        let high = a.max(b).max(c).ceil().as_uvec3();
        let ab = b - a;
        let ac = c - a;
        let area = ab.truncate().perp_dot(ac.truncate());
        if area.abs() < 0.001 {
            continue;
        }
        for y in low.y..high.y.min(SIZE as u32) {
            for x in low.x..high.x.min(SIZE as u32) {
                let p = Vec2::new(x as f32 + 0.5, y as f32 + 0.5) - a.truncate();
                let u = p.perp_dot(ac.truncate()) / area;
                let v = ab.truncate().perp_dot(p) / area;
                if u < 0. || v < 0. || u + v > 1. {
                    continue;
                }
                let z = a.z + ab.z * u + ac.z * v;
                let i = y as usize * SIZE + x as usize;
                if z > depth[i] {
                    pixels[i] = color;
                    depth[i] = z;
                }
            }
        }
    }
    ColorImage::new([SIZE, SIZE], pixels)
}

pub(crate) fn illustration(p: &Play, key: &str, who: Option<Person>) -> ColorImage {
    let f = &p.data.look.forms[key];
    let winged = matches!(f.shape.as_str(), "moth" | "louse");
    let mut faces = vec![];
    let angle = if who.is_some() {
        0.24
    } else if winged {
        0.44
    } else {
        -0.76
    };
    let rotation = Quat::from_rotation_x(if who.is_some() { 0.08 } else { 0.25 })
        * Quat::from_rotation_y(angle);
    let mut model = |mesh: Model, pose: Transform| {
        let motion = Affine3A::from_rotation_translation(
            rotation * pose.rotation,
            rotation * pose.translation,
        );
        draw(&mesh.solid, motion, false, &mut faces);
        draw(&mesh.glow, motion, true, &mut faces);
    };
    if let Some(id) = who.filter(|&id| id != Person::Copper) {
        model(actors::fighter(f), Transform::IDENTITY);
        for side in [-1., 1.] {
            model(actors::boot(id, &p.game), actors::step(side, 0., 0.));
        }
        model(actors::kit(id, &p.game, &p.data), Transform::IDENTITY);
        model(
            actors::weapon(id, &p.game, &p.data),
            actors::grip(id, &p.game, &p.data, 0., 0.),
        );
    } else {
        model(actors::model(f), Transform::IDENTITY);
    }
    if winged {
        for side in [-1., 1.] {
            model(
                actors::wing(f, side),
                Transform::from_translation(Vec3::Y * if f.shape == "moth" { 1.27 } else { 1.66 }),
            );
        }
    }
    raster(faces)
}
/// Miniature of the landmark as seen on this crossing. Only the last
/// selection is retained so browsing the book cannot grow the atlas.
pub(crate) fn keepsake(ctx: &egui::Context, stop: Stop) -> TextureHandle {
    let id = egui::Id::new("window roads miniature");
    if let Some((stamp, texture)) = ctx.data(|d| d.get_temp::<(Stop, TextureHandle)>(id))
        && stamp == stop
    {
        return texture;
    }
    let model = streets::landmark(stop.street, stop.step);
    let pose = Affine3A::from_rotation_translation(
        Quat::from_rotation_x(0.18) * Quat::from_rotation_y(0.27),
        Vec3::ZERO,
    );
    let mut faces = Vec::new();
    draw(&model.solid, pose, false, &mut faces);
    draw(&model.glow, pose, true, &mut faces);
    let texture = ctx.load_texture(
        "Road miniature",
        raster(faces),
        egui::TextureOptions::LINEAR,
    );
    ctx.data_mut(|d| d.insert_temp(id, (stop, texture.clone())));
    texture
}

/// Keep at most the last outfit and the last creature. Do not cache every
/// possible combination of evolving gear or content revisions.
pub fn image(ctx: &egui::Context, p: &Play, key: &str, who: Option<Person>) -> TextureHandle {
    let id = egui::Id::new(("plate", who.is_some()));
    let outfit = who.map(|a| (p.game.role(&p.data, a), &p.game.members[&a].kit));
    let signature = format!("{}:{}:{outfit:?}", p.revision, key);
    if let Some((stamp, texture)) = ctx.data(|d| d.get_temp::<(String, TextureHandle)>(id))
        && stamp == signature
    {
        return texture;
    }
    let tex = ctx.load_texture(
        "Field plate",
        illustration(p, key, who),
        egui::TextureOptions::LINEAR,
    );
    ctx.data_mut(|d| d.insert_temp(id, (signature, tex.clone())));
    tex
}
