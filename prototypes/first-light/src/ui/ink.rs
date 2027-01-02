//! The design uses a 1024 × 640 safe area. All drawing AND input use the same
//! affine transform so resizing, DPI and ultrawide windows agree on every target.
use super::*;
mod cast;
mod typography;
use egui::{
    Color32, FontFamily, FontId, Mesh, Painter, Pos2, Rect, Shape, Stroke, TextureHandle,
    epaint::Vertex, pos2, vec2,
};
use std::{collections::BTreeMap, path::Path};
pub use typography::*;

pub type Ink = Color32;
pub const WHITE: Ink = Ink::from_rgb(255, 249, 235);
pub const PALE: Ink = Ink::from_rgb(210, 217, 225);
pub const GOLD: Ink = Ink::from_rgb(251, 213, 144);
pub const MINT: Ink = Ink::from_rgb(134, 240, 222);
pub const RED: Ink = Ink::from_rgb(223, 52, 57);
pub const ROSE: Ink = Ink::from_rgb(255, 155, 137);
pub const NIGHT: Ink = Ink::from_rgb(7, 11, 19);
pub const NAVY: Ink = Ink::from_rgb(17, 24, 36);
pub const CLEAR: Ink = Ink::TRANSPARENT;
pub const TITLE: &str = "librecaslondisplay";
pub const HEAVY: &str = "cinzel-display";
pub const BODY: &str = "crimsonpro";
pub const LABEL: &str = "barlowcondensed";
pub const CAPS: &str = "cinzel";
pub const SANS: &str = "dmsans";
pub const LEFT: egui::Align = egui::Align::Min;
pub const RIGHT: egui::Align = egui::Align::Max;
pub const MID: egui::Align = egui::Align::Center;
pub fn alpha(col: Ink, a: u8) -> Ink {
    Ink::from_rgba_unmultiplied(col.r(), col.g(), col.b(), a)
}
pub fn rect(x: f32, y: f32, w: f32, h: f32) -> Rect {
    Rect::from_min_size(pos2(x, y), vec2(w, h))
}

pub struct Library {
    pub images: BTreeMap<String, TextureHandle>,
    revision: Option<u32>,
    pub studio_faces: bool,
}
impl Library {
    /// Populate the chapter's visitor seals from their actual geometry.
    /// Loading one texture per body also serves currency-size badges.
    pub fn street_plates(&mut self, ctx: &egui::Context, p: &Play) {
        if self.revision == Some(p.revision) {
            return;
        }
        self.revision = Some(p.revision);
        for (key, foe) in &p.data.road.species {
            if foe.avatar != *key
                || !matches!(
                    key.as_str(),
                    "marrow"
                        | "dial"
                        | "pipit"
                        | "otter"
                        | "hare"
                        | "kettle"
                        | "frog"
                        | "crab"
                        | "ram"
                        | "rook"
                        | "kite"
                        | "idol"
                        | "stag"
                        | "wisp"
                )
            {
                continue;
            }
            let pixels = crate::presentation::plate::illustration(p, key, None);
            let tex = ctx.load_texture(key, pixels, egui::TextureOptions::LINEAR);
            self.images.insert(key.clone(), tex.clone());
            self.images.insert(format!("art-{key}"), tex);
        }
    }
    pub fn read(ctx: &egui::Context, assets: &Path) -> std::result::Result<Self, String> {
        let mut fonts = egui::FontDefinitions::default();
        let fallbacks = fonts.families[&FontFamily::Proportional].clone();
        for id in [TITLE, BODY, LABEL, SANS, CAPS] {
            let path = assets.join(format!("fonts/{id}.ttf"));
            let bytes = std::fs::read(&path).map_err(|e| format!("{} • {e}", path.display()))?;
            fonts
                .font_data
                .insert(id.to_owned(), egui::FontData::from_owned(bytes).into());
            let mut names = vec![id.to_owned()];
            names.extend(fallbacks.iter().cloned());
            fonts.families.insert(FontFamily::Name(id.into()), names);
        }
        // Use the installed set as a unit. A clone without it still renders
        // every label at its original bundled metrics.
        let mode = std::env::var("ANEMOIA_FIRST_LIGHT_TYPE").ok();
        let dir = typography::desktop_folder(mode.as_deref(), std::env::var_os("LOCALAPPDATA"));
        let loaded = typography::install(&mut fonts, dir.as_deref());
        if loaded {
            eprintln!("First Light · Eiko, Frama and Fraktion Mono");
        } else if matches!(mode.as_deref(), Some("studio" | "eiko")) {
            eprintln!("First Light · incomplete local type set, using bundled fonts");
        }
        ctx.set_fonts(fonts);
        let mut images = BTreeMap::new();
        for item in std::fs::read_dir(assets.join("ui")).map_err(|e| e.to_string())? {
            let path = item.map_err(|e| e.to_string())?.path();
            if path.extension().and_then(|e| e.to_str()) != Some("png") {
                continue;
            }
            let id = path.file_stem().unwrap().to_string_lossy().into_owned();
            let bytes = image::open(&path)
                .map_err(|e| format!("{} • {e}", path.display()))?
                .into_rgba8();
            if let Some(fg) = cast::matte(&id, &bytes) {
                let name = format!("silhouette-{}", id.trim_start_matches("art-"));
                let img = egui::ColorImage::from_rgba_unmultiplied(
                    [fg.width() as usize, fg.height() as usize],
                    fg.as_raw(),
                );
                images.insert(
                    name.clone(),
                    ctx.load_texture(name, img, egui::TextureOptions::LINEAR),
                );
            }
            let photo = egui::ColorImage::from_rgba_unmultiplied(
                [bytes.width() as usize, bytes.height() as usize],
                bytes.as_raw(),
            );
            images.insert(
                id.clone(),
                ctx.load_texture(id, photo, egui::TextureOptions::LINEAR),
            );
        }
        Ok(Self {
            images,
            revision: None,
            studio_faces: loaded,
        })
    }
}
pub struct Pad<'a> {
    pub ctx: &'a egui::Context,
    pub painter: Painter,
    pub lib: &'a Library,
    pub scale: f32,
    pub origin: Pos2,
    pub viewport: Rect,
    pub pointer: Option<Pos2>,
    pub clicked: bool,
    pub pressed: bool,
    pub released: bool,
    pub controller: bool,
    pub roam: bool,
    pub trip: bool,
    pub reply: bool,
    pub fired: Option<Rect>,
    pub live: bool,
    unseen: bool,
    pub focus: Option<usize>,
    pub gear_preview: Option<GearPreview>,
    resized_snap: Option<(String, Action)>,
    focus_anchor: Option<Action>,
    focus_key: Option<String>,
    pub next: Option<Action>,
    pub branch: Option<Pos2>,
    pub waylight: Option<Pos2>,
    // Protected artwork includes feedback after the timed action has closed.
    pub timing_ink: Vec<Rect>,
    pub trail: Vec<Pos2>,
    pub enemies: BTreeMap<u8, Pos2>,
    pub anchors: BTreeMap<Option<Person>, Pos2>,
    scroll_step: i32,
    pub page_turning: bool,
    pub targets: Vec<(Rect, String, Action)>,
    // Nominate a safe confirmation glyph and visible silhouette at the
    // point of drawing. Grids keep their numeric corner on the right.
    pub tips: BTreeMap<usize, (String, String)>,
    pub help_band: Option<Rect>,
    pub pins: std::cell::RefCell<BTreeMap<usize, Option<Pos2>>>,
    pub prompts: BTreeMap<usize, system::Prompt>,
    // A command's printed face excludes the forgiving hit area's vertical padding.
    pub slants: BTreeMap<usize, Rect>,
}
impl<'a> Pad<'a> {
    pub fn new(s: &Play, ctx: &'a egui::Context, lib: &'a Library) -> Self {
        Self::build(s, ctx, lib, false)
    }

