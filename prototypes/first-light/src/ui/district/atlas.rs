//! North is up on both views. The city sheet folds the vertical tower into
//! the northern hills. The local sheet is a continuous projection in metres.
use super::*;
use anemoia::world::Card;
use egui::{Mesh, Shape, Stroke, epaint::Vertex};
use std::f32::consts::TAU;

const INK: Ink = Ink::from_rgb(66, 42, 34);
const VELLUM: Ink = Ink::from_rgb(255, 231, 181);
const VERMILION: Ink = Ink::from_rgb(161, 46, 48);
const TEAL: Ink = Ink::from_rgb(24, 90, 90);

fn chart_xy(card: &Card) -> (f32, f32) {
    let a = card.address;
    match (a.x(), a.y(), a.z()) {
        (127, 0, 127) => (277., 230.),
        (128, 0, 127) => (466., 248.),
        (127, 0, 128) => (121., 290.),
        (128, 0, 128) => (308., 342.),
        (_, 1, _) => (143., 162.),
        (_, 2, _) => (240., 103.),
        (127, 3, _) => (396., 136.),
        (128, 3, _) => (500., 78.),
        (_, 13, _) => (327., 48.),
        _ => (300., 200.),
    }
}
fn point(r: Rect, (x, y): (f32, f32)) -> Pos2 {
    pos2(
        r.left() + x / 600. * r.width(),
        r.top() + y / 400. * r.height(),
    )
}
fn visible(s: &Play, card: &Card) -> bool {
    let g = &s.game;
    g.progress.visited(card.id)
        || s.data.world.cards().iter().any(|a| {
            g.progress.visited(a.id)
                && a.exits.iter().any(|e| {
                    e.to.card == card.id && (!e.secret || g.progress.allows(a.id, &e.when))
                })
        })
}

fn polygon(u: &Pad, pts: &[Pos2], colour: Ink) {
    let points = pts.iter().map(|p| u.p(p.x, p.y)).collect();
    u.painter
        .add(Shape::convex_polygon(points, colour, Stroke::NONE));
}
fn ray(u: &Pad, a: Pos2, b: Pos2, colour: Ink, w: f32) {
    u.line(a.x, a.y, b.x, b.y, colour, w);
}
fn compass(u: &Pad, c: Pos2, r: f32) {
    u.dot(c.x, c.y, r * 0.77, alpha(VELLUM, 196));
    for radius in [0.49, 0.68, 0.76] {
        u.ring(c.x, c.y, r * radius, 0.8, INK);
    }
    for j in 0..32 {
        let a = TAU * j as f32 / 32.;
        let d = vec2(a.sin(), -a.cos()) * r;
        ray(u, c + d * 0.64, c + d * 0.73, INK, 0.8);
        if j % 4 != 0 {
            continue;
        }
        let l = if j % 8 == 0 { 1. } else { 0.54 };
        let side = vec2(d.y, -d.x) * 0.16 * l;
        polygon(
            u,
            &[c, c + side, c + d * l],
            if j == 0 { VERMILION } else { INK },
        );
        polygon(u, &[c, c - side, c + d * l], VELLUM);
        ray(u, c - side, c + d * l, INK, 0.8);
    }
    u.dot(c.x, c.y, 3.6, INK);
    u.dot(c.x, c.y, 2., GOLD);
    u.text(c.x, c.y - r - 6., 18., "N", HEAVY, 12., INK, MID);
}

