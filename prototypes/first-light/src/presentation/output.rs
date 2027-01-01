//! Shared texture target for Windows compatibility presentation and batch stills.
use bevy::prelude::*;
/// Render the same camera and egui pass to a texture without a swapchain.
#[derive(Resource)]
pub struct Offscreen(pub Handle<Image>);

pub fn target(app: &mut App, size: (u32, u32), bgra: bool) {
    use bevy::render::render_resource::{TextureFormat, TextureUsages};
    let format = if bgra {
        TextureFormat::Bgra8UnormSrgb
    } else {
        TextureFormat::Rgba8UnormSrgb
    };
    let mut image = Image::new_target_texture(size.0, size.1, format, None);
    image.texture_descriptor.usage |= TextureUsages::COPY_SRC;
    let handle = app.world_mut().resource_mut::<Assets<Image>>().add(image);
    app.insert_resource(Offscreen(handle));
    // Without a swapchain there is no frame-latency limit. Wait for each
    // submitted frame so that the CPU cannot queue unbounded GPU work.
    use bevy::render::{Render, RenderApp, RenderSystems};
    app.sub_app_mut(RenderApp)
        .add_systems(Render, finish_frame.after(RenderSystems::Render));
}
fn finish_frame(device: Res<bevy::render::renderer::RenderDevice>) {
    device
        .poll(bevy::render::render_resource::PollType::wait_indefinitely())
        .expect("Failed to finish offscreen frame");
}

use bevy_egui::{EguiPreUpdateSet, PrimaryEguiContext, input::WindowToEguiContextMap};

/// Texture-backed input shares the same client-to-egui wiring in the
/// interactive Windows renderer and isolated no-window acceptance runs.
pub fn bind_input(app: &mut App) {
    app.add_systems(
        PreUpdate,
        bind.after(EguiPreUpdateSet::InitContexts)
            .before(EguiPreUpdateSet::ProcessInput),
    );
}
fn bind(
    window: Single<(Entity, &Window)>,
    context: Single<Entity, With<PrimaryEguiContext>>,
    mut map: ResMut<WindowToEguiContextMap>,
    target: Res<Offscreen>,
    mut images: ResMut<Assets<Image>>,
) {
    let (id, w) = *window;
    // Input for an image target needs the window-to-context mapping that
    // egui usually derives from a camera's Window target.
    let context = *context;
    if map.context_to_window.get(&context) != Some(&id) {
        map.window_to_contexts
            .entry(id)
            .or_default()
            .insert(context);
        map.context_to_window.insert(context, id);
    }
    let size = w.physical_size();
    if size.min_element() > 0 && images.get(&target.0).is_some_and(|im| im.size() != size) {
        let mut image = images.get_mut(&target.0).unwrap();
        let mut extent = image.texture_descriptor.size;
        extent.width = size.x;
        extent.height = size.y;
        image.resize(extent);
    }
}
