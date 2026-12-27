//! Shared sparse chart, projection, culling, picking and floor drawing.
use super::*;
use anemoia::{
    story::Progress,
    world::{Address, Scene as Setting, Source},
};
use bevy_egui::egui::{PointerButton, Shape, StrokeKind};
use std::collections::{BTreeMap, HashMap, HashSet};

#[derive(Clone, Copy)]
enum Motif {
    City,
    Grove,
    Tower,
}
pub(super) struct Door {
    pub(super) label: String,
    pub(super) at: Option<Address>,
    pub(super) locked: bool,
    secret: bool,
}
pub struct Site {
    pub address: Address,
    pub id: CardId,
    pub name: String,
    kind: Motif,
    pub(super) doors: Vec<Door>,
}
impl Site {
    fn palette(&self) -> (Ink, Ink) {
        match self.kind {
            Motif::City => (Ink::from_rgb(98, 65, 56), Ink::from_rgb(249, 173, 129)),
            Motif::Grove => (Ink::from_rgb(30, 85, 81), SKY),
            Motif::Tower => (Ink::from_rgb(53, 67, 116), Ink::from_rgb(164, 189, 255)),
        }
    }
}

/// Strip undiscovered rooms and target identities before layout, picking or floor selection.
#[derive(Default)]
pub struct Chart {
    pub sites: Vec<Site>,
    index: HashMap<CardId, usize>,
    by_cell: HashMap<Address, usize>,
    rows: BTreeMap<i16, Vec<usize>>,
    pub disconnected: HashSet<CardId>,
    #[cfg(feature = "editor")]
    pub route: Vec<CardId>,
    route_edges: HashSet<(CardId, Address)>,
}
impl Chart {
    pub fn build(source: &Source, save: Option<&Progress>) -> Self {
        let mut chart = Self::default();
        for c in &source.cards {
            if save.is_some_and(|s| !s.visited(c.id)) {
                continue;
            }
            let i = chart.sites.len();
            chart.rows.entry(c.address.y()).or_default().push(i);
            chart.index.insert(c.id, i);
            chart.by_cell.insert(c.address, i);
            let kind = if c.address.is_city() {
                Motif::City
            } else if c.scene == Setting::Grove {
                Motif::Grove
            } else {
                Motif::Tower
            };
            chart.sites.push(Site {
                address: c.address,
                id: c.id,
                name: c.name.clone(),
                kind,
                doors: vec![],
            });
        }
        for c in &source.cards {
            let Some(&i) = chart.index.get(&c.id) else {
                continue;
            };
            for e in &c.exits {
                if save.is_some_and(|s| !s.known(c.id, e)) {
                    continue;
                }
                let linked = save.is_none_or(|s| s.linked(c.id, e));
                let target = chart.get(e.to.card).filter(|_| linked);
                let at = target.map(|site| site.address);
                chart.sites[i].doors.push(Door {
                    label: e.label.clone(),
                    at,
                    locked: save.map_or(!e.when.is_empty(), |s| !s.allows(c.id, &e.when)),
                    secret: e.secret,
                });
            }
        }
        chart
    }
    #[cfg(feature = "editor")]
    pub fn set_route(&mut self, route: Vec<CardId>) {
        self.route_edges = route
            .windows(2)
            .filter_map(|w| Some((w[0], self.get(w[1])?.address)))
            .collect();
        self.route = route;
    }
    /// The first room on each occupied floor, from the bottom up.
    pub fn floors(&self) -> impl Iterator<Item = &Site> {
        self.rows.values().map(|row| &self.sites[row[0]])
    }
    fn visible(&self, atlas: &Atlas) -> impl Iterator<Item = &Site> {
        self.rows
            .iter()
            .filter(move |(y, _)| atlas.shows(**y) || atlas.shows_ghost(**y))
            .flat_map(|(_, sites)| sites)
            .map(|&i| &self.sites[i])
    }
    pub fn get(&self, id: CardId) -> Option<&Site> {
        self.index.get(&id).map(|&i| &self.sites[i])
    }
    pub fn at(&self, a: Address) -> Option<&Site> {
        self.by_cell.get(&a).map(|&i| &self.sites[i])
    }
}