fn surface(u: &Pad, r: Rect, local: bool) {
    let tex = paper::texture(u, local);
    u.flat(r.expand(5.), NIGHT);
    u.painter
        .image(tex.id(), u.area(r), rect(0., 0., 1., 1.), Ink::WHITE);
    u.edge(r.expand(3.), alpha(GOLD, 185), 1.);
    u.edge(r.shrink(5.), alpha(INK, 181), 0.9);
    u.edge(r.shrink(8.), alpha(INK, 155), 0.62);
    for (x, y) in [(-1., -1.), (-1., 1.), (1., -1.), (1., 1.)] {
        let p = r.center() + vec2((r.width() / 2. - 8.) * x, (r.height() / 2. - 8.) * y);
        u.gem(p.x, p.y, 6., INK);
        u.gem(p.x, p.y, 3., GOLD);
        u.line(p.x - 19. * x, p.y, p.x, p.y - 19. * y, alpha(INK, 178), 1.);
    }
    compass(u, r.left_top() + vec2(43., 54.), 30.);
    let p = r.right_bottom() - vec2(54., 27.);
    for j in 0..6 {
        u.flat(
            rect(p.x + j as f32 * 10. - 30., p.y, 10., 3.),
            if j % 2 == 0 { INK } else { VELLUM },
        );
    }
    u.edge(rect(p.x - 30., p.y, 60., 3.), INK, 0.8);
}

// A tapered pin with a punched brass eye. The map label uses a light ink
// halo, so it can cross water and woodland without a rectangular backdrop.
fn pin(u: &Pad, p: Pos2, label: &str, width: f32, dye: Ink, hot: bool, above: bool) {
    let top = p - vec2(0., 14.);
    let a = if hot { 12. } else { 10. };
    let c = if hot { VERMILION } else { dye };
    u.dot(p.x + 1., p.y + 1., 4.4, alpha(INK, 102));
    polygon(
        u,
        &[top - vec2(a, 0.), p + vec2(0., 3.), top + vec2(a, 0.)],
        INK,
    );
    polygon(
        u,
        &[
            top - vec2(a - 1.1, 0.),
            p + vec2(0., 1.),
            top + vec2(a - 1.1, 0.),
        ],
        c,
    );
    u.dot(top.x, top.y, a + 1., INK);
    u.dot(top.x, top.y, a, c);
    u.ring(top.x, top.y, a - 2., 1., GOLD);
    u.gem(top.x, top.y, 4., VELLUM);
    if hot {
        u.ring(top.x, top.y, a + 3.4, 1.3, VELLUM);
    }
    let pt = (width / (label.chars().count().max(1) as f32 * 0.55)).min(18.5);
    let font = egui::FontId::new(pt * u.scale, egui::FontFamily::Name(BODY.into()));
    let gal = u.painter.layout_no_wrap(label.to_owned(), font, INK);
    let pos = u.p(p.x, p.y + if above { -41. } else { 13. }) - gal.size() * 0.5;
    for d in [
        (-1., -1.),
        (-1., 1.),
        (1., -1.),
        (1., 1.),
        (-1.5, 0.),
        (1.5, 0.),
        (0., 1.6),
        (0., -1.5),
    ] {
        u.painter.galley_with_override_text_color(
            pos + vec2(d.0, d.1) * u.scale,
            gal.clone(),
            VELLUM,
        );
    }
    u.painter
        .galley_with_override_text_color(pos, gal, if hot { VERMILION } else { INK });
}

fn pin_hit(u: &mut Pad, p: Pos2, w: f32, key: &str, a: Action, above: bool) -> bool {
    let top = if above { -54. } else { -29. };
    let r = rect(p.x - w * 0.5, p.y + top, w, 59.);
    let hot = u.hit(r, key, a);
    // Keep the confirmation glyph clear of the name and the enamel head.
    if u.controller {
        u.pin(Some(pos2(p.x + 26., p.y - 14.)));
    }
    hot
}

