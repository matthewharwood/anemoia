//! The controller reads the same hit regions and queues the same commands
//! as the mouse. No platform cursor warping and no synthetic desktop input.
use crate::desktop::{Action, Panel, Play};
use bevy::prelude::*;
use bevy_egui::egui::{Pos2, Rect, Vec2 as Offset, pos2, vec2};
use first_light::Command as Cmd;
use std::collections::VecDeque;

mod movement;
pub(crate) use movement::neighbor;
type Targets = [(Rect, String, Action)];

#[derive(Clone, Copy, PartialEq)]
pub enum PondPress {
    Hand,
    Aim,
    Drop,
}

/// Snap clear of the story sentence or just below the compact sign's
/// confirmation glyph. Free stick movement and mouse input stay exact.
fn landing(rect: Rect, action: &Action) -> Pos2 {
    if matches!(action, Action::Do(Cmd::Jump)) {
        // Keep the glove beside the spatial A glyph and above its label.
        return rect.center() + vec2(36., -13.);
    }
    if matches!(action, Action::Do(Cmd::Steer(_))) {
        return if rect.height() >= 100. {
            pos2(rect.right() - 40., rect.bottom() - 30.)
        } else {
            pos2(rect.right() - 18., rect.bottom() - 10.)
        };
    }
    rect.center()
}

