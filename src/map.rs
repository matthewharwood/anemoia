//! Shared map rendering. The player sees only rooms and doors in the save.
mod atlas;
pub use atlas::{Atlas, Chart};

use crate::{
    player::View,
    runtime::{Game, Page},
    validation::Run,
};
use anemoia::world::CardId;
use bevy::prelude::*;
use bevy_egui::{
    EguiContexts, EguiPrimaryContextPass,
    egui::{
        self, Align2, Color32 as Ink, FontId, Painter, Pos2, Rect as Box2, Response, RichText,
        Stroke, Ui, pos2, vec2,
    },
};

pub fn plugin(app: &mut App) {
    app.add_systems(EguiPrimaryContextPass, (overlay, player_map));
}

pub const PAPER: Ink = Ink::from_rgb(236, 233, 219);
pub const GOLD: Ink = Ink::from_rgb(255, 199, 106);
pub const SKY: Ink = Ink::from_rgb(136, 221, 206);
pub const MUTED: Ink = Ink::from_rgb(146, 164, 178);
pub const NIGHT: Ink = Ink::from_rgb(13, 19, 29);
pub const DEEP: Ink = Ink::from_rgb(22, 30, 42);
pub const PINK: Ink = Ink::from_rgb(235, 123, 115);
pub const LINE: Ink = Ink::from_rgb(50, 65, 80);
#[cfg(feature = "editor")]
pub const BLUE: Ink = Ink::from_rgb(120, 168, 235);

/// Notices, prompts and the fade between cards.
fn overlay(mut egui: EguiContexts, game: Res<Game>, view: Res<View>, run: Res<Run>) -> Result {
    if run.automatic() || view.replay.is_some() || game.page != Page::Play {
        return Ok(());
    }
    let ctx = egui.ctx_mut()?;
    let screen = ctx.content_rect();
    let painter = ctx.layer_painter(egui::LayerId::new(
        egui::Order::Foreground,
        egui::Id::new("signals"),
    ));
    let text = |y: f32, msg: &str, color: Ink| {
        if msg.is_empty() {
            return;
        }
        let center = pos2(screen.center().x, y);
        let width = (screen.width() - 72.).max(120.);
        let label = painter.layout(msg.to_owned(), FontId::proportional(16.), color, width);
        let rect = Box2::from_center_size(center, label.size() + vec2(32., 17.));
        painter.rect_filled(rect, 5., Ink::from_black_alpha(182));
        painter.galley(center - label.size() * 0.5, label, color);
    };
    let fresh = game.message_time > 0.;
    if fresh {
        text(screen.top() + 56., &game.notice, PAPER);
    }
    if !game.prompt.is_empty() {
        text(screen.bottom() - 70., &game.prompt, GOLD);
    } else if fresh {
        text(screen.bottom() - 70., &game.hint, PAPER);
    }
    if game.fade > 0. {
        painter.rect_filled(screen, 0., Ink::from_black_alpha((game.fade * 255.) as u8));
    }
    text(screen.center().y, &game.error, Ink::LIGHT_RED);
    Ok(())
}