fn road(u: &Pad, from: Pos2, to: Pos2, open: bool, miniature: bool) {
    let d = to - from;
    let turn = vec2(-d.y, d.x).normalized() * d.length().min(196.) * 0.093;
    let at = |i| {
        let t = i as f32 / 38.;
        from + d * t + turn * ((t * TAU).sin() * 0.42 + (t * std::f32::consts::PI).sin())
    };
    if open {
        for (width, dye) in [(4.5, alpha(INK, 155)), (2.6, VELLUM)] {
            let pts: Vec<_> = (0..=38)
                .map(|i| {
                    let p = at(i);
                    u.p(p.x, p.y)
                })
                .collect();
            let width = if miniature { width * 0.58 } else { width };
            u.painter
                .add(Shape::line(pts, Stroke::new(width * u.scale, dye)));
        }
        if !miniature {
            for i in (1..38).step_by(2) {
                ray(u, at(i), at(i + 1), alpha(INK, 125), 0.72);
            }
        }
    } else {
        for i in (1..38).step_by(if miniature { 6 } else { 2 }) {
            let p = at(i);
            u.dot(p.x, p.y, if miniature { 0.85 } else { 1.47 }, INK);
        }
    }
}
fn streets(u: &Pad, s: &Play, r: Rect, miniature: bool) {
    let (g, c) = (&s.game, &s.data);
    let anchor = |card: &Card| point(r, chart_xy(card));
    let mut drawn = Vec::new();
    for a in c.world.cards().iter().filter(|a| g.progress.visited(a.id)) {
        for e in &a.exits {
            let b = c.world.get(e.to.card).unwrap();
            let pass = g.progress.allows(a.id, &e.when);
            if (e.secret && !pass) || drawn.contains(&(b.id, a.id)) {
                continue;
            }
            road(u, anchor(a), anchor(b), pass, miniature);
            drawn.push((a.id, b.id));
        }
    }
}
pub(super) fn city(u: &mut Pad, s: &Play, r: Rect) {
    surface(u, r, false);
    streets(u, s, r, false);
    let (g, c) = (&s.game, &s.data);
    let here = c.world.get(g.here()).unwrap();
    for a in c.world.cards().iter().filter(|a| visible(s, a)) {
        let p = point(r, chart_xy(a));
        let you = a.id == g.here();
        let action = here
            .exits
            .iter()
            .find(|e| e.to.card == a.id)
            .and_then(|e| reachable(s, &e.key));
        let hue = if you {
            VERMILION
        } else if action.is_some() || g.progress.visited(a.id) {
            TEAL
        } else {
            INK
        };
        let width = (r.width() * 0.23).min(144.);
        let hot = action.is_some_and(|v| pin_hit(u, p, width, "", v, false));
        pin(u, p, &a.name, width, hue, hot, false);
        if you {
            u.ring(p.x, p.y - 14., 15., 1.8, VERMILION);
        }
    }
}

pub(super) fn plots(u: &mut Pad, s: &Play, r: Rect, selected: usize) {
    surface(u, r, true);
    let pos = point(r, local_xy(s.walker.eye));
    for (i, lot) in LOTS.iter().enumerate() {
        let p = point(r, local_xy(plots::portal(i)));
        // The home portal is on the west bank, 24.5 m from Prism grove.
        // Keep both hitboxes inside that gap even at the narrowest aspect.
        let w = (r.width() * 0.207).min(156.);
        // Keep the bearing legible even when standing inside the ring.
        let above = (pos.x - p.x).abs() < w * 0.5 + 12. && (pos.y - p.y - 13.).abs() < 24.;
        let hot = pin_hit(u, p, w, digit(i), Action::Select(i), above);
        let built = s.game.built(plots::project(i));
        let tint = if i == selected {
            VERMILION
        } else if built {
            TEAL
        } else {
            INK
        };
        pin(u, p, lot.name, w, tint, hot, above);
        if !u.controller {
            let x = p.x + if pos.x < p.x { 22. } else { -22. };
            u.dot(x, p.y - 14., 7.3, alpha(VELLUM, 212));
            u.text(x, p.y - 14., 14., digit(i), LABEL, 14., INK, MID);
        }
        if i == selected {
            u.ring(p.x, p.y - 14., 15., 1.8, VERMILION);
        }
    }
    bearing(u, pos, s.walker.yaw, 9.);
}

fn bearing(u: &Pad, p: Pos2, yaw: f32, size: f32) {
    let dir = vec2(yaw.sin(), -yaw.cos()) * size;
    let side = vec2(dir.y, -dir.x) * 0.59;
    u.dot(p.x, p.y, size * 1.29, alpha(NIGHT, 206));
    u.ring(p.x, p.y, size * 1.30, 1., GOLD);
    polygon(u, &[p + dir, p - dir * 0.67 + side, p - dir * 0.36], MINT);
    polygon(u, &[p + dir, p - dir * 0.67 - side, p - dir * 0.36], WHITE);
}