#[derive(Default)]
pub struct Hit {
    pub hover: Option<Address>,
    pub click: Option<Address>,
    pub double: bool,
    pub moved: Option<(CardId, Address)>,
}
pub struct Atlas {
    pub level: i16,
    pub stacked: bool,
    pub ghost: bool,
    pub zoom: f32,
    pub slice: bool,
    pub empty: Option<Address>,
    pub fit: bool,
    pan: egui::Vec2,
    yaw: f32,
    tilt: f32,
    drag: Option<CardId>,
    origin: [f32; 2],
}
impl Default for Atlas {
    fn default() -> Self {
        Self {
            level: 1,
            stacked: true,
            ghost: false,
            zoom: 124.,
            slice: false,
            empty: None,
            fit: false,
            pan: egui::Vec2::ZERO,
            yaw: 0.61,
            tilt: 0.51,
            drag: None,
            origin: [127.; 2],
        }
    }
}
impl Atlas {
    pub fn focus(&mut self, address: Address) {
        self.level = address.y();
        self.origin = [address.x() as f32, address.z() as f32];
        self.pan = egui::Vec2::ZERO;
        self.drag = None;
        self.fit = false;
    }
    fn shows(&self, y: i16) -> bool {
        if (y == 0) != (self.level == 0) {
            return false;
        }
        if self.stacked {
            !self.slice || y <= self.level
        } else {
            y == self.level
        }
    }
    fn shows_ghost(&self, y: i16) -> bool {
        !self.stacked && self.ghost && y != 0 && self.level != 0 && self.level_height(y).abs() < 1.6
    }
    fn frame_all(&mut self, data: &Chart, sz: egui::Vec2) {
        self.fit = false;
        let mut frame = Box2::NOTHING;
        for site in data.visible(self) {
            frame.extend_with(Pos2::ZERO + self.offset(site.address) / self.zoom);
        }
        if !frame.is_finite() {
            return;
        }
        let dim = frame.size() + vec2(2.25, 2.25);
        self.zoom = (sz.x / dim.x).min(sz.y / dim.y).clamp(1., 150.);
        self.pan = -frame.center().to_vec2() * self.zoom;
    }
    fn level_height(&self, y: i16) -> f32 {
        (y.max(0) - self.level.max(0)) as f32 * 1.54
    }
    /// Where a cell lands relative to the focused one, in pixels.
    fn offset(&self, a: Address) -> egui::Vec2 {
        let [x, z] = self.origin;
        self.project(a.x() as f32 - x, self.level_height(a.y()), a.z() as f32 - z)
    }
    fn project(&self, dx: f32, dy: f32, dz: f32) -> egui::Vec2 {
        if !self.stacked {
            return vec2(dx, dz) * self.zoom;
        }
        let (s, c) = self.yaw.sin_cos();
        let (u, v) = self.tilt.sin_cos();
        vec2(dx * c + dz * s, (dz * c - dx * s) * u - dy * v) * self.zoom
    }
    fn address_at(&self, p: egui::Vec2) -> Option<Address> {
        let (mut x, mut z) = (p.x / self.zoom, p.y / self.zoom);
        if self.stacked {
            let (s, c) = self.yaw.sin_cos();
            z /= self.tilt.sin();
            (x, z) = (x * c - z * s, x * s + z * c);
        }
        Address::at(
            (self.origin[0] + x).round() as i32,
            self.level as i32,
            (self.origin[1] + z).round() as i32,
        )
    }
    /// Pan, zoom and orbit. In the designer's floor view, a drag from a card moves it.
    fn navigate(&mut self, ui: &Ui, r: &Response, cursor: Option<Pos2>, movable: Option<&Chart>) {
        let center = r.rect.center();
        if r.hovered() {
            let scroll = ui.input(|i| i.smooth_scroll_delta.y);
            let old = self.zoom;
            self.zoom = (old * (scroll * 0.003).exp()).clamp(1., 226.);
            if let Some(pt) = cursor {
                let delta = pt - center - self.pan;
                self.pan += delta * (1. - self.zoom / old);
            }
        }
        if let Some(data) = movable.filter(|_| r.drag_started_by(PointerButton::Primary)) {
            let origin = ui.input(|i| i.pointer.press_origin());
            let cell = origin.and_then(|a| self.address_at(a - center - self.pan));
            self.drag = cell.and_then(|a| data.at(a)).map(|site| site.id);
        }
        let shift = ui.input(|i| i.modifiers.shift);
        if self.stacked && r.dragged_by(PointerButton::Primary) && !shift {
            self.yaw -= r.drag_delta().x * 0.01;
            self.tilt = (self.tilt + r.drag_delta().y * 0.008).clamp(0.2, 1.34);
        } else if r.dragged() && self.drag.is_none() {
            self.pan += r.drag_delta();
        }
    }
    pub fn canvas(
        &mut self,
        ui: &mut Ui,
        data: &Chart,
        selected: Option<CardId>,
        designer: bool,
    ) -> Hit {
        let (r, p) = ui.allocate_painter(ui.available_size(), egui::Sense::click_and_drag());
        let rect = r.rect;
        if rect.width() < 50. || rect.height() < 50. {
            return Hit::default();
        }
        if self.fit {
            self.frame_all(data, rect.size());
        }
        let pointer = r.hover_pos().or_else(|| r.interact_pointer_pos());
        let cursor = pointer.filter(|c| rect.contains(*c));
        let movable = designer && !self.stacked;
        self.navigate(ui, &r, cursor, movable.then_some(data));

        let sheet = Sheet {
            atlas: self,
            data,
            center: rect.center() + self.pan,
            rect,
            cursor,
            selected,
            p,
        };
        sheet.p.rect_filled(rect, 0., NIGHT);
        sheet.grid();
        let mut hit = Hit {
            hover: sheet.sites(),
            ..default()
        };
        if movable {
            hit.hover = sheet.designer();
            if r.drag_stopped() {
                hit.moved = self.drag.take().zip(hit.hover);
            }
        }
        if !ui.input(|i| i.pointer.primary_down()) {
            self.drag = None;
        }
        if r.clicked() {
            hit.click = hit.hover;
            hit.double = r.double_clicked();
        }
        hit
    }
}

