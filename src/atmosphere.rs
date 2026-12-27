//! Light transport through a baked, tree-shadowed medium, before temporal resolve.
use bevy::{
    core_pipeline::{
        Core3dSystems, FullscreenShader,
        fullscreen_material::{FullscreenMaterial, FullscreenMaterialPlugin},
        prepass::ViewPrepassTextures,
        schedule::Core3d,
        tonemapping::tonemapping,
    },
    ecs::{schedule::ScheduleConfigs, system::BoxedSystem},
    prelude::*,
    render::{
        RenderApp, RenderStartup,
        extract_component::{
            ComponentUniforms, DynamicUniformIndex, ExtractComponent, ExtractComponentPlugin,
            UniformComponentPlugin,
        },
        render_resource::{
            binding_types::{sampler, texture_2d, texture_3d, texture_depth_2d, uniform_buffer},
            *,
        },
        renderer::{RenderContext, RenderDevice, RenderQueue, ViewQuery},
        view::ViewTarget,
    },
};

pub fn plugin(app: &mut App) {
    app.add_plugins((
        ExtractComponentPlugin::<Air>::default(),
        UniformComponentPlugin::<Air>::default(),
        FullscreenMaterialPlugin::<Grade>::default(),
    ));
    app.sub_app_mut(RenderApp)
        .add_systems(RenderStartup, init)
        .add_systems(
            Core3d,
            integrate
                .after(Core3dSystems::MainPass)
                .before(Core3dSystems::EarlyPostProcess),
        );
}

#[derive(Component, Default, Clone, Copy, ExtractComponent, ShaderType)]
#[extract_app(RenderApp)]
pub struct Air {
    eye: Vec4,
    forward: Vec4,
    right: Vec4,
    up: Vec4,
}
impl Air {
    pub fn with_clearing(mut self, on: bool) -> Self {
        self.up.w = f32::from(on as u8);
        self
    }
    pub fn new(camera: &Transform, aspect: f32, t: f32, fov: f32) -> Self {
        let s = (fov * 0.5).tan();
        Self {
            eye: camera.translation.extend(t),
            forward: camera.forward().extend(crate::camera::NEAR),
            right: (*camera.right() * s * aspect).extend(0.),
            up: (*camera.up() * s).extend(0.),
        }
    }
}

/// Fits and applies residual color in display space, after HDR lens effects.
#[derive(Component, Default, Clone, Copy, ExtractComponent, ShaderType)]
#[extract_app(RenderApp)]
pub struct Grade {
    pub intensity: f32,
}
impl FullscreenMaterial for Grade {
    fn fragment_shader() -> bevy::shader::ShaderRef {
        "shaders/grade.wgsl".into()
    }
    fn schedule_configs(system: ScheduleConfigs<BoxedSystem>) -> ScheduleConfigs<BoxedSystem> {
        system.in_set(Core3dSystems::PostProcess).after(tonemapping)
    }
}

fn mist(p: Vec3) -> Vec4 {
    let Vec3 { x, y, z } = p;
    let ray = x - 0.75 * y;
    let cross = z + 0.5 * y;
    let mut light = 1.;
    for &(tx, tz, r) in crate::grove::trees::trunks() {
        let d = (tx - x) * 0.83205 - (tz - z) * 0.5547;
        if d > 0. && d < (13. - y) * 0.9 {
            let perp = ((tx - x) * 0.5547 + (tz - z) * 0.83205).abs();
            light *= 0.35 + 0.65 * ((perp - r * 0.69) / (0.25 + d * 0.07)).clamp(0., 1.);
        }
    }
    let n = (ray * 1.6 + cross * 1.23).sin() * 0.45
        + (ray * 3.8 - cross * 0.7).cos() * 0.35
        + (ray * 8. + cross * 2.3).sin() * 0.2;
    let phase = (ray * 1.65 + cross * 0.64) + 0.21 * n;
    let spectrum = Vec3::new(phase.sin(), (phase - 2.1).sin(), (phase + 2.1).sin());
    let veil = (-(x * 0.19).powi(2) - ((z + 9.) * 0.23).powi(2)).exp();
    let mist = ((x * 0.87 + z * 0.44).sin() + (y * 2.3 + z * 1.1).cos()) * 0.12;
    let hue = Vec3::new(0.62, 0.52, 0.69)
        + Vec3::new(0.085, 0.07, 0.075) * veil
        + spectrum * 0.39
        + Vec3::new(0.08, -0.05, -0.11) * (y * 1.64 + mist).cos();
    let energy = (0.43 + 0.45 * light + n * 0.4 * light) * (1. + 0.095 * y.clamp(0., 8.));
    let density = 0.22 + 0.42 * veil + 0.11 * n + 0.18 * (-(y * 0.9).powi(2)).exp() + 0.09 * mist;
    (hue * energy * 0.65).extend(density)
}

