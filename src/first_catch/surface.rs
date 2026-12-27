//! The skin detail and copper scales use the same source maps as WebGL.
//! Pack coordinates ahead of skinning so pores and gold thread follow the joint.
use super::{Encounter, Member, path};
use crate::kit;
use bevy::{
    pbr::{ExtendedMaterial, MaterialExtension},
    prelude::*,
    render::render_resource::AsBindGroup,
    shader::ShaderRef,
};
pub(super) type Skin = ExtendedMaterial<StandardMaterial, Fiber>;
#[derive(Asset, AsBindGroup, Reflect, Clone, Debug)]
pub(super) struct Fiber {
    #[uniform(100)]
    params: Vec4,
    #[texture(101)]
    #[sampler(102)]
    detail: Handle<Image>,
    #[texture(103)]
    #[sampler(104)]
    grain: Handle<Image>,
}
impl MaterialExtension for Fiber {
    fn fragment_shader() -> ShaderRef {
        "encounters/first-catch/visitor.wesl".into()
    }
}
pub(super) fn code(name: &str) -> u8 {
    match name {
        "Gilded hand PBR" => 1,
        "Right shin PBR" => 2,
        "Ivory linen PBR" => 3,
        "Venn_PBR" => 4,
        "Nella_PBR" => 5,
        "Clear flint" => 6,
        "Copper scales" => 7,
        "Milled gold" | "Heirloom trim PBR" => 8,
        _ => 0,
    }
}
pub(super) fn attach(w: &mut World, e: Entity, m: StandardMaterial, kind: u8) {
    let mesh = w.get::<Mesh3d>(e).unwrap().0.clone();
    if let Some(mut mesh) = w.resource_mut::<Assets<Mesh>>().get_mut(&mesh)
        && !mesh.contains_attribute(Mesh::ATTRIBUTE_COLOR)
        && let Some(v) = mesh
            .attribute(Mesh::ATTRIBUTE_POSITION)
            .and_then(|a| a.as_float3())
    {
        let data = v
            .iter()
            .map(|&[x, y, z]| [0.50 + x * 0.31, 0.26 + y * 0.32, 0.43 + z * 0.31, 1.])
            .collect::<Vec<_>>();
        mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, data);
    }
    let source = match kind {
        3 => "linen.png",
        4 => "Venn-face.png",
        5 => "Nella-face.png",
        _ => "pores.png",
    };
    let assets = w.resource::<AssetServer>();
    let extension = Fiber {
        params: Vec4::new(kind as f32, 0., 0., 0.),
        detail: assets.load(path(source)),
        grain: assets.load(path("grain.png")),
    };
    let skin = kit::add(w, ExtendedMaterial { base: m, extension });
    w.entity_mut(e)
        .remove::<MeshMaterial3d<StandardMaterial>>()
        .insert(MeshMaterial3d(skin));
}
pub(super) fn expressions(
    scene: Single<&Encounter>,
    models: Query<(&Member, &Transform, &Visibility)>,
    mut materials: ResMut<Assets<Skin>>,
) {
    let p = &scene.play;
    let line = p.caption.map(|(id, end)| {
        let take = &scene.take.speech[id];
        let i = (((p.age - end + take.duration) + 0.018) * 30.).max(0.);
        let sample = |v: &[u8]| {
            let read = |i| v.get(i).copied().unwrap_or(0) as f32 / 255.;
            read(i as usize).lerp(read(i as usize + 1), i.fract())
        };
        (take.actor.as_str(), sample(&take.jaw), sample(&take.shape))
    });
    // Read the active base after retargeting, so the contact shadow stays
    // against the palm when the player looks away from the guided route.
    let active = if p.phase as u32 >= anemoia::collection::Lesson::Reward as u32 {
        "Mint"
    } else {
        "Rose"
    };
    let center = models
        .iter()
        .find(|(m, _, v)| m.id == active && **v != Visibility::Hidden)
        .map_or(Vec3::new(0., -20., 0.), |(_, tr, _)| {
            tr.transform_point(Vec3::NEG_Y * 0.076)
        });
    let mut updates = Vec::with_capacity(4);
    for (id, m) in materials.iter() {
        let old = m.extension.params;
        if old.x == 1. {
            let next = Vec4::new(old.x, center.x, center.y, center.z);
            if old != next {
                updates.push((id, next));
            }
            continue;
        }
        let (actor, shift) = match old.x as i32 {
            4 => ("Venn", 0.32),
            5 => ("Nella", 1.87),
            _ => continue,
        };
        let (_, jaw, round) = line
            .filter(|(who, _, _)| *who == actor)
            .unwrap_or(("", 0., 0.));
        let clock = if p.guided { p.t } else { p.age };
        let at = (clock + shift + 0.22 * (clock * 0.68).sin()).rem_euclid(5.31);
        let blink = 1. - ((at - 2.95).abs() / 0.082).min(1.);
        let next = Vec4::new(old.x, jaw, round, blink);
        if next != old {
            updates.push((id, next));
        }
    }
    for (id, v) in updates {
        if let Some(mut m) = materials.get_mut(id) {
            m.extension.params = v;
        }
    }
}