#[derive(Default)]
pub struct Controls {
    pub pad: bool,
    pub connected: bool,
    pub cursor: Option<Pos2>,
    pub drift: Offset,
    pub walk: Vec2,
    pub look: Vec2,
    pub run: bool,
    /// Right stick pages a document without displacing the hand.
    pub scrollable: bool,
    /// Source page and action for a requested controller turn.
    pub page_focus: Option<(usize, Action)>,
    pub scroll: i32,
    scroll_held: i32,
    scroll_repeat: f32,
    pub point_world: bool,
    pub confirm: bool,
    pub release: bool,
    pub held: bool,
    /// Only this gamepad's South release can complete a pending press.
    south_owner: Option<Entity>,
    pub pressed_target: Option<Action>,
    pub pressed_stroke: Option<(u64, usize, u8)>,
    pub shortcut: Option<&'static str>,
    pub direction: Offset,
    pub fork: Option<first_light::Turn>,
    pub trail: VecDeque<(Pos2, f32)>,
    pub ripple: Option<(Rect, f32)>,
    pub drag: Option<(first_light::Person, Pos2)>,
    pub gear_drag: Option<(String, Pos2)>,
    pub gear_preview: Option<crate::ui::GearPreview>,
    pub gear_command: Option<Action>,
    pub pond_press: Option<(PondPress, bool)>,
    pub last_mouse: Option<Pos2>,
    /// A stationary pointer belongs to the previous surface. Let the
    /// next real movement or press opt back into previews.
    pub parked_at: Option<Pos2>,
    pub snap: bool,
    // A snapped hand has a destination. Free stick positions do not.
    snapped: Option<(Pos2, String, Action)>,
    layout: Option<(Rect, f32, Pos2, f32)>,
    last_read: Option<Rect>,
    last_jump: Option<Rect>,
    pub restore: Option<Action>,
    /// Back can appear twice on a confirmation. Keep its binding as well
    /// as the action when the player switches between Tab and the D-pad.
    pub decision_focus: Option<(String, Action)>,
    pub restore_key: Option<String>,
    /// Timed prompts can vanish. The footer and the report also share Pause.
    pub trip_focus: Option<(String, Action)>,
    /// Last painted E action when a lantern and jump share the trail.
    pub trail_prompt: Option<Action>,
    /// Resident and raw scene counter for the last painted question.
    pub reply_turn: Option<(first_light::Person, u32)>,
    pub glide: Option<(Pos2, f32)>,
    repeat: f32,
    last_direction: Offset,
}
fn radial(axis: Vec2) -> Vec2 {
    let len = axis.length();
    if len < 0.20 || !len.is_finite() {
        return Vec2::ZERO;
    }
    axis.normalize_or_zero() * ((len - 0.2) / 0.8).clamp(0., 1.)
}
impl Controls {
    pub fn mouse_mode(&mut self) {
        self.pad = false;
        self.cancel();
        self.cursor = None;
    }
    pub fn cancel_press(&mut self) {
        self.south_owner = None;
        self.pressed_target = None;
        self.pressed_stroke = None;
        self.drag = None;
        self.gear_drag = None;
        self.pond_press = None;
    }
    pub fn cancel(&mut self) {
        self.last_jump = None;
        self.point_world = false;
        self.snapped = None;
        self.restore = None;
        self.restore_key = None;
        self.page_focus = None;
        self.glide = None;
        self.cancel_press();
        self.run = false;
        self.scroll = 0;
        self.scroll_held = 0;
        self.held = false;
        self.confirm = false;
        self.release = false;
        self.shortcut = None;
        self.walk = Vec2::ZERO;
        self.look = Vec2::ZERO;
        self.drift = Offset::ZERO;
        self.direction = Offset::ZERO;
        self.fork = None;
        self.last_direction = Offset::ZERO;
        self.trail.clear();
    }
    pub fn enter(&mut self) {
        // Keep the last drawn Inspect offer until the next paint can
        // reject a shortcut carried across a changed wearer. Dispatch
        // retires it on a completed action or a different view.
        self.gear_command = None;
        self.decision_focus = None;
        self.trip_focus = None;
        self.trail_prompt = None;
        self.reply_turn = None;
        self.parked_at = self.last_mouse;
        self.scrollable = false;
        self.scroll = 0;
        self.snap = true;
        self.snapped = None;
        self.last_read = None;
        self.last_jump = None;
        self.restore = None;
        self.restore_key = None;
        self.page_focus = None;
        self.cancel_press();
        self.point_world = false;
        self.trail.clear();
        self.cursor = None;
    }
    fn read(&mut self, entity: Entity, g: &Gamepad, free: bool, dt: f32) {
        use GamepadButton::*;
        let hit = |k| g.just_pressed(k);
        let axis = |a, b| f32::from(g.pressed(a)) - f32::from(g.pressed(b));
        let left = radial(g.left_stick());
        let mut right = radial(g.right_stick());
        let d = vec2(axis(DPadRight, DPadLeft), axis(DPadDown, DPadUp));
        let active = left != Vec2::ZERO
            || right != Vec2::ZERO
            || d != Offset::ZERO
            || g.digital().get_just_pressed().next().is_some()
            || g.digital().get_just_released().next().is_some();
        if active && !self.pad {
            self.pond_press = None;
            self.snap = true;
            self.pad = true;
        }
        if !self.pad {
            return;
        }
        if free && hit(RightThumb) {
            self.point_world = !self.point_world;
            self.cursor = None;
            self.snap = self.point_world;
        }
        if free && d != Offset::ZERO {
            self.point_world = true;
        }
        if free && (left != Vec2::ZERO || right != Vec2::ZERO) && !self.point_world {
            self.cursor = None;
        }
        // The same trigger is parry in combat and a tab switch in menus.
        self.run = free
            && !self.point_world
            && (g.pressed(RightTrigger2)
                || g.get(RightTrigger2).unwrap_or_default() > 0.42
                || g.pressed(LeftThumb)
                || g.pressed(LeftTrigger));
        // Keep the hand on the row even when the scrolling thumb drifts
        // sideways. A concurrent left-stick movement still moves the hand.
        if !free && self.scrollable {
            self.step_scroll(-right.y, dt);
            right = Vec2::ZERO;
        } else {
            self.step_scroll(0., dt);
        }
        if free && !self.point_world {
            self.walk = left;
            self.look = right;
        } else {
            let stick = if left.length_squared() > right.length_squared() {
                left
            } else {
                right
            };
            let precision = if g.pressed(LeftThumb) { 0.28 } else { 1. };
            self.drift = vec2(stick.x, -stick.y) * dt * (250. + stick.length() * 670.) * precision;
        }
        self.repeat -= dt;
        if d != Offset::ZERO && (d != self.last_direction || self.repeat <= 0.) {
            self.direction = d;
            self.repeat = if d != self.last_direction { 0.36 } else { 0.14 };
        }
        self.last_direction = d;
        // A held D-pad direction used to browse a report is never a vote at
        // the next fork. Only a fresh edge can take the route shortcut.
        self.fork = [
            (DPadLeft, first_light::Turn::Left),
            (DPadUp, first_light::Turn::Straight),
            (DPadRight, first_light::Turn::Right),
        ]
        .into_iter()
        .find_map(|(key, way)| hit(key).then_some(way));
        self.held = g.pressed(South);
        self.confirm = hit(South);
        if self.confirm {
            self.south_owner = (!free || self.point_world).then_some(entity);
        }
        self.release = self.south_owner == Some(entity) && g.just_released(South) && !self.held;
        if self.release {
            self.south_owner = None;
        }
        if hit(East) && free && self.point_world {
            self.enter();
        } else {
            self.shortcut = if hit(East) {
                Some("Esc")
            } else if hit(North) {
                Some("Tab")
            } else if hit(Select) {
                Some("J")
            } else if hit(Start) {
                Some("Start")
            } else if hit(West) {
                Some("West")
            } else if hit(LeftTrigger2) {
                Some("LT")
            } else if hit(RightTrigger2) {
                Some("RT")
            } else if hit(LeftTrigger) {
                Some("LB")
            } else if hit(RightTrigger) {
                Some("RB")
            } else if self.confirm && free && !self.point_world {
                Some("E")
            } else {
                None
            };
        }
    }
    fn step_scroll(&mut self, axis: f32, dt: f32) {
        let direction = if axis.abs() < 0.38 {
            0
        } else {
            axis.signum() as i32
        };
        self.scroll = 0;
        self.scroll_repeat -= dt;
        if direction != 0 && (self.scroll_held != direction || self.scroll_repeat <= 0.) {
            self.scroll = direction;
            self.scroll_repeat = if self.scroll_held == direction {
                0.24
            } else {
                0.48
            };
        }
        self.scroll_held = direction;
    }
    pub fn position(&self, bounds: Rect) -> Option<Pos2> {
        let point = self.cursor.unwrap_or(pos2(512., 320.)) + self.drift;
        if self.cursor.is_none() && self.drift == Offset::ZERO {
            return None;
        }
        Some(bounds.shrink(2.).clamp(point))
    }
    /// Restored controls, section shortcuts and directional steps all need
    /// the exact binding when the same action appears in more than one place.
    pub fn snap_to(&mut self, (rect, key, action): &(Rect, String, Action)) {
        let at = landing(*rect, action);
        self.cursor = Some(at);
        self.snapped = Some((at, key.clone(), action.clone()));
    }
    /// Tab faces are drawn before reflow sees the completed target list.
    /// Preview the same destination without moving the tip or its press.
    pub fn resized_snap(&self, layout: (Rect, f32, Pos2, f32)) -> Option<(String, Action)> {
        let (previous, key, action) = self.snapped.as_ref()?;
        (self.pad
            && self.drift == Offset::ZERO
            && self.cursor == Some(*previous)
            && self.layout.is_some_and(|old| old != layout))
        .then(|| (key.clone(), action.clone()))
    }
    /// A drag threshold has meaning only within one transform. A new
    /// confirmation may arrive in the first frame at the new scale.
    pub fn reflow(
        &mut self,
        layout: (Rect, f32, Pos2, f32),
        targets: &Targets,
        pointer: &mut Option<Pos2>,
    ) {
        if self.drift != Offset::ZERO {
            self.snapped = None;
        }
        if !self.layout.replace(layout).is_some_and(|old| old != layout) {
            return;
        }
        // Old hand samples use the previous screen transform.
        self.trail.clear();
        self.pond_press = None;
        if self.drag.is_some() || self.gear_drag.is_some() {
            // A fresh press in this sample already owns the new window size.
            if self.confirm {
                self.drag = None;
                self.gear_drag = None;
                self.pressed_target = None;
                self.pressed_stroke = None;
            } else {
                self.cancel_press();
            }
        }
        if self.pad
            && let Some((previous, key, action)) = &mut self.snapped
            && self.cursor == Some(*previous)
        {
            let target = targets.iter().find(|(_, k, a)| k == key && a == action);
            // Preserve a matched hold. Reprojecting a displaced hand must
            // never rescue a release that would fail the original hit test.
            if !target.is_some_and(|(r, _, _)| pointer.is_some_and(|at| r.contains(at))) {
                self.pressed_target = None;
            }
            self.cursor = target.map(|(r, _, a)| landing(*r, a));
            *pointer = self.cursor;
            if let Some(at) = self.cursor {
                *previous = at;
            } else {
                // A vanished target needs a new direction before A can act.
                self.snapped = None;
            }
        }
    }
    /// Choose a target by direction in screen coordinates, with wrapping at
    /// an outside edge. The pointer can always leave the grid by stick.
    pub fn navigate(&mut self, targets: &Targets, at: Option<Pos2>, free: bool) {
        self.move_pointer(targets, at, free, false);
    }
    pub fn spatial(&self, panel: &Panel) -> bool {
        !matches!(panel, Panel::World | Panel::Pond)
            && self.drag.is_none()
            && self.gear_drag.is_none()
    }
    pub fn navigate_menu(&mut self, targets: &Targets, at: Option<Pos2>) {
        self.move_pointer(targets, at, false, true);
    }
    fn move_pointer(&mut self, targets: &Targets, at: Option<Pos2>, free: bool, menu: bool) {
        if !self.pad || free && !self.point_world {
            return;
        }
        // A temporary typewriter control may expire without a button
        // press. Only redirect the pointer if it is still on that control.
        let read = targets
            .iter()
            .find(|(_, _, a)| *a == Action::Read)
            .map(|v| v.0);
        let lost = read.is_none()
            && self
                .last_read
                .is_some_and(|r| at.is_some_and(|pt| r.contains(pt)));
        self.last_read = read;
        let at = if lost {
            self.snap = true;
            None
        } else {
            at
        };
        // The prompt follows a moving branch. A stationary glove over
        // empty forest can acquire it once. Never redirect a held press,
        // an intentional menu focus or a player moving away with the stick.
        let jumping = Action::Do(Cmd::Jump);
        let next = targets.iter().find(|(_, _, a)| *a == jumping).map(|t| t.0);
        let previous = self.last_jump;
        self.last_jump = next;
        let at = if let Some(r) = next
            && self.drift == Offset::ZERO
            && self.direction == Offset::ZERO
            && self.restore.is_none()
            && self.drag.is_none()
            && (previous
                .is_some_and(|v| at.is_some_and(|p| p.distance_sq(landing(v, &jumping)) < 1.))
                || previous.is_none()
                    && !self.held
                    && !self.release
                    && at.is_none_or(|pt| !targets.iter().any(|(b, _, _)| b.contains(pt))))
        {
            Some(landing(r, &jumping))
        } else {
            at
        };
        self.cursor = at;
        if targets.is_empty() {
            return;
        }
        let choosing_reply = targets
            .iter()
            .any(|(_, _, action)| matches!(action, Action::Go(Panel::Talk(_)) | Action::Reply(..)));
        let priority = |k: &str, action: &Action| match action {
            Action::Read | Action::AdvanceLine => 0,
            _ if k == "T" && choosing_reply => 0,
            Action::Do(Cmd::Recruit(_)) => 0,
            // The primary Close control should still be the landing
            // point when an inspectable profile row (1) is added above it.
            Action::Back if k == "E" => 1,
            Action::Reply(_, 0) => 1,
            Action::NewGame => 3,
            Action::Quit => 20,
            _ => match k {
                "E" => 2,
                "C" if matches!(action, Action::Do(Cmd::Snare)) => 1,
                "Space" => 3,
                "R" => 7,
                "1" => 2,
                "Esc" => 9,
                _ => 4,
            },
        };
        let default = targets
            .iter()
            .min_by_key(|(_, key, a)| priority(key, a))
            .unwrap();
        if self.snap && at.is_none() {
            self.snapped = None;
            let key = self.restore_key.take();
            let restored = self.restore.take().and_then(|a| {
                targets
                    .iter()
                    .find(|(_, k, act)| a == *act && key.as_ref().is_none_or(|old| old == k))
            });
            if let Some(target) = restored.or_else(|| key.is_none().then_some(default)) {
                self.snap_to(target);
            }
        }
        if self.drift != Offset::ZERO || self.direction != Offset::ZERO || self.confirm {
            self.glide = None;
        }
        self.snap = false;
        if self.direction == Offset::ZERO {
            return;
        }
        let dir = self.direction.normalized();
        let from = self
            .cursor
            .unwrap_or_else(|| landing(default.0, &default.2));
        if let Some(i) = neighbor(targets, from, dir, menu) {
            self.snap_to(&targets[i]);
        }
    }

