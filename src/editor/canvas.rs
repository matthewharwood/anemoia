//! The metric floor plan and the live viewport share markers, picking and dragging.
use super::*;
use egui::{Painter, PointerButton as Mouse, Sense};

#[derive(Default)]
pub(super) struct Layout {
    zoom: f32,
    pan: egui::Vec2,
    pub drag: Option<Drag>,
}
pub(super) struct Drag {
    start: [f32; 2],
    item: Item,
    draw: bool,
}

/// Draw every marker and return the one nearest to the pointer, within reach.
/// `place` gives a screen position and the radius of the item's trigger.
fn markers(
    p: &Painter,
    card: &Card,
    selected: Item,
    pointer: Option<Pos2>,
    mut reach: f32,
    place: impl Fn(Item, Point) -> Option<(Pos2, f32)>,
) -> Option<Item> {
    let mut labels = Vec::new();
    let mut nearest = None;
    for item in Item::all(card) {
        let Some((at, radius)) = item.point(card).and_then(|point| place(item, point)) else {
            continue;
        };
        marker(p, at, card, item, item == selected, radius, &mut labels);
        let distance = pointer.map_or(f32::MAX, |m| at.distance(m));
        if distance < reach {
            nearest = Some(item);
            reach = distance;
        }
    }
    nearest
}
fn marker(
    p: &Painter,
    q: Pos2,
    card: &Card,
    item: Item,
    current: bool,
    radius: f32,
    labels: &mut Vec<Box2>,
) {
    let (symbol, ink) = match item {
        Item::Card | Item::Bounds | Item::Block(_) => return,
        Item::Prop(_) => ("P", BLUE),
        Item::Entry(_) => ("A", SKY),
        Item::Hotspot(_) => ("H", GOLD),
        Item::Exit(_) => ("E", Ink::from_rgb(207, 166, 244)),
    };
    if let Item::Entry(i) = item {
        let yaw = card.entries[i].yaw.to_radians();
        let heading = egui::Vec2::angled(yaw - std::f32::consts::FRAC_PI_2);
        p.arrow(q, heading * 24., Stroke::new(1.75, ink));
    }
    if radius > 1. {
        p.circle_filled(q, radius, ink.gamma_multiply(0.06));
        p.circle_stroke(q, radius, Stroke::new(1., ink.gamma_multiply(0.7)));
    }
    let r = if current { 10. } else { 7. };
    p.circle_filled(q, r + 1., NIGHT);
    p.circle_stroke(q, r, Stroke::new(1.3, ink));
    if current {
        p.circle_stroke(q, r + 4., Stroke::new(1., PAPER));
    }
    p.text(
        q,
        Align2::CENTER_CENTER,
        symbol,
        FontId::monospace(10.),
        ink,
    );
    if current || matches!(item, Item::Exit(_) | Item::Entry(_)) {
        label(p, q, item.title(card), ink, current, labels);
    }
}
/// Set a label beside its marker, then step it towards the middle until it is clear of others.
fn label(p: &Painter, q: Pos2, text: String, ink: Ink, current: bool, labels: &mut Vec<Box2>) {
    let area = p.clip_rect();
    let text = p.layout_no_wrap(text, FontId::proportional(12.5), ink);
    let mut b = Align2::LEFT_CENTER.anchor_size(q + vec2(15., 0.), text.size());
    if b.right() > area.right() - 6. {
        b = Align2::RIGHT_CENTER.anchor_size(q - vec2(15., 0.), text.size());
    }
    let down = b.center().y <= area.center().y;
    let step = (text.size().y + 7.) * if down { 1. } else { -1. };
    for _ in 0..labels.len() {
        if labels.iter().all(|prev| !prev.intersects(b.expand(6.))) {
            break;
        }
        b = b.translate(vec2(0., step));
    }
    let shift = (b.center().y - q.y).abs();
    if !current && shift > 64. {
        return;
    }
    if shift > 5. {
        p.line_segment([q, b.center()], Stroke::new(0.8, ink));
    }
    labels.push(b);
    p.rect_filled(b.expand(3.), 2., Ink::from_black_alpha(205));
    p.galley(b.min, text, ink);
}