/// One frame of the map, drawn from the back to the front.
struct Sheet<'a> {
    atlas: &'a Atlas,
    data: &'a Chart,
    p: Painter,
    rect: Box2,
    center: Pos2,
    cursor: Option<Pos2>,
    selected: Option<CardId>,
}
impl Sheet<'_> {
    fn screen(&self, a: Address) -> Pos2 {
        self.center + self.atlas.offset(a)
    }
    fn tile(&self, at: Pos2, size: f32) -> Box2 {
        Box2::from_center_size(at, vec2(size, size) * self.atlas.zoom)
    }
    fn touches(&self, area: Box2) -> bool {
        self.cursor.is_some_and(|m| area.contains(m))
    }

    /// The grid is a set of lines. Empty addresses never create entities.
    fn grid(&self) {
        let Atlas { zoom, origin, .. } = *self.atlas;
        for k in (0..=255).step_by(if zoom < 5. { 5 } else { 1 }) {
            let d = k as f32 - 0.5;
            let ink = if k % 5 == 0 {
                Ink::from_rgb(35, 48, 62)
            } else {
                Ink::from_rgb(24, 35, 48)
            };
            for along in [true, false] {
                let points = [-0.5, 254.5].map(|v| {
                    let (x, z) = if along { (d, v) } else { (v, d) };
                    self.center + self.atlas.project(x - origin[0], 0., z - origin[1])
                });
                if self
                    .rect
                    .intersects(Box2::from_two_pos(points[0], points[1]))
                {
                    self.p.line_segment(points, Stroke::new(1., ink));
                }
            }
        }
        if self.atlas.stacked || zoom <= 36. {
            return;
        }
        let number = |at, i: i32| small(&self.p, at, Align2::CENTER_CENTER, &i.to_string(), MUTED);
        for i in 0..=254 {
            let at = self.center + (vec2(i as f32, i as f32) - egui::Vec2::from(origin)) * zoom;
            if at.x > self.rect.left() + 27. && at.x < self.rect.right() - 15. {
                number(pos2(at.x, self.rect.top() + 15.), i);
            }
            if at.y > self.rect.top() + 27. && at.y < self.rect.bottom() - 15. {
                number(pos2(self.rect.left() + 20., at.y), i);
            }
        }
    }

    /// Draw links, then cards sorted by depth, then labels. Returns the card under the pointer.
    fn sites(&self) -> Option<Address> {
        let atlas = self.atlas;
        let cell = atlas.zoom;
        let visible = self.rect.expand(cell * 1.4);
        let mut hover = None;
        let mut sites = Vec::new();
        for site in self.data.visible(atlas) {
            let a = site.address;
            let at = self.screen(a);
            if !visible.contains(at) {
                continue;
            }
            if !atlas.shows(a.y()) {
                let ghost = Stroke::new(1., LINE);
                self.p
                    .rect_stroke(self.tile(at, 0.93), 3., ghost, StrokeKind::Inside);
            } else if cell < 10. {
                let current = self.selected == Some(site.id);
                let (ink, size) = if current {
                    (GOLD, cell.max(5.))
                } else {
                    (site.palette().1, (cell * 0.75).max(1.))
                };
                let dot = Box2::from_center_size(at, vec2(size, size));
                self.p.rect_filled(dot, 0., ink);
                if self.touches(dot.expand(0.45)) {
                    hover = Some(a);
                }
            } else {
                self.links(site, at);
                let (s, c) = atlas.yaw.sin_cos();
                let depth = (a.z() as f32 * c - a.x() as f32 * s) * atlas.tilt.cos()
                    + atlas.level_height(a.y()) * atlas.tilt.sin();
                sites.push((depth, site, at));
            }
        }
        sites.sort_unstable_by(|a, b| a.0.total_cmp(&b.0));
        let mut labels = vec![];
        for (_, site, at) in sites {
            let current = self.selected == Some(site.id);
            let (base, accent) = site.palette();
            let edge = if self.data.disconnected.contains(&site.id) {
                PINK
            } else if current {
                GOLD
            } else {
                accent
            };
            let face = base.gamma_multiply(if current { 1.3 } else { 1. });
            let touched = if atlas.stacked {
                if cell >= 52. {
                    labels.push((at + vec2(cell * 0.64, 0.), site, edge));
                }
                self.cube(at, face, edge, current)
            } else {
                if cell > 76. {
                    labels.push((at + vec2(0., cell * 0.41 + 14.), site, edge));
                }
                self.room(site, at, face, edge, current)
            };
            if touched {
                hover = Some(site.address);
            }
        }
        for (at, site, edge) in labels {
            self.label(at, site, edge);
        }
        hover
    }
    fn links(&self, site: &Site, from: Pos2) {
        for door in &site.doors {
            let Some(target) = door.at.filter(|a| self.atlas.shows(a.y())) else {
                continue;
            };
            let to = self.screen(target);
            let (tint, width) = if self.data.route_edges.contains(&(site.id, target)) {
                (GOLD, 4.)
            } else if door.locked {
                (PINK, 2.)
            } else {
                (Ink::from_rgb(92, 150, 162), 2.)
            };
            self.p.line_segment([from, to], Stroke::new(width, tint));
            if from.distance(to) < 18. {
                continue;
            }
            let v = (to - from).normalized();
            let n = v.rot90();
            let mid = from.lerp(to, 0.55);
            let arrow = vec![mid + v * 6., mid - v * 4. + n * 4., mid - v * 4. - n * 4.];
            self.p.add(Shape::convex_polygon(arrow, tint, Stroke::NONE));
        }
    }
    /// The three faces of a card that point at the viewer.
    fn cube(&self, at: Pos2, face: Ink, edge: Ink, current: bool) -> bool {
        const R: f32 = 0.38;
        let corner = |x: f32, y: f32, z: f32| at + self.atlas.project(x * R, y * R, z * R);
        let ring = |y| [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)].map(|(x, z)| corner(x, y, z));
        let (top, base) = (ring(1.), ring(-1.));
        let side = |i: usize| [top[i], top[(i + 1) % 4], base[(i + 1) % 4], base[i]];
        let (s, c) = self.atlas.yaw.sin_cos();
        let stroke = Stroke::new(if current { 1.8 } else { 1. }, edge);
        let mut touched = false;
        for (corners, light) in [
            (side(if s > 0. { 3 } else { 1 }), 0.67),
            (side(if c > 0. { 2 } else { 0 }), 1.),
            (top, 1.42),
        ] {
            let fill = face.gamma_multiply(light);
            self.p
                .add(Shape::convex_polygon(corners.to_vec(), fill, stroke));
            touched |= self.cursor.is_some_and(|m| in_face(corners, m));
        }
        if current {
            self.p.circle_filled(corner(0., 1., 0.), 4., GOLD);
        }
        touched
    }
    fn room(&self, site: &Site, at: Pos2, face: Ink, edge: Ink, current: bool) -> bool {
        let cell = self.atlas.zoom;
        let b = self.tile(at, 0.82);
        let stroke = Stroke::new(if current { 2.5 } else { 1.25 }, edge);
        self.p.rect_filled(b, 4., face);
        self.p.rect_stroke(b, 4., stroke, StrokeKind::Inside);
        if cell > 34. {
            glyph(&self.p, at, site.kind, cell * 0.21, edge);
        }
        let doors = site.doors.iter().enumerate();
        for (i, door) in doors.filter(|_| cell >= 30.) {
            // Point at the destination, or up or down when it shares this cell.
            let offset = door.at.map(|a| self.screen(a) - at).unwrap_or_default();
            let d = if offset.length_sq() > 1. {
                offset.normalized()
            } else if door.at.is_some_and(|a| a.y() > site.address.y()) {
                vec2(0., -1.)
            } else {
                vec2(0., 1.)
            };
            let q = at
                + d * (cell * 0.405 / d.x.abs().max(d.y.abs()))
                + d.rot90() * (i % 3) as f32 * 8.;
            let tint = if door.locked {
                PINK
            } else if door.secret {
                GOLD
            } else {
                PAPER
            };
            self.p.circle_filled(q, 4., tint);
        }
        self.touches(b)
    }
    fn label(&self, at: Pos2, site: &Site, edge: Ink) {
        let p = &self.p;
        let (align, text) = if self.atlas.stacked {
            let line = [at - vec2(24., 0.), at - vec2(7., 0.)];
            p.line_segment(line, Stroke::new(1., edge));
            let text = format!("{}  /  {}", site.address.label(), site.name);
            (Align2::LEFT_CENTER, text)
        } else {
            (Align2::CENTER_CENTER, site.name.clone())
        };
        let galley = p.layout_no_wrap(text, FontId::proportional(14.), edge);
        let rect = align.anchor_size(at, galley.size());
        p.rect_filled(rect.expand(3.), 3., NIGHT);
        p.galley(rect.min, galley, edge);
    }

    /// Mark the chosen empty cell and the one under the pointer.
    fn designer(&self) -> Option<Address> {
        let vacant = |a: &Address| self.atlas.shows(a.y()) && self.data.at(*a).is_none();
        if let Some(a) = self.atlas.empty.filter(vacant) {
            let b = self.tile(self.screen(a), 0.82);
            self.p.rect_filled(b, 3., GOLD.gamma_multiply(0.1));
            self.p
                .rect_stroke(b, 3., Stroke::new(1.8, GOLD), StrokeKind::Inside);
            if self.atlas.zoom > 35. {
                let font = FontId::proportional(23.);
                self.p
                    .text(b.center(), Align2::CENTER_CENTER, "+", font, GOLD);
            }
        }
        let cursor = self.cursor?;
        let hover = self.atlas.address_at(cursor - self.center)?;
        let blocked = self.atlas.drag.is_some() && self.data.at(hover).is_some();
        let stroke = Stroke::new(1.5, if blocked { PINK } else { GOLD });
        let b = self.tile(self.screen(hover), 0.94);
        self.p.rect_stroke(b, 3., stroke, StrokeKind::Inside);
        Some(hover)
    }
}

