//! Screen-space hand with the index fingertip exactly at the tested position.
use super::*;
use egui::{Pos2, Stroke, StrokeKind, vec2};
// Timed water commands are re-sampled every frame. The selected offering
// identifies the button, while the release determines where it lands.
pub(super) fn same_control(down: &Action, up: &Action) -> bool {
    match (down, up) {
        (Action::Do(Cmd::Launch(a)), Action::Do(Cmd::Launch(b))) => {
            a.items == b.items && a.arc == b.arc && a.drop == b.drop
        }
        (
            Action::Do(Cmd::Wish {
                items: a, arc: aa, ..
            }),
            Action::Do(Cmd::Wish {
                items: b, arc: bb, ..
            }),
        ) => a == b && aa == bb,
        (Action::Do(Cmd::Toss { item: a, .. }), Action::Do(Cmd::Toss { item: b, .. })) => a == b,
        (Action::Do(Cmd::Handful { count: a, .. }), Action::Do(Cmd::Handful { count: b, .. })) => {
            a == b
        }
        _ => down == up,
    }
}
// LT and RT choose a peer in the current surface. Shoulders remain
// page controls. Resolve against this frame's real actions, so hidden
// sections and unavailable pages cannot receive controller input.
fn section(s: &Play, u: &Pad) -> Option<Action> {
    use Panel::*;
    let button = s.controls.shortcut?;
    let wearer = matches!(s.panel, Gear(_) | Compare(..)) && matches!(button, "LB" | "RB");
    let forward = match button {
        "LB" if wearer => false,
        "RB" if wearer => true,
        "LT" => false,
        "RT" => true,
        _ => return None,
    };
    let adjacent = |i: usize, n: usize| {
        if forward {
            (i + 1) % n
        } else {
            (i + n - 1) % n
        }
    };
    let pages = |a: &Action| matches!(a,Action::Flip(n) if (*n>0)==forward);
    let guide = [Journal, Chart, Bestiary, Chronicles];
    if let Some(i) = guide.iter().position(|v| *v == s.panel) {
        let next = Action::Go(guide[adjacent(i, guide.len())].clone());
        return u.targets.iter().any(|(_, _, a)| *a == next).then_some(next);
    }
    if matches!(
        s.panel,
        Title | Survey(..) | Results(..) | Trace(..) | WindowRoads
    ) {
        return u
            .targets
            .iter()
            .map(|(_, _, a)| a)
            .find(|a| pages(a))
            .cloned();
    }
    let mut current = None;
    let mut options = Vec::new();
    for (_, _, a) in &u.targets {
        let selected = match (&s.panel, a) {
            (World, Action::Haul(lost)) if s.game.reading => *lost == s.lost,
            (Archive(_), Action::Haul(lost)) => *lost == s.lost,
            (Profile(_), Action::BuildTab(gear)) => *gear == (s.page == 1),
            (Gear(p), Action::Wearer(who)) if wearer => p == who,
            (Compare(a, b), Action::CompareSide(left, p)) if *left == wearer => {
                if *left {
                    a == p
                } else {
                    b == p
                }
            }
            (Gear(_), Action::Filter(kind)) if !wearer => *kind == s.filter,
            (Tower | Companions | Case | Craft | Keeper | Plots, Action::Select(i)) => {
                *i == s.selected
            }
            (Stores, Action::Filter(kind)) => *kind == s.filter,
            (Crew, Action::Ally(p)) if s.moving.is_none() => {
                s.roster().get(s.page * 3 + s.selected) == Some(p)
            }
            _ => continue,
        };
        if selected {
            current = Some(options.len());
        }
        options.push(a);
    }
    let i = current?;
    (options.len() > 1).then(|| options[adjacent(i, options.len())].clone())
}
// Restore the exact page link or row, even across a resize. A different
// control at the old point must never inherit focus or an earlier press.
fn page_focus(u: &Pad, b: &mut crate::controls::Controls, page: usize, lost: bool) {
    let Some((from, source)) = b.page_focus.take() else {
        return;
    };
    // A queued turn may be discarded. Leave the next press on this page alone.
    if from == page {
        return;
    }
    if b.direction != egui::Vec2::ZERO || b.drift != egui::Vec2::ZERO {
        return;
    }
    let under = u
        .targets
        .iter()
        .find(|(r, _, _)| b.cursor.is_some_and(|p| r.contains(p)));
    if under.is_some_and(|(_, _, a)| *a == source) {
        return;
    }
    b.cancel_press();
    if u.page_turning {
        // A moving sheet temporarily hides all inventory hit regions.
        b.page_focus = Some((from, source));
        if under.is_some() {
            b.cursor = None;
        }
        return;
    }
    let target = u
        .targets
        .iter()
        .find(|(_, _, a)| *a == source)
        .or_else(|| {
            u.targets
                .iter()
                .find(|(_, _, a)| matches!(a, Action::Select(_) | Action::Offset(0)))
        })
        .or_else(|| {
            u.targets
                .iter()
                .find(|(_, key, a)| (key == "Q" && *a == Action::Back) || *a == Action::Haul(!lost))
        });
    if let Some(target) = target {
        b.snap_to(target);
    } else {
        b.cursor = None;
    }
}
pub fn finish(u: &mut Pad, s: &mut Play) {
    if !u.live {
        return;
    }
    let world = s.panel == Panel::World && !s.in_field();
    let field = s.in_field();
    let trip = s.game.expedition.is_some();
    // The simulation advances before egui receives this frame's presses.
    // At a direct swap a tap aimed at the last painted E must not commit
    // the other action before its cue has appeared. LT stays independent.
    let trail_prompt = u.targets.iter().find_map(|(_, key, action)| {
        (key == "E" && matches!(action, Action::Do(Cmd::Jump | Cmd::Follow)))
            .then(|| action.clone())
    });
    let swapped = s
        .controls
        .trail_prompt
        .as_ref()
        .zip(trail_prompt.as_ref())
        .is_some_and(|(previous, current)| previous != current);
    if swapped && u.next == trail_prompt && u.down("E") {
        u.next = None;
        u.fired = None;
    }
    s.controls.trail_prompt = trail_prompt;
    s.controls.reflow(
        (u.viewport, u.scale, u.origin, u.ctx.pixels_per_point()),
        &u.targets,
        &mut u.pointer,
    );
    let mouse_took_over = s.controls.pad
        && !s.controls.held
        && u.ctx
            .pointer_hover_pos()
            .zip(s.controls.last_mouse)
            .is_some_and(|(mouse, last)| last.distance_sq(mouse) > 4.);
    if s.panel == Panel::Pond && !mouse_took_over {
        pond::input(u, s);
    }
    // The three gathering strokes reuse the same action and rectangle.
    // A delayed frame can cross the entire gap between two open windows.
    let stroke = s
        .game
        .expedition
        .as_ref()
        .and_then(|t| t.contact_window().map(|(i, _, _)| (t.id, t.step, i)));
    // A press can outlive a prompt. Resolve clicks against the action that
    // was under the finger on press. Explicit drops below use their own rules.
    if u.pressed {
        s.controls.pressed_target = u.pointer.and_then(|at| {
            u.targets
                .iter()
                .find(|(r, _, _)| r.contains(at))
                .map(|(_, _, a)| a.clone())
        });
        s.controls.pressed_stroke = stroke;
    }
    // Auto can replace a question before this frame's input is dispatched.
    // Even a full loop back to the same words needs a fresh reply.
    if let Panel::Talk(who) = s.panel {
        let turn = (who, s.game.people[&who].scene);
        if s.controls
            .reply_turn
            .replace(turn)
            .is_some_and(|old| old != turn)
        {
            if matches!(s.controls.pressed_target, Some(Action::Reply(..))) {
                s.controls.cancel_press();
            }
            if matches!(u.next, Some(Action::Reply(..))) {
                u.next = None;
                u.fired = None;
            }
        }
    }
    if s.controls.pressed_target == Some(Action::Do(Cmd::Gather))
        && s.controls.pressed_stroke != stroke
    {
        s.controls.cancel_press();
    }
    if s.panel.confirmation()
        && let Some(down) = &s.controls.pressed_target
        && (s.controls.direction != egui::Vec2::ZERO
            || !u
                .pointer
                .is_some_and(|p| u.targets.iter().any(|(r, _, a)| r.contains(p) && a == down)))
    {
        s.controls.cancel_press();
    }
    if swapped && u.pressed && s.controls.pressed_target == s.controls.trail_prompt {
        s.controls.pressed_target = None;
    }
    // Freeze a report on press. A timed mouse stroke also belongs to
    // the window under the press, even if release falls on the next swing.
    // Focused A keeps its normal matching-release contract.
    let immediate = u
        .pointer
        .filter(|_| u.pressed && !s.game.paused && s.panel == Panel::World)
        .and_then(|at| {
            u.targets.iter().find(|(r, key, action)| {
                r.contains(at)
                    && match action {
                        Action::Do(Cmd::Pause) => key == "H",
                        Action::Do(Cmd::Gather) => {
                            !u.controller
                                && s.game
                                    .expedition
                                    .as_ref()
                                    .is_some_and(|t| t.harvest_window())
                        }
                        _ => false,
                    }
            })
        });
    if let Some((r, _, action)) = immediate {
        s.controls.pressed_target = None;
        u.next = Some(action.clone());
        u.fired = Some(*r);
    }
    if u.released && immediate.is_none() {
        let down = s.controls.pressed_target.take();
        s.controls.pressed_stroke = None;
        let aiming_water = u.fired.is_none()
            && down.is_none()
            && matches!(
                &u.next,
                Some(Action::Do(
                    Cmd::Toss { .. } | Cmd::Wish { .. } | Cmd::Launch(_)
                ))
            );
        // A fresh key parks the pointer. Its command has no mouse target
        // and cannot be invalidated by an unrelated mouse-up in this pass.
        if u.pointer.is_some()
            && !aiming_water
            && !down
                .as_ref()
                .zip(u.next.as_ref())
                .is_some_and(|(a, b)| same_control(a, b))
        {
            u.next = None;
            u.fired = None;
        }
    }
    if s.panel == Panel::Crew {
        let under = u
            .pointer
            .and_then(|v| u.targets.iter().find(|(r, _, _)| r.contains(v)));
        if u.pressed
            && let Some((_, _, Action::Ally(person))) = under
            && let Some(pt) = u.pointer
        {
            s.controls.drag = Some((*person, pt));
        }
        if u.released
            && let Some((person, start)) = s.controls.drag.take()
            && let Some(pt) = u.pointer
            && start.distance(pt) > 5.
        {
            u.next = None;
            if let Some((r, _, action)) = under {
                let dest = match action {
                    Action::Ally(to) => s.game.position(*to),
                    Action::Do(Cmd::Place(_, n)) => Some(*n as usize),
                    _ => None,
                };
                if let Some(n) = dest {
                    u.next = Some(Action::Do(Cmd::Place(person, n as u8)));
                    u.fired = Some(*r);
                }
            }
        }
    }
    if let Panel::Gear(who) = s.panel {
        // The comparison panel can mirror a tile's action. Its command is
        // clickable, but only actual stock and body tiles participate in drags.
        let under = u.pointer.and_then(|pt| {
            u.targets
                .iter()
                .enumerate()
                .find(|(i, (r, _, _))| !u.slants.contains_key(i) && r.contains(pt))
                .map(|(_, target)| target)
        });
        if u.pressed
            && let Some((_, _, Action::Select(index))) = under
            && let Some(pt) = u.pointer
            && let Some((id, _)) = s.gear_rows(who).get(*index)
            && s.filter.is_none()
            && s.game.amount(id) > 0
        {
            s.controls.gear_drag = Some(((*id).clone(), pt));
        }
        if u.released
            && let Some((id, start)) = s.controls.gear_drag.take()
            && let Some(pt) = u.pointer
            && pt.distance(start) > 5.
        {
            u.next = None;
            if let Some((r, _, Action::GearSlot(person, slot))) = under {
                if slot.accepts(s.data.rules.items[&id].slot) {
                    // Dropping an identical spare must not detach an
                    // already fitted catch from the current weapon.
                    u.next = Some(if s.game.members[person].kit.get(slot) == Some(&id) {
                        Action::GearSlot(*person, *slot)
                    } else {
                        wardrobe::fit(*person, id, *slot)
                    });
                    u.fired = Some(*r);
                } else {
                    s.notice(format!(
                        "{} needs the {} slot.",
                        s.data.rules.items[&id].name,
                        s.data.rules.items[&id].slot.unwrap().key()
                    ));
                }
            }
        }
    }
    let opening = s.opening();
    let tab = if s.controls.pad { section(s, u) } else { None };
    let inspecting_bag = s.inspecting_bag();
    let b = &mut s.controls;
    let now = s.real_time;
    if let Some(mouse) = u.ctx.pointer_hover_pos() {
        if mouse_took_over {
            b.mouse_mode();
        }
        if !b.pad {
            if u.pressed
                || b.pond_press.is_some()
                || b.parked_at.is_some_and(|p| p.distance_sq(mouse) >= 1.)
            {
                b.parked_at = None;
            }
            if u.ctx.input(|i| {
                i.events.iter().any(|ev| {
                    matches!(
                        ev,
                        egui::Event::Key {
                            pressed: true,
                            repeat: false,
                            ..
                        }
                    )
                })
            }) && !u.pressed
            {
                b.parked_at = Some(mouse);
            }
            if b.parked_at.is_some() {
                u.ctx.set_cursor_icon(egui::CursorIcon::None);
            }
        }
        b.last_mouse = Some(mouse);
    }
    if opening {
        if matches!(s.controls.shortcut, Some("E" | "Esc"))
            || u.clicked
            || u.down("Enter")
            || u.down("E")
            || u.down("Esc")
        {
            u.next = Some(Action::SkipIntro);
        }
        return;
    }
    let mut direct = None;
    if b.pad {
        // The first controller edge after a keyboard command only
        // acquires focus. Recover exactly that live action or fall back to
        // normal pad entry. Never steer by a recycled tile number.
        if matches!(s.panel, Panel::Gear(_))
            && b.snap
            && b.confirm
            && u.pointer.is_none()
            && b.direction == egui::Vec2::ZERO
            && b.drift == egui::Vec2::ZERO
            && b.restore.is_none()
            && b.restore_key.is_none()
            && let Some(last) = b.gear_command.as_ref()
            && u.targets
                .iter()
                .any(|(_, key, now)| key == "E" && now == last)
        {
            b.restore = Some(last.clone());
            b.restore_key = Some("E".into());
            b.cancel_press();
        }
        if !b.spatial(&s.panel) {
            b.navigate(&u.targets, u.pointer, world);
        } else {
            if b.snap
                && u.pointer.is_none()
                && b.restore.is_none()
                && b.restore_key.is_none()
                && let Some(i) = guide::entry(&s.panel, u)
            {
                b.restore = Some(u.targets[i].2.clone());
                b.restore_key = Some(u.targets[i].1.clone());
            }
            b.navigate_menu(&u.targets, u.pointer);
        }
        page_focus(u, b, s.page, s.lost);
        if let Some(tab) = tab {
            // A page shortcut need not move the hand to a button which
            // can disappear at either end. LB/RB already leave it in place.
            if !matches!(tab, Action::Flip(_))
                && let Some(target) = u.targets.iter().find(|(_, _, a)| *a == tab)
            {
                b.glide = b.cursor.map(|pt| (pt, now));
                b.snap_to(target);
            }
            direct = Some(tab);
        } else {
            direct = b.direct(&s.panel, field, trip, &u.targets);
        }
        if b.shortcut == Some("Tab")
            && !field
            && s.game.built(Project::Home)
            && !s.panel.modal()
            && !matches!(s.panel, Panel::Board | Panel::Talk(_))
            && !inspecting_bag
            && s.moving.is_none()
        {
            direct = Some(Action::Go(Panel::Board));
        }
        if b.shortcut == Some("Esc") && world && !s.walker.path.is_empty() {
            s.walker.stop();
            direct = None;
        }
        if let Some(action) = direct.as_ref() {
            let binding = match (b.shortcut, action) {
                (Some("Tab"), Action::Go(Panel::Board)) => Some("Tab"),
                (Some("West"), Action::Go(Panel::Tower)) if world => Some("T"),
                _ => None,
            };
            u.fired = u
                .targets
                .iter()
                .filter(|(_, _, a)| a == action)
                .min_by_key(|(_, key, _)| binding.is_some_and(|k| key != k))
                .map(|(r, _, _)| *r);
        }
    }
    if let Some(action) = direct {
        u.next = Some(action);
    }
    // A retained menu cursor is inert during walk mode. Showing it would
    // suggest the wrong target for A, which uses the nearby interaction.
    let at = if b.pad && !u.roam {
        b.cursor
    } else {
        u.pointer
    };
    if b.pad || at.is_some() {
        u.ctx.set_cursor_icon(egui::CursorIcon::None);
    }
    let active = if b.pad || u.focus.is_none() {
        at.and_then(|pt| u.targets.iter().position(|(r, _, _)| r.contains(pt)))
    } else {
        u.focus
    };
    // Left and A can arrive in the same sample. Moving straight to
    // Inspect is not a drag onto a worn slot. Retire the grid press and
    // keep the comparison until a fresh A on the visible command.
    if b.pad
        && u.pressed
        && b.direction != egui::Vec2::ZERO
        && b.gear_drag.is_some()
        && u.gear_preview.is_some()
        && active.is_some_and(|i| u.targets[i].1 == "E")
    {
        b.cancel_press();
    }
    // Directional navigation and LT/RT may have moved the focus since
    // the grid was drawn. Use the same final target as the A cue.
    if let Panel::Gear(who) = s.panel
        && let Some(i) = active
        && !u.slants.contains_key(&i)
        && b.gear_drag
            .as_ref()
            .is_none_or(|(_, start)| at.is_some_and(|point| point.distance(*start) <= 5.))
    {
        wardrobe::focus_prompt(u, s, who, i);
    }
    let b = &mut s.controls;
    letterpress::resolve(u, active);
    let down = if b.pad {
        b.held
    } else {
        u.ctx.input(|i| i.pointer.primary_down())
    };
    if down
        && let Some(i) = active
        && let Some(face) = u.slants.get(&i)
        && b.pressed_target
            .as_ref()
            .is_some_and(|a| same_control(a, &u.targets[i].2))
    {
        letterpress::sheet(u, face.shrink(1.), alpha(NIGHT, 38));
        u.line(
            face.left() + 12.,
            face.bottom() - 3.,
            face.right() - 12.,
            face.bottom() - 3.,
            if b.pad { NIGHT } else { GOLD },
            2.2,
        );
    }
    if let Some(r) = u.fired {
        b.ripple = Some((r, now));
    }
    if let Some((r, t)) = b.ripple {
        let age = ((now - t) / 0.39).min(1.);
        let glow = 1. - age;
        if age < 1. {
            let index = u.targets.iter().position(|(area, _, _)| *area == r);
            let shade = alpha(GOLD, (63. * glow * glow) as u8);
            if let Some(face) = index.and_then(|i| u.slants.get(&i)) {
                // The next reply can be a purchase. Keep even transient ink
                // inside the command that was actually pressed.
                letterpress::sheet(u, face.shrink(1.), shade);
            } else {
                if let Some(i) = index {
                    u.painter.rect_filled(u.area(r), 3., shade);
                    outline(u, i, 1. + age * 6., 1.45, alpha(GOLD, (197. * glow) as u8));
                }
                for n in 0..6 {
                    let x = r.left() + r.width() * (0.08 + n as f32 * 0.165);
                    u.gem(
                        x,
                        r.top() - age * (14. + (n % 3) as f32 * 6.),
                        2.7 * glow,
                        alpha(MINT, (240. * glow) as u8),
                    );
                }
            }
        }
    }
    // During a held drag only the drop preview should cover the world.
    // The idle hint for a socket can hide the dragged item or its owner.
    if b.held || u.ctx.input(|i| i.pointer.primary_down()) {
        u.tips.clear();
    }
    let Some(at) = at else {
        b.trail.clear();
        if let Some(i) = u.focus {
            focus(u, i, false, now);
        }
        return;
    };
    if let Some(i) = active {
        focus(u, i, b.pad, now);
    }
    let snapped = active.is_some_and(|i| at.distance_sq(u.targets[i].0.center()) < 0.01)
        && b.drift == egui::Vec2::ZERO;
    let at = if let Some((from, began)) = b.glide
        && b.pad
    {
        let t = ((now - began) / 0.18).clamp(0., 1.);
        if t >= 1. {
            b.glide = None;
        }
        from.lerp(at, t * t * (3. - 2. * t))
    } else {
        at
    };
    let hovering = active.filter(|&i| u.targets[i].0.contains(at));
    // An Auto choice becomes noninteractive story copy at the same place
    // on screen. Do not paint an opaque, parked glove over the answer.
    let reading_road = s.panel == Panel::World
        && s.game
            .expedition
            .as_ref()
            .is_some_and(|t| t.path().is_some() && (hovering.is_none() || t.fork_left().is_some()));
    let rest = hand_rest(
        &mut b.trail,
        at,
        now,
        (hovering.is_some() || reading_road) && !down,
    );
    // A click on one beat can leave the hand right over the next beat,
    // including an unclickable receipt moving beneath a stationary mouse.
    // Cover the cuff and its trail as well as the point of contact.
    if u.timing_ink.iter().any(|r| r.expand(36.).contains(at)) {
        // Keep the last position and its timestamp for the existing fade.
        // Earlier points would leave a trail over a moving cue.
        b.trail.drain(..b.trail.len().saturating_sub(1));
        let aiming = b.pad && hovering.is_some();
        if (!b.pad || !snapped) && (!aiming || rest < 1.) {
            let opacity = u.painter.opacity();
            if aiming {
                u.painter.set_opacity(opacity * (1. - rest));
            }
            let tone = match hovering {
                Some(_) if down => MINT,
                Some(_) => GOLD,
                None => WHITE,
            };
            if let Some(face) = u.timing_ink.iter().find(|r| r.contains(at)) {
                caption_tip(u, *face, at, tone);
            } else if aiming {
                aim_tip(u, at, down);
            } else {
                u.ring(at.x, at.y, 3., 2.8, NIGHT);
                u.ring(at.x, at.y, 3., 1.3, tone);
            }
            u.painter.set_opacity(opacity);
        }
        if b.pad
            && let Some(i) = active
        {
            confirmation(u, i, down);
        }
        return;
    }
    // Keep the focus frame and point along its edges. The glove can
    // cover the category, retreat label or the price and route below
    // a preview title, or even the command being held.
    if let Some(i) = hovering
        && (matches!(
            u.targets[i].2,
            Action::Highlight(_) | Action::Go(Panel::Leave)
        ) || matches!(s.panel, Panel::Tower | Panel::Craft))
    {
        b.trail.clear();
        if !b.pad || !snapped {
            let face = u.slants.get(&i).copied().unwrap_or(u.targets[i].0);
            caption_tip(u, face, at, if down { MINT } else { GOLD });
        }
        if b.pad {
            confirmation(u, i, down);
        }
        return;
    }
    if hovering.is_none()
        && matches!(s.panel, Panel::Tower | Panel::Craft)
        && preview_tip(u, at, &mut b.trail)
    {
        if b.pad
            && let Some(i) = active
        {
            confirmation(u, i, down);
        }
        return;
    }
    // The glove can hide a stock count even while its tip is above the
    // number. Keep the exact tip until a spare actually starts moving.
    if let Some(i) = hovering
        && matches!(s.panel, Panel::Gear(_))
        && matches!(u.targets[i].2, Action::Select(_))
        && !u.slants.contains_key(&i)
        && b.gear_drag
            .as_ref()
            .is_none_or(|(_, from)| at.distance(*from) <= 5.)
    {
        let held = down
            && b.pressed_target
                .as_ref()
                .is_some_and(|a| same_control(a, &u.targets[i].2));
        b.trail.clear();
        if !b.pad || !snapped {
            wardrobe::stock_tip(u, u.targets[i].0, at, held);
        }
        if b.pad {
            if held && let Some(cue) = u.cue_at(i) {
                u.ring(cue.x, cue.y, 13.5, 1.4, GOLD);
            }
            confirmation(u, i, held);
        }
        return;
    }
    if b.pad
        && b.drag.is_none()
        && b.gear_drag.is_none()
        && let Some(i) = active
        && (u.prompts.contains_key(&i)
            || snapped && !matches!(u.targets[i].2, Action::SkipIntro) && u.cue_at(i).is_some())
    {
        // With an exact D-pad landing the outline and binding carry focus.
        // Keep the exact point while aiming or pressing. At rest the
        // outline carries focus without masking a timed instruction.
        if !snapped && rest < 1. {
            let opacity = u.painter.opacity();
            u.painter.set_opacity(opacity * (1. - rest));
            aim_tip(u, at, down);
            u.painter.set_opacity(opacity);
        }
        confirmation(u, i, down);
        return;
    }
    let tile = s.game.reading
        && matches!(s.panel, Panel::World)
        && hovering.is_some_and(|i| matches!(u.targets[i].2, Action::Select(_)));
    let mut last = None;
    let opacity = u.painter.opacity();
    let mut ghosts = 0;
    for &(pt, t) in b.trail.iter().rev() {
        if now - t > 0.041 * (ghosts + 1) as f32 && at.distance(pt) > 10. && ghosts < 4 {
            u.painter
                .set_opacity(opacity * (0.32 - ghosts as f32 * 0.074));
            hand(u, pt, false, 0.);
            ghosts += 1;
        }
    }
    u.painter.set_opacity(opacity);
    for &(pt, t) in &b.trail {
        let f = (1. - (now - t) / 0.22).max(0.);
        if let Some(prev) = last {
            let prev: Pos2 = prev;
            let a = at.distance(pt);
            if prev.distance(pt) < 410. {
                u.line(
                    prev.x,
                    prev.y,
                    pt.x,
                    pt.y,
                    alpha(MINT, (f * 145.) as u8),
                    f * 2.7,
                );
                if a > 3. {
                    u.gem(pt.x, pt.y, f * 2.4, alpha(GOLD, (f * 225.) as u8));
                }
            }
        }
        last = Some(pt);
    }
    if let Some((person, from)) = b.drag
        && from.distance(at) > 5.
    {
        u.line(from.x, from.y, at.x, at.y, alpha(GOLD, 158), 1.2);
        u.portrait(avatar(person), at.x + 24., at.y + 21., 47.);
    }
    let body = hovering.and_then(|i| match u.targets[i] {
        (r, _, Action::GearSlot(_, slot)) if !u.slants.contains_key(&i) => Some((r, slot)),
        _ => None,
    });
    if let Some((key, from)) = &b.gear_drag
        && from.distance(at) > 5.
    {
        // Dock beside the socket, towards the portrait. Neither the worn
        // item nor the next row should disappear under a dragged spare.
        let preview = body.map_or(at + vec2(24., 22.), |(r, slot)| {
            let x = match slot {
                Slot::Head | Slot::Coat | Slot::Boots => r.right() + 32.,
                Slot::Tool | Slot::Ring | Slot::Band => r.left() - 32.,
            };
            egui::pos2(x, r.center().y)
        });
        u.item_seal(
            key,
            &s.data.rules.items[key].icon,
            preview.x,
            preview.y,
            50.,
        );
    }
    // Keep text readable through a stationary glove. Retain a bright tip.
    let fade = if tile {
        0.25
    } else if reading_road {
        0.9
    } else {
        0.7
    };
    u.painter.set_opacity(opacity * (1. - rest * fade));
    let over_haul = hovering.is_some_and(|i| matches!(u.targets[i].2, Action::Haul(_)));
    let over_gear = b.pad
        && matches!(s.panel, Panel::Gear(_))
        && hovering
            .is_some_and(|i| matches!(u.targets[i].2, Action::Select(_) | Action::GearSlot(..)));
    let compact_sign = b.pad
        && hovering.is_some_and(|i| {
            let (r, _, a) = &u.targets[i];
            r.height() < 100. && matches!(a, Action::Do(Cmd::Steer(_)))
        });
    // Keep the wrist below the quantity and out of the control lane.
    hand(
        u,
        at,
        down,
        if body.is_some() || over_haul {
            -2.75
        } else if over_gear || compact_sign {
            -1.
        } else if s.panel == Panel::Pond && s.cast_age.is_none() && at.x < 639. && at.y <= 508. {
            // Ease the cuff away from the two landing captions at the bank.
            ((at.y - 472.) / 28.).clamp(0., 1.)
        } else if tile {
            rest
        } else {
            0.
        },
    );
    u.painter.set_opacity(opacity);
    if rest > 0. {
        u.dot(at.x, at.y, 2.6, alpha(NIGHT, (rest * 218.) as u8));
        u.dot(at.x, at.y, 1.6, alpha(GOLD, (rest * 255.) as u8));
    }
    // The cursor, drag preview and ghosts must never obscure the binding.
    if b.pad
        && let Some(i) = active
    {
        confirmation(u, i, down);
    }
}