    pub fn direct(
        &self,
        panel: &Panel,
        active: bool,
        trip: bool,
        targets: &Targets,
    ) -> Option<Action> {
        if self.shortcut.is_none()
            && trip
            && *panel == Panel::World
            && let Some(way) = self.fork
        {
            return targets
                .iter()
                .find(|(_, _, v)| *v == Action::Do(Cmd::Steer(way)))
                .map(|v| v.2.clone());
        }
        let key = self.shortcut?;
        if panel.modal() && key == "Start" && *panel != Panel::Help {
            return None;
        }
        let keyed = |k: &str| {
            targets
                .iter()
                .find(|(_, s, _)| s == k)
                .map(|(_, _, a)| a.clone())
        };
        let command = |cmd: Cmd| {
            targets
                .iter()
                .find(|(_, _, a)| matches!(a,Action::Do(act) if *act==cmd))
                .map(|(_, _, a)| a.clone())
        };
        let world = *panel == Panel::World;
        match key {
            "Esc" if trip && world => keyed("R"),
            "Esc" if world && active => Some(Action::Back),
            "Esc" => Some(Action::Back),
            "Start" if trip && world => Some(Action::Do(Cmd::Pause)),
            "Start" if *panel == Panel::Help => Some(Action::Back),
            "Start" => Some(Action::Go(Panel::Help)),
            "Tab" if world && active => keyed("V").or_else(|| keyed("P")),
            "Tab" if *panel == Panel::Board => Some(Action::Back),
            "Tab" if !active => keyed("Tab"),
            "J" if *panel == Panel::Journal => Some(Action::Back),
            "J" => keyed("J"),
            "West" if world && trip => command(Cmd::Snare),
            "LT" if world && trip => command(Cmd::Gather).or_else(|| command(Cmd::Follow)),
            "West" if world && !active => keyed("T"),
            "West" if *panel == Panel::Crew => keyed("G"),
            "West" if matches!(panel, Panel::Talk(_) | Panel::Answer(..)) => {
                keyed("R").or_else(|| keyed("A"))
            }
            "West" => None,
            "RT" if world => command(Cmd::Parry).or_else(|| command(Cmd::Counter)),
            "LB" if trip && world => command(Cmd::Flash),
            "LB" if matches!(panel, Panel::Talk(_) | Panel::Answer(..) | Panel::Visit(..)) => {
                keyed("Enter")
            }
            "RB" if trip && world => command(Cmd::Assist).or_else(|| command(Cmd::Continue)),
            "LB" | "RB" => targets
                .iter()
                .find(|(_, _, a)| matches!(a,Action::Flip(n) if (*n>0)==(key=="RB")))
                .map(|(_, _, a)| a.clone()),
            "E" => keyed("E"),
            _ => None,
        }
    }
}