/// Metres to pixels in the floor plan.
struct Plan {
    center: Pos2,
    base: [f32; 2],
    scale: f32,
}
impl Plan {
    fn screen(&self, [x, z]: [f32; 2]) -> Pos2 {
        self.center + vec2(x - self.base[0], z - self.base[1]) * self.scale
    }
    fn rect(&self, a: Bounds) -> Box2 {
        Box2::from_two_pos(self.screen(a.min), self.screen(a.max))
    }
    fn local(&self, at: Pos2) -> [f32; 2] {
        let d = (at - self.center) / self.scale;
        [self.base[0] + d.x, self.base[1] + d.y]
    }

    fn grid(&self, p: &Painter, area: Box2) {
        let spacing = match self.scale {
            ..7. => 10.,
            ..=120. => 1.,
            _ => 0.25,
        };
        let (low, high) = (self.local(area.min), self.local(area.max));
        for axis in 0..2 {
            let first = (low[axis] / spacing).floor() as i32;
            let last = (high[axis] / spacing).ceil() as i32;
            for i in first..=last.min(first.saturating_add(1200)) {
                let (mut a, mut b) = (low, high);
                a[axis] = i as f32 * spacing;
                b[axis] = a[axis];
                let ink = match i {
                    0 => [BLUE, PINK][axis],
                    _ if i % 5 == 0 => LINE,
                    _ => Ink::from_rgb(32, 45, 56),
                };
                let stroke = Stroke::new(1., ink.gamma_multiply(0.65));
                p.line_segment([self.screen(a), self.screen(b)], stroke);
            }
        }
    }
    /// The walkable frame, tree clearances and blockers.
    fn collision(&self, p: &Painter, c: &Card, selected: Item) {
        let border = self.rect(c.bounds);
        let ink = if selected == Item::Bounds { GOLD } else { SKY };
        p.rect_stroke(border, 1., Stroke::new(1.7, ink), StrokeKind::Inside);
        if c.scene == Setting::Grove {
            for &(x, z, r) in crate::grove::trees::trunks() {
                let q = self.screen([x, z]);
                let radius = crate::player::clearance(r) * self.scale;
                if border.expand(radius).contains(q) {
                    p.circle_filled(q, r * self.scale, Ink::from_rgb(58, 83, 75));
                    p.circle_stroke(q, radius, Stroke::new(1., Ink::from_rgb(86, 134, 117)));
                }
            }
        }
        for (i, wall) in c.blockers.iter().enumerate() {
            let current = selected == Item::Block(i);
            let stroke = Stroke::new(1.2, if current { GOLD } else { PINK });
            p.rect_filled(self.rect(*wall), 1., Ink::from_rgb(83, 49, 51));
            p.rect_stroke(self.rect(*wall), 1., stroke, StrokeKind::Inside);
        }
    }
}