// A gap is never a target. Keep the point neutral even during a drag.
// Test the printed bounds on this layer, including wrapped copy, so a
// parked wrist or an earlier sample cannot hide a status or heading.
fn preview_tip(u: &Pad, at: Pos2, trail: &mut std::collections::VecDeque<(Pos2, f32)>) -> bool {
    use egui::Rect;
    let glove = |p: Pos2| Rect::from_min_max(p - vec2(5., 5.), p + vec2(35., 35.));
    let sweep = u.area(
        trail
            .iter()
            .fold(glove(at), |area, (p, _)| area.union(glove(*p))),
    );
    let mut overlap = false;
    let mut ink = Rect::NOTHING;
    u.ctx.graphics(|g| {
        let Some(layer) = g.get(u.painter.layer_id()) else {
            return;
        };
        for shape in layer.all_entries() {
            let egui::Shape::Text(text) = &shape.shape else {
                continue;
            };
            let face = Rect::from_min_size(text.pos, text.galley.size()).intersect(shape.clip_rect);
            if !face.is_positive() || !face.intersects(sweep) {
                continue;
            }
            overlap = true;
            let words = Rect::from_min_size(
                ((face.min - u.origin) / u.scale).to_pos2(),
                face.size() / u.scale,
            )
            .expand(5.);
            if words.contains(at) {
                ink = ink.union(words);
            }
        }
    });
    if !overlap {
        return false;
    }
    trail.clear();
    if ink.is_positive() {
        caption_tip(u, ink, at, WHITE);
    } else {
        u.ring(at.x, at.y, 3., 2.8, NIGHT);
        u.ring(at.x, at.y, 3., 1.3, WHITE);
    }
    true
}

