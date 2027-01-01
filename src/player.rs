use crate::{
    cards::Current,
    grove::{fern::HERO, terrain, trees::trunks},
    runtime::{Advance, free},
    validation::Run,
};
use anemoia::world::{Card, Entry, Scene};
use bevy::{
    input::mouse::AccumulatedMouseMotion,
    prelude::*,
    window::{CursorGrabMode, CursorOptions},
};

pub fn plugin(app: &mut App) {
    app.init_resource::<View>()
        .init_resource::<Path>()
        .insert_resource(Time::<Fixed>::from_hz(120.))
        .add_systems(
            PreUpdate,
            (controls, animate)
                .chain()
                .after(Advance)
                .run_if(free)
                .run_if(crate::first_catch::legacy),
        )
        .add_systems(
            FixedUpdate,
            walk.run_if(free).run_if(crate::first_catch::legacy),
        );
}

#[derive(Resource)]
pub struct View {
    pub position: Vec3,
    pub forward: Vec3,
    pub replay: Option<f32>,
    pub touch: bool,
    pub focus: f32,
    pub aperture: f32,
    pub fov: f32,
    pub cut: bool,
    yaw: f32,
    pitch: f32,
    eye_height: f32,
    velocity: Vec2,
    stride: f32,
    still: f32,
}
impl Default for View {
    fn default() -> Self {
        Self {
            position: Vec3::new(0., 1.35, 0.),
            forward: Vec3::NEG_Z,
            replay: None,
            touch: false,
            focus: 3.4,
            aperture: 1.50,
            fov: crate::camera::FOV,
            cut: true,
            yaw: 0.,
            pitch: -0.09,
            eye_height: 1.32,
            velocity: Vec2::ZERO,
            stride: 0.,
            still: 0.,
        }
    }
}
impl View {
    pub fn enter(card: &Card, entry: &Entry) -> Self {
        let yaw = entry.yaw.to_radians();
        let pitch = entry.pitch_radians(&card.scene);
        let mut v = Self {
            position: Vec3::from_array(entry.at),
            yaw,
            pitch,
            eye_height: if card.scene == Scene::Grove {
                1.32
            } else {
                entry.at[1]
            },
            aperture: card.look.aperture,
            fov: card.look.fov,
            ..default()
        };
        v.forward = v.rotation() * Vec3::NEG_Z;
        v
    }
    pub fn orient(&mut self, pos: Vec3, yaw: f32, pitch: f32) {
        self.position = pos;
        self.yaw = yaw;
        self.pitch = pitch;
        self.forward = self.rotation() * Vec3::NEG_Z;
        self.cut = true;
        self.velocity = Vec2::ZERO;
        self.replay = None;
    }
    /// The replay owns the wind, so a captured frame always looks the same.
    pub fn clock(&self, time: &Time) -> f32 {
        self.replay.unwrap_or_else(|| time.elapsed_secs())
    }
    pub fn rotation(&self) -> Quat {
        Quat::from_rotation_y(-self.yaw) * Quat::from_rotation_x(self.pitch)
    }
}

