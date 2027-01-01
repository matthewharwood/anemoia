use super::{Encounter, Game, Lesson, Member, Take, View, play::Player, take::blend};
use crate::kit;
use bevy::{camera::visibility::NoFrustumCulling, gltf::GltfMaterialName, prelude::*};
use std::{collections::HashMap, f32::consts::FRAC_PI_2};

pub(super) struct Rig {
    pub(super) targets: Vec<(usize, Entity)>,
    membrane: Vec<(f32, Entity)>,
    rings: Vec<Entity>,
}
fn descendants(w: &World, e: Entity, out: &mut Vec<Entity>) {
    if let Some(children) = w.get::<Children>(e) {
        for child in children.iter() {
            out.push(child);
            descendants(w, child, out);
        }
    }
}
fn finish(w: &mut World, e: Entity, id: &str) {
    if w.get::<Mesh3d>(e).is_none() {
        return;
    }
    if matches!(id, "Left" | "Right" | "Venn" | "Walker" | "Nella") {
        // Joint bounds can leave the skin's rest-pose box at full reach.
        w.entity_mut(e).insert(NoFrustumCulling);
    }
    let Some(handle) = w.get::<MeshMaterial3d<StandardMaterial>>(e) else {
        return;
    };
    let Some(mut m) = w
        .resource::<Assets<StandardMaterial>>()
        .get(&handle.0)
        .cloned()
    else {
        return;
    };
    let name = w.get::<GltfMaterialName>(e).map_or("", |s| s.0.as_str());
    let kind = super::surface::code(name);
    match name {
        "Heirloom trim PBR" => {
            m.metallic = 0.48;
            m.perceptual_roughness = 0.68;
            // Each copy keeps its own ribbon even when both share a glTF.
            if let Some(map) = m.base_color_texture.as_ref()
                && let Some(mut img) = w.resource::<Assets<Image>>().get(map).cloned()
                && let Some(pixels) = &mut img.data
            {
                let tint = if id == "Mint" {
                    [0.274, 1., 0.687]
                } else {
                    [1.16, 0.287, 0.331]
                };
                for c in pixels.as_chunks_mut::<4>().0 {
                    let r = c[0] as f32;
                    let ratio = (c[2] as f32 / c[1].max(1) as f32).powf(2.2);
                    let f = ((ratio - 0.387) / 0.43).clamp(0., 1.);
                    let k = f * f * (3. - 2. * f);
                    for i in 0..3 {
                        c[i] = (c[i] as f32).lerp(r * f32::sqrt(tint[i]), k) as u8;
                    }
                }
                m.base_color_texture = Some(kit::add(w, img));
            }
        }
        "Clear flint" => {
            m.alpha_mode = AlphaMode::Opaque;
            m.ior = 1.48;
            m.specular_transmission = 0.98;
            m.thickness = 0.00254;
            m.base_color = Color::srgba(1., 0.895, 0.76, 0.135);
            m.metallic = 0.;
            m.perceptual_roughness = 0.125;
            m.reflectance = 0.87;
            m.double_sided = false;
            m.cull_mode = Some(bevy::render::render_resource::Face::Back);
        }
        "Milled gold" => {
            m.metallic = 0.7;
            m.perceptual_roughness = 0.27;
        }
        "Ivory linen PBR" => {
            m.perceptual_roughness = 0.88;
            m.metallic = 0.;
        }
        "Gilded hand PBR" | "Right shin PBR" => {
            m.double_sided = true;
            m.cull_mode = None;
            m.perceptual_roughness = 0.80;
            m.reflectance = 0.27;
            m.metallic = 0.014;
            m.metallic_roughness_texture = None;
        }
        "Copper scales" => {
            m.double_sided = true;
            m.cull_mode = None;
            m.perceptual_roughness = 0.53;
        }
        "Venn_PBR" | "Nella_PBR" => {
            m.reflectance = 0.36;
            m.perceptual_roughness = 0.66;
        }
        _ => return,
    }
    if kind > 0 {
        super::surface::attach(w, e, m, kind);
        return;
    }
    let mat = kit::add(w, m);
    w.entity_mut(e).insert(MeshMaterial3d(mat));
}
impl Rig {
    pub fn bind(w: &mut World, root: Entity, t: &Take) -> Self {
        let members: Vec<_> = w
            .query::<(Entity, &Member)>()
            .iter(w)
            .filter(|(_, m)| m.root == root)
            .map(|(e, m)| (e, m.id))
            .collect();
        let mut targets = Vec::new();
        let mut membrane = Vec::new();
        for (member, id) in members {
            let mut nodes = Vec::new();
            descendants(w, member, &mut nodes);
            let mut names = HashMap::<String, Entity>::new();
            names.insert("@".into(), member);
            for e in nodes {
                if let Some(n) = w.get::<Name>(e) {
                    names.entry(n.to_string()).or_insert(e);
                    if let Some(band) = n.as_str().strip_prefix("Membrane ")
                        && let Ok(step) = band.parse::<f32>()
                    {
                        membrane.push((t.gate + step / 30., e));
                    }
                }
                finish(w, e, id);
            }
            for (i, c) in t.tracks.iter().enumerate().filter(|(_, c)| c.id == id) {
                if let Some(&e) = names.get(&c.key) {
                    if w.get::<Visibility>(e).is_none() {
                        w.entity_mut(e).insert(Visibility::Inherited);
                    }
                    if matches!(c.key.as_str(), "FootL" | "FootR") {
                        let offset = match id {
                            "Venn" => 2,
                            "Nella" => 4,
                            _ => 0,
                        };
                        w.entity_mut(e).insert(crate::grove::terrain::Sole(
                            offset + usize::from(c.key == "FootR"),
                        ));
                    }
                    targets.push((i, e));
                } else {
                    error!("Missing rig target {id} / {}", c.key)
                }
            }
        }
        info!(
            "First Catch · {} bound channels · {} shell bands",
            targets.len(),
            membrane.len()
        );
        let mut rings = Vec::new();
        let shape = kit::add(w, Mesh::from(Torus::new(0.981, 1.)));
        let glow = kit::add(
            w,
            StandardMaterial {
                base_color: Color::srgba(1., 0.84, 0.72, 0.5),
                emissive: LinearRgba::rgb(410., 222., 92.),
                alpha_mode: AlphaMode::Add,
                ..default()
            },
        );
        for _ in 0..3 {
            rings.push(
                w.spawn((
                    ChildOf(root),
                    Transform::IDENTITY,
                    Visibility::Hidden,
                    Mesh3d(shape.clone()),
                    MeshMaterial3d(glow.clone()),
                ))
                .id(),
            );
        }
        for (at, intensity, color) in [
            ([10.36, 2.55, -5.75], 980., [1., 0.77, 0.49]),
            ([3.45, 2.98, -6.24], 660., [1., 0.91, 0.84]),
        ] {
            w.spawn((
                ChildOf(root),
                Transform::from_translation(Vec3::from_array(at)),
                PointLight {
                    color: Color::srgb_from_array(color),
                    intensity,
                    radius: 0.64,
                    range: 3.84,
                    ..default()
                },
            ));
        }
        Self {
            targets,
            membrane,
            rings,
        }
    }
    pub fn count(&self) -> (usize, usize) {
        (self.targets.len(), self.membrane.len())
    }
}
fn visible(show: bool) -> Visibility {
    if show {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    }
}
fn follow(pose: &mut Transform, from: Transform, v: &View) {
    let swing = v.rotation() * from.rotation.inverse();
    pose.translation = v.position + swing * (pose.translation - from.translation);
    pose.rotation = swing * pose.rotation;
}
fn local_hand(t: &Take, i: usize, at: f32, v: &View) -> Transform {
    let mut hand = t.pose(i, at).0;
    follow(&mut hand, t.root("Eye", at), v);
    hand
}
fn smooth(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}
fn hand_weight(t: f32, left: bool) -> f32 {
    if left {
        return 1.;
    }
    let in_action = |a, b| smooth((t - a) / 0.36) * smooth((b - t) / 0.36);
    1. - in_action(51.74, 54.98) - in_action(68.10, 84.4) - smooth((t - 87.91) / 0.38)
}
// Interpolate idle intervals only after changing to the player's frame.
// Glass, fingers and the insect share a transform all the way back to Venn.
fn live_pose(t: &Take, p: &Player, v: &View, i: usize, time: f32, tilt: f32) -> (Transform, bool) {
    let c = &t.tracks[i];
    let root = c.key == "@";
    let (mut pose, mut show) = t.pose(i, time);
    let stow = if p.phase == Lesson::Complete {
        smooth((p.rest - 0.31) / 0.92)
    } else {
        0.
    };
    let down = v.rotation() * Vec3::new(0.112, -0.599, 0.024) * stow;
    match c.id.as_str() {
        "Left" | "Right" => {
            let left = c.id == "Left";
            let h = hand_weight(time, left).max(smooth((stow - 0.69) / 0.31));
            if root {
                follow(&mut pose, t.root("Eye", time), v);
                if !left {
                    pose.translation += down;
                }
                let loose = blend(&local_hand(t, i, 0., v), &local_hand(t, i, 3.9, v), tilt);
                pose = blend(&pose, &loose, h);
                pose.translation.y += h
                    * (0.0036 * (p.age * 2.52).sin()
                        + p.speed * 0.013 * (p.walk * std::f32::consts::TAU).sin());
            } else if h > 0. {
                let loose = blend(&t.pose(i, 0.).0, &t.pose(i, 3.9).0, tilt);
                pose = blend(&pose, &loose, h);
            }
        }
        "Copper" | "Rose" if root && p.phase == Lesson::Filled => {
            follow(&mut pose, t.root("Eye", time), v)
        }
        "Mint" if root && p.phase == Lesson::Complete => {
            follow(&mut pose, t.root("Eye", time), v);
            pose.translation += down;
            show &= stow < 0.682;
        }
        "Copper" if !root && p.rest > 0. => {
            let side = if c.key.ends_with('L') { 1. } else { -1. };
            let lag = if c.key.starts_with("Hind") { 0.25 } else { 0. };
            let slow = 0.5 + 0.5 * (p.age * 2.05).sin();
            let flutter = 0.5 + 0.5 * (p.age * 26.31 - lag).sin();
            let open = 0.14 + 0.18 * slow + 0.85 * flutter * slow.powi(3);
            pose.rotation = pose
                .rotation
                .slerp(Quat::from_rotation_y(side * open), smooth(p.rest / 0.38));
        }
        "Nella" | "Venn" if !root && p.rest > 0. && matches!(c.key.as_str(), "Head" | "Neck") => {
            let shift = if c.id == "Venn" { 0.49 } else { 2.54 };
            pose.rotation *=
                Quat::from_rotation_x(0.008 * (p.age * 1.84 + shift).sin() * smooth(p.rest / 0.46));
        }
        _ => {}
    }
    (pose, show)
}
pub(super) fn sample(t: &Take, p: &Player, v: &View, i: usize, tilt: f32) -> (Transform, bool) {
    let (mut live, show) = live_pose(t, p, v, i, p.t, tilt);
    if let Some((from, at, span)) = p.anticipation {
        let prior = live_pose(t, p, v, i, from, tilt).0;
        live = blend(&prior, &live, smooth((p.age - at) / span));
    }
    (live, show)
}
pub(super) fn pose(
    set: Single<&Encounter>,
    v: Res<View>,
    g: Res<Game>,
    mut actors: Query<(&mut Transform, &mut Visibility)>,
) {
    let Encounter {
        take: t,
        play: p,
        rig,
    } = *set;
    let time = p.t;
    let delta = t.gate;
    let body = if p.guided { None } else { p.gait.solve(p.age) };
    let tilt = smooth((-v.forward.y - 0.412) / 0.57);
    for &(i, e) in &rig.targets {
        let Ok((mut transform, mut visibility)) = actors.get_mut(e) else {
            continue;
        };
        let c = &t.tracks[i];
        let (pose, show) = if p.guided {
            t.pose(i, time)
        } else if c.id == "Walker" {
            let (mut pose, mut show) = t.pose(i, time);
            if c.key == "@" {
                show = v.forward.y < -0.305;
            }
            if let Some(body) = &body {
                body.apply(&c.key, &mut pose);
            }
            (pose, show)
        } else {
            sample(t, p, &v, i, tilt)
        };
        if *transform != pose {
            *transform = pose;
        }
        let value = visible(show);
        if *visibility != value {
            *visibility = value;
        }
    }
    for &(at, e) in &rig.membrane {
        if let Ok((_, mut vis)) = actors.get_mut(e) {
            let active = visible(time < at);
            if *vis != active {
                *vis = active;
            }
        }
    }
    for (i, &e) in rig.rings.iter().enumerate() {
        if let Ok((mut ring, mut vis)) = actors.get_mut(e) {
            let u = (time - delta - 0.45 - i as f32 * 0.133) / 1.72;
            *vis = visible((0.005..1.).contains(&u) && g.fade < 0.5);
            if (0.005..1.).contains(&u) {
                *ring = Transform::from_xyz(9.57 + 0.39 * u * u, 2.005, -5.75)
                    .with_rotation(Quat::from_rotation_z(FRAC_PI_2))
                    .with_scale(Vec3::splat(1.485 * u));
            }
        }
    }
}
