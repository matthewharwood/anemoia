//! One interaction surface for the whole game. A target is both a visible
//! response and a keyboard binding routed through the desktop command queue.
mod annals;
mod ascent;
mod bag;
mod battlefield;
mod dawn;
mod daylight;
mod district;
mod ending;
mod exchange;
mod guide;
mod ink;
mod letterpress;
mod loadout;
mod objects;
mod people;
mod pointer;
mod pond;
mod returns;
mod roster;
mod spire;
mod survey;
mod symbols;
mod system;
#[cfg(test)]
mod tests;
mod town;
mod wardrobe;
pub(crate) use wardrobe::GearPreview;
mod widgets;
mod window_roads;

use crate::desktop::{Action, Panel, Play};
use crate::presentation::{Body, Eye};
use bevy::prelude::{App, Camera, GlobalTransform, Local, Query, ResMut, Single, Vec3, With};
#[cfg(windows)]
use bevy::prelude::{Assets, Image, Res};
use bevy_egui::{EguiContexts, EguiPrimaryContextPass, egui};
use first_light::{Command as Cmd, *};
use ink::*;
use widgets::*;

pub fn plugin(app: &mut App) {
    #[cfg(windows)]
    {
        use bevy::prelude::{IntoScheduleConfigs, PreUpdate};
        use bevy_egui::EguiPreUpdateSet;
        app.add_systems(
            PreUpdate,
            client_screen_rect
                .after(EguiPreUpdateSet::ProcessInput)
                .before(EguiPreUpdateSet::BeginPass),
        );
    }
    app.add_systems(EguiPrimaryContextPass, draw);
}

// A native resize reaches Window before egui reads the camera. Bevy updates
// that camera later in PostUpdate, in time to render this same UI pass.
#[cfg(windows)]
fn client_screen_rect(
    windows: Query<&bevy::window::Window, With<bevy::window::PrimaryWindow>>,
    frame: Option<Res<crate::compat::Frame>>,
    texture: Option<Res<crate::presentation::output::Offscreen>>,
    images: Option<Res<Assets<Image>>>,
    mut contexts: Query<
        (
            &Camera,
            &bevy::camera::RenderTarget,
            &bevy_egui::EguiOutput,
            &mut bevy_egui::EguiInput,
        ),
        With<bevy_egui::PrimaryEguiContext>,
    >,
) {
    use bevy::{camera::RenderTarget, window::WindowRef};
    let Ok(window) = windows.single() else { return };
    let size = window.physical_size();
    if size.min_element() == 0 {
        return;
    }
    for (camera, target, output, mut input) in &mut contexts {
        let pp = output.pixels_per_point;
        if camera.viewport.is_some() || !camera.is_active || !pp.is_finite() || pp <= 0. {
            continue;
        }
        match target {
            RenderTarget::Window(WindowRef::Primary) => {}
            // Only the interactive compatibility camera shares the client
            // extent. Wait for both the new generation and its texture.
            RenderTarget::Image(image)
                if image.scale_factor == 1.
                    && frame.as_ref().is_some_and(|f| f.targets(size))
                    && texture.as_ref().is_some_and(|t| t.0 == image.handle)
                    && images
                        .as_ref()
                        .and_then(|i| i.get(&image.handle))
                        .is_some_and(|i| i.size() == size) => {}
            _ => continue,
        }
        let screen = egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            egui::vec2(size.x as f32, size.y as f32) / pp,
        );
        if input.screen_rect != Some(screen) {
            input.screen_rect = Some(screen);
        }
    }
}