pub fn small(p: &Painter, at: Pos2, align: Align2, text: &str, col: Ink) {
    p.text(at, align, text, FontId::monospace(11.5), col);
}
pub fn root(ctx: &egui::Context, id: &str, f: impl FnOnce(&mut Ui, Box2)) {
    let screen = ctx.content_rect();
    egui::Area::new(egui::Id::new(id))
        .fixed_pos(screen.min)
        .movable(false)
        .order(egui::Order::Middle)
        .constrain(false)
        .default_size(screen.size())
        .fade_in(false)
        .show(ctx, |ui| {
            ui.set_min_size(screen.size());
            ui.set_max_size(screen.size());
            ui.set_clip_rect(screen);
            let spacing = ui.spacing_mut();
            spacing.item_spacing = vec2(7., 7.);
            spacing.button_padding = vec2(10., 6.);
            let visuals = ui.visuals_mut();
            visuals.override_text_color = Some(PAPER);
            visuals.selection.bg_fill = Ink::from_rgb(52, 94, 98);
            visuals.widgets.inactive.bg_fill = Ink::from_rgb(36, 49, 64);
            visuals.widgets.hovered.bg_fill = Ink::from_rgb(52, 71, 90);
            visuals.extreme_bg_color = NIGHT;
            f(ui, screen);
        });
}
pub fn region<R>(ui: &mut Ui, name: &str, r: Box2, f: impl FnOnce(&mut Ui) -> R) -> R {
    let mut child = ui.new_child(egui::UiBuilder::new().id_salt(name).max_rect(r));
    child.set_clip_rect(r.intersect(ui.clip_rect()));
    f(&mut child)
}
pub fn button(ui: &mut Ui, title: &str, active: bool) -> Response {
    let (ink, fill, edge) = if active {
        (NIGHT, SKY, SKY)
    } else {
        (PAPER, Ink::from_rgb(35, 47, 62), LINE)
    };
    ui.add(
        egui::Button::new(RichText::new(title).size(14.).color(ink))
            .corner_radius(5.)
            .fill(fill)
            .stroke(Stroke::new(1., edge)),
    )
}
pub fn tag(ui: &mut Ui, title: &str) {
    ui.label(RichText::new(title).size(11.5).monospace().color(MUTED));
}
pub fn emblem(p: &Painter, c: Pos2, size: f32) {
    for r in [0.53, 0.97] {
        p.circle_stroke(c, r * size, Stroke::new(1., GOLD));
    }
    for i in 0..4 {
        let d = egui::Vec2::angled(i as f32 * std::f32::consts::FRAC_PI_2);
        p.line_segment(
            [c + d * size * 0.32, c + d * size * 1.23],
            Stroke::new(1.4, GOLD),
        );
    }
    p.circle_filled(c, size * 0.17, GOLD);
}

#[derive(Default)]
struct PlayerMap {
    chart: Chart,
    atlas: Atlas,
    selection: Option<CardId>,
    opened: bool,
}
impl PlayerMap {
    /// Chart the save once, when the atlas opens.
    fn open(&mut self, game: &Game, width: f32) {
        self.chart = Chart::build(game.catalog.source(), Some(&game.state));
        self.locate(game);
        self.atlas.stacked = self.atlas.level != 0;
        self.atlas.zoom = if width < 900. { 85. } else { 122. };
        self.opened = true;
    }
    fn locate(&mut self, game: &Game) {
        if let Some(here) = game.current().and_then(|id| self.chart.get(id)) {
            self.selection = Some(here.id);
            self.atlas.focus(here.address);
        }
    }

    fn notebook(&mut self, ui: &mut Ui, game: &Game) {
        tag(ui, "DISCOVERED FLOORS");
        ui.add_space(5.);
        ui.horizontal_wrapped(|ui| {
            for first in self.chart.floors() {
                let address = first.address;
                let shown = address.y() == self.atlas.level;
                if button(ui, &address.label(), shown).clicked() {
                    self.selection = Some(first.id);
                    self.atlas.focus(address);
                }
            }
        });
        ui.add_space(14.);
        ui.separator();
        ui.add_space(11.);
        let Some(site) = self.selection.and_then(|id| self.chart.get(id)) else {
            return;
        };
        let here = Some(site.id) == game.current();
        let title = if here { "YOU ARE HERE" } else { "VISITED" };
        ui.label(RichText::new(title).monospace().size(12.).color(GOLD));
        ui.label(RichText::new(&site.name).color(PAPER).size(26.));
        let a = site.address;
        tag(ui, &format!("X {}    Y {}    Z {}", a.x(), a.y(), a.z()));
        ui.add_space(10.);
        ui.label(format!("Visits   {}", game.state.visits(site.id)));
        ui.add_space(18.);
        tag(ui, "KNOWN PASSAGES");
        if site.doors.is_empty() {
            ui.label("No passages recorded.");
        }
        for door in &site.doors {
            let tint = if door.locked { PINK } else { SKY };
            ui.label(RichText::new(&door.label).color(tint).size(15.));
            let beyond = door.at.and_then(|a| self.chart.at(a));
            let info = match beyond {
                _ if door.locked => "Locked",
                Some(room) => &room.name,
                None => "Unexplored",
            };
            tag(ui, info);
        }
        ui.add_space(12.);
        ui.separator();
        ui.add_space(12.);
        tag(ui, "EQUIPPED");
        ui.label(game.state.equipped.as_deref().unwrap_or("Empty"));
        ui.add_space(12.);
        if button(ui, "Fit map", false).clicked() {
            self.atlas.fit = true;
        }
        if button(ui, "Locate me", false).clicked() {
            self.locate(game);
        }
    }
}

