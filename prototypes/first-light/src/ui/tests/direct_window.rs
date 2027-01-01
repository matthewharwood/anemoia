//! The egui input stage can still report the prior camera viewport on resize.
//! Drive the installed systems without any OS window, graphics or input plugin.
use bevy::{
    camera::{RenderTarget, Viewport},
    prelude::*,
    window::{PrimaryWindow, WindowRef, WindowResolution},
};
use bevy_egui::{EguiInput, EguiOutput, EguiPreUpdateSet, PrimaryEguiContext, egui};

fn rect(width: f32, height: f32) -> egui::Rect {
    egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(width, height))
}

#[derive(Resource, Default)]
struct Seen(Option<egui::Rect>);

fn previous_camera(mut raw: Single<&mut EguiInput>) {
    raw.screen_rect = Some(rect(1440., 900.));
    raw.events = vec![egui::Event::PointerMoved(egui::pos2(810., 535.))];
}

fn begin_pass(raw: Single<&EguiInput>, mut seen: ResMut<Seen>) {
    assert!(matches!(&raw.events[..], [egui::Event::PointerMoved(p)] if *p==egui::pos2(810.,535.)));
    seen.0 = raw.screen_rect;
}

fn fixture() -> (App, Entity, Entity) {
    let mut app = App::new();
    crate::ui::plugin(&mut app);
    app.init_resource::<Seen>()
        .configure_sets(
            PreUpdate,
            (EguiPreUpdateSet::ProcessInput, EguiPreUpdateSet::BeginPass).chain(),
        )
        .add_systems(
            PreUpdate,
            previous_camera.in_set(EguiPreUpdateSet::ProcessInput),
        )
        .add_systems(PreUpdate, begin_pass.in_set(EguiPreUpdateSet::BeginPass));
    let window = app
        .world_mut()
        .spawn((Window::default(), PrimaryWindow))
        .id();
    let camera = app
        .world_mut()
        .spawn((Camera::default(), PrimaryEguiContext))
        .id();
    (app, window, camera)
}

fn observe(app: &mut App, window: Entity, w: u32, h: u32) -> egui::Rect {
    app.world_mut()
        .get_mut::<Window>(window)
        .unwrap()
        .resolution = WindowResolution::new(w, h);
    app.world_mut().resource_mut::<Seen>().0 = None;
    app.world_mut().run_schedule(PreUpdate);
    app.world().resource::<Seen>().0.unwrap()
}

#[test]
fn first_direct_pass_uses_this_window_before_camera_catches_up() {
    let (mut app, window, camera) = fixture();
    for (width, height) in [
        (1440, 900),
        (1472, 900),
        (1440, 900),
        (1600, 828),
        (1440, 900),
        (1473, 900),
        (1440, 901),
    ] {
        assert_eq!(
            observe(&mut app, window, width, height),
            rect(width as f32, height as f32)
        );
    }
    app.world_mut()
        .get_mut::<EguiOutput>(camera)
        .unwrap()
        .pixels_per_point = 2.;
    assert_eq!(observe(&mut app, window, 1600, 828), rect(800., 414.));
    app.world_mut()
        .get_mut::<EguiOutput>(camera)
        .unwrap()
        .pixels_per_point = 1.5;
    assert_eq!(observe(&mut app, window, 1440, 900), rect(960., 600.));
}

#[test]
fn preserve_image_and_non_primary_or_partial_camera_layouts() {
    let (mut app, window, camera) = fixture();
    let prev = rect(1440., 900.);
    let other = app.world_mut().spawn(Window::default()).id();
    for target in [
        RenderTarget::Image(Handle::<Image>::default().into()),
        RenderTarget::Window(WindowRef::Entity(other)),
    ] {
        app.world_mut().entity_mut(camera).insert(target);
        assert_eq!(observe(&mut app, window, 1600, 828), prev);
    }
    app.world_mut()
        .entity_mut(camera)
        .insert(RenderTarget::default());
    app.world_mut().get_mut::<Camera>(camera).unwrap().viewport = Some(Viewport::default());
    assert_eq!(observe(&mut app, window, 1600, 828), prev);
    app.world_mut().get_mut::<Camera>(camera).unwrap().viewport = None;
    app.world_mut().get_mut::<Camera>(camera).unwrap().is_active = false;
    assert_eq!(observe(&mut app, window, 1600, 828), prev);
    app.world_mut().get_mut::<Camera>(camera).unwrap().is_active = true;
    app.world_mut().entity_mut(window).remove::<PrimaryWindow>();
    assert_eq!(observe(&mut app, window, 1600, 828), prev);
}

