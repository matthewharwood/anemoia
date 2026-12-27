//! Elapsed time can settle a grasp. A point, a click or an accessibility
//! key chooses the target. Once chosen it stays selected through the walk.
pub(super) mod visit;
use super::{Current, ENTRY, Encounter, Game, Lesson, Run, Take, View, path, trail};
use anemoia::{
    collection::{self, Action},
    story::Progress,
    volumes::Gate,
};
use bevy::{
    audio::Volume,
    prelude::*,
    window::{CursorGrabMode, CursorOptions},
};
use std::{collections::VecDeque, f32::consts::TAU};

#[derive(Component)]
pub(super) struct Voice;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Target {
    Object(Action),
    Follow,
    Go,
}
#[derive(Default)]
pub(super) struct Player {
    pub guided: bool,
    pub gait: super::gait::Gait,
    pub held: bool,
    pub rest: f32,
    // When the player acts early, blend across the remaining idle pose.
    // Position and camera movement are always driven by the live walk.
    pub anticipation: Option<(f32, f32, f32)>,
    pub t: f32,
    pub phase: Lesson,
    pub age: f32,
    pub yaw: f32,
    pitch: f32,
    pub ground: f32,
    pub speed: f32,
    pub walk: f32,
    pub hover: Option<Target>,
    pub pending: Option<Action>,
    pub cc: bool,
    pub caption: Option<(usize, f32)>,
    pub click: Option<(Vec2, f32)>,
    pub cursor: Option<Vec2>,
    pub gate: Gate,
    pub initialized: bool,
    pub proof: usize,
    path: VecDeque<Vec2>,
    gesture: Option<(Vec2, Vec2, bool)>,
    voice_until: f32,
    queue: VecDeque<usize>,
    auto_turn: bool,
}
fn damp(hz: f32, dt: f32) -> f32 {
    1. - (-hz * dt).exp()
}
fn turn(a: f32, b: f32) -> f32 {
    (b - a).sin().atan2((b - a).cos())
}
fn angles(rot: Quat) -> (f32, f32) {
    let (y, x, _) = rot.to_euler(EulerRot::YXZ);
    (-y, x)
}
fn aim(delta: Vec3) -> (f32, f32) {
    (delta.x.atan2(-delta.z), delta.y.atan2(delta.xz().length()))
}
pub(super) fn slot() -> Vec2 {
    Vec2::new(86., 60.)
}
fn expected(s: Lesson) -> Option<Action> {
    match s {
        Lesson::Offered => Some(Action::Jar),
        Lesson::Borrowed => Some(Action::Pocket),
        Lesson::Equipped => Some(Action::Butterfly),
        Lesson::Filled => Some(Action::Collector),
        Lesson::Reward => Some(Action::Gift),
        _ => None,
    }
}
fn pick(t: &Take, p: &Player, v: &View, size: Vec2, xy: Vec2) -> Option<Target> {
    if p.phase.duration_ms() != 0 {
        return None;
    }
    let camera = v.rotation().inverse();
    let fit = |a: Vec3, w: f32, h: f32| {
        let local = camera * (a - v.position);
        if local.z > -0.045 || local.z < -18. {
            return false;
        }
        let f = size.y / (-2. * local.z * (v.fov * 0.5).tan());
        let center = size * 0.5 + Vec2::new(local.x, -local.y) * f;
        let distance = (xy - center) / (Vec2::new(w, h) * f).max(Vec2::splat(25.));
        distance.length_squared() < 1.
    };
    let root = |id: &str| t.root(id, p.t).translation;
    if let Some(a) = expected(p.phase) {
        let hit = match a {
            Action::Jar => fit(root("Rose"), 0.079, 0.11),
            Action::Pocket => xy.distance(slot()) < 32.,
            Action::Butterfly => fit(root("Copper"), 0.064, 0.055),
            Action::Collector => ["Venn", "Nella"]
                .into_iter()
                .any(|name| fit(root(name) + Vec3::Y * 1.23, 0.301, 0.55)),
            Action::Gift => fit(root("Mint"), 0.079, 0.11),
            _ => false,
        };
        if hit {
            return Some(Target::Object(a));
        }
    }
    if p.phase == Lesson::Waiting
        && (fit(root("Copper"), 0.073, 0.069) || fit(Vec3::new(11.4, 2.18, -5.75), 3.96, 2.56))
    {
        return Some(Target::Follow);
    }
    if ground_point(t, v, size, xy).is_some() {
        return Some(Target::Go);
    }
    None
}
fn ground_point(t: &Take, v: &View, size: Vec2, xy: Vec2) -> Option<Vec2> {
    let n = (xy - size * 0.5) * 2. * (0.5 * v.fov).tan() / size.y;
    let ray = v.rotation() * Vec3::new(n.x, -n.y, -1.).normalize();
    for i in 2..196 {
        let p = v.position + ray * i as f32 * 0.063;
        if p.y < t.ground(p.xz()) + 0.046 {
            return Some(p.xz());
        }
    }
    None
}
impl Player {
    pub fn new(v: &View, check: bool) -> Self {
        let (yaw, pitch) = angles(v.rotation());
        Self {
            yaw,
            pitch,
            guided: check,
            ground: v.position.y - 1.32,
            cc: true,
            ..default()
        }
    }
    fn restore(&mut self, t: &Take, state: &Progress) {
        self.initialized = true;
        if self.guided {
            return;
        }
        self.phase = if state.flags.contains("grove.first-catch") {
            Lesson::Complete
        } else if state.flags.contains("grove.await-gift") {
            Lesson::Reward
        } else if state.inventory.contains("jar.copper-butterfly") {
            Lesson::Filled
        } else if state.inventory.contains("jar.loan") {
            if state.equipped.as_deref() == Some("jar.loan") {
                Lesson::Equipped
            } else {
                Lesson::Borrowed
            }
        } else {
            return;
        };
        self.t = t
            .record
            .get(self.phase as usize)
            .map_or(t.duration(), |m| m.at - 0.04);
        self.gate.fired = true;
        if self.phase == Lesson::Complete {
            self.rest = 2.;
        }
    }
    fn advance(&mut self, g: &mut Game, a: Action) {
        let next = self.phase.advance(a);
        if next == self.phase {
            return;
        }
        self.phase = next;
        if self.guided || next.duration_ms() != 0 || next == Lesson::Offered {
            return;
        }
        collection::store(&mut g.state, next);
        g.persist();
    }
    fn request(&mut self, t: &Take, v: &View, a: Action) {
        if expected(self.phase) != Some(a) || self.pending == Some(a) {
            return;
        }
        self.guided = false;
        self.path.clear();
        self.pending = Some(a);
        self.auto_turn = false;
        if a != Action::Pocket {
            let mark = t.record[self.phase as usize].at;
            let spot = t.root("Eye", mark).translation.xz();
            self.path = trail::route(t, v.position.xz(), spot, true);
        }
    }
    fn queue_click(&mut self, t: &Take, v: &View, size: Vec2, xy: Vec2) {
        let Some(target) = pick(t, self, v, size, xy) else {
            return;
        };
        self.click = Some((xy, self.age));
        match target {
            Target::Object(a) => self.request(t, v, a),
            Target::Follow | Target::Go => {
                let follow = target == Target::Follow;
                let goal = if follow {
                    Vec2::new(3.43, -5.76)
                } else if let Some(at) = ground_point(t, v, size, xy) {
                    at
                } else {
                    return;
                };
                self.pending = None;
                self.guided = false;
                self.path = trail::route(t, v.position.xz(), goal, self.gate.fired);
                self.auto_turn = follow;
            }
        }
    }
    fn picture(&mut self, t: &Take, v: &mut View) {
        let eye = t.root("Eye", self.t);
        (self.yaw, self.pitch) = angles(eye.rotation);
        v.orient(eye.translation, self.yaw, self.pitch);
        v.cut = false;
        v.focus = eye.scale.x;
        v.aperture = eye.scale.y;
        v.fov = eye.scale.z;
        if self.guided {
            v.replay = Some(self.t)
        }
        self.ground = t.ground(v.position.xz());
    }
    fn manual(
        &mut self,
        t: &Take,
        v: &mut View,
        g: &mut Game,
        card: &anemoia::world::Card,
        dir: Vec2,
        dt: f32,
    ) {
        self.held = false;
        if self
            .anticipation
            .is_some_and(|(_, start, span)| self.age - start >= span)
        {
            self.anticipation = None;
        }
        if self.phase.duration_ms() != 0 {
            let m = &t.record[self.phase as usize];
            self.t = (self.t + dt).min(m.at);
            self.picture(t, v);
            if self.t >= m.at {
                self.advance(g, Action::Settled);
            }
            return;
        }
        let before = v.position;
        let mut xz = before.xz();
        if dir.length_squared() > 0. {
            self.path.clear();
            self.pending = None;
            self.auto_turn = false;
            let forward = Vec2::new(self.yaw.sin(), -self.yaw.cos());
            let step = (dir.y * forward + dir.x * forward.perp()) * dt * 1.54;
            for part in [Vec2::X * step.x, Vec2::Y * step.y] {
                let dest = xz + part;
                if trail::free(dest, self.gate.fired) {
                    xz = dest;
                }
            }
        } else if let Some(&waypoint) = self.path.front() {
            let d = waypoint - xz;
            let k = if self.pending.is_some() { 1.4 } else { 1.29 };
            xz += d.clamp_length_max(k * dt);
            if xz.distance(waypoint) < 0.001 {
                self.path.pop_front();
            }
            if self.auto_turn || self.pending.is_some() {
                let target = self
                    .path
                    .get(1)
                    .or(self.path.front())
                    .copied()
                    .unwrap_or(waypoint)
                    - xz;
                if target.length() > 0.01 {
                    self.yaw += turn(self.yaw, target.x.atan2(-target.y)) * damp(5., dt);
                    self.pitch = self.pitch.lerp(-0.108, damp(4., dt));
                }
            }
        }
        xz = Vec2::from_array(card.slide(before.xz().to_array(), xz.to_array()));
        let dist = before.xz().distance(xz);
        self.walk = (self.walk + dist / 1.056).rem_euclid(1.);
        self.speed = self
            .speed
            .lerp((dist / dt.max(0.0001)).min(1.), damp(12., dt));
        self.ground = self.ground.lerp(t.ground(xz), damp(14., dt));
        let y = self.ground
            + 1.321
            + 0.011 * self.speed * (2. * TAU * self.walk).sin()
            + 0.003 * (self.age * 1.85).sin();
        let mut pos = Vec3::new(xz.x, before.y.lerp(y, damp(13., dt)), xz.y);
        let mut focus = if self.pitch < -0.77 { 1.28 } else { 3.4 };
        let mut aperture = if self.pitch < -0.77 { 6.62 } else { 2.15 };
        let old_gate = self.gate.fired;
        self.gate
            .advance(&ENTRY, before.to_array(), pos.to_array(), true, true);
        if !old_gate && self.gate.fired {
            self.t = t.gate;
        }
        if !self.gate.fired {
            let target = if xz.x > 0.67 && xz.y < -4. {
                (25.3 + 2.59 * (xz.x - 0.67)).min(t.gate - 0.025)
            } else if xz.y < -3.4 {
                (16.5 + (-xz.y - 3.4) * 3.3).min(25.)
            } else if xz.y < -1.8 {
                14.7
            } else {
                7.1
            };
            self.t = (self.t + dt * (1. + self.speed * 2.15)).min(target.max(self.t));
            self.held = self.t >= target;
        } else {
            let until = t.record.get(self.phase as usize);
            let barrier = until.map_or(t.duration(), |m| m.at - 0.034);
            // Recorded pauses allow the viewer to read the scene. Free
            // play shortens them to a hand raising or an insect landing.
            // Fire the selection click in the same frame. Never skip flight.
            if let Some(a) = self.pending {
                let span = match a {
                    Action::Pocket => 0.24,
                    Action::Butterfly => 0.32,
                    Action::Collector => 0.54,
                    _ => 0.67,
                };
                let lead = if a == Action::Pocket { 0. } else { span };
                let landed = a != Action::Butterfly || self.t >= t.mark(Lesson::Equipped) + 7.82;
                if landed && self.t < barrier - lead && self.anticipation.is_none() {
                    self.anticipation = Some((self.t, self.age, span));
                    self.t = barrier - lead;
                }
            }
            self.t = (self.t + dt).min(barrier);
            self.held = self.t >= barrier;
            if self.phase == Lesson::Waiting && self.held {
                self.t = t.mark(Lesson::Offered);
                self.advance(g, Action::Greet);
            } else if let (Some(a), Some(m)) = (self.pending, until)
                && self.path.is_empty()
            {
                let eye = t.root("Eye", m.at);
                let (yaw, pitch) = angles(eye.rotation);
                let pick = a == Action::Pocket;
                if !pick {
                    let k = damp(10., dt);
                    let next = pos.xz().move_towards(eye.translation.xz(), dt * 0.7);
                    pos = Vec3::new(next.x, before.y.lerp(eye.translation.y, k), next.y);
                    self.yaw += turn(self.yaw, yaw) * k;
                    self.pitch = self.pitch.lerp(pitch, k);
                    focus = eye.scale.x;
                    aperture = eye.scale.y;
                }
                // The route may finish before the insect lands. Keep the
                // click latched while the butterfly finishes its approach.
                let near = pos.distance(eye.translation) < 0.006
                    && turn(self.yaw, yaw).abs() < 0.009
                    && (pitch - self.pitch).abs() < 0.009;
                if self.held && (pick || near) {
                    self.t = m.at;
                    self.pending = None;
                    self.advance(g, a);
                    if !pick {
                        self.picture(t, v);
                        return;
                    }
                }
            }
        }
        if self.held && self.phase.duration_ms() == 0 {
            self.rest = (self.rest + dt).min(2.);
        } else {
            self.rest = (self.rest - dt * 6.).max(0.);
        }
        if self.pending.is_none() {
            let subject = match self.phase {
                Lesson::Equipped => t.root("Copper", self.t).translation,
                Lesson::Offered => t.root("Rose", self.t).translation,
                Lesson::Reward => t.root("Mint", self.t).translation,
                Lesson::Filled | Lesson::Complete
                    if self.phase == Lesson::Filled || self.rest < 0.68 =>
                {
                    let jar = if self.phase == Lesson::Filled {
                        "Rose"
                    } else {
                        "Mint"
                    };
                    let eye = t.root("Eye", self.t);
                    let delta = t.root(jar, self.t).translation - eye.translation;
                    pos + v.forward * -(eye.rotation.inverse() * delta).z
                }
                _ if self.gate.fired => t.root("Venn", self.t).translation + Vec3::Y * 1.48,
                _ => t.root("Copper", self.t).translation,
            };
            let a = subject - pos;
            if a.normalize_or_zero().dot(v.forward) > 0.84 {
                focus = a.length().clamp(0.29, 6.85);
                aperture = if focus < 0.62 { 5.45 } else { 2.8 };
            }
            if self.auto_turn && self.path.is_empty() {
                let (yaw, pitch) = aim(Vec3::new(8.25, 1.7, -5.75) - pos);
                self.yaw += turn(self.yaw, yaw) * damp(5., dt);
                self.pitch = self.pitch.lerp(pitch, damp(5., dt));
            }
        }
        self.pitch = self.pitch.clamp(-1.558, 1.23);
        v.orient(pos, self.yaw, self.pitch);
        v.cut = false;
        v.focus = v.focus.lerp(focus, damp(7., dt));
        v.aperture = v.aperture.lerp(aperture, damp(6., dt));
        v.fov = v.fov.lerp(
            1.12 - 0.10 * (-self.pitch - 0.47).clamp(0., 1.),
            damp(7., dt),
        );
    }
}