pub fn sample(
    mut p: ResMut<Play>,
    pads: Query<(Entity, &Gamepad, Option<&Name>)>,
    time: Res<Time<Real>>,
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    windows: Query<&Window>,
) {
    let free = p.panel == Panel::World && !p.in_field();
    let b = &mut p.controls;
    b.direction = Offset::ZERO;
    b.fork = None;
    b.drift = Offset::ZERO;
    b.shortcut = None;
    b.confirm = false;
    b.release = false;
    b.run = false;
    b.scroll = 0;
    b.look = Vec2::ZERO;
    b.walk = Vec2::ZERO;
    if windows.iter().any(|w| !w.focused) {
        b.cancel();
        return;
    }
    let connected = !pads.is_empty();
    if connected != b.connected {
        b.connected = connected;
        if connected {
            for (_, _, name) in &pads {
                eprintln!(
                    "Gamepad connected · {}",
                    name.map_or("game controller", Name::as_str)
                );
            }
        } else {
            b.mouse_mode();
            eprintln!("Gamepad disconnected");
        }
    }
    if keys.get_just_pressed().next().is_some() || mouse.get_just_pressed().next().is_some() {
        b.mouse_mode();
        return;
    }
    // A fresh press can take over. An older release on another controller
    // must neither confirm nor discard the current controller's choice.
    let Some((entity, g, _)) = pads.iter().max_by_key(|(id, g, _)| {
        if g.digital().get_just_pressed().next().is_some() {
            5
        } else if b.south_owner == Some(*id) {
            4
        } else if g.digital().get_just_released().next().is_some() {
            3
        } else if g.digital().get_pressed().next().is_some() {
            2
        } else if g.left_stick().length() > 0.20 || g.right_stick().length() > 0.20 {
            1
        } else {
            0
        }
    }) else {
        return;
    };
    if let Some(owner) = b.south_owner
        && (owner != entity
            || !(g.pressed(GamepadButton::South) || g.just_released(GamepadButton::South)))
    {
        b.cancel_press();
    }
    b.read(entity, g, free, time.delta_secs().min(0.08));
}