fn aim_tip(u: &Pad, at: Pos2, down: bool) {
    u.ring(at.x, at.y, 4.4, 2.6, NIGHT);
    u.ring(at.x, at.y, 4.4, 1.1, if down { MINT } else { GOLD });
    u.dot(at.x, at.y, 1.2, WHITE);
}

fn caption_tip(u: &Pad, r: egui::Rect, at: Pos2, tone: Ink) {
    // Opposing strokes project the exact axes of the tip onto the frame.
    for (color, thickness) in [(NIGHT, 3.5), (tone, 1.8)] {
        for y in [r.top(), r.bottom()] {
            u.line(
                (at.x - 3.5).max(r.left()),
                y,
                (at.x + 3.5).min(r.right()),
                y,
                color,
                thickness,
            );
        }
        for x in [r.left(), r.right()] {
            u.line(
                x,
                (at.y - 3.5).max(r.top()),
                x,
                (at.y + 3.5).min(r.bottom()),
                color,
                thickness,
            );
        }
    }
}

fn confirmation(u: &Pad, i: usize, down: bool) {
    if let Some(system::Prompt::Tab { icon, tone }) = u.prompts.get(&i) {
        wardrobe::tab_prompt(u, icon, *tone, down);
    } else if let Some(p) = u.cue_at(i) {
        let (_, key, act) = &u.targets[i];
        if !matches!(act, Action::SkipIntro) {
            if down
                && matches!(
                    u.prompts.get(&i),
                    Some(
                        system::Prompt::Caption
                            | system::Prompt::Preview
                            | system::Prompt::Contact { .. }
                    )
                )
            {
                u.ring(p.x, p.y, 12.6, 1., GOLD);
            }
            let label = if matches!(act, Action::Back) && key != "E" {
                "B"
            } else {
                "A"
            };
            badge(u, p, label, true);
            if matches!(u.prompts.get(&i), Some(system::Prompt::Preview)) {
                u.text(p.x, p.y + 23., 33., "View", SANS, 13.8, WHITE, MID);
            }
        }
    }
}
fn outline(u: &Pad, i: usize, gap: f32, weight: f32, ink: Ink) {
    if let Some((r, _, _)) = u.targets.get(i) {
        u.painter.rect_stroke(
            u.area(r.expand(gap)),
            3.,
            Stroke::new(u.scale * weight, ink),
            StrokeKind::Outside,
        );
    }
}
fn focus(u: &Pad, i: usize, pad: bool, now: f32) {
    let Some((r, _, act)) = u.targets.get(i) else {
        return;
    };
    if matches!(act, Action::SkipIntro) {
        return;
    }
    u.help_at(i, now);
    if u.slants.contains_key(&i) {
        return;
    }
    if matches!(u.prompts.get(&i), Some(system::Prompt::Tab { .. })) {
        // The lower gold edge belongs to the open category. This upper
        // notch follows focus even when the player hasn't selected it.
        u.line(
            r.center().x - 6.,
            r.top() + 3.,
            r.center().x + 6.,
            r.top() + 3.,
            WHITE,
            1.8,
        );
    }
    let pulse = 0.5 + 0.5 * (now * 4.).sin();
    outline(
        u,
        i,
        1.4,
        if pad { 1.8 } else { 1.05 },
        alpha(GOLD, (172. + pulse * 70.) as u8),
    );
    u.gem(r.left() - 3., r.center().y, 3.2 + pulse, GOLD);
}

