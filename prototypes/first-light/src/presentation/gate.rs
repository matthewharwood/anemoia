//! Transition is attached to the real camera so it also runs on the compatibility target.
use super::*;
use bevy::{render::render_resource::AsBindGroup, shader::ShaderRef};

#[derive(Asset, AsBindGroup, Reflect, Debug, Clone)]
struct Threshold {
    #[uniform(0)]
    phase: Vec4,
}
impl Material for Threshold {
    fn fragment_shader() -> ShaderRef {
        "shaders/threshold.wesl".into()
    }
    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Blend
    }
}
pub fn plugin(app: &mut App) {
    app.add_plugins(MaterialPlugin::<Threshold>::default())
        .add_systems(Startup, spawn.after(setup))
        .add_systems(Update, sweep.after(camera));
}
fn spawn(
    mut commands: Commands,
    eye: Single<Entity, With<Eye>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<Threshold>>,
) {
    commands.spawn((
        ChildOf(*eye),
        Mesh3d(meshes.add(Rectangle::new(1., 1.))),
        MeshMaterial3d(materials.add(Threshold { phase: Vec4::ZERO })),
        Transform::from_xyz(0., 0., -0.11),
        Visibility::Hidden,
        NotShadowCaster,
        NotShadowReceiver,
    ));
}
fn sweep(
    play: Res<Play>,
    eye: Single<&Projection, With<Eye>>,
    mut materials: ResMut<Assets<Threshold>>,
    mut plane: Single<(&mut Transform, &MeshMaterial3d<Threshold>, &mut Visibility)>,
) {
    let (tr, mat, vis) = &mut *plane;
    let Some(door) = play.passage.as_ref() else {
        **vis = Visibility::Hidden;
        return;
    };
    let Projection::Perspective(view) = *eye else {
        return;
    };
    let scale = 0.225 * (view.fov * 0.5).tan();
    tr.scale = Vec3::new(view.aspect_ratio * scale, scale, 1.);
    if let Some(mut g) = materials.get_mut(&mat.0) {
        g.phase = Vec4::new(door.coverage(), view.aspect_ratio, door.time, 0.);
    }
    **vis = Visibility::Visible;
}