#[cfg(test)]
mod tests {
    use super::*;
    use first_light::Turn;

    #[test]
    fn compact_fork_keeps_the_glove_clear_of_materials_and_confirm() {
        let mut pad = Controls {
            pad: true,
            ..Default::default()
        };
        let signs: Vec<_> = Turn::ALL
            .into_iter()
            .enumerate()
            .map(|(idx, turn)| {
                let r = Rect::from_center_size(
                    pos2(332. + 180. * idx as f32, if idx == 1 { 245. } else { 261. }),
                    vec2(170., 68.),
                );
                (r, (idx + 1).to_string(), Action::Do(Cmd::Steer(turn)))
            })
            .collect();
        pad.enter();
        for (r, _, cmd) in &signs {
            pad.navigate(&signs, pad.cursor, false);
            let tip = pad.cursor.unwrap();
            assert_eq!(tip, landing(*r, cmd));
            assert!(r.shrink(8.).contains(tip));
            // Envelope of the upright hand, including the edge and cuff.
            let hand = Rect::from_min_max(tip - vec2(12., 4.), tip + vec2(12., 32.));
            let materials = Rect::from_center_size(r.center() + vec2(6., 16.), vec2(91., 18.));
            let confirm =
                Rect::from_center_size(pos2(r.right() - 18., r.center().y), vec2(28., 28.));
            assert!(!hand.intersects(materials) && !hand.intersects(confirm));
            assert!(
                signs
                    .iter()
                    .all(|(other, _, _)| r == other || !hand.intersects(*other))
            );
            pad.direction = vec2(1., 0.);
        }
        pad.direction = Offset::ZERO;
        let free = signs[0].0.center();
        pad.navigate(&signs, Some(free), false);
        assert_eq!(pad.cursor, Some(free));
        assert_eq!(landing(signs[0].0, &Action::Back), free);
    }