#[expect(
    clippy::too_many_arguments,
    reason = "Live pointer and keyboard input, camera, scene and speech share a single frame clock"
)]
pub(super) fn control(
    mut scene: Single<&mut Encounter>,
    active: Res<Current>,
    mut view: ResMut<View>,
    mut g: ResMut<Game>,
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    buttons: Res<ButtonInput<MouseButton>>,
    mut cursor: Single<(&mut CursorOptions, &Window)>,
    run: Res<Run>,
    mut cmd: Commands,
    assets: Res<AssetServer>,
    voices: Query<Entity, With<Voice>>,
) {
    let Encounter {
        play: p, take: t, ..
    } = &mut **scene;
    let (opts, window) = &mut *cursor;
    opts.grab_mode = CursorGrabMode::None;
    opts.visible = !run.lesson_check;
    view.touch = false;
    if !p.initialized {
        p.restore(t, &g.state);
    }
    let dt = time.delta_secs().min(0.0667);
    let last = p.t;
    if run.lesson_check && !run.lesson_walk {
        if run.lesson_film.is_some() {
            p.t = p.proof as f32 / super::film::FPS as f32;
        } else if p.proof < super::proof::SHOT.len() {
            p.t = super::proof::SHOT[p.proof];
        }
        p.age = p.t;
        p.phase = t.phase(p.t);
        p.caption = t.cues.iter().find_map(|q| {
            let i = q.name.strip_prefix("line")?.parse::<usize>().ok()? - 1;
            let end = q.at + t.speech[i].duration;
            (p.t >= q.at && p.t < end).then_some((i, end))
        });
        p.picture(t, &mut view);
        return;
    }
    let v = &mut *view;
    let size = window.size();
    let point = window.cursor_position();
    if run.lesson_walk {
        p.age += dt;
        visit::step(p, t, v, size, dt);
        p.manual(t, v, &mut g, &active.card, Vec2::ZERO, dt);
    } else {
        if !window.focused {
            p.gesture = None;
            return;
        }
        if keys.any_just_pressed([KeyCode::KeyR, KeyCode::Home, KeyCode::KeyH]) {
            for e in &voices {
                cmd.entity(e).try_despawn();
            }
            *v = View::enter(&active.card, &active.card.entries[0]);
            *p = Player::new(v, keys.just_pressed(KeyCode::KeyR));
            p.initialized = true;
            return;
        }
        if keys.just_pressed(KeyCode::KeyV) {
            p.cc = !p.cc
        }
        p.age += dt;
        p.cursor = point;
        let down = |key| f32::from(u8::from(keys.pressed(key)));
        let dir = Vec2::new(
            down(KeyCode::KeyD) - down(KeyCode::KeyA),
            down(KeyCode::KeyW) - down(KeyCode::KeyS),
        )
        .normalize_or_zero();
        if dir.length_squared() > 0. || keys.just_pressed(KeyCode::Escape) {
            p.guided = false;
            p.path.clear();
            p.auto_turn = false;
            p.pending = None;
        }
        if p.phase.duration_ms() == 0 {
            if let Some(xy) = point {
                if buttons.just_pressed(MouseButton::Left) {
                    p.gesture = Some((xy, xy, false));
                }
                if let Some((start, prev, dragged)) = p.gesture {
                    let drag = dragged || start.distance(xy) > 4.;
                    if drag {
                        p.guided = false;
                        p.auto_turn = false;
                        let delta = if dragged { xy - prev } else { xy - start };
                        p.yaw += delta.x * 0.0043;
                        p.pitch -= delta.y * 0.0043;
                    }
                    if buttons.just_released(MouseButton::Left) {
                        if !drag {
                            p.queue_click(t, v, size, xy);
                        }
                        p.gesture = None;
                    } else {
                        p.gesture = Some((start, xy, drag));
                    }
                }
            } else if !buttons.pressed(MouseButton::Left) {
                p.gesture = None;
            }
            if keys.any_just_pressed([KeyCode::KeyI, KeyCode::Digit2]) {
                p.request(t, v, Action::Pocket);
            }
            if keys.just_pressed(KeyCode::Enter) {
                if let Some(action) = expected(p.phase) {
                    p.request(t, v, action);
                } else if p.phase == Lesson::Waiting {
                    p.path = trail::route(t, v.position.xz(), Vec2::new(3.43, -5.76), p.gate.fired);
                    p.auto_turn = true;
                    p.guided = false;
                }
            }
        } else {
            p.gesture = None;
        }
        if p.guided {
            p.t = (p.t + dt).min(t.duration());
            p.gate.fired = p.t >= t.gate;
            p.phase = t.phase(p.t);
            p.picture(t, v);
            if p.t == t.duration() {
                p.guided = false;
            }
        } else {
            p.manual(t, v, &mut g, &active.card, dir, dt);
        }
    }
    if !p.guided {
        p.gait.update(t, v, dt);
    }
    p.hover = point.and_then(|xy| pick(t, p, v, size, xy));
    if p.caption.is_some_and(|(_, end)| end < p.age) {
        p.caption = None
    }
    for (index, cue) in t.cues.iter().enumerate() {
        if last < cue.at && cue.at <= p.t {
            if cue.name.starts_with("line") {
                let skip = matches!(
                    (
                        cue.name.as_str(),
                        p.pending.or(match p.phase {
                            Lesson::Receiving => Some(Action::Jar),
                            Lesson::Catching => Some(Action::Butterfly),
                            Lesson::Returning => Some(Action::Collector),
                            _ => None,
                        })
                    ),
                    ("line2", Some(Action::Jar))
                        | ("line4", Some(Action::Butterfly))
                        | ("line5", Some(Action::Collector))
                );
                if !skip {
                    p.queue.push_back(index)
                }
            } else {
                cmd.spawn((
                    ChildOf(active.root),
                    AudioPlayer::new(assets.load(path(&format!("{}.ogg", cue.name)))),
                    PlaybackSettings::DESPAWN
                        .with_speed(cue.speed)
                        .with_volume(Volume::Linear(cue.level)),
                ));
            }
        }
    }
    if p.age >= p.voice_until
        && let Some(index) = p.queue.pop_front()
    {
        let cue = &t.cues[index];
        let id = cue.name[4..].parse::<usize>().unwrap() - 1;
        let end = p.age + t.speech[id].duration;
        p.caption = Some((id, end));
        p.voice_until = end + 0.18;
        cmd.spawn((
            ChildOf(active.root),
            Voice,
            AudioPlayer::new(assets.load(path(&format!("{}.ogg", cue.name)))),
            PlaybackSettings::DESPAWN.with_volume(Volume::Linear(cue.level)),
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use anemoia::{
        author,
        world::{Card, Source},
    };
    struct Visitor {
        game: Game,
        view: View,
        player: Player,
        take: Take,
        card: Card,
    }
    const SIZE: Vec2 = Vec2::new(1180., 738.);
    impl Visitor {
        fn start() -> Self {
            let source: Source = author::read(&author::assets_root().join("world.ron")).unwrap();
            let card = source
                .cards
                .into_iter()
                .find(super::super::is_home)
                .unwrap();
            let view = View::enter(&card, &card.entries[0]);
            let player = Player::new(&view, false);
            Self {
                game: Game::default(),
                view,
                player,
                take: Take::load().unwrap(),
                card,
            }
        }
        fn wait(&mut self, seconds: f32) {
            let p = &mut self.player;
            for _ in 0..(seconds * 60.).round() as usize {
                p.age += 1. / 60.;
                let before = self.view.position;
                p.manual(
                    &self.take,
                    &mut self.view,
                    &mut self.game,
                    &self.card,
                    Vec2::ZERO,
                    1. / 60.,
                );
                assert!(
                    before.distance(self.view.position) < 0.09,
                    "jump {:?} {:.3}: {before} -> {}",
                    p.phase,
                    p.t,
                    self.view.position
                );
            }
        }
        fn point(&mut self, id: &str, expected: Target) {
            let mut at = self.take.root(id, self.player.t).translation;
            if matches!(id, "Venn" | "Nella") {
                at.y += 1.21;
            }
            let (yaw, pitch) = aim(at - self.view.position);
            self.player.yaw = yaw;
            self.player.pitch = pitch;
            self.player.auto_turn = false;
            self.view.orient(self.view.position, yaw, pitch);
            let pixel = SIZE * 0.5;
            let hit = pick(&self.take, &self.player, &self.view, SIZE, pixel);
            assert_eq!(hit, Some(expected), "missed {id} at {}", self.player.t);
            self.player.queue_click(&self.take, &self.view, SIZE, pixel);
        }
        fn pocket(&mut self) {
            self.player
                .queue_click(&self.take, &self.view, SIZE, slot());
        }
        fn require(&self, s: Lesson) {
            assert_eq!(
                s,
                self.player.phase,
                "time={} at={} pending={:?} queue={}",
                self.player.t,
                self.view.position,
                self.player.pending,
                self.player.path.len()
            );
        }
    }
    #[test]
    fn walk_from_the_first_butterfly_take_a_loan_and_click_during_flight() {
        use Target::{Follow, Object};
        let mut v = Visitor::start();
        v.point("Copper", Follow);
        v.wait(56.);
        v.require(Lesson::Offered);
        v.point("Rose", Object(Action::Jar));
        v.wait(27.);
        v.require(Lesson::Borrowed);
        v.pocket();
        v.wait(1.1);
        v.require(Lesson::Equipped);
        v.point("Copper", Object(Action::Butterfly));
        v.wait(23.);
        v.require(Lesson::Filled);
        v.point("Nella", Object(Action::Collector));
        v.wait(39.);
        v.require(Lesson::Reward);
        v.point("Mint", Object(Action::Gift));
        v.wait(12.);
        v.require(Lesson::Complete);
        assert!(v.game.state.flags.contains("grove.first-catch"));
        assert_eq!(
            v.game.state.inventory,
            ["jar.empty".into()].into_iter().collect()
        );
    }
    #[test]
    fn early_clicks_shorten_conversation_but_keep_a_continuous_catch() {
        use Target::{Follow, Object};
        let mut v = Visitor::start();
        let actor = |name| {
            v.take
                .tracks
                .iter()
                .position(|c| c.id == name && c.key == "@")
                .unwrap()
        };
        let [glass, bug, gift] = [actor("Rose"), actor("Copper"), actor("Mint")];
        let pose = |v: &Visitor, index| {
            super::super::stage::sample(&v.take, &v.player, &v.view, index, 0.)
        };
        let next = |v: &mut Visitor, phase: Lesson, limit: f32| {
            let start = v.player.age;
            let mut prior = pose(v, glass);
            while v.player.phase != phase && v.player.age - start < limit {
                v.wait(1. / 60.);
                let now = pose(v, glass);
                if prior.1 && now.1 && v.player.gate.fired && v.player.t > 34. {
                    let jump = now.0.translation.distance(prior.0.translation);
                    assert!(
                        jump < 0.135,
                        "jar moved {jump}m at {:?}, {}",
                        v.player.phase,
                        v.player.t
                    );
                }
                if matches!(
                    v.player.phase,
                    Lesson::Filled
                        | Lesson::Returning
                        | Lesson::Reward
                        | Lesson::Taking
                        | Lesson::Complete
                ) {
                    let inside = pose(v, bug).0.translation.distance(now.0.translation);
                    assert!(
                        now.1 && inside < 0.021,
                        "lost catch at {:?} ({inside})",
                        v.player.phase
                    );
                }
                prior = now;
            }
            v.require(phase);
        };
        v.point("Copper", Follow);
        next(&mut v, Lesson::Offered, 24.);
        v.point("Rose", Object(Action::Jar));
        next(&mut v, Lesson::Receiving, 1.65);
        next(&mut v, Lesson::Borrowed, 2.4);
        assert!(!pose(&v, glass).1);
        v.pocket();
        next(&mut v, Lesson::Equipped, 0.03);
        v.point("Copper", Object(Action::Butterfly));
        let start = v.player.age;
        next(&mut v, Lesson::Catching, 10.);
        assert!(v.player.age - start > 7.8);
        next(&mut v, Lesson::Filled, 2.17);
        v.point("Venn", Object(Action::Collector));
        next(&mut v, Lesson::Returning, 8.);
        next(&mut v, Lesson::Reward, 2.25);
        v.point("Mint", Object(Action::Gift));
        next(&mut v, Lesson::Taking, 1.7);
        next(&mut v, Lesson::Complete, 2.25);
        assert!(pose(&v, gift).1);
        v.wait(8.);
        assert!(!pose(&v, gift).1 && pose(&v, glass).1);
        assert!(v.game.state.inventory.contains("jar.empty"));
    }

    #[test]
    fn idle_never_requires_a_timed_click_and_restoring_the_jar_is_safe() {
        let mut v = Visitor::start();
        v.game.state.inventory.insert("jar.loan".into());
        v.player.restore(&v.take, &v.game.state);
        v.require(Lesson::Borrowed);
        v.pocket();
        v.wait(180.);
        v.require(Lesson::Equipped);
        v.point("Copper", Target::Object(Action::Butterfly));
        v.wait(90.);
        v.require(Lesson::Filled);
        let filled = v.game.state.clone();
        v.player = Player::new(&v.view, false);
        v.player.restore(&v.take, &filled);
        v.require(Lesson::Filled);
        v.wait(2.);
        v.point("Venn", Target::Object(Action::Collector));
        v.wait(50.);
        v.require(Lesson::Reward);
        v.player = Player::new(&v.view, false);
        v.player.restore(&v.take, &v.game.state);
        v.require(Lesson::Reward);
    }
}