// Keep the newest sample after the ghosts expire. It times a stationary
// hover without advancing the game or changing the hit position.
fn hand_rest(
    trail: &mut std::collections::VecDeque<(Pos2, f32)>,
    at: Pos2,
    now: f32,
    reading: bool,
) -> f32 {
    if trail.back().is_none_or(|(pt, _)| pt.distance(at) > 1.) {
        trail.push_back((at, now));
    }
    while trail.len() > 1 && (trail.len() > 25 || now - trail[0].1 > 0.22) {
        trail.pop_front();
    }
    let (_, since) = trail.back_mut().unwrap();
    if !reading {
        *since = now;
    }
    let t = ((now - *since - 0.18) / 0.15).clamp(0., 1.);
    t * t * (3. - 2. * t)
}

fn hand(u: &Pad, p: Pos2, down: bool, turn: f32) {
    // Rotate the cuff clear of the delivery card's label around the
    // fingertip. The tooltip and click continue to share that same point.
    let scale = if down {
        0.94
    } else {
        1.18 - 0.24 * turn.abs().min(1.)
    };
    let (sine, cosine) = (-turn * std::f32::consts::FRAC_PI_4).sin_cos();
    let o =
        |x: f32, y: f32| (p + vec2(x * cosine - y * sine, x * sine + y * cosine) * scale).to_vec2();
    let segments = [
        (2., 2., 11., 11., 5.7),
        (8., 13., 15., 20., 9.4),
        (11., 8., 18., 15., 6.),
        (15., 7., 21., 13., 5.),
        (18., 6., 23., 12., 4.),
        (9., 12., 3., 12., 5.3),
    ];
    for (ink, w) in [(NIGHT, 3.7), (GOLD, 1.7), (WHITE, 0.)] {
        for (x, y, x2, y2, size) in segments {
            let a = o(x, y);
            let b = o(x2, y2);
            let r = (size + w) * scale;
            u.line(a.x, a.y, b.x, b.y, ink, r);
            u.dot(a.x, a.y, r * 0.5, ink);
            u.dot(b.x, b.y, r * 0.5, ink);
        }
    }
    for (x, y) in [(11., 9.), (15., 8.), (18., 7.)] {
        let a = o(x, y);
        let b = o(x + 2.8, y + 2.8);
        u.line(a.x, a.y, b.x, b.y, alpha(NIGHT, 180), 0.95);
    }
    for (x, y, x2, y2) in [
        (6., 13., 9., 14.),
        (10., 16., 13., 18.),
        (17., 13., 19., 15.),
    ] {
        let a = o(x, y);
        let b = o(x2, y2);
        u.line(a.x, a.y, b.x, b.y, alpha(NIGHT, 82), 1.05);
    }
    let a = o(15., 22.);
    let b = o(24., 14.);
    u.line(a.x, a.y, b.x, b.y, NIGHT, 6. * scale);
    u.line(a.x, a.y, b.x, b.y, GOLD, 3.4 * scale);
    let centre = (a + b) * 0.5;
    u.gem(centre.x, centre.y, 3.1 * scale, NIGHT);
    u.gem(centre.x, centre.y, 1.8 * scale, MINT);
}
pub fn badge(u: &Pad, p: Pos2, name: &str, lit: bool) {
    let c = match name {
        "A" => Ink::from_rgb(91, 220, 93),
        "B" => Ink::from_rgb(255, 83, 70),
        "X" => Ink::from_rgb(67, 161, 255),
        "Y" => Ink::from_rgb(255, 209, 53),
        _ => WHITE,
    };
    let (x, y) = (p.x, p.y);
    if matches!(name, "LT" | "RT" | "LB" | "RB") {
        let right = if name.starts_with('R') { 1. } else { -1. };
        let trigger = name.ends_with('T');
        let points = if trigger {
            [
                (-13., 9.),
                (-12., -4.),
                (-8., -12.),
                (7., -13.),
                (12., -11.),
                (15., 10.),
                (-12., 10.),
            ]
        } else {
            [
                (-14., 9.),
                (-15., -4.),
                (-13., -9.),
                (9., -9.),
                (14., -6.),
                (15., 8.),
                (-12., 9.),
            ]
        };
        let mut pts = points
            .iter()
            .map(|&(a, b)| u.p(x + a * right, y + b))
            .collect::<Vec<_>>();
        if right < 0. {
            pts.reverse()
        }
        u.painter.add(egui::Shape::convex_polygon(
            pts,
            if lit { GOLD } else { WHITE },
            Stroke::new(1.9 * u.scale, NIGHT),
        ));
        if trigger {
            u.line(x - 8., y - 8.5, x + 8., y - 9., alpha(NAVY, 141), 0.9);
        }
        u.text(x, y + 0.45, 23., name, LABEL, 15., NIGHT, MID);
        return;
    }
    u.dot(x, y + 1., 12.2, NIGHT);
    u.dot(x, y, 11.4, if lit { c } else { NAVY });
    u.ring(x, y, 10.65, 1.28, c);
    u.ring(x, y, 11.75, 0.88, NIGHT);
    if matches!(name, "A" | "B" | "X" | "Y") {
        u.dot(x - 4., y - 6.4, 2.45, alpha(WHITE, 68));
        u.text(
            x,
            y - 0.25,
            16.,
            name,
            SANS,
            16.8,
            if lit { NIGHT } else { c },
            MID,
        );
        return;
    }
    let c = if lit { NIGHT } else { c };
    if name == "≡" {
        for dy in [-3.7, 0., 3.7] {
            u.line(p.x - 5., p.y + dy, p.x + 5., p.y + dy, c, 1.35);
        }
    } else if name == "View" {
        for (dx, dy) in [(-6., -5.), (-2., -1.)] {
            let r = rect(p.x + dx, p.y + dy, 8., 6.);
            u.flat(r, NIGHT);
            u.edge(r, c, 1.);
        }
    } else {
        u.text(p.x, p.y, 16., name, LABEL, 14.5, c, MID);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_resting_hand_yields_to_text_and_reappears_on_motion_or_press() {
        let mut trail = Default::default();
        let at = Pos2::new(260., 150.);
        assert_eq!(hand_rest(&mut trail, at, 0., true), 0.);
        assert!((0.1..0.9).contains(&hand_rest(&mut trail, at, 0.25, true)));
        for t in [0.35, 0.6, 1., 10.] {
            assert_eq!(hand_rest(&mut trail, at, t, true), 1.);
            assert_eq!(trail.len(), 1);
        }
        let moved = at + vec2(3., 0.);
        assert_eq!(hand_rest(&mut trail, moved, 10.1, true), 0.);
        assert_eq!(trail.len(), 1, "a stale point cannot create a new ghost");
        assert_eq!(hand_rest(&mut trail, moved, 11., true), 1.);
        assert_eq!(hand_rest(&mut trail, moved, 11.1, false), 0.);
        assert_eq!(hand_rest(&mut trail, moved, 11.2, true), 0.);
        for i in 1..=100 {
            let pt = moved + vec2(i as f32 * 2., 0.);
            assert_eq!(hand_rest(&mut trail, pt, 12. + i as f32 * 0.001, true), 0.);
            assert!(trail.len() <= 25);
        }
    }
}
