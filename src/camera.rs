//! One camera and one listener for the whole world. Cards only change its lens and its air.
use crate::{atmosphere::Air, player::View, runtime, validation::Run};
use bevy::{
    anti_alias::taa::TemporalAntiAliasing,
    camera::{Hdr, RenderTarget},
    core_pipeline::tonemapping::Tonemapping,
    pbr::{
        ScreenSpaceAmbientOcclusion as AmbientOcclusion,
        ScreenSpaceAmbientOcclusionQualityLevel as Quality,
    },
    post_process::{
        bloom::Bloom,
        dof::{DepthOfField, DepthOfFieldMode},
    },
    prelude::*,
    render::render_resource::{TextureFormat, TextureUsages},
};

pub const FOV: f32 = 1.12;
pub const NEAR: f32 = 0.035;
/// The offscreen target matches the full built-in display.
pub const PANEL: UVec2 = UVec2::new(3456, 2234);

#[derive(Component)]
pub struct MainEye;
/// Black bars that crop the replay to the portrait source frame.
#[derive(Component)]
struct Gate;
#[derive(Resource)]
pub struct Panel(pub Handle<Image>);

pub fn plugin(app: &mut App) {
    app.add_systems(Startup, setup)
        .add_systems(Update, photograph.after(runtime::interact));
}

pub(crate) fn optics() -> (Bloom, DepthOfField) {
    (
        Bloom {
            intensity: 0.083,
            ..Bloom::NATURAL
        },
        DepthOfField {
            mode: DepthOfFieldMode::Bokeh,
            sensor_height: 0.028,
            max_circle_of_confusion_diameter: 50.,
            max_depth: 28.,
            ..default()
        },
    )
}

fn setup(mut commands: Commands, run: Res<Run>, mut images: ResMut<Assets<Image>>) {
    let (bloom, dof) = optics();
    let mut eye = commands.spawn((
        MainEye,
        Camera3d::default(),
        // Two slices are a third cheaper than the default and look the same after the resolve.
        AmbientOcclusion {
            quality_level: Quality::Custom {
                slice_count: 2,
                samples_per_slice_side: 3,
            },
            ..default()
        },
        Hdr,
        Msaa::Off,
        TemporalAntiAliasing::default(),
        Tonemapping::TonyMcMapface,
        bloom,
        dof,
        SpatialListener::new(0.19),
    ));
    if run.panel() || run.lesson_check {
        let size = if run.lesson_check {
            UVec2::new(1920, 1200)
        } else {
            PANEL
        };
        let mut panel = Image::new_target_texture(
            size.x,
            size.y,
            TextureFormat::Rgba8Unorm,
            Some(TextureFormat::Rgba8UnormSrgb),
        );
        panel.texture_descriptor.usage |= TextureUsages::COPY_SRC;
        let panel = images.add(panel);
        eye.insert((
            RenderTarget::Image(panel.clone().into()),
            bevy::camera::ShadowLodOrigin,
        ));
        commands.insert_resource(Panel(panel));
    }
    for (left, right) in [(px(0.), Val::Auto), (Val::Auto, px(0.))] {
        commands.spawn((
            Gate,
            Node {
                position_type: PositionType::Absolute,
                left,
                right,
                height: percent(100.),
                width: px(0.),
                ..default()
            },
            BackgroundColor(Color::BLACK),
        ));
    }
}

type EyeComponents<'a> = (
    &'a mut Transform,
    &'a mut DepthOfField,
    &'a mut TemporalAntiAliasing,
    &'a mut Projection,
    Option<&'a mut Air>,
);

fn photograph(
    v: Res<View>,
    run: Res<Run>,
    window: Single<&Window>,
    mut gates: Query<&mut Node, With<Gate>>,
    mut camera: Single<EyeComponents<'_>, With<MainEye>>,
    time: Res<Time>,
) {
    let (pose, dof, taa, projection, air) = &mut *camera;
    if run.lesson()
        && let Projection::Perspective(lens) = &mut **projection
    {
        lens.fov = v.fov;
    }
    pose.translation = v.position;
    pose.rotation = v.rotation();
    dof.aperture_f_stops = v.aperture;
    dof.focal_distance = v.focus;
    if v.cut {
        taa.reset = true;
    }
    if let Some(air) = air {
        let frame = if run.panel() {
            PANEL.as_vec2()
        } else {
            window.size()
        };
        **air =
            Air::new(pose, frame.x / frame.y, v.clock(&time), v.fov).with_clearing(run.lesson());
    }
    let mut width = px(0.);
    if v.replay.is_some() && !run.lesson() {
        width = px((window.width() - window.height() * 9. / 16.).max(0.) / 2.);
    }
    for mut gate in &mut gates {
        if gate.width != width {
            gate.width = width;
        }
    }
}