pub(super) fn layout(ui: &mut Ui, ed: &mut Studio) {
    let (r, p) = ui.allocate_painter(ui.available_size(), Sense::click_and_drag());
    let area = r.rect;
    let (shift, scroll, pressed, down) = ui.input(|i| {
        (
            i.modifiers.shift,
            i.smooth_scroll_delta.y,
            i.pointer.press_origin(),
            i.pointer.primary_down(),
        )
    });
    if r.hovered() {
        ed.layout.zoom = (ed.layout.zoom + scroll * 0.003).clamp(-2., 3.8);
    }
    if r.dragged_by(Mouse::Secondary) || r.dragged_by(Mouse::Middle) {
        ed.layout.pan += r.drag_delta();
    }
    // Frame the committed bounds, so the plan holds still while they are redrawn.
    let frame = ed.card().bounds;
    let size = frame.size();
    let fit = ((area.width() - 90.) / size[0]).min((area.height() - 90.) / size[1]);
    let plan = Plan {
        center: area.center() + ed.layout.pan,
        base: frame.center(),
        scale: (fit * ed.layout.zoom.exp()).clamp(0.25, 700.),
    };
    let local = |at: Pos2| {
        let snap = |v: f32| if shift { (v * 4.).round() / 4. } else { v };
        plan.local(at).map(snap)
    };

    let mut c = ed.draft.take().unwrap_or_else(|| ed.card().clone());
    p.rect_filled(area, 0., NIGHT);
    p.rect_filled(plan.rect(c.bounds), 2., Ink::from_rgb(24, 37, 46));
    plan.grid(&p, area);
    plan.collision(&p, &c, ed.item);
    map::small(
        &p,
        plan.rect(c.bounds).left_top() - vec2(0., 16.),
        Align2::LEFT_CENTER,
        &format!("{:.2} × {:.2} m", size[0], size[1]),
        SKY,
    );
    let pointer = r.interact_pointer_pos().or_else(|| r.hover_pos());
    let origin = pressed.or(pointer);
    let nearest = markers(&p, &c, ed.item, origin, 16., |item, [x, _, z]| {
        let radius = match item {
            Item::Exit(i) => c.exits[i].radius,
            Item::Hotspot(i) => c.hotspots[i].radius,
            _ => 0.,
        };
        Some((plan.screen([x, z]), plan.scale * radius))
    });
    let under = |wall: &Bounds| origin.is_some_and(|m| plan.rect(*wall).contains(m));
    let nearest = nearest.or_else(|| c.blockers.iter().rposition(under).map(Item::Block));

    if let Some(q) = pointer {
        let at = local(q);
        // Bounds and blockers are drawn. Everything else is placed with a click.
        let draws = |t: &Item| matches!(t, Item::Bounds | Item::Block(_));
        let drawing = ed.tool.filter(draws);
        if r.drag_started_by(Mouse::Primary)
            && let Some(start) = origin.map(local)
        {
            let draw = drawing.is_some();
            ed.layout.drag = drawing.or(nearest).map(|item| Drag { start, item, draw });
            if !draw {
                ed.item = nearest.unwrap_or(ed.item);
            }
        }
        if r.clicked_by(Mouse::Primary) && drawing.is_none() {
            match ed.tool {
                Some(tool) => ed.add(tool, at),
                None => ed.item = nearest.unwrap_or(Item::Card),
            }
        }
        if let Some(drag) = &ed.layout.drag {
            let ([x, z], start) = (at, drag.start);
            if drag.draw {
                let drawn = Bounds {
                    min: [x.min(start[0]), z.min(start[1])],
                    max: [x.max(start[0]), z.max(start[1])],
                };
                let stroke = Stroke::new(2., GOLD);
                p.rect_stroke(plan.rect(drawn), 0., stroke, StrokeKind::Outside);
                if r.drag_stopped() && drawn.valid() {
                    if drag.item == Item::Bounds {
                        c.bounds = drawn;
                        ed.item = Item::Bounds;
                    } else {
                        ed.item = Item::Block(c.blockers.len());
                        c.blockers.push(drawn);
                    }
                }
            } else if let Some([from_x, _, from_z]) = drag.item.point(ed.card()) {
                let to = [from_x + x - start[0], from_z + z - start[1]];
                drag.item.place(&mut c, to);
            }
            if r.drag_stopped() {
                ed.modify(c);
                ed.layout.drag = None;
                ed.tool = None;
            } else {
                ed.draft = Some(c);
            }
        }
        map::small(
            &p,
            area.right_bottom() - vec2(18., 15.),
            Align2::RIGHT_CENTER,
            &format!("X {:+.2}   Z {:+.2}", at[0], at[1]),
            PAPER,
        );
    }
    if !down {
        ed.layout.drag = None;
        ed.draft = None;
    }
    if let Some(tool) = ed.tool {
        map::small(
            &p,
            area.min + vec2(16., 15.),
            Align2::LEFT_CENTER,
            &format!("PLACE {}   /   ESC cancels", tool.kind().to_uppercase()),
            GOLD,
        );
    }
}