fn draw(
    mut contexts: EguiContexts,
    mut local: Local<Option<Library>>,
    mut play: ResMut<Play>,
    eye: Single<(&Camera, &GlobalTransform), With<Eye>>,
    actors: Query<(&Body, &GlobalTransform)>,
    exercise: Option<ResMut<crate::exercise::Check>>,
    #[cfg(windows)] mut frame: Option<ResMut<crate::compat::Frame>>,
) -> bevy::prelude::Result {
    let ctx = contexts.ctx_mut()?;
    let Some(lib) = local.as_mut() else {
        let path = play.content.parent().unwrap().join("assets");
        match Library::read(ctx, &path) {
            Ok(l) => *local = Some(l),
            Err(e) => {
                eprintln!("UI resources • {e}");
                play.quit = true;
            }
        }
        return Ok(());
    };
    #[cfg(windows)]
    let blocked = frame.as_mut().is_some_and(|frame| {
        let pixels = ctx.content_rect().size() * ctx.pixels_per_point();
        frame.painted(
            bevy::prelude::UVec2::new(pixels.x.round() as u32, pixels.y.round() as u32),
            ctx.input(|i| i.pointer.any_down()),
        )
    });
    lib.street_plates(ctx, &play);
    #[cfg(windows)]
    let mut ui = if blocked {
        Pad::waiting(
            &mut play,
            ctx,
            lib,
            frame.as_ref().is_some_and(|f| f.waiting()),
        )
    } else {
        Pad::new(&play, ctx, lib)
    };
    #[cfg(not(windows))]
    let mut ui = Pad::new(&play, ctx, lib);
    let s = &*play;
    if s.game.expedition.is_some() || s.game.practice.is_some() {
        let (camera, view) = *eye;
        if let Some(spark) = s
            .game
            .expedition
            .as_ref()
            .and_then(crate::presentation::land::wood::waylight)
            && let Ok(point) = camera.world_to_viewport(view, spark)
        {
            ui.waylight = Some(((egui::pos2(point.x, point.y) - ui.origin) / ui.scale).to_pos2());
        }
        if let Some(t) = &s.game.expedition
            && let Some(mark) = crate::presentation::land::wood::obstacle(t)
            && let Ok(pt) = camera.world_to_viewport(
                view,
                crate::presentation::land::wood::world(t, mark.translation + Vec3::Y * 0.18),
            )
        {
            ui.branch = Some(((egui::pos2(pt.x, pt.y) - ui.origin) / ui.scale).to_pos2());
        }
        for (body, tr) in &actors {
            let anchor = tr.translation()
                + Vec3::Y
                    * if body.actor.is_some() {
                        2.06
                    } else if s
                        .game
                        .expedition
                        .as_ref()
                        .is_some_and(|t| t.foe_key(&s.data) == "louse")
                    {
                        1.66
                    } else {
                        1.35
                    };
            if let Ok(point) = camera.world_to_viewport(view, anchor) {
                let screen = ((egui::pos2(point.x, point.y) - ui.origin) / ui.scale).to_pos2();
                if body.actor.is_none() {
                    ui.enemies.insert(body.rank, screen);
                    if s.game
                        .expedition
                        .as_ref()
                        .is_some_and(|t| t.target_rank() != body.rank)
                    {
                        continue;
                    }
                }
                ui.anchors.insert(body.actor, screen);
            }
        }
    }
    if s.panel == Panel::World && !s.in_field() {
        use crate::presentation::land;
        let (camera, view) = *eye;
        let project = |world: Vec3| {
            camera
                .world_to_viewport(view, world)
                .ok()
                .map(|pt| ((egui::pos2(pt.x, pt.y) - ui.origin) / ui.scale).to_pos2())
        };
        // Use the actual routed grid points. They disappear as you pass
        // them, and never draw a line through the pond or the house.
        ui.trail = s
            .walker
            .path
            .iter()
            .take(24)
            .filter_map(|&p| project(p.with_y(0.16)))
            .collect();
        if !s.game.built(Project::Home) {
            ui.waylight = if s.game.foundation_ready(&s.data) {
                project(land::SITE + Vec3::Y * 1.25)
            } else {
                project(land::GATE + Vec3::Y * 2.3)
            };
        }
        if s.game.built(Project::Home) {
            for p in [Person::Nella, Person::Venn, Person::Sela, Person::Kiva] {
                if let Some(location) = s.actor_at(p) {
                    let target = if p == Person::Nella && !s.inside() {
                        land::HOUSE + Vec3::new(0., 2.74, 1.99)
                    } else {
                        location + Vec3::Y * 2.14
                    };
                    if let Some(point) = project(target) {
                        ui.anchors.insert(Some(p), point);
                    }
                }
            }
        }
    }
    if s.panel == Panel::World && !s.in_field() && s.game.trips == 0 {
        let (camera, view) = *eye;
        let home = crate::presentation::land::HOUSE;
        let lamp = home + Vec3::new(1.43, -1.50, 1.57) * crate::presentation::land::HOUSE_SCALE;
        if let Ok(point) = camera.world_to_viewport(view, lamp) {
            ui.anchors.insert(
                None,
                ((egui::pos2(point.x, point.y) - ui.origin) / ui.scale).to_pos2(),
            );
        }
    }
    scene(&mut ui, s);
    if !s.save_blocked() && (!s.warning.is_empty() || s.toast_for > 0. && s.payments.is_empty()) {
        let warning = !s.warning.is_empty();
        let text = if warning { &s.warning } else { &s.toast };
        let w = (text.chars().count() as f32 * 7.6 + 76.).clamp(231., 833.);
        let y = if s.panel == Panel::World && !s.in_field() {
            110.
        } else {
            45.
        };
        ui.grad(
            rect(512. - w * 0.5, y - 14., w, 30.),
            [alpha(NIGHT, 250); 4],
            9.,
        );
        ui.text(
            512.,
            y,
            w - 36.,
            text,
            SANS,
            14.,
            if warning { ROSE } else { MINT },
            MID,
        );
        ui.gem(529. - w * 0.5, y, 2.4, if warning { ROSE } else { MINT });
    }
    if let Some(mut check) = exercise
        && ui.live
    {
        check.targets.clone_from(&ui.targets);
    }
    dispatch(&mut play, ui);
    Ok(())
}
fn stock_link(panel: &Panel, action: &Action) -> bool {
    matches!(
        (panel, action),
        (
            Panel::Gear(_),
            Action::Inventory | Action::Go(Panel::Stores)
        ) | (Panel::Stores, Action::Go(Panel::Craft))
    )
}
fn stock_focus(panel: &Panel, action: &Action) -> bool {
    stock_link(panel, action)
        || matches!(
            action,
            Action::Back | Action::Go(Panel::Tower) | Action::Wearer(_) | Action::SortBag
        )
}
fn dispatch(play: &mut Play, mut ui: Pad) {
    pointer::finish(&mut ui, play);
    play.controls.gear_command = None;
    // Never carry a transient comparison across a command or a modal.
    play.controls.gear_preview = if ui.live && ui.next.is_none() {
        ui.gear_preview.take().map(|mut offer| {
            offer.settle(&ui, play.controls.cursor);
            offer
        })
    } else {
        None
    };
    if ui.live {
        play.controls.scrollable = ui
            .targets
            .iter()
            .any(|(_, _, a)| matches!(a, Action::Flip(_) | Action::Offset(_)))
            || matches!(
                play.panel,
                Panel::Survey(..)
                    | Panel::Archive(..)
                    | Panel::Chronicles
                    | Panel::Journal
                    | Panel::Trace(..)
            )
            || (play.panel == Panel::World && play.game.reading);
        if ui.next.is_none() && ui.scroll() != 0 && !play.controls.held {
            ui.next = ui.targets.iter().find_map(|(_, _, a)| {
                matches!(a,Action::Flip(n) if n.signum() == ui.scroll()).then_some(a.clone())
            });
        }
    }
    if ui.live {
        let n = ui.targets.len();
        if ui.trip {
            play.hotkey = ui.focus.filter(|_| !ui.controller);
        }
        // Keep the visible control when changing devices. In Gear and Bag
        // a spent stack can put an unrelated command at the old index.
        let stock = matches!(play.panel, Panel::Gear(_) | Panel::Stores);
        if play.panel.remembers_focus() || stock {
            play.hotkey = if ui.controller {
                play.controls.cursor.and_then(|point| {
                    let mut hits = ui
                        .targets
                        .iter()
                        .enumerate()
                        .filter(|(_, t)| t.0.contains(point));
                    let (i, (_, _, action)) = hits.next()?;
                    let safe = !stock || stock_focus(&play.panel, action);
                    (safe && hits.next().is_none()).then_some(i)
                })
            } else {
                ui.focus
            };
        }
        let free = play.panel == Panel::World && !play.in_field();
        // Returning to a caller can change the roster or number of slots.
        // Never land on an unrelated action at the old ordinal.
        if !play.controls.pad && play.controls.restore.take().is_some() {
            play.controls.restore_key = None;
            if play.hotkey.is_some() {
                // Pad::hit resolved both the action and its initiating key.
                play.hotkey = ui.focus;
            }
        }
        // Controls is a global shortcut on Guide pages, not a row.
        // Return to the row we were reading, not the last one chosen.
        if play.panel.guide()
            && (ui.next == Some(Action::Go(Panel::Help)) || (ui.next.is_none() && ui.down("F1")))
        {
            let focus = play.hotkey.and_then(|i| ui.targets.get(i));
            play.activated = focus.map(|t| t.2.clone());
            play.activated_key = focus.map(|t| t.1.clone());
            play.pending = Some(Action::Go(Panel::Help));
        } else if let Some(action) = ui.next.take() {
            let reviewing = play.panel == Panel::World
                && play.in_field()
                && matches!(action, Action::Back | Action::Go(Panel::Leave));
            let origin = reviewing
                .then(|| {
                    let under = play
                        .controls
                        .cursor
                        .filter(|_| ui.controller)
                        .or(ui.pointer)
                        .and_then(|p| ui.targets.iter().position(|(r, _, _)| r.contains(p)));
                    under.or(ui.focus).filter(|&i| i < ui.targets.len())
                })
                .flatten();
            let fired = ui
                .targets
                .iter()
                .position(|(r, _, a)| Some(*r) == ui.fired && pointer::same_control(a, &action));
            // The same destination may be offered twice, for example by
            // the Family header and its contextual action below the detail.
            // A review shortcut returns to the control under the hand.
            // Its binding can differ from the shortcut that opened Leave.
            play.activated_key = origin.or(fired).and_then(|i| {
                let (_, key, a) = &ui.targets[i];
                // E can start or stop sharing T's destination. Record the
                // exact hand target even if it is unique when opened.
                if free && ui.controller && action == Action::Go(Panel::Tower) {
                    return (!ui.roam).then(|| key.clone());
                }
                (!key.is_empty()
                    && ui
                        .targets
                        .iter()
                        .enumerate()
                        .any(|(j, (_, _, other))| i != j && a == other))
                .then(|| key.clone())
            });
            play.activated = Some(origin.map_or(&action, |i| &ui.targets[i].2).clone());
            play.hotkey = if ui.controller && stock_link(&play.panel, &action) {
                // Escape may return to the link opened with A.
                fired
            } else if ui.controller || ui.clicked || ui.pressed {
                None
            } else {
                fired.or_else(|| {
                    ui.targets
                        .iter()
                        .position(|(_, _, a)| pointer::same_control(a, &action))
                })
            };
            if ui.controller
                && play.panel == Panel::WindowRoads
                && matches!(action, Action::Flip(_))
            {
                // Page links disappear at the ends. Stay on the same tile
                // if unlocked, otherwise navigation lands on the first one.
                let at = ui.pointer.and_then(|p| {
                    ui.targets.iter().find_map(|(r, _, a)| {
                        (r.contains(p) && matches!(a, Action::Select(_))).then(|| a.clone())
                    })
                });
                play.controls.restore = Some(at.unwrap_or(Action::Select(0)));
            } else if ui.controller
                && matches!(action, Action::Flip(_))
                && !matches!(play.panel, Panel::Title | Panel::Survey(..))
            {
                if let Some(at) = play.controls.cursor
                    && let Some((_, _, a)) = ui.targets.iter().find(|(r, _, _)| r.contains(at))
                    && matches!(a, Action::Flip(_) | Action::Select(_))
                {
                    play.controls.page_focus = Some((play.page, a.clone()));
                } else if let Some((from, _)) = &mut play.controls.page_focus {
                    // A reversal can start while moving rows have no hit regions.
                    *from = play.page;
                }
            } else if matches!(action, Action::Haul(_)) {
                play.controls.page_focus = None;
            }
            play.pending = Some(action);
        } else if ui.down("Esc") {
            if play.panel == Panel::World && play.game.expedition.is_some() {
                play.pending = Some(Action::Do(Cmd::Pause));
            } else if free && !play.walker.path.is_empty() {
                play.walker.stop();
            } else {
                play.pending = Some(Action::Back);
            }
        } else if ui.down("F5") && !play.panel.modal() {
            play.pending = Some(Action::Reload);
        } else if ui.down("F1") && !play.panel.modal() {
            play.pending = Some(Action::Go(Panel::Help));
        } else if free && ui.down("Tab") && play.game.built(Project::Home) {
            play.pending = Some(Action::Go(Panel::Board));
        } else if !free && n > 0 {
            // Tab follows reading order and takes priority over a simultaneous arrow.
            let tab = ui.stroke("Tab");
            let arrow = [
                ("ArrowUp", egui::Vec2::UP),
                ("ArrowLeft", egui::Vec2::LEFT),
                ("ArrowDown", egui::Vec2::DOWN),
                ("ArrowRight", egui::Vec2::RIGHT),
            ]
            .into_iter()
            .find_map(|(key, dir)| (tab.is_none() && ui.down(key)).then_some(dir));
            if arrow.is_some() || tab.is_some() {
                let reverse =
                    tab.is_some_and(|m| m.shift) || arrow.is_some_and(|d| d.x < 0. || d.y < 0.);
                let start = play.hotkey.filter(|&i| i < n);
                play.hotkey = match (play.controls.spatial(&play.panel), start, arrow) {
                    (true, Some(i), Some(dir)) => {
                        crate::controls::neighbor(&ui.targets, ui.targets[i].0.center(), dir, true)
                            .or(Some(i))
                    }
                    (_, Some(i), _) if reverse => Some((i + n - 1) % n),
                    (_, Some(i), _) => Some((i + 1) % n),
                    (_, None, _) if tab.is_some() && reverse => Some(n - 1),
                    (_, None, _) => {
                        guide::entry(&play.panel, &ui).or(Some(if reverse { n - 1 } else { 0 }))
                    }
                };
            } else if !ui.controller && ui.pointer.is_some() {
                play.hotkey = None;
            }
            if play.hotkey.is_some_and(|i| i >= n) {
                play.hotkey = None;
            }
        }
        if play.panel.remembers_focus() || stock {
            let target = play.hotkey.and_then(|i| ui.targets.get(i));
            // E is also drawn on a tile as Inspect. Only the command
            // itself can transfer keyboard focus to the controller.
            if matches!(play.panel, Panel::Gear(_))
                && !ui.controller
                && play.pending.is_none()
                && let Some((_, key, action)) = target
                && key == "E"
            {
                play.controls.gear_command = Some(action.clone());
            }
            play.controls.decision_focus = target
                .filter(|(_, _, action)| !stock || stock_focus(&play.panel, action))
                .map(|(_, key, action)| (key.clone(), action.clone()));
            if !stock && !ui.controller && !ui.pressed {
                play.controls.cursor = target.map(|(r, _, _)| r.center());
            }
        }
        if ui.trip {
            play.controls.trip_focus = play
                .hotkey
                .and_then(|i| ui.targets.get(i))
                .map(|(_, key, action)| (key.clone(), action.clone()));
        }
    }
}
fn scene(u: &mut Pad, s: &Play) {
    use Panel::*;
    let mut home_banner = None;
    match &s.panel {
        Title => dawn::title(u, s),
        World => {
            if let Some(t) = &s.game.expedition {
                ascent::fight(u, s, t);
            } else if let Some(l) = &s.game.practice {
                ascent::practice(u, s, l);
            } else if let Some(age) = s.curtain {
                ending::draw(u, s, age);
            } else if s.game.reading {
                returns::returning(u, s, s.game.receipts.front().unwrap());
            } else {
                home_banner = town::field(u, s);
                // The first loss can precede both the house and the field guide.
                // Reopen the settled, immutable receipt without re-awarding it.
                if !s.game.built(Project::Home)
                    && s.walker.path.is_empty()
                    && let Some(receipt) = s.game.receipts.front()
                {
                    let x = u.right_edge() - 174.;
                    u.grad(rect(x - 7., 77., 181., 34.), [alpha(NIGHT, 193); 4], 6.);
                    u.link(
                        x,
                        94.,
                        174.,
                        "H",
                        "Last battle log",
                        Action::Go(Trace(receipt.id, false)),
                    );
                }
            }
        }
        Board => town::board(u, s),
        Projects => town::projects(u, s),
        ConfirmBuild(p) => town::build(u, s, *p),
        Craft => town::craft(u, s),
        Stores => bag::stores(u, s),
        Pond => pond::draw(u, s),
        Tower => ascent::tower(u, s),
        Companions => people::residents(u, s),
        Profile(p) => roster::profile(u, s, *p),
        Compare(a, b) => roster::compare(u, s, *a, *b),
        Talk(p) | Answer(p, _) | Visit(p, _) => people::talk(u, s, *p),
        Family => people::family(u, s),
        Arrival(id) => people::child(u, s, *id),
        ConfirmInvite(p) => people::invite(u, s, *p),
        Classes => people::classes(u, s),
        Crew => loadout::crew(u, s),
        Gear(p) => wardrobe::gear(u, s, *p),
        Case | Keeper => loadout::case(u, s),
        Book => loadout::book(u, s),
        ConfirmBreed(a, b) => loadout::pair(u, s, *a, *b),
        Chart => guide::chart(u, s),
        Plots => district::show(u, s),
        Survey(route, id) => survey::standalone(u, s, *route, *id),
        Journal => guide::journal(u, s),
        WindowRoads => window_roads::guide(u, s),
        Bestiary => guide::bestiary(u, s),
        Archive(id) => returns::archive(u, s, *id),
        Chronicles => annals::chronicles(u, s),
        Results(id, from_return) => returns::results(u, s, *id, *from_return),
        Trace(id, from_return) => annals::trace(u, s, *id, *from_return),
        Growth(id) => annals::growth(u, s, *id),
        Help => annals::help(u, s),
        Leave => battlefield::leave(u, s),
    }
    // A restored row is known only after the page has registered its targets.
    if matches!(s.panel, Journal | Chart | Bestiary | Chronicles) {
        guide::navigation(u);
    }
    exchange::draw(u, s);
    if let Some(f) = home_banner {
        town::home_banner(u, f);
    }
    if s.save_blocked() {
        let mut strip = u.ctx.content_rect();
        strip.min.y = u.area(u.viewport).bottom();
        let painter = u.ctx.layer_painter(egui::LayerId::new(
            egui::Order::Foreground,
            egui::Id::new("save-status"),
        ));
        painter.rect_filled(strip, 0, NIGHT);
        painter.hline(strip.x_range(), strip.top(), egui::Stroke::new(1., ROSE));
        painter.text(
            strip.center(),
            egui::Align2::CENTER_CENTER,
            &s.warning,
            egui::FontId::new(
                (15. * u.scale).max(13.),
                egui::FontFamily::Name(SANS.into()),
            ),
            ROSE,
        );
    }
}