#[derive(Resource)]
struct Path(Vec<[f32; 8]>);
impl Default for Path {
    fn default() -> Self {
        let keys = include_str!("../assets/camera.csv")
            .lines()
            .filter(|l| !l.starts_with('#') && !l.is_empty())
            .map(|l| {
                l.split(',')
                    .map(|x| x.trim().parse().unwrap())
                    .collect::<Vec<_>>()
                    .try_into()
                    .unwrap()
            })
            .collect();
        Self(keys)
    }
}
impl Path {
    // Time-weighted cubic Hermite interpolation preserves the glide at irregular keys.
    fn at(&self, t: f32) -> [f32; 8] {
        let k = &self.0;
        let i = k.partition_point(|p| p[0] <= t).clamp(1, k.len() - 1);
        let [a, b, c, d] = [
            k[i.saturating_sub(2)],
            k[i - 1],
            k[i],
            k[(i + 1).min(k.len() - 1)],
        ];
        let dt = c[0] - b[0];
        let u = ((t - b[0]) / dt).clamp(0., 1.);
        std::array::from_fn(|j| {
            let m = (c[j] - a[j]) * dt / (c[0] - a[0]);
            let n = (d[j] - b[j]) * dt / (d[0] - b[0]);
            b[j] + (c[j] - b[j]) * u * u * (3. - 2. * u) + u * (1. - u) * (m * (1. - u) - n * u)
        })
    }
}
fn controls(
    active: Res<Current>,
    mut view: ResMut<View>,
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    motion: Res<AccumulatedMouseMotion>,
    mut cursor: Single<(&mut CursorOptions, &Window)>,
    run: Res<Run>,
) {
    let (options, window) = &mut *cursor;
    view.touch = false;
    view.cut = false;
    let scripted = run.hidden_walk(window);
    if (!window.focused && !scripted) || keys.just_pressed(KeyCode::Escape) {
        options.grab_mode = CursorGrabMode::None;
        options.visible = true;
        view.velocity = Vec2::ZERO;
        return;
    }
    if run.automatic() {
        return;
    }
    if keys.just_pressed(KeyCode::Home) || keys.just_pressed(KeyCode::KeyH) {
        *view = View::enter(&active.card, &active.card.entries[0]);
    }
    if keys.just_pressed(KeyCode::KeyR) && active.card.scene == Scene::Grove {
        *view = View {
            replay: Some(0.),
            ..default()
        };
    }
    let walking = keys.any_pressed([KeyCode::KeyW, KeyCode::KeyS, KeyCode::KeyD, KeyCode::KeyA]);
    if walking && view.replay.take().is_some() {
        view.cut = true;
    }
    if !scripted && (mouse.just_pressed(MouseButton::Left) || walking || view.replay.is_some()) {
        view.touch =
            mouse.just_pressed(MouseButton::Left) && !options.visible && view.replay.is_none();
        options.grab_mode = CursorGrabMode::Locked;
        options.visible = false;
    }
    if (scripted || !options.visible) && view.replay.is_none() && !view.cut {
        view.yaw += motion.delta.x * 0.0021;
        view.pitch = (view.pitch - motion.delta.y * 0.0021).clamp(-1.53, 1.53);
    }
}
fn animate(mut v: ResMut<View>, path: Res<Path>, time: Res<Time>, run: Res<Run>) {
    if let Some(t) = run.playhead() {
        v.cut = run.cut();
        v.replay = Some(t);
    }
    if let Some(t) = v.replay {
        let t = if run.automatic() || v.cut {
            t
        } else {
            t + time.delta_secs()
        };
        let [_, x, y, z, yaw, pitch, focus, aperture] = path.at(t);
        v.position = Vec3::new(x, y, z);
        v.yaw = yaw;
        v.pitch = pitch;
        v.focus = focus;
        v.aperture = aperture;
        v.replay = if t > 15. {
            v.cut = true;
            None
        } else {
            Some(t)
        };
    }
    if let Some((position, yaw, pitch)) = run.tour() {
        v.replay = None;
        v.position = position;
        v.yaw = yaw;
        v.pitch = pitch;
        v.focus = 3.4;
        v.aperture = 1.6;
    }
    v.forward = v.rotation() * Vec3::NEG_Z;
}
pub fn clearance(r: f32) -> f32 {
    1.17 * r + 0.245
}
pub fn avoid_trees(mut p: Vec2) -> Vec2 {
    for &(x, z, r) in trunks() {
        let center = Vec2::new(x, z);
        let offset = p - center;
        let min = clearance(r);
        if offset.length_squared() < min * min {
            p = center + offset.normalize_or(Vec2::X) * min;
        }
    }
    p
}
/// Distance to the first thing under the crosshair: the dew frond, a trunk or the moss.
fn sight(eye: Vec3, forward: Vec3) -> f32 {
    for d in (1..80).map(|i| i as f32 * 0.085) {
        let at = eye + forward * d;
        if at.distance_squared(HERO) < 0.055 {
            return eye.distance(HERO);
        }
        if at.y < terrain::height(at.x, at.z) + 0.06
            || trunks()
                .iter()
                .any(|&(x, z, r)| at.xz().distance_squared(Vec2::new(x, z)) < r * r)
        {
            return d;
        }
    }
    3.4
}
fn walk(
    active: Res<Current>,
    time: Res<Time<Fixed>>,
    keys: Res<ButtonInput<KeyCode>>,
    mut v: ResMut<View>,
    run: Res<Run>,
    window: Single<&Window>,
) {
    if v.replay.is_some() || run.automatic() || (!window.focused && !run.hidden_walk(&window)) {
        return;
    }
    let dt = time.delta_secs();
    let down = |k| if keys.pressed(k) { 1. } else { 0. };
    let dir = Vec2::new(
        down(KeyCode::KeyD) - down(KeyCode::KeyA),
        down(KeyCode::KeyS) - down(KeyCode::KeyW),
    )
    .normalize_or_zero();
    let speed = if keys.any_pressed([KeyCode::ControlLeft, KeyCode::ControlRight]) {
        0.48
    } else if keys.any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight]) {
        3.2
    } else {
        1.45
    };
    let desired = Vec2::from_angle(v.yaw).rotate(dir) * speed;
    v.velocity = v.velocity.lerp(desired, 1. - (-14. * dt).exp());
    let card = &active.card;
    let grove = card.scene == Scene::Grove;
    let mut goal = v.position.xz() + v.velocity * dt;
    if grove {
        goal = avoid_trees(goal);
    }
    let p = Vec2::from_array(card.slide(v.position.xz().to_array(), goal.to_array()));
    let distance = (p - v.position.xz()).length();
    if distance > 0.00001 || v.stride > 0. {
        v.stride += distance;
        let eye = v.eye_height
            + if grove { terrain::floor(p.x, p.y) } else { 0. }
            + v.velocity.length().min(1.) * 0.009 * (v.stride * 9.52).sin();
        v.position = Vec3::new(
            p.x,
            v.position.y + (eye - v.position.y) * (1. - (-9. * dt).exp()),
            p.y,
        );
    }
    // A slight hold prevents focus hunting in response to passing leaves.
    v.still += dt;
    if grove && v.still > 0.08 {
        v.still = 0.;
        let focus = sight(v.position, v.forward).clamp(0.35, 4.0);
        v.focus += (focus - v.focus) * (1. - (-0.45f32).exp());
        let base = card.look.aperture;
        v.aperture += (if v.focus < 1.2 { base.max(2.5) } else { base } - v.aperture) * 0.3;
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn keyframes_and_lens_are_valid() {
        let path = Path::default();
        for key in &path.0 {
            for (a, b) in key.iter().zip(path.at(key[0])) {
                assert!((a - b).abs() < 1e-4);
            }
        }
        for frame in 0..360 {
            let [_, x, y, z, _, _, focus, f] = path.at(frame as f32 / 24.);
            assert!(focus > 0.3 && f > 1. && y > terrain::height(x, z));
            assert!(avoid_trees(Vec2::new(x, z)).distance(Vec2::new(x, z)) < 1e-4);
        }
    }
    #[test]
    fn input_can_interrupt_the_glide_then_release_the_mouse() {
        use bevy::ecs::system::RunSystemOnce;
        let mut world = World::new();
        let route: anemoia::world::Source =
            ron::from_str(include_str!("../tests/first-route.ron")).unwrap();
        let grove = route.cards.into_iter().find(|c| c.scene == Scene::Grove);
        world.insert_resource(Current {
            root: Entity::PLACEHOLDER,
            card: grove.unwrap(),
            origin: default(),
        });
        world.init_resource::<Run>();
        world.init_resource::<ButtonInput<KeyCode>>();
        world.init_resource::<ButtonInput<MouseButton>>();
        world.init_resource::<AccumulatedMouseMotion>();
        world.init_resource::<View>();
        world.init_resource::<Path>();
        world.init_resource::<Time>();
        let win = world
            .spawn((
                Window {
                    focused: true,
                    ..default()
                },
                CursorOptions::default(),
            ))
            .id();
        world
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::KeyR);
        world.run_system_once(controls).unwrap();
        world.run_system_once(animate).unwrap();
        assert_eq!(world.resource::<View>().replay, Some(0.));
        world.resource_mut::<ButtonInput<KeyCode>>().reset_all();
        world
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::KeyW);
        world.run_system_once(controls).unwrap();
        assert!(world.resource::<View>().replay.is_none());
        let mut clock = Time::<Fixed>::from_hz(120.);
        clock.advance_by(clock.timestep());
        world.insert_resource(clock);
        for _ in 0..120 {
            world.run_system_once(walk).unwrap();
        }
        assert!(world.resource::<View>().position.z < -1.2);
        world.resource_mut::<AccumulatedMouseMotion>().delta = Vec2::new(120., -220.);
        world.run_system_once(controls).unwrap();
        world.run_system_once(animate).unwrap();
        assert!(world.resource::<View>().forward.x > 0. && world.resource::<View>().forward.y > 0.);
        world.resource_mut::<ButtonInput<KeyCode>>().reset_all();
        world
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::Escape);
        world.run_system_once(controls).unwrap();
        assert!(world.get::<CursorOptions>(win).unwrap().visible);
    }
    #[test]
    fn trunks_keep_their_distance() {
        for &(x, z, r) in &trunks()[..8] {
            let c = Vec2::new(x, z);
            assert!(avoid_trees(c).distance(c) > r + 0.2);
        }
    }
}
