use super::{
    Encounter, Lesson,
    play::{Target, slot},
};
use anemoia::collection::{Action, Pocket};
use bevy::prelude::*;
use bevy_egui::{
    EguiContexts,
    egui::{self, Align2, Color32, FontId, Pos2, Rect, Stroke, pos2, vec2},
};

/// Render the actual hot area. Input and HUD use logical window pixels.
pub(super) fn draw(
    mut contexts: EguiContexts,
    set: Single<&Encounter>,
    window: Single<&Window>,
    game: Res<super::Game>,
) -> Result {
    let state = &set.play;
    let ctx = contexts.ctx_mut()?;
    let screen = ctx.content_rect();
    let unit = screen.height() / window.height();
    let xy = |v: Vec2| pos2(screen.min.x + v.x * unit, screen.min.y + v.y * unit);
    let layer = ctx.layer_painter(egui::LayerId::new(
        egui::Order::Foreground,
        egui::Id::new("first catch"),
    ));
    let ivory = Color32::from_rgb(255, 244, 215);
    let mint = Color32::from_rgb(177, 244, 209);
    let amber = Color32::from_rgb(255, 193, 111);
    let shadow = Color32::from_rgba_unmultiplied(16, 24, 21, 201);
    let label = |at: Pos2, msg: &str, ink, size| {
        let line = layer.layout(
            msg.to_owned(),
            FontId::proportional(size),
            ink,
            screen.width() * 0.84,
        );
        let shape = Rect::from_center_size(at, line.size() + vec2(26., 13.));
        layer.rect_filled(shape, 10., shadow);
        layer.galley(shape.center() - line.size() * 0.5, line, ink);
    };
    let pocket = state.phase.pocket();
    if pocket != Pocket::Clear {
        let center = xy(slot());
        let (color, name) = match pocket {
            Pocket::Mint => (mint, "Empty jar"),
            Pocket::Occupied => (amber, "Copper butterfly"),
            Pocket::Selected => (mint, "Jar selected"),
            _ => (ivory, "Borrowed jar"),
        };
        let sw = Stroke::new(1.45 * unit, color);
        layer.circle_filled(center, 25. * unit, shadow);
        layer.circle_stroke(center, 21. * unit, sw);
        let shape = Rect::from_center_size(center + vec2(0., 1. * unit), vec2(14., 19.) * unit);
        layer.rect_stroke(shape, 3., sw, egui::StrokeKind::Inside);
        layer.line_segment(
            [
                center + vec2(-8., -10.) * unit,
                center + vec2(8., -10.) * unit,
            ],
            sw,
        );
        if pocket == Pocket::Occupied {
            for x in [-3., 3.] {
                layer.circle_filled(center + vec2(x, 0.) * unit, 3.3 * unit, amber);
            }
        }
        label(center + vec2(0., 45. * unit), name, color, 13. * unit);
    }
    if state.guided {
        let ease = |v: f32| {
            let k = v.clamp(0., 1.);
            k * k * (3. - 2. * k)
        };
        for m in &set.take.record {
            let diff = state.t - m.at;
            if !(-1.715..0.78).contains(&diff) {
                continue;
            }
            let t = state.t.min(m.at);
            let actor = match m.action() {
                Some(Action::Jar) => "Rose",
                Some(Action::Gift) => "Mint",
                Some(Action::Butterfly) => "Copper",
                Some(Action::Collector) => "Venn",
                Some(Action::Pocket) => "",
                _ => continue,
            };
            let at = if actor.is_empty() {
                xy(slot())
            } else {
                let v = set.take.root("Eye", t);
                let mut goal = set.take.root(actor, t).translation;
                if actor == "Venn" {
                    goal += Vec3::Y * 1.24;
                }
                let l = v.rotation.inverse() * (goal - v.translation);
                if l.z >= -0.04 {
                    continue;
                }
                let s = screen.height() / (-2. * l.z * (v.scale.z * 0.5).tan());
                screen.center() + vec2(l.x, -l.y) * s
            };
            let travel = 1. - ease((diff + 1.58) / 1.313);
            let pointer = at
                + vec2(if actor.is_empty() { 96. } else { 54. }, 67.) * unit * travel
                + vec2(0., 9. * (travel * std::f32::consts::PI).sin()) * unit;
            let alpha = ease((diff + 1.715) / 0.545) * (1. - ease((diff - 0.238) / 0.513));
            let scale = unit * (1. - 0.185 * (-152. * diff * diff).exp());
            let color = |ink: Color32| ink.gamma_multiply(alpha);
            let pts = [
                (0., 0.),
                (4., 23.),
                (9., 17.),
                (14., 25.),
                (18., 23.),
                (13., 15.),
                (21., 14.),
            ];
            let path = pts
                .iter()
                .map(|(x, y)| pointer + vec2(*x, *y) * scale)
                .collect();
            layer.add(egui::Shape::convex_polygon(
                path,
                color(ivory),
                Stroke::new(1.75 * unit, color(shadow)),
            ));
            if (0.0..0.595).contains(&diff) {
                layer.circle_stroke(
                    at,
                    unit * (10. + 23. * ease(diff / 0.58)),
                    Stroke::new(
                        2.0 * unit,
                        color(ivory).gamma_multiply(1. - ease(diff / 0.594)),
                    ),
                );
            }
        }
    }
    if !state.guided
        && let Some(at) = state.cursor
        && let Some(Target::Object(_) | Target::Follow) = state.hover
    {
        layer.circle_stroke(xy(at), 12. * unit, Stroke::new(1.5, ivory));
    }
    if let Some((at, time)) = state.click
        && state.age - time < 0.32
    {
        layer.circle_stroke(
            xy(at),
            (7. + 68. * (state.age - time)) * unit,
            Stroke::new(1.5, ivory),
        );
    }
    let base = pos2(screen.center().x, screen.bottom() - screen.height() * 0.092);
    if let Some((n, _)) = state.caption
        && state.cc
    {
        let line = &set.take.speech[n];
        label(base, &line.text, ivory, 17. * unit);
        let mid = base - vec2(0., 27. * unit);
        layer.text(
            mid + vec2(1., 1.),
            Align2::CENTER_CENTER,
            &line.actor,
            FontId::proportional(13. * unit),
            Color32::BLACK,
        );
        layer.text(
            mid,
            Align2::CENTER_CENTER,
            &line.actor,
            FontId::proportional(13. * unit),
            ivory,
        );
    } else if !state.guided
        && state.pending.is_none()
        && (state.held || state.age < 6.)
        && game.prompt.is_empty()
        && (game.hint.is_empty() || game.message_time <= 0.)
    {
        let hint = match state.phase {
            Lesson::Waiting if !state.gate.fired => {
                "Drag to look down   ·   Click the path to walk"
            }
            Lesson::Offered => "Click the jar in Nella’s hand",
            Lesson::Borrowed => "Select the jar in your pocket",
            Lesson::Equipped => "Click the butterfly",
            Lesson::Filled => "Click Venn to return the catch",
            Lesson::Reward => "Take Nella’s empty jar",
            _ => "",
        };
        if !hint.is_empty() {
            label(base, hint, ivory, 14. * unit);
        }
    }
    Ok(())
}