fn player_map(
    mut contexts: EguiContexts,
    mut game: ResMut<Game>,
    mut map: Local<PlayerMap>,
) -> Result {
    if game.page != Page::Map {
        map.opened = false;
        return Ok(());
    }
    let ctx = contexts.ctx_mut()?;
    let map = &mut *map;
    if !map.opened {
        map.open(&game, ctx.content_rect().width());
    }
    root(ctx, "discovered", |ui, r| {
        let p = ui.painter().clone();
        p.rect_filled(r, 0., NIGHT);
        let side = (r.width() * 0.275).clamp(230., 342.).min(r.width() * 0.42);
        let left = Box2::from_min_max(r.min + vec2(0., 72.), r.max - vec2(side, 48.));
        let right = Box2::from_min_max(left.right_top(), r.max - vec2(0., 48.));
        p.rect_filled(right, 0., DEEP);
        for (a, b) in [
            (left.left_top(), right.right_top()),
            (left.left_bottom(), right.right_bottom()),
        ] {
            p.line_segment([a, b], Stroke::new(1., LINE));
        }
        emblem(&p, r.min + vec2(40., 36.), 14.);
        p.text(
            r.min + vec2(70., 35.),
            Align2::LEFT_CENTER,
            "Atlas",
            FontId::proportional(27.),
            PAPER,
        );
        if r.width() > 760. {
            small(
                &p,
                r.min + vec2(150., 37.),
                Align2::LEFT_CENTER,
                "A N E M O I A   /   FIELD NOTES",
                MUTED,
            );
        }
        let controls = Box2::from_min_size(r.right_top() + vec2(-321., 18.), vec2(312., 48.));
        region(ui, "controls", controls, |ui| {
            ui.horizontal(|ui| {
                if button(ui, "Floor", !map.atlas.stacked).clicked() {
                    map.atlas.stacked = false;
                }
                if button(ui, "3D stack", map.atlas.stacked).clicked() {
                    map.atlas.stacked = true;
                }
                ui.add_space(12.);
                if button(ui, "Close    M", false).clicked() {
                    game.page = Page::Play;
                }
            });
        });
        let hit = region(ui, "discovery", left, |ui| {
            map.atlas.canvas(ui, &map.chart, map.selection, false)
        });
        if let Some(site) = hit.click.and_then(|a| map.chart.at(a)) {
            map.selection = Some(site.id);
            map.atlas.level = site.address.y();
        }
        region(ui, "notebook", right.shrink(23.), |ui| {
            egui::ScrollArea::vertical()
                .auto_shrink([false, false])
                .show(ui, |ui| map.notebook(ui, &game));
        });
        let tip = if map.atlas.stacked {
            "DRAG  Orbit      SHIFT + DRAG  Pan      SCROLL  Zoom"
        } else {
            "DRAG  Pan      SCROLL  Zoom"
        };
        small(
            &p,
            r.left_bottom() + vec2(24., -24.),
            Align2::LEFT_CENTER,
            tip,
            MUTED,
        );
        small(
            &p,
            r.right_bottom() + vec2(-24., -24.),
            Align2::RIGHT_CENTER,
            &format!("{}  PLACES DISCOVERED", map.chart.sites.len()),
            SKY,
        );
    });
    Ok(())
}