#[test]
fn invalid_pixels_per_point_keeps_the_existing_egui_bounds() {
    let (mut app, window, camera) = fixture();
    for pp in [0., -1., f32::NAN, f32::INFINITY] {
        app.world_mut()
            .get_mut::<EguiOutput>(camera)
            .unwrap()
            .pixels_per_point = pp;
        assert_eq!(observe(&mut app, window, 1472, 900), rect(1440., 900.));
    }
}

fn texture_client(compat: bool) -> (App, Entity, Entity, Handle<Image>) {
    use crate::presentation::output::Offscreen;
    let (mut app, window, camera) = fixture();
    app.init_resource::<bevy_egui::input::WindowToEguiContextMap>()
        .init_resource::<Assets<Image>>();
    if compat {
        app.add_plugins(crate::compat::plugin);
    } else {
        crate::presentation::output::bind_input(&mut app);
    }
    let texture = app
        .world_mut()
        .resource_mut::<Assets<Image>>()
        .add(Image::default());
    app.insert_resource(Offscreen(texture.clone()));
    app.world_mut()
        .entity_mut(camera)
        .insert(RenderTarget::Image(texture.clone().into()));
    (app, window, camera, texture)
}

#[test]
fn first_matching_texture_pass_uses_the_client_without_unlocking_input() {
    let (mut app, window, camera, texture) = texture_client(true);
    for (w, h, pp) in [
        (1440, 900, 1.),
        (1472, 900, 1.),
        (1440, 900, 1.),
        (1600, 828, 1.),
        (1440, 900, 2.),
        (1473, 900, 1.5),
        (1440, 901, 1.),
    ] {
        app.world_mut()
            .get_mut::<EguiOutput>(camera)
            .unwrap()
            .pixels_per_point = pp;
        let current = observe(&mut app, window, w, h);
        let size = UVec2::new(w, h);
        assert_eq!(
            app.world()
                .resource::<Assets<Image>>()
                .get(&texture)
                .unwrap()
                .size(),
            size
        );
        assert_eq!(current, rect(w as f32 / pp, h as f32 / pp));
        let mut frame = app.world_mut().resource_mut::<crate::compat::Frame>();
        assert!(frame.painted(size, false));
        assert!(frame.waiting());
    }
}

#[test]
fn preserve_unrelated_scaled_partial_or_missing_texture_bounds() {
    let (mut app, window, camera, texture) = texture_client(true);
    let prev = rect(1440., 900.);
    let other = app
        .world_mut()
        .resource_mut::<Assets<Image>>()
        .add(Image::default());
    let mut scaled = bevy::camera::ImageRenderTarget::from(texture.clone());
    scaled.scale_factor = 2.;
    for target in [
        RenderTarget::Image(other.into()),
        RenderTarget::Image(scaled),
    ] {
        app.world_mut().entity_mut(camera).insert(target);
        assert_eq!(observe(&mut app, window, 1600, 828), prev);
    }
    app.world_mut()
        .entity_mut(camera)
        .insert(RenderTarget::Image(texture.clone().into()));
    app.world_mut().get_mut::<Camera>(camera).unwrap().viewport = Some(Viewport::default());
    assert_eq!(observe(&mut app, window, 1600, 828), prev);
    app.world_mut().get_mut::<Camera>(camera).unwrap().viewport = None;
    app.world_mut()
        .resource_mut::<Assets<Image>>()
        .remove(&texture);
    assert_eq!(observe(&mut app, window, 1600, 828), prev);
}

#[test]
fn batch_target_and_late_extent_mismatch_keep_the_original_camera_bounds() {
    let (mut app, window, _, texture) = texture_client(true);
    let prev = rect(1440., 900.);
    app.add_systems(
        PreUpdate,
        (move |mut images: ResMut<Assets<Image>>| {
            let mut image = images.get_mut(&texture).unwrap();
            let mut extent = image.texture_descriptor.size;
            extent.width = 1472;
            image.resize(extent);
        })
        .in_set(EguiPreUpdateSet::ProcessInput),
    );
    assert_eq!(observe(&mut app, window, 1600, 828), prev);
    let (mut app, window, _, _) = texture_client(false);
    // A batch target has no compatibility window. Its own extent may match
    // by coincidence and must keep the camera's original bounds.
    assert_eq!(observe(&mut app, window, 1472, 828), prev);
}