/// A narrow bank of mist disperses the key light into a spectrum, beside a broad warm shaft.
/// Both only vary across the sun's direction. Roots keep the faint edges precise in 8 bits.
fn beam(u: f32, v: f32) -> Vec3 {
    let center = u - 0.52 * v + 1.52 + 0.07 * (u * 2.24 + v * 1.54).sin();
    let band = 0.49 * (-0.36 * (v + 6.35).powi(2) - 2.2 * center * center).exp();
    let hue = 0.502 + 0.497 * (Vec3::new(1.56, -0.53, -2.62) + center * 4.3).cos();
    let warmth = (-3.8 * (u + 1.47).powi(2) - 0.6 * (v + 7.6).powi(2)).exp();
    let grain = 0.84 + 0.15 * (13. * u + 0.52 * v).sin() + 0.11 * (19.6 * u - 0.63 * v).sin();
    let light = band * hue.powf(1.5) + warmth * grain * Vec3::new(0.83, 0.45, 0.33);
    (light / 1.5).sqrt()
}

const FIELD: UVec3 = UVec3::new(160, 56, 160);
const BEAMS: UVec3 = UVec3::new(512, 256, 1);
const CUBE: UVec3 = UVec3::splat(33);
pub const FIELD_BYTES: usize = (FIELD.x * FIELD.y * FIELD.z * 4) as usize;

fn texels(size: UVec3, color: impl Fn(Vec3) -> Vec4) -> Vec<u8> {
    let mut data = Vec::with_capacity(4 * size.element_product() as usize);
    for z in 0..size.z {
        for y in 0..size.y {
            for x in 0..size.x {
                let texel = color(UVec3::new(x, y, z).as_vec3());
                data.extend(texel.to_array().map(|c| (c * 255. + 0.5) as u8));
            }
        }
    }
    data
}
pub fn bake() -> Vec<u8> {
    texels(FIELD, |p| {
        mist(p / (FIELD.as_vec3() - 1.) * Vec3::new(46., 16., 46.) - Vec3::new(23., 2., 23.))
    })
}

fn beam_field() -> Vec<u8> {
    texels(BEAMS, |p| {
        beam((p.x + 0.5) / 32. - 13., (p.y + 0.5) / 16. - 14.5).extend(1.)
    })
}
fn grade_field() -> Vec<u8> {
    texels(CUBE, |p| {
        let c = p / 32.;
        let green = (c.y - c.x.max(c.z)).max(0.);
        let graded = c * Vec3::new(1.025, 1.065, 0.94);
        (graded + green * Vec3::new(-0.13, 0.011, 0.19)).extend(1.)
    })
}
pub fn export(out: &crate::web_bake::Bake) -> std::io::Result<()> {
    out.bytes("beams.rgba", &beam_field())?;
    out.bytes("grade.rgba", &grade_field())
}