    #[test]
    fn steering_leaves_all_three_answer_lines_readable() {
        let mut pad = Controls {
            pad: true,
            ..Default::default()
        };
        let cards: Vec<_> = Turn::ALL
            .into_iter()
            .enumerate()
            .map(|(idx, turn)| {
                let card = Rect::from_min_size(
                    pos2(104. + 276. * idx as f32, if idx == 1 { 242. } else { 258. }),
                    vec2(264., 125.),
                );
                (card, (idx + 1).to_string(), Action::Do(Cmd::Steer(turn)))
            })
            .collect();

        pad.enter();
        for (card, _, cmd) in &cards {
            pad.navigate(&cards, pad.cursor, false);
            let tip = pad.cursor.unwrap();
            assert!(card.contains(tip) && card.contains(tip + vec2(33., 27.)));
            assert!(tip.y > card.center().y + 23. && tip.x > card.center().x + 72.);
            assert_eq!(tip, landing(*card, cmd));
            pad.direction = vec2(1., 0.);
        }
        let p = cards[1].0.center() + vec2(7., -11.);
        pad.direction = Offset::ZERO;
        pad.navigate(&cards, Some(p), false);
        assert_eq!(pad.cursor, Some(p));
        pad.enter();
        pad.restore = Some(cards[2].2.clone());
        pad.navigate(&cards, None, false);
        assert_eq!(pad.cursor, Some(landing(cards[2].0, &cards[2].2)));
    }
}