pub(super) fn legend(u: &Pad, r: Rect, y: f32, local: bool) {
    let (first, second, third) = if local {
        ("Position", "Selected", "Built")
    } else {
        ("You are here", "Open road", "Closed")
    };
    for (i, label) in [first, second, third].iter().enumerate() {
        let cell = r.width() / 3.;
        let x = r.left() + i as f32 * cell + 14.;
        match i {
            0 if local => bearing(u, pos2(x, y), 0., 8.),
            1 if !local => u.line(x - 9., y, x + 9., y, VELLUM, 2.),
            2 if !local => {
                for j in [-1., 0., 1.] {
                    u.dot(x + j * 7., y, 1.9, GOLD);
                }
            }
            _ => {
                u.dot(x, y, 7., if i == 2 { TEAL } else { VERMILION });
                u.ring(x, y, 7., 1., GOLD);
                u.gem(x, y, 3., VELLUM);
            }
        }
        u.small(x + 18., y, cell - 34., label, WHITE);
    }
}

/// The plan is a detail of the very same survey as the large chart. Crop in
/// map units so its pin still marks the correct ring in wide menu layouts.
pub(in crate::ui) fn inset(u: &Pad, r: Rect, plot: usize) {
    let tex = paper::texture(u, true);
    let (x, y) = local_xy(plots::portal(plot));
    let w = (r.width() / r.height() * 76.).clamp(180., 350.);
    let h = w * r.height() / r.width();
    let x0 = (x - w * 0.57).clamp(0., 600. - w);
    let y0 = (y - h * 0.39).clamp(0., 400. - h);
    let uv = rect(x0 / 600., y0 / 400., w / 600., h / 400.);
    u.painter.image(tex.id(), u.area(r), uv, Ink::WHITE);
    u.edge(r.shrink(4.), alpha(INK, 188), 1.);
    u.edge(r.shrink(7.), alpha(INK, 156), 0.74);
    let p = r.left_top() + vec2((x - x0) / w * r.width(), (y - y0) / h * r.height());
    pin(
        u,
        p,
        &format!("Plot {}", plot + 1),
        81.,
        VERMILION,
        false,
        false,
    );
    compass(u, r.right_top() + vec2(-45., 51.), 28.);
    u.edge(r, alpha(GOLD, 183), 1.);
}

/// Beyond the Ward the sheet shows connections between streets. Their
/// arches face different ways in each street's own walking coordinates.
fn ahead(s: &Play) -> Option<&Card> {
    let here = s.data.world.get(s.game.here())?;
    let forward = vec2(s.walker.yaw.sin(), -s.walker.yaw.cos());
    here.exits
        .iter()
        .filter(|exit| s.game.progress.allows(here.id, &exit.when))
        .filter_map(|exit| {
            let delta = Vec3::from(exit.at) - s.walker.eye;
            let bearing = vec2(delta.x, delta.z).normalized();
            let alignment = forward.dot(bearing);
            let to = s.data.world.get(exit.to.card)?;
            (to.address.is_city() && alignment >= 22.5_f32.to_radians().cos())
                .then_some((alignment, to))
        })
        .max_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, card)| card)
}