    /// The display can still show the previous menu. Keep painting the
    /// focused control, but accept no shortcuts on an unseen layout.
    #[cfg(any(windows, test))]
    pub(super) fn waiting(
        s: &mut Play,
        ctx: &'a egui::Context,
        lib: &'a Library,
        unseen: bool,
    ) -> Self {
        let c = &mut s.controls;
        c.cancel_press();
        c.confirm = false;
        c.release = false;
        if unseen {
            c.shortcut = None;
            c.fork = None;
            c.direction = egui::Vec2::ZERO;
            c.drift = egui::Vec2::ZERO;
            c.scroll = 0;
            let wheel = egui::Id::new(("wheel", std::mem::discriminant(&s.panel)));
            ctx.data_mut(|mem| mem.remove::<(f32, f32)>(wheel));
        }
        let mut u = Self::build(s, ctx, lib, unseen);
        u.pressed = false;
        u.released = false;
        u.clicked = false;
        if !u.controller {
            u.pointer = None;
        }
        u
    }
    fn build(s: &Play, ctx: &'a egui::Context, lib: &'a Library, unseen: bool) -> Self {
        let mut area = ctx.content_rect();
        // Keep a failed write visible across panels, away from headings,
        // timed cues and buttons. The game and its targets share the inset.
        if s.save_blocked() {
            let scale = (area.width() / 1024.).min(area.height() / 640.);
            area.max.y -= (30. * scale).max(26.).min(area.height() * 0.2);
        }
        let scale = (area.width() / 1024.).min(area.height() / 640.).max(0.05);
        let origin = area.center() - vec2(512., 320.) * scale;
        let viewport = Rect::from_min_size(
            pos2(
                (area.left() - origin.x) / scale,
                (area.top() - origin.y) / scale,
            ),
            area.size() / scale,
        );
        let mut painter = ctx.layer_painter(egui::LayerId::new(
            egui::Order::Middle,
            egui::Id::new("lantern"),
        ));
        if let Some(door) = &s.passage {
            painter.set_opacity((1. - door.coverage() * 1.6).max(0.));
        }
        let live = !s.proof
            && s.curtain.is_none()
            && s.passage.is_none()
            && s.report_fade == 0.
            && ctx.current_pass_index() == 0;
        let controller = s.controls.pad;
        let pointing =
            controller && (s.panel != Panel::World || s.in_field() || s.controls.point_world);
        // Replacing a panel under a stationary mouse must not select the
        // control it covered. Keyboard actions use the pinned selection.
        let parked = ctx
            .pointer_hover_pos()
            .zip(s.controls.parked_at)
            .is_some_and(|(p, q)| p.distance_sq(q) < 1.);
        let use_keys = ctx.input(|i| {
            !i.pointer.primary_pressed()
                && !(s.panel == Panel::Pond
                    && i.pointer.button_pressed(egui::PointerButton::Secondary))
                && (parked
                    || i.events.iter().any(|ev| {
                        matches!(
                            ev,
                            egui::Event::Key {
                                pressed: true,
                                repeat: false,
                                ..
                            }
                        )
                    }))
        });
        let pointer = if controller {
            if live && pointing {
                s.controls.position(viewport)
            } else {
                None
            }
        } else if live && !use_keys {
            ctx.pointer_hover_pos()
                .map(|p| ((p - origin) / scale).to_pos2())
        } else {
            None
        };
        let clicked = live
            && if controller {
                pointing && s.controls.release
            } else {
                !use_keys && ctx.input(|i| i.pointer.primary_clicked())
            };
        let pressed = live
            && if controller {
                pointing && s.controls.confirm
            } else {
                ctx.input(|i| i.pointer.primary_pressed())
            };
        let released = live
            && if controller {
                pointing && s.controls.release
            } else {
                ctx.input(|i| i.pointer.primary_released())
            };
        let trip = s.panel == Panel::World && s.game.expedition.is_some();
        // The pointer is already absent while parked for keyboard input.
        // Once it returns, give hover and the focus outline the same owner.
        let pointing_now = !unseen && !controller && pointer.is_some();
        let remembered = if trip {
            &s.controls.trip_focus
        } else {
            &s.controls.decision_focus
        };
        let (focus_anchor, focus_key) = if controller || pointing_now || s.hotkey.is_none() {
            (None, None)
        } else if let Some(anchor) = &s.controls.restore {
            (Some(anchor.clone()), s.controls.restore_key.clone())
        } else if let Some((key, action)) = remembered {
            (Some(action.clone()), Some(key.clone()))
        } else {
            (None, None)
        };
        Self {
            ctx,
            painter,
            lib,
            scale,
            origin,
            viewport,
            pointer,
            clicked,
            pressed,
            released,
            controller,
            roam: s.panel == Panel::World && !s.in_field() && !s.controls.point_world,
            trip,
            reply: matches!(
                s.panel,
                Panel::Talk(_) | Panel::Answer(..) | Panel::Visit(..)
            ),
            fired: None,
            gear_preview: None,
            live,
            unseen,
            resized_snap: pointer.and_then(|_| {
                s.controls
                    .resized_snap((viewport, scale, origin, ctx.pixels_per_point()))
            }),
            focus: if pointing_now
                || focus_anchor.is_some()
                || (controller
                    && (trip
                        || s.panel.remembers_focus()
                        || matches!(s.panel, Panel::Gear(_) | Panel::Stores)))
            {
                None
            } else {
                s.hotkey
            },
            focus_anchor,
            focus_key,
            next: None,
            branch: None,
            waylight: None,
            timing_ink: Vec::new(),
            trail: Vec::new(),
            enemies: BTreeMap::new(),
            anchors: BTreeMap::new(),
            page_turning: false,
            scroll_step: if live
                && !unseen
                && !pressed
                && !released
                && !s.controls.held
                && !ctx.input(|i| i.pointer.primary_down())
            {
                let wheel = ctx.input(|i| {
                    i.events
                        .iter()
                        .filter_map(|e| match e {
                            egui::Event::MouseWheel { unit, delta, .. } => Some(
                                -delta.y
                                    * match unit {
                                        egui::MouseWheelUnit::Line => 28.,
                                        egui::MouseWheelUnit::Page => 64.,
                                        _ => 1.,
                                    },
                            ),
                            _ => None,
                        })
                        .sum::<f32>()
                });
                if wheel.abs() > 0.01 {
                    // Accumulate short trackpad packets. Never process inertia from
                    // the previous view, or advance through multiple pages at once.
                    let id = egui::Id::new(("wheel", std::mem::discriminant(&s.panel)));
                    ctx.data_mut(|d| {
                        let (mut acc, last) = d.get_temp::<(f32, f32)>(id).unwrap_or_default();
                        if s.real_time - last > 0.22 || acc.signum() != wheel.signum() {
                            acc = 0.;
                        }
                        acc += wheel;
                        let step = if acc.abs() >= 16. {
                            acc.signum() as i32
                        } else {
                            0
                        };
                        d.insert_temp(id, (if step == 0 { acc } else { 0. }, s.real_time));
                        step
                    })
                } else if controller {
                    s.controls.scroll
                } else {
                    0
                }
            } else {
                0
            },
            targets: vec![],
            tips: Default::default(),
            help_band: None,
            pins: Default::default(),
            prompts: Default::default(),
            slants: Default::default(),
        }
    }
    pub fn scroll(&self) -> i32 {
        self.scroll_step
    }
    /// Modifiers belong to the press, even if released in the same frame.
    pub(super) fn stroke(&self, k: &str) -> Option<egui::Modifiers> {
        if !self.live || self.unseen {
            return None;
        }
        let key = egui::Key::from_name(k)?;
        self.ctx.input(|i| {
            i.events.iter().find_map(|event| match event {
                egui::Event::Key {
                    key: pressed,
                    pressed: true,
                    repeat: false,
                    modifiers,
                    ..
                } if *pressed == key => Some(*modifiers),
                _ => None,
            })
        })
    }
    pub fn down(&self, k: &str) -> bool {
        self.stroke(k).is_some()
    }
    pub fn pin(&self, p: Option<Pos2>) {
        if let Some(i) = self.targets.len().checked_sub(1) {
            self.pins.borrow_mut().insert(i, p);
        }
    }
    pub fn cue_at(&self, i: usize) -> Option<Pos2> {
        let r = self.targets.get(i)?.0;
        if let Some(p) = self.pins.borrow().get(&i) {
            return *p;
        }
        if r.height() < 24. || r.width() < 27. {
            return None;
        }
        Some(super::system::socket(r))
    }
    /// Only the tab's highlight follows a snapped destination on resize.
    /// Hit-testing and release validation still use the original point.
    pub fn tab_hit(&mut self, r: Rect, k: &str, a: Action) -> bool {
        let highlight = self
            .resized_snap
            .as_ref()
            .map(|(key, action)| key == k && *action == a);
        let hot = self.hit(r, k, a);
        highlight.unwrap_or(hot)
    }
    pub(super) fn default_enter(&self) -> bool {
        self.focus.is_none() && self.focus_anchor.is_none()
    }
    pub fn hit(&mut self, r: Rect, k: &str, a: Action) -> bool {
        let i = self.targets.len();
        let over = self.pointer.is_some_and(|p| r.contains(p));
        // Resolve the returning control before hit-testing Enter. A missing
        // target must not transfer a press to the old ordinal.
        if self.focus.is_none()
            && self.focus_key.as_deref().is_none_or(|key| key == k)
            && self
                .focus_anchor
                .as_ref()
                .is_some_and(|last| pointer::same_control(last, &a))
        {
            self.focus = Some(i);
        }
        let focus = self.focus == Some(i);
        if over {
            self.ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        if self.next.is_none()
            && (over && self.clicked
                || focus && self.down("Enter")
                || !k.is_empty() && (k != "Enter" || self.default_enter()) && self.down(k))
        {
            self.fired = Some(r);
            self.next = Some(a.clone());
        }
        self.targets.push((r, k.into(), a));
        over || focus
    }
    /// Let the central view breathe on a wide desktop, up to the playtest's
    /// 3440 × 1440. Everything is still in one inverse-transform hit space.
    pub fn extra(&self) -> f32 {
        (-self.viewport.left()).clamp(0., 252.44)
    }
    pub fn left(&self) -> f32 {
        40. - self.extra()
    }
    pub fn right_edge(&self) -> f32 {
        984. + self.extra()
    }
    pub fn p(&self, x: f32, y: f32) -> Pos2 {
        self.origin + vec2(x, y) * self.scale
    }
    pub fn area(&self, r: Rect) -> Rect {
        Rect::from_min_size(self.p(r.min.x, r.min.y), r.size() * self.scale)
    }
    pub fn flat(&self, r: Rect, c: Ink) {
        self.painter.rect_filled(self.area(r), 0, c);
    }
    pub fn edge(&self, r: Rect, c: Ink, w: f32) {
        self.painter.rect_stroke(
            self.area(r),
            0,
            Stroke::new(w * self.scale, c),
            egui::StrokeKind::Inside,
        );
    }
    pub fn line(&self, x: f32, y: f32, x2: f32, y2: f32, c: Ink, w: f32) {
        self.painter.line_segment(
            [self.p(x, y), self.p(x2, y2)],
            Stroke::new((w * self.scale).max(0.7), c),
        );
    }
    pub fn gem(&self, x: f32, y: f32, r: f32, c: Ink) {
        self.painter.add(Shape::convex_polygon(
            vec![
                self.p(x - r, y),
                self.p(x, y - r),
                self.p(x + r, y),
                self.p(x, y + r),
            ],
            c,
            Stroke::NONE,
        ));
    }
    pub fn ring(&self, x: f32, y: f32, r: f32, w: f32, c: Ink) {
        self.painter
            .circle_stroke(self.p(x, y), r * self.scale, Stroke::new(self.scale * w, c));
    }
    pub fn dot(&self, x: f32, y: f32, r: f32, c: Ink) {
        self.painter.circle_filled(self.p(x, y), r * self.scale, c);
    }
    pub fn grad(&self, r: Rect, cols: [Ink; 4], slash: f32) {
        let a = self.area(r);
        let d = slash * self.scale;
        let pos = [
            a.left_top() + vec2(d, 0.),
            a.right_top(),
            a.right_bottom() - vec2(d, 0.),
            a.left_bottom(),
        ];
        let mut mesh = Mesh::default();
        for (pos, color) in pos.into_iter().zip(cols) {
            mesh.vertices.push(Vertex {
                pos,
                uv: egui::epaint::WHITE_UV,
                color,
            });
        }
        mesh.indices.extend_from_slice(&[0, 1, 2, 0, 2, 3]);
        self.painter.add(Shape::mesh(mesh));
    }
    pub fn vertical(&self, r: Rect, a: Ink, b: Ink) {
        self.grad(r, [a, a, b, b], 0.);
    }
    pub fn across(&self, r: Rect, a: Ink, b: Ink) {
        self.grad(r, [a, b, b, a], 0.);
    }
    pub fn rule(&self, x: f32, y: f32, w: f32) {
        self.gem(x, y, 2.4, GOLD);
        self.across(rect(x, y, w, 0.85), alpha(GOLD, 213), alpha(GOLD, 16));
    }
    pub fn icon(&self, id: &str, x: f32, y: f32, n: f32) {
        self.mark(id, x, y, n, GOLD);
    }
    pub fn seal(&self, id: &str, x: f32, y: f32, n: f32) {
        self.seal_frame(x, y, n);
        self.icon(id, x, y, n * 0.495);
    }
    pub fn item_seal(&self, key: &str, icon: &str, x: f32, y: f32, n: f32) {
        self.seal_frame(x, y, n);
        self.item_mark(key, icon, x, y, n * 0.495);
    }
    fn seal_frame(&self, x: f32, y: f32, n: f32) {
        self.dot(x, y, n * 0.46, alpha(NIGHT, 233));
        self.icon("face", x, y, n * 0.82);
        self.ring(x, y, n * 0.405, 0.9, GOLD);
        self.icon("bezel", x, y, n * 0.94);
        for (dx, dy) in [(0., 1.), (1., 0.), (0., -1.), (-1., 0.)] {
            self.gem(x + dx * n * 0.47, y + dy * n * 0.47, n * 0.042, GOLD);
        }
    }
    pub fn art(&self, id: &str, r: Rect) {
        if id == "dial" {
            // Allow for the swept crest and keep the name clear of the feet.
            self.vertical(r, Ink::from_rgb(39, 43, 67), NIGHT);
            let n = r.width().min(r.height());
            let x = r.center().x + (r.width() - n) * 0.21;
            let y = r.center().y;
            self.ring(x, y, n * 0.46, 0.7, alpha(GOLD, 120));
            self.ring(x, y, n * 0.444, 0.7, alpha(GOLD, 75));
            for k in 0..12 {
                let (dx, dy) = (std::f32::consts::TAU * k as f32 / 12.).sin_cos();
                self.gem(x + dx * n * 0.46, y + dy * n * 0.46, n * 0.009, GOLD);
            }
            self.mark(id, x, y, n * 0.90, GOLD);
            return;
        }
        if id == "marrow" && !self.lib.images.contains_key(id) {
            self.vertical(r, NAVY, NIGHT);
            let n = r.width().min(r.height());
            self.mark(id, r.center().x, r.center().y, n * 0.7, GOLD);
            return;
        }
        if matches!(
            id,
            "herb"
                | "pebble"
                | "rock"
                | "wood"
                | "ore"
                | "wrap"
                | "cuff"
                | "blade"
                | "hood"
                | "bellcap"
                | "stride"
                | "greaves"
                | "brook"
                | "basalt"
                | "ember"
                | "coil"
                | "twilight"
                | "oldkey"
                | "chip"
        ) {
            return self.vignette(id, r);
        }
        let id = cast::asset(id);
        let Some(tex) = cast::grid(self.lib, id) else {
            self.flat(r, NAVY);
            self.seal(
                "crest",
                r.center().x,
                r.center().y,
                r.height().min(r.width()) * 0.5,
            );
            return;
        };
        let aspect = tex.aspect_ratio();
        if matches!(id, "sela-rain" | "kiva" | "asha") {
            let (dst, uv) = cast::rain_frame(r, aspect);
            self.painter.image(tex.id(), self.area(dst), uv, Ink::WHITE);
            return;
        }
        let w = (r.aspect_ratio() / aspect).min(1.);
        let h = (aspect / r.aspect_ratio()).min(1.);
        let pivot = match id {
            "venn" => 0.0,
            "nella" | "hero" => 0.17,
            _ => 0.5,
        };
        let uv = rect((1. - w) * 0.5, (1. - h) * pivot, w, h);
        self.painter.image(tex.id(), self.area(r), uv, Ink::WHITE);
    }
    /// A silhouette in texture space. Each row is a left and right boundary
    /// in the portrait's 300 × 350 tracing guide. Source paintings stay intact.
    pub fn speaker(&self, id: &str, warmth: f32, enter: f32, time: f32) {
        if matches!(id, "sela" | "kiva") {
            let cx = self.left() + 167. + self.extra() * 0.28 - enter * 27.;
            self.cutout(
                cx,
                if id == "kiva" {
                    Person::Kiva
                } else {
                    Person::Sela
                },
                true,
                time,
                warmth,
            );
            return;
        }
        let outline: &[(u16, u16, u16)] = match id {
            "nella" => &[
                (13, 132, 150),
                (19, 127, 160),
                (27, 120, 170),
                (36, 114, 179),
                (48, 108, 192),
                (57, 107, 200),
                (72, 105, 207),
                (80, 100, 208),
                (86, 91, 206),
                (96, 80, 209),
                (105, 73, 209),
                (123, 74, 206),
                (136, 74, 211),
                (141, 73, 220),
                (146, 73, 250),
                (153, 71, 262),
                (169, 70, 270),
                (199, 65, 273),
                (224, 59, 271),
                (245, 59, 268),
                (263, 62, 272),
                (278, 72, 278),
                (284, 131, 285),
                (303, 140, 297),
                (328, 180, 290),
                (350, 200, 289),
            ],
            "venn" => &[
                (3, 99, 115),
                (8, 92, 121),
                (14, 73, 126),
                (25, 65, 132),
                (37, 59, 138),
                (49, 58, 146),
                (62, 61, 148),
                (73, 69, 147),
                (81, 78, 146),
                (97, 86, 145),
                (118, 88, 139),
                (125, 66, 142),
                (131, 60, 154),
                (139, 58, 180),
                (146, 57, 191),
                (169, 56, 205),
                (189, 55, 214),
                (206, 55, 225),
                (219, 55, 231),
                (235, 55, 235),
                (258, 56, 235),
                (274, 55, 228),
                (281, 55, 209),
                (312, 56, 224),
                (350, 55, 237),
            ],
            _ => &[
                (2, 85, 114),
                (10, 73, 126),
                (19, 62, 130),
                (39, 51, 148),
                (57, 49, 165),
                (70, 52, 176),
                (90, 55, 177),
                (107, 70, 171),
                (115, 90, 165),
                (125, 85, 159),
                (134, 67, 152),
                (141, 66, 146),
                (156, 65, 136),
                (161, 49, 154),
                (173, 38, 174),
                (196, 27, 181),
                (217, 20, 187),
                (236, 20, 205),
                (257, 20, 232),
                (276, 33, 229),
                (300, 50, 220),
                (350, 62, 208),
            ],
        };
        let Some(tex) = self.lib.images.get(&format!("art-{id}")) else {
            return;
        };
        let pulse = (warmth * std::f32::consts::PI).sin();
        let dy = pulse * 6. + (time * 1.17).sin() * 0.45;
        let size = (1.49 + self.extra() * 0.0018).min(1.79);
        let orb = self.left() + 108. + self.extra() * 0.28;
        let mid = match id {
            "venn" => 123.,
            "nella" => 147.,
            _ => 130.,
        };
        let ux = orb - mid * size - enter * 27.;
        let uy = 85. - dy;
        let point =
            |x: u16, y: u16| self.p(ux + x as f32 * size, uy + y as f32 * (300. / 350.) * size);
        for i in (0..16).rev() {
            self.dot(
                orb,
                246.,
                (80. + 8.5 * i as f32) * (1. + 0.02 * dy),
                alpha(if warmth > 0. { MINT } else { GOLD }, 5),
            );
        }
        for j in 0..44 {
            let i = j as f32;
            let arc = i * 2.4 + time * (0.1 + 0.015 * (i % 5.));
            let drift = (i * 69.51 - time * (8. + i % 7. * 4.)).rem_euclid(351.);
            let size = 1.35 + 0.81 * (i + time * 2.).cos();
            let px = orb + arc.sin() * (128. + i % 9. * 14.);
            self.gem(
                px,
                drift + 66.,
                size + warmth * 1.75,
                alpha(if j % 4 == 0 { MINT } else { GOLD }, 159),
            );
        }
        let mut mesh = Mesh::with_texture(tex.id());
        let mut last = None;
        for &(y, left, right) in outline {
            let i = mesh.vertices.len() as u32;
            let a = point(left, y);
            let b = point(right, y);
            if let Some((l, r)) = last {
                self.painter
                    .line_segment([l, a], Stroke::new(self.scale * 3.5, alpha(GOLD, 185)));
                self.painter
                    .line_segment([r, b], Stroke::new(self.scale * 2.8, alpha(GOLD, 147)));
            }
            for col in 0..=10 {
                let k = col as f32 / 10.;
                let x = f32::from(left) * (1. - k) + f32::from(right) * k;
                let uv = pos2(x / 300., y as f32 / 350.);
                let pos = a.lerp(b, k) + cast::ribs(id, uv, time) * self.scale;
                if col > 0 && i > 0 {
                    let v = i + col;
                    mesh.add_triangle(v - 12, v - 11, v);
                    mesh.add_triangle(v - 12, v, v - 1);
                }
                let v = ((y as f32 / 350. * 3.5 + time * 0.71).sin() + 1.) * 0.5;
                let light = (v * 15. + pulse * 12.).min(22.) as u8;
                mesh.vertices.push(Vertex {
                    pos,
                    uv,
                    color: Ink::from_rgb(250 + light / 5, 237 + light * 4 / 5, 232 + light),
                });
            }
            last = Some((a, b));
        }
        self.painter.add(Shape::mesh(mesh));
        // Eyelid lines and catchlights use the paintings' own eye angles.
        // This leaves every source pixel and the face silhouette undistorted.
        let (left, right, tilt, skin) = match id {
            "venn" => ((111., 59.), (135., 51.), -0.31, Ink::from_rgb(155, 96, 61)),
            "nella" => ((144., 105.), (171., 94.), -0.4, Ink::from_rgb(173, 106, 73)),
            _ => ((144., 73.), (167., 83.), 0.43, Ink::from_rgb(138, 81, 58)),
        };
        let blink = (1. - ((time + tilt).rem_euclid(4.7) - 2.1).abs() / 0.11)
            .max(0.)
            .max((1. - (warmth - 0.78).abs() * 7.).max(0.));
        let at = |a: f32, b: f32| self.p(ux + a * size, uy + b * size);
        for (ex, ey) in [left, right] {
            if blink > 0. {
                let mut lash = Vec::new();
                let mut lid = Mesh::default();
                // Vary the shading across a continuous surface. Nella's
                // tapered inner corners extend past the old five-unit mask.
                let radius = if id == "nella" { 7.22 } else { 5.63 };
                for k in -9..=9 {
                    let unit = k as f32 / 9.;
                    let v = unit * radius;
                    let height = if id == "nella" { 2.98 } else { 2.5 } * (1. - unit * unit * 0.90);
                    let base = ey + v * tilt;
                    let q = at(ex + v, base + height * (2. * blink - 1.));
                    let j = lid.vertices.len() as u32;
                    let shade = |f: f32| {
                        Ink::from_rgb(
                            (skin.r() as f32 * f) as u8,
                            (skin.g() as f32 * f) as u8,
                            (skin.b() as f32 * f) as u8,
                        )
                    };
                    lid.colored_vertex(at(ex + v, base - height), shade(0.72 - 0.35 * unit * unit));
                    lid.colored_vertex(q, shade(1.08 - 0.56 * unit * unit));
                    if j > 0 {
                        lid.add_triangle(j - 2, j - 1, j);
                        lid.add_triangle(j, j - 1, j + 1);
                    }
                    lash.push(q);
                }
                self.painter.add(Shape::mesh(lid));
                self.painter.add(Shape::line(
                    lash,
                    Stroke::new(1.30 * self.scale, Ink::from_rgb(49, 28, 22)),
                ));
            } else {
                self.painter.circle_filled(
                    at(ex + 0.8, ey - 0.4),
                    self.scale * (0.55 + warmth * 0.65),
                    alpha(WHITE, 159),
                );
            }
        }
        if pulse > 0. {
            for n in 0..18 {
                let a = n as f32 * 2.399;
                let x = orb + a.sin() * (123. + pulse * 81.);
                let y = 242. + a.cos() * (133. + pulse * 74.) - (1. - warmth) * 56.;
                self.gem(
                    x,
                    y,
                    (1. + (n % 3) as f32) * pulse,
                    alpha(GOLD, (pulse * 249.) as u8),
                );
            }
        }
    }
    /// Both transparent portraits have a common eye line. Eyelid anchors
    /// live in the original painting's coordinates and move with the breath.
    pub fn cutout(&self, cx: f32, who: Person, active: bool, time: f32, heat: f32) {
        let drake = who != Person::Hero;
        let warrior = who == Person::Kiva;
        let (key, left, right, skin) = if warrior {
            (
                "art-kiva",
                (351., 222.),
                (419., 207.),
                Ink::from_rgb(139, 76, 52),
            )
        } else if drake {
            (
                "art-sela-rain",
                (414.5, 340.5),
                (514.5, 351.8),
                Ink::from_rgb(129, 61, 39),
            )
        } else {
            (
                "art-orchard-guard",
                (500., 440.),
                (623., 433.),
                Ink::from_rgb(152, 87, 56),
            )
        };
        let Some(tex) = self.lib.images.get(key) else {
            return;
        };
        let (w, h) = (tex.size()[0] as f32, tex.size()[1] as f32);
        let rise = if drake {
            (time * 1.1 + 1.4).sin() * 0.4
        } else {
            (time * 1.75).sin() * 1.8
        } + (heat * std::f32::consts::PI).sin() * 5.;
        // Match the distance between the eyes to the player portrait. The
        // warrior's taller source then extends below the dialogue rail.
        let guard_scale = (476. + self.extra() * 0.135) / 1448.;
        let scale = if warrior {
            guard_scale * 123. / 68. * 1.12
        } else if drake {
            (462. + self.extra() * 0.135) / h
        } else {
            guard_scale
        };
        let cy = (if drake && !warrior { 224. } else { 233. }) + self.extra() * 0.102 - rise;
        let x = cx - scale * (left.0 + right.0) * 0.5;
        let x = if drake && !warrior {
            x.max(self.left() + 5.)
        } else {
            x
        };
        let y = cy - scale * (left.1 + right.1) * 0.5;
        let tint = if active {
            Ink::WHITE
        } else {
            Ink::from_rgb(224, 222, 233)
        };
        let color = if drake { GOLD } else { MINT };
        for j in 0..18 {
            let drift = (43. * j as f32 - time * 14.).rem_euclid(320.);
            let a = 2.4 * j as f32 + time * 0.18;
            self.gem(
                cx + a.sin() * 153.,
                drift + 67.,
                1.45 + a.cos() * 0.62,
                alpha(color, 171),
            );
        }
        let frame = rect(x, y, w * scale, h * scale);
        if drake {
            cast::draw_rain(self, tex, frame, tint, time);
        } else {
            self.painter
                .image(tex.id(), self.area(frame), rect(0., 0., 1., 1.), tint);
        }
        let blink = if drake {
            cast::blink(time)
        } else {
            (1. - ((time.rem_euclid(4.43) - 1.55).abs() / 0.117)).clamp(0., 1.)
        };
        let at = |px: f32, py: f32| self.p(x + px * scale, y + py * scale);
        // Trace each eye independently, in texture pixels. A single shared
        // tilt exposes the inner sclera during a blink in a three-quarter pose.
        let lids = if drake {
            [
                [
                    (390., 332., 339.),
                    (399., 330., 347.),
                    (412., 329., 355.),
                    (424., 331., 356.),
                    (434., 336., 356.),
                    (444., 350., 355.),
                ],
                [
                    (493., 358., 363.),
                    (502., 347., 364.),
                    (513., 342., 366.),
                    (524., 341., 366.),
                    (533., 342., 365.),
                    (540., 346., 356.),
                ],
            ]
        } else {
            [
                [
                    (472., 439., 444.),
                    (484., 431., 450.),
                    (496., 427., 453.),
                    (508., 429., 453.),
                    (520., 435., 451.),
                    (533., 445., 450.),
                ],
                [
                    (593., 443., 448.),
                    (606., 428., 445.),
                    (620., 422., 445.),
                    (634., 420., 444.),
                    (646., 425., 441.),
                    (655., 430., 434.),
                ],
            ]
        };
        for ((ex, ey), outline) in [left, right].into_iter().zip(lids) {
            if blink > 0. {
                let mut mesh = Mesh::default();
                let mut lash = Vec::new();
                for (xx, upper, lower) in outline {
                    let (xx, upper, lower) = if warrior {
                        let (ox, oy) = if ex == left.0 {
                            (414.5, 340.5)
                        } else {
                            (514.5, 351.8)
                        };
                        (
                            ex + (xx - ox) * 0.77,
                            ey + (upper - oy) * 0.77,
                            ey + (lower - oy) * 0.77,
                        )
                    } else {
                        (xx, upper, lower)
                    };
                    let i = mesh.vertices.len() as u32;
                    let tip = at(xx, upper + (lower - upper) * blink);
                    let shade = (1. - ((xx - ex) / 35.).powi(2)).clamp(0., 1.);
                    let shadow = |f: f32| {
                        Ink::from_rgb(
                            (skin.r() as f32 * f) as u8,
                            (skin.g() as f32 * f) as u8,
                            (skin.b() as f32 * f) as u8,
                        )
                    };
                    mesh.colored_vertex(at(xx, upper), shadow(0.42 + shade * 0.3));
                    mesh.colored_vertex(tip, shadow(0.69 + shade * 0.54));
                    if i > 0 {
                        mesh.add_triangle(i - 2, i - 1, i);
                        mesh.add_triangle(i, i - 1, i + 1);
                    }
                    lash.push(tip);
                }
                self.painter.add(Shape::mesh(mesh));
                self.painter.add(Shape::line(
                    lash,
                    Stroke::new(1.35 * self.scale, Ink::from_rgb(42, 20, 14)),
                ));
            } else {
                self.painter.circle_filled(
                    at(ex + if drake { 1.5 } else { 3. }, ey - 4.),
                    0.75 * self.scale,
                    alpha(WHITE, 200),
                );
            }
        }
    }
    pub fn portrait(&self, id: &str, x: f32, y: f32, n: f32) {
        let id = cast::asset(id);
        if !matches!(
            id,
            "venn" | "nella" | "sela-rain" | "kiva" | "asha" | "hero" | "copper"
        ) {
            self.dot(x, y, n * 0.46, NIGHT);
        }
        let r = n * 0.395;
        if let Some(tex) = cast::grid(self.lib, id) {
            let (center, radius) = cast::crop(id, tex.aspect_ratio());
            let mut mesh = Mesh::with_texture(tex.id());
            for i in 0..36 {
                let (sy, cx) = (std::f32::consts::TAU * i as f32 / 36.).sin_cos();
                mesh.vertices.push(Vertex {
                    pos: self.p(x + r * cx, y + r * sy),
                    uv: center + radius * vec2(cx, sy),
                    color: Ink::WHITE,
                });
                if i >= 2 {
                    mesh.indices.extend_from_slice(&[0, i - 1, i]);
                }
            }
            self.painter.add(Shape::mesh(mesh));
        }
        if id == "marrow" && !self.lib.images.contains_key(id) {
            self.mark(id, x, y, n * 0.57, GOLD);
        }
        self.ring(x, y, r, 0.8, GOLD);
        self.icon("bezel", x, y, n * 0.9);
        for s in [-1., 1.] {
            self.gem(x, y + n * 0.45 * s, 2.1, GOLD);
        }
    }

    /// Draw in a fixed design width. Menus never shorten item names or hide
    /// a reply. Wrapped prose instead uses the paragraph method below.
    #[allow(clippy::too_many_arguments)]
    pub fn text(
        &self,
        x: f32,
        y: f32,
        width: f32,
        msg: &str,
        font: &str,
        pt: f32,
        color: Ink,
        align: egui::Align,
    ) -> f32 {
        if msg.is_empty() || width <= 0. {
            return 0.;
        }
        let lay = |n: f32| {
            let mut job = egui::text::LayoutJob::simple_singleline(
                msg.into(),
                FontId::new(
                    n * self.scale,
                    FontFamily::Name(if font == HEAVY { CAPS } else { font }.into()),
                ),
                color,
            );
            if font == HEAVY {
                job.sections[0].format.coords.push(b"wght", 850.);
                job.sections[0].format.extra_letter_spacing = n * 0.018 * self.scale;
            }
            if font == LABEL {
                job.sections[0].format.extra_letter_spacing = n * 0.081 * self.scale;
            }
            self.painter.layout_job(job)
        };
        let mut gal = lay(pt);
        let space = width * self.scale;
        if gal.size().x > space {
            gal = lay(pt * (space / gal.size().x) * 0.98);
        }
        let pt = self.p(x, y) - vec2(gal.size().x * align.to_factor(), gal.size().y * 0.5);
        let result = gal.size().x / self.scale;
        self.painter.galley_with_override_text_color(
            pt + vec2(0., 1.1 * self.scale),
            gal.clone(),
            alpha(NIGHT, ((130 * u16::from(color.a())) / 255) as u8),
        );
        self.painter.galley(pt, gal, color);
        result
    }
    pub fn label(&self, x: f32, y: f32, w: f32, msg: &str, c: Ink) {
        self.text(x, y, w, &msg.to_uppercase(), LABEL, 13., c, LEFT);
    }
    pub fn right(&self, x: f32, y: f32, w: f32, msg: &str, c: Ink) {
        self.text(x, y, w, msg, LABEL, 15., c, RIGHT);
    }
    pub fn title(&self, x: f32, y: f32, w: f32, msg: &str, pt: f32) {
        self.text(x, y, w, msg, TITLE, pt, WHITE, LEFT);
    }
    pub fn body(&self, x: f32, y: f32, w: f32, msg: &str, pt: f32, c: Ink) {
        self.text(x, y, w, msg, BODY, pt, c, LEFT);
    }
    pub fn small(&self, x: f32, y: f32, w: f32, msg: &str, c: Ink) {
        self.text(x, y, w, msg, SANS, 13.5, c, LEFT);
    }
    pub fn prose(&self, r: Rect, msg: &str, size: f32, c: Ink) {
        self.paragraph(r, msg, size, c, false);
    }
    pub fn paragraph(&self, r: Rect, msg: &str, size: f32, c: Ink, center_y: bool) {
        let mut n = size;
        let mut gal;
        loop {
            gal = self.painter.layout(
                msg.into(),
                FontId::new(n * self.scale, FontFamily::Name(BODY.into())),
                c,
                r.width() * self.scale,
            );
            if gal.size().y <= r.height() * self.scale || n <= 11. {
                break;
            }
            n -= 0.5;
        }
        let offset = if center_y {
            (r.height() - gal.size().y / self.scale).max(0.) * 0.5
        } else {
            0.
        };
        let p = self.p(r.left(), r.top() + offset);
        self.painter.galley_with_override_text_color(
            p + vec2(0., 1.1 * self.scale),
            gal.clone(),
            alpha(NIGHT, 153),
        );
        self.painter.galley(p, gal, c);
    }
    pub fn bar(&self, r: Rect, f: f32, col: Ink) {
        let d = (r.height() * 0.3).min(r.width() * 0.25);
        self.grad(r, [alpha(NIGHT, 207); 4], d);
        if f > 0. {
            let s = Rect::from_min_size(
                r.min,
                vec2((r.width() * f.clamp(0., 1.)).max(d * 2.), r.height()),
            );
            let depth = 1. - 0.23 * f.clamp(0., 1.);
            let shade = |value: f32| {
                Ink::from_rgb(
                    (col.r() as f32 * value) as u8,
                    (col.g() as f32 * value) as u8,
                    (col.b() as f32 * value) as u8,
                )
            };
            self.grad(s, [col, shade(depth), shade(depth * 0.82), shade(0.93)], d);
        }
    }
}