/// A free camera that can leave the walkable bounds without moving them.
#[derive(Default)]
pub(super) struct Rig {
    card: Option<CardId>,
    pos: Vec3,
    yaw: f32,
    pitch: f32,
}
impl Rig {
    pub fn reset_if_needed(&mut self, id: CardId, e: &Entry, scene: &Setting) {
        if self.card.replace(id) != Some(id) {
            self.reset(e, scene);
        }
    }
    pub fn reset(&mut self, e: &Entry, scene: &Setting) {
        self.pos = Vec3::from_array(e.at);
        self.yaw = e.yaw.to_radians();
        self.pitch = e.pitch_radians(scene);
    }
    fn rotation(&self) -> Quat {
        Quat::from_rotation_y(-self.yaw) * Quat::from_rotation_x(self.pitch)
    }
    fn forward(&self) -> Vec3 {
        self.rotation() * Vec3::NEG_Z
    }
    pub fn entry(&self, key: String) -> Entry {
        Entry {
            key,
            at: self.pos.to_array(),
            yaw: self.yaw.to_degrees(),
            pitch: Some(self.pitch.to_degrees().clamp(-88., 88.)),
            ..default()
        }
    }
    fn fly(&mut self, ui: &Ui, r: &egui::Response, dt: f32) {
        if r.dragged_by(Mouse::Secondary) {
            self.yaw += r.drag_delta().x * 0.004;
            self.pitch = (self.pitch - r.drag_delta().y * 0.004).clamp(-1.54, 1.54);
        }
        if r.hovered() && !ui.ctx().egui_wants_keyboard_input() {
            use egui::Key::{A, D, E, Q, S, W};
            ui.input(|i| {
                let axis = |to, from| f32::from(i.key_down(to)) - f32::from(i.key_down(from));
                let speed = if i.modifiers.shift { 8. } else { 3. };
                let walk = self.rotation() * Vec3::new(axis(D, A), 0., axis(S, W));
                self.pos += (walk + Vec3::Y * axis(E, Q)) * speed * dt;
                self.pos += self.forward() * i.smooth_scroll_delta.y * 0.012;
            });
        }
    }
}

/// Project and pick against the same full-window perspective used for gameplay.
pub(super) fn scene(
    ui: &mut Ui,
    ed: &mut Studio,
    v: &mut View,
    active: &Current,
    screen: Box2,
    dt: f32,
) {
    let (r, p) = ui.allocate_painter(ui.available_size(), Sense::click_and_drag());
    if active.card.id != ed.selected {
        return;
    }
    let mut card = ed.draft.take().unwrap_or_else(|| ed.card().clone());
    ed.cam.fly(ui, &r, dt);
    let rig = &ed.cam;
    if v.position != rig.pos || v.forward.distance_squared(rig.forward()) > 0.0000001 {
        v.orient(rig.pos, rig.yaw, rig.pitch);
    } else {
        v.cut = false;
    }
    v.touch = false;
    if !ed.markers {
        return;
    }
    let focal = screen.height() * 0.5 / (v.fov * 0.5).tan();
    let project = |at: Point| {
        let view = rig.rotation().inverse() * (Vec3::from_array(at) - rig.pos);
        (view.z < -0.04).then(|| screen.center() + vec2(view.x, -view.y) * focal / (-view.z))
    };
    let (pressed, down) = ui.input(|i| (i.pointer.press_origin(), i.pointer.primary_down()));
    let pointer = pressed.or(r.hover_pos());
    let nearest = markers(&p, &card, ed.item, pointer, 17., |_, point| {
        let at = project(point).filter(|at| r.rect.contains(*at))?;
        Some((at, 0.))
    });
    for Bounds { min, max } in std::iter::once(&card.bounds).chain(&card.blockers) {
        let corners = [
            [min[0], 0.03, min[1]],
            [max[0], 0.03, min[1]],
            [max[0], 0.03, max[1]],
            [min[0], 0.03, max[1]],
        ];
        for j in 0..4 {
            if let (Some(a), Some(b)) = (project(corners[j]), project(corners[(j + 1) % 4])) {
                p.line_segment([a, b], Stroke::new(1., SKY.gamma_multiply(0.6)));
            }
        }
    }
    if let Some(item) = nearest {
        let dragging = r.drag_started_by(Mouse::Primary);
        if dragging || r.clicked() {
            ed.item = item;
        }
        if dragging {
            ed.layout.drag = Some(Drag {
                start: [0.; 2],
                item,
                draw: false,
            });
        }
    }
    // Slide the object over the horizontal plane at its own height.
    if let Some(drag) = &ed.layout.drag
        && let Some([_, height, _]) = drag.item.point(&card)
        && let Some(m) = r.interact_pointer_pos()
    {
        let delta = (m - screen.center()) / focal;
        let ray = rig.rotation() * Vec3::new(delta.x, -delta.y, -1.);
        let t = (height - rig.pos.y) / ray.y;
        if (0.1..100.).contains(&t) {
            let hit = rig.pos + ray * t;
            drag.item.place(&mut card, [hit.x, hit.z]);
        }
        if r.drag_stopped() {
            ed.modify(card);
            ed.layout.drag = None;
        } else {
            ed.draft = Some(card);
        }
    }
    if !down {
        ed.layout.drag = None;
        ed.draft = None;
    }
}