pub(in crate::ui) fn minimap(u: &Pad, s: &Play) {
    let (g, c) = (&s.game, &s.data);
    let local = g.here() == c.home();
    let tex = paper::miniature(u, local);
    let radius = 59.;
    let center = pos2(u.right_edge() - radius, if local { 90. } else { 78. });
    let frame = Rect::from_center_size(center, vec2(radius * 2., radius * 2.));
    let mut mesh = Mesh::with_texture(tex.id());
    let vertex = |v: egui::Vec2| Vertex {
        pos: u.p(center.x + v.x * radius, center.y + v.y * radius),
        uv: pos2(0.5 + v.x * 0.5, 0.5 + v.y * 0.5),
        color: Ink::WHITE,
    };
    mesh.vertices.push(vertex(egui::Vec2::ZERO));
    for i in 0..=72 {
        let a = TAU * i as f32 / 72.;
        mesh.vertices.push(vertex(vec2(a.cos(), a.sin())));
        if i > 0 {
            mesh.indices.extend_from_slice(&[0, i, i + 1]);
        }
    }
    u.dot(center.x, center.y, radius + 5., alpha(NIGHT, 222));
    u.painter.add(Shape::mesh(mesh));
    let mark = |p: Pos2, built: bool| {
        if p.distance(center) > radius - 3. {
            return;
        }
        u.dot(p.x, p.y, 3.7, INK);
        u.dot(p.x, p.y, 2.75, if built { TEAL } else { GOLD });
        u.dot(p.x, p.y, 1.1, if built { WHITE } else { INK });
    };
    if local {
        for i in 0..LOTS.len() {
            mark(
                point(frame, local_xy(plots::portal(i))),
                g.built(plots::project(i)),
            );
        }
        let gate = point(frame, local_xy(crate::presentation::land::GATE));
        u.gem(gate.x, gate.y, 4.5, VERMILION);
        u.gem(gate.x, gate.y, 2., VELLUM);
        // Mark the actual route independently of frame rate and step count.
        // Neither the red trail nor its tip may escape the compass rim.
        let mut prev = point(frame, local_xy(s.walker.eye));
        for &step in &s.walker.path {
            let p = point(frame, local_xy(step));
            if p.distance(center) < radius - 2. && prev.distance(p) >= 3.1 {
                u.dot(p.x, p.y, 1.76, VELLUM);
                u.dot(p.x, p.y, 1.22, VERMILION);
                prev = p;
            }
        }
        if let Some(&step) = s.walker.path.back() {
            let p = point(frame, local_xy(step));
            if p.distance(center) < radius - 4. {
                u.ring(p.x, p.y, 4., 1.45, VERMILION);
            }
        }
        let d = point(frame, local_xy(s.walker.eye)) - center;
        bearing(
            u,
            center + d.normalized() * d.length().min(radius - 10.),
            s.walker.yaw,
            7.7,
        );
    } else {
        streets(u, s, frame, true);
        let gate = ahead(s);
        for card in c.world.cards().iter().filter(|a| visible(s, a)) {
            let p = point(frame, chart_xy(card));
            if card.id == g.here() {
                u.dot(p.x, p.y, 8.5, INK);
                u.dot(p.x, p.y, 7.5, VERMILION);
                u.ring(p.x, p.y, 6., 1., GOLD);
                u.gem(p.x, p.y, 3.5, VELLUM);
            } else {
                mark(p, g.progress.visited(card.id));
                if gate.is_some_and(|to| to.id == card.id) {
                    u.ring(p.x, p.y, 6., 2.8, INK);
                    u.ring(p.x, p.y, 6., 1.5, VELLUM);
                }
            }
        }
        let caption = gate.map_or_else(|| "City map".into(), |to| format!("Ahead  ·  {}", to.name));
        u.grad(
            rect(center.x - 71., 141., 142., 25.),
            [alpha(NIGHT, 235); 4],
            5.,
        );
        u.text(center.x, 153., 131., &caption, SANS, 14., WHITE, MID);
    }
    u.ring(center.x, center.y, radius, 1.75, GOLD);
    u.ring(center.x, center.y, radius + 3., 0.9, alpha(GOLD, 151));
    for j in 0..24 {
        let a = TAU * j as f32 / 24.;
        let d = vec2(a.cos(), a.sin());
        if j % 6 == 0 {
            let p = center + d * radius;
            u.gem(p.x, p.y, 4.1, NIGHT);
            u.gem(p.x, p.y, 2.9, GOLD);
        } else {
            ray(
                u,
                center + d * (radius - 3.),
                center + d * radius,
                INK,
                0.82,
            );
        }
    }
    if local {
        u.dot(center.x, center.y - radius, 10.8, NIGHT);
        u.ring(center.x, center.y - radius, 10., 1., GOLD);
        u.text(center.x, center.y - radius, 16., "N", HEAVY, 13., GOLD, MID);
    }
}