#[derive(Resource)]
struct Medium {
    layout: BindGroupLayoutDescriptor,
    pipeline: CachedRenderPipelineId,
    sampler: Sampler,
    mist: TextureView,
    beams: TextureView,
    grade: TextureView,
}
fn init(
    mut commands: Commands,
    device: Res<RenderDevice>,
    queue: Res<RenderQueue>,
    assets: Res<AssetServer>,
    fullscreen: Res<FullscreenShader>,
    cache: Res<PipelineCache>,
) {
    // Keep non-grove cards usable even if a work-in-progress bake is missing.
    let baked = std::fs::read(anemoia::author::assets_root().join("cards/air.bin"));
    let Some(fog) = baked.ok().filter(|data| data.len() == FIELD_BYTES) else {
        return;
    };
    let volume = |size: UVec3, data: Vec<u8>| {
        device
            .create_texture_with_data(
                &queue,
                &TextureDescriptor {
                    label: Some("Grove field"),
                    size: Extent3d {
                        width: size.x,
                        height: size.y,
                        depth_or_array_layers: size.z,
                    },
                    mip_level_count: 1,
                    sample_count: 1,
                    dimension: TextureDimension::D3,
                    format: TextureFormat::Rgba8Unorm,
                    usage: TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST,
                    view_formats: &[],
                },
                default(),
                &data,
            )
            .create_view(&default())
    };
    let linear = TextureSampleType::Float { filterable: true };
    let layout = BindGroupLayoutDescriptor::new(
        "Atmosphere",
        &BindGroupLayoutEntries::sequential(
            ShaderStages::FRAGMENT,
            (
                texture_2d(linear),
                texture_depth_2d(),
                sampler(SamplerBindingType::Filtering),
                texture_3d(linear),
                texture_3d(linear),
                texture_3d(linear),
                uniform_buffer::<Air>(true),
            ),
        ),
    );
    commands.insert_resource(Medium {
        pipeline: cache.queue_render_pipeline(RenderPipelineDescriptor {
            label: Some("Grove atmospheric scattering".into()),
            layout: vec![layout.clone()],
            vertex: fullscreen.to_vertex_state(),
            fragment: Some(FragmentState {
                shader: assets.load("shaders/air.wgsl"),
                targets: vec![Some(TextureFormat::Rgba16Float.into())],
                ..default()
            }),
            ..default()
        }),
        layout,
        sampler: device.create_sampler(&SamplerDescriptor {
            mag_filter: FilterMode::Linear,
            min_filter: FilterMode::Linear,
            ..default()
        }),
        mist: volume(FIELD, fog),
        beams: volume(BEAMS, beam_field()),
        grade: volume(CUBE, grade_field()),
    });
}

fn integrate(
    view: ViewQuery<(&ViewTarget, &ViewPrepassTextures, &DynamicUniformIndex<Air>), With<Air>>,
    medium: If<Res<Medium>>,
    cache: Res<PipelineCache>,
    device: Res<RenderDevice>,
    uniforms: Res<ComponentUniforms<Air>>,
    mut ctx: RenderContext,
) {
    let (target, prepass, index) = view.into_inner();
    let (Some(pipeline), Some(depth), Some(air)) = (
        cache.get_render_pipeline(medium.pipeline),
        prepass.depth_only_view(),
        uniforms.uniforms().binding(),
    ) else {
        return;
    };
    let pair = target.post_process_write();
    let group = device.create_bind_group(
        "Atmosphere",
        &cache.get_bind_group_layout(&medium.layout),
        &BindGroupEntries::sequential((
            pair.source,
            depth,
            &medium.sampler,
            &medium.mist,
            &medium.beams,
            &medium.grade,
            air,
        )),
    );
    let mut pass = ctx
        .command_encoder()
        .begin_render_pass(&RenderPassDescriptor {
            label: Some("Grove"),
            color_attachments: &[Some(RenderPassColorAttachment {
                view: pair.destination,
                depth_slice: None,
                resolve_target: None,
                ops: Operations::default(),
            })],
            ..default()
        });
    pass.set_pipeline(pipeline);
    pass.set_bind_group(0, &group, &[index.index()]);
    pass.draw(0..3, 0..1);
}