fn in_face(poly: [Pos2; 4], pt: Pos2) -> bool {
    let mut signs = [false; 2];
    for j in 0..4 {
        let a = poly[j];
        let d = poly[(j + 1) % 4] - a;
        let v = pt - a;
        signs[usize::from(d.x * v.y - d.y * v.x > 0.)] = true;
    }
    !(signs[0] && signs[1])
}
fn glyph(p: &Painter, o: Pos2, kind: Motif, r: f32, ink: Ink) {
    let line = Stroke::new(1.7, ink);
    match kind {
        Motif::City => {
            p.circle_stroke(o - vec2(0., r * 0.33), r * 0.55, line);
            for x in [-0.55, 0., 0.55] {
                p.line_segment([o + vec2(x, -0.32) * r, o + vec2(x, 0.91) * r], line);
            }
            p.line_segment([o + vec2(-0.82, 0.93) * r, o + vec2(0.82, 0.93) * r], line);
        }
        Motif::Grove => {
            for h in [0., 0.55, 1.1] {
                p.add(Shape::line(
                    vec![
                        o + vec2(-0.66, h - 0.3) * r,
                        o + vec2(0., h - 1.) * r,
                        o + vec2(0.66, h - 0.3) * r,
                    ],
                    line,
                ));
            }
            p.line_segment([o - vec2(0., 0.91 * r), o + vec2(0., r)], line);
        }
        Motif::Tower => {
            p.circle_stroke(o, r * 0.67, line);
            p.circle_filled(o, r * 0.16, ink);
            for j in 0..8 {
                let d = egui::Vec2::angled(j as f32 * std::f32::consts::FRAC_PI_4);
                p.line_segment([o + d * r * 0.81, o + d * r * 1.05], line);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn levels(chart: &Chart) -> Vec<i16> {
        chart.floors().map(|site| site.address.y()).collect()
    }
    #[test]
    fn projection_inverts_even_after_rotation() {
        let mut a = Atlas::default();
        for yaw in [0.02, 0.86, 2.9, 4.21] {
            a.yaw = yaw;
            assert_eq!(
                a.address_at(a.project(-5., 0., 11.)),
                Address::at(122, 1, 138)
            );
        }
    }
    #[test]
    fn basement_is_independent_from_city_and_hidden_until_arrival() {
        use anemoia::{
            story::Effect,
            world::{Card, Catalog},
        };
        let mut src: Source = ron::from_str(include_str!("../../tests/first-route.ron")).unwrap();
        let basement = Card::blank(Address::at(127, -1, 127).unwrap());
        let hidden = basement.id;
        let mut door = src.cards[1].exits[1].clone();
        door.to = basement.destination();
        door.label = "Unmarked door".into();
        door.key = "lower".into();
        src.cards[1].exits.push(door);
        src.cards.push(basement);
        let world = Catalog::compile(src).unwrap();
        let tower = &world.cards()[1];
        let lower = tower.exits.last().unwrap();
        let mut p = Progress::default();
        p.arrive(world.source().start.clone());
        p.arrive(tower.destination());
        assert!(!p.discover(tower.id, lower));
        let chart = Chart::build(world.source(), Some(&p));
        assert_eq!(levels(&chart), [0, 1]);
        assert!(chart.get(hidden).is_none());
        assert!(chart.get(tower.id).unwrap().doors.is_empty());
        p.apply(tower.id, &[Effect::Equip("Viewing glass".into())]);
        assert!(p.discover(tower.id, lower));
        let chart = Chart::build(world.source(), Some(&p));
        assert!(chart.get(tower.id).unwrap().doors[0].at.is_none());
        assert!(!levels(&chart).contains(&-1));
        let arrived = p.travel(&world, "lower").unwrap();
        let chart = Chart::build(world.source(), Some(&arrived));
        assert_eq!(levels(&chart), [-1, 0, 1]);
        assert_eq!(
            chart.at(Address::at(127, -1, 127).unwrap()).unwrap().id,
            hidden
        );
        assert!(
            chart
                .at(Address::at(127, 0, 127).unwrap())
                .unwrap()
                .address
                .is_city()
        );
        assert_eq!(
            chart.get(tower.id).unwrap().doors[0].at,
            Address::at(127, -1, 127)
        );
    }
    #[test]
    fn undiscovered_targets_cannot_reach_the_layout() {
        let src: Source = ron::from_str(include_str!("../../tests/first-route.ron")).unwrap();
        let mut p = Progress::default();
        p.arrive(src.cards[1].destination());
        assert!(!p.discover(src.cards[1].id, &src.cards[1].exits[1]));
        p.discover(src.cards[1].id, &src.cards[1].exits[0]);
        let chart = Chart::build(&src, Some(&p));
        assert_eq!(levels(&chart), [1]);
        assert_eq!(chart.sites.len(), 1);
        assert_eq!(chart.sites[0].doors.len(), 1);
        assert!(chart.sites[0].doors[0].at.is_none());
    }
}
