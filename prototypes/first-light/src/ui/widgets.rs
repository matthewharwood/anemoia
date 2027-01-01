use super::*;
use egui::{Rect, Stroke, StrokeKind, vec2};
pub fn count(n: u32) -> String {
    format!("{:02}:{:02}", n / 60, n % 60)
}
pub fn exchange(text: &str) -> (&str, &str) {
    text.split_once('\t').unwrap_or(("·", text))
}
pub fn seconds(n: u32) -> String {
    count(n.div_ceil(HZ))
}
pub fn avatar(p: Person) -> &'static str {
    match p {
        Person::Hero => "hero",
        Person::Nella => "nella",
        Person::Venn => "venn",
        Person::Sela => "sela",
        Person::Copper => "copper",
        Person::Kiva => "kiva",
    }
}
pub fn item_art(key: &str) -> &str {
    match key {
        "glass" => "lens",
        "brass" => "ward",
        _ => key,
    }
}
pub fn project_art(b: Project) -> &'static str {
    match b {
        Project::Home => "home",
        Project::Glassworks => "lens",
        Project::Stall
        | Project::Apiary
        | Project::Weavery
        | Project::Orchard
        | Project::Stable
        | Project::Herbary => "ward",
        Project::Keeper => "keeper",
        Project::Bedroom => "room",
    }
}
pub fn tick(yes: bool) -> &'static str {
    if yes { "ON" } else { "OFF" }
}
pub fn clears(n: u32) -> String {
    if n == 1 {
        "1 clear".into()
    } else {
        format!("{n} clears")
    }
}
pub fn fights_won(n: u32) -> String {
    let noun = if n == 1 { "fight" } else { "fights" };
    format!("{n} {noun} won")
}
pub fn digit(i: usize) -> &'static str {
    ["1", "2", "3", "4", "5", "6", "7", "8", "9", "0"]
        .get(i)
        .copied()
        .unwrap_or_default()
}
/// A normalized gauge or animation phase. Elapsed time may keep growing
/// while the UI holds on the fully revealed state.
pub fn ratio(x: u32, y: u32) -> f32 {
    x.min(y) as f32 / y.max(1) as f32
}
pub fn rect_row(i: usize) -> Rect {
    rect(48., 142. + i as f32 * 56., 461., 52.)
}

impl Pad<'_> {
    pub fn shade(&self, dark: u8) {
        let r = self.viewport;
        self.flat(r, alpha(NIGHT, dark));
        self.vertical(
            rect(r.left(), r.top(), r.width(), 195. - r.top()),
            alpha(NIGHT, 210),
            CLEAR,
        );
        self.vertical(
            rect(r.left(), 320., r.width(), r.bottom() - 320.),
            CLEAR,
            alpha(NIGHT, 235),
        );
        self.vertical(
            rect(r.left(), 444., r.width(), r.bottom() - 444.),
            CLEAR,
            alpha(NIGHT, 238),
        );
        let side = (155. - r.left()).max(165.);
        self.across(
            rect(r.left(), r.top(), side, r.height()),
            alpha(NIGHT, 118),
            CLEAR,
        );
        self.across(
            rect(r.right() - side, r.top(), side, r.height()),
            CLEAR,
            alpha(NIGHT, 118),
        );
    }
    pub fn cover(&self) {
        self.shade(204);
        self.across(
            rect(
                self.viewport.left(),
                self.viewport.top(),
                self.viewport.width(),
                self.viewport.height(),
            ),
            alpha(NIGHT, 135),
            alpha(NIGHT, 30),
        );
    }
    pub fn heading(&self, icon: &str, tag: &str, name: &str) {
        self.heading_before(icon, tag, name, self.right_edge());
    }
    /// A heading must leave the neighboring key or first tile fully visible.
    pub fn heading_before(&self, icon: &str, tag: &str, name: &str, edge: f32) {
        let x = self.left();
        let length = self.right_edge() - x;
        self.seal(icon, x + 30., 52., 59.);
        self.label(x + 73., 34., 464., tag, GOLD);
        if self.lib.studio_faces {
            let room = (edge - (x + 72.) - 12.).min(485.);
            self.text(x + 72., 62., room, name, SECTION, 33., WHITE, LEFT);
        } else {
            self.title(x + 72., 62., 485., name, 35.);
        }
        self.rule(x, 96., length);
        self.gem(self.right_edge(), 96., 2.8, GOLD);
    }
    pub fn close(&mut self) {
        self.link(
            self.right_edge() - 88.,
            47.,
            89.,
            "Esc",
            "Back",
            Action::Back,
        );
    }
    pub fn head(&self, icon: &str, eyebrow: &str, title: &str) {
        self.seal(icon, 76., 64., 64.);
        self.label(122., 42., 598., eyebrow, GOLD);
        self.title(121., 70., 646., title, 37.);
        self.rule(47., 116., 929.);
    }
    pub fn scene_title(&self, icon: &str, place: &str, title: &str) {
        self.seal(icon, 66., 53., 56.);
        self.label(106., 35., 382., place, GOLD);
        self.text(105., 57., 424., title, CAPS, 23., WHITE, LEFT);
        self.rule(106., 80., 244.);
    }
    pub fn tabs_hint(&self, x: f32, y: f32, label: &str) {
        if self.controller {
            super::pointer::badge(self, egui::pos2(x + 15., y), "LT", false);
            super::pointer::badge(self, egui::pos2(x + 48., y), "RT", false);
            self.text(x + 72., y, 105., label, SANS, 14., PALE, LEFT);
        }
    }
    pub(super) fn shortcut(&self, key: &str, action: Option<&Action>) -> &'static str {
        match (key, action) {
            ("E", Some(Action::Back)) => "",
            ("Esc", _) | (_, Some(Action::Back | Action::Go(Panel::Leave))) => "B",
            ("Tab", _) => "Y",
            ("E", _) if self.roam => "A",
            ("V", _) if self.trip => "Y",
            ("T", _) if self.roam => "X",
            ("G", Some(Action::Arrange(_))) => "X",
            ("Enter", _) if self.reply => "LB",
            ("A", _) if self.reply && !self.targets.iter().any(|(_, k, _)| k == "R") => "X",
            ("R", Some(Action::Do(Cmd::Recruit(_)))) if self.reply => "X",
            ("F1", _) if !self.trip => "≡",
            ("Space", _) if self.trip => "≡",
            ("J", _) => "View",
            ("Z", Some(Action::Flip(_))) if !self.trip => "LB",
            ("X", Some(Action::Flip(_))) if !self.trip => "RB",
            ("E", Some(Action::Do(Cmd::Continue))) | ("E", Some(Action::Do(Cmd::Assist))) => "RB",
            (_, Some(Action::Do(Cmd::Counter))) => "RT",
            (_, Some(Action::Do(Cmd::Flash))) => "LB",
            // The focused control receives the A cue at this socket.
            _ => "",
        }
    }
    pub fn keycap(&self, key: &str, x: f32, y: f32, active: bool) -> f32 {
        if self.controller {
            // Only name a shortcut that the controller dispatcher actually
            // accepts. Everything else can be pointed at and confirmed.
            let action = self
                .targets
                .last()
                .filter(|(_, k, _)| k == key)
                .map(|(_, _, a)| a);
            let center = egui::pos2(x + 12.5, y);
            if self
                .targets
                .last()
                .is_some_and(|(r, k, _)| k == key && r.contains(center))
            {
                self.pin(Some(center));
            }
            let direct = self.shortcut(key, action);
            if active
                && !self.roam
                && self
                    .targets
                    .last()
                    .is_some_and(|(r, k, _)| r.contains(center) && *k == key)
            {
                // The focus pass paints one centered A (or B). A
                // shortcut underneath would bleed through its edges.
                return 25.;
            }
            if direct.is_empty() {
                self.gem(x + 12.5, y, 4., alpha(PALE, 161));
                self.gem(x + 12.5, y, 2., NIGHT);
            } else {
                super::pointer::badge(self, egui::pos2(x + 12.5, y), direct, active);
            }
            return 25.;
        }
        // Enter confirms a different control. Keep the link and its original hit area.
        if self.reply && key == "Enter" && !active && !self.default_enter() {
            return 0.;
        }
        let w = if key.len() > 1 {
            12. + key.len() as f32 * 6.8
        } else {
            25.
        };
        let r = rect(x, y - 12., w, 24.);
        let color = if active { GOLD } else { WHITE };
        self.painter
            .rect_filled(self.area(r.translate(vec2(0., 2.))), 3., alpha(NIGHT, 191));
        self.painter.rect_filled(self.area(r), 3., alpha(NAVY, 233));
        self.painter.rect_stroke(
            self.area(r),
            3.,
            Stroke::new(0.8 * self.scale, alpha(color, 197)),
            StrokeKind::Inside,
        );
        self.line(x + 3., y + 9.5, x + w - 3., y + 9.5, alpha(color, 98), 0.7);
        // A condensed Q has a short vertical tail that can read as O in
        // a small window. Retain the narrower digit and the same key frame.
        let round_letter = matches!(key, "Q" | "O");
        self.text(
            r.center().x,
            y - if round_letter { 1. } else { 0.5 },
            w - 5.,
            &key.to_uppercase(),
            if round_letter {
                SANS
            } else {
                self.lib.face(KEYS, LABEL)
            },
            if round_letter { 18. } else { 14.4 },
            color,
            MID,
        );
        w
    }
    pub fn link(&mut self, x: f32, y: f32, w: f32, k: &str, label: &str, a: Action) {
        let area = rect(x, y - 17., w, 34.);
        let back = k == "Esc" && a == Action::Back;
        // The page bumper lives on the left. Its confirmation socket is
        // already reserved on the right, so both shortcuts remain visible.
        let paging = self.controller && matches!(a, Action::Flip(_)) && matches!(k, "Z" | "X");
        // The fitted talent names a creature detail. The leading verb
        // takes the place of the controller diamond and leaves A on the right.
        let view = self.controller && matches!(a, Action::InspectFit(..));
        let active = self.hit(area, k, a);
        let l = if view {
            self.text(
                x + 2.5,
                y,
                28.,
                "View",
                LABEL,
                13.4,
                if active { GOLD } else { PALE },
                LEFT,
            );
            33.
        } else if k.is_empty() {
            0.
        } else {
            self.keycap(k, x, y, active && !paging) + 8.
        };
        self.text(
            x + l,
            y,
            // Esc already reserves its B at the leading edge. Pinning
            // another socket at the right squeezes the same label twice.
            w - l - if back { 0. } else { self.reserve(area) },
            label,
            self.lib.face(COMMAND, SANS),
            14.,
            if active { GOLD } else { WHITE },
            LEFT,
        );
        if active {
            self.across(rect(x + l, y + 13., w - l, 1.), GOLD, CLEAR);
        }
    }
    pub fn back(&mut self) {
        self.link(874., 47., 118., "Esc", "Back", Action::Back);
    }
    pub fn hint(&self, y: f32, icon: &str, tag: &str, text: &str) {
        self.icon(icon, 56., y, 17.);
        self.label(74., y, 485., tag, GOLD);
        self.prose(rect(47., y + 20., 507., 69.), text, 18., WHITE);
    }
    #[allow(clippy::too_many_arguments)]
    pub fn cmd(
        &mut self,
        x: f32,
        y: f32,
        w: f32,
        key: &str,
        label: &str,
        primary: bool,
        a: Action,
    ) {
        self.marked_cmd(x, y, w, key, label, primary, a, None);
    }
    /// One trailing socket and one leading inline mark. Label width accounts
    /// for both before layout, even when the device changes on focus.
    #[allow(clippy::too_many_arguments)]
    pub fn marked_cmd(
        &mut self,
        x: f32,
        y: f32,
        w: f32,
        key: &str,
        label: &str,
        primary: bool,
        a: Action,
        mark: Option<&str>,
    ) {
        let r = rect(x, y, w, 37.);
        let over = self.hit(r.expand2(vec2(0., 3.)), key, a);
        self.slants.insert(self.targets.len() - 1, r);
        let index = self.targets.len() - 1;
        let focused = if self.controller {
            self.pointer
                .is_some_and(|p| self.targets[index].0.contains(p))
        } else {
            self.focus == Some(index)
        };
        if self.controller {
            self.pin(Some(egui::pos2(r.right() - 25., r.center().y)));
            if !self.roam {
                self.prompt(system::Prompt::Command {
                    primary,
                    label: label.to_owned(),
                    mark: mark.map(str::to_owned),
                });
            }
        }
        letterpress::command(
            self,
            index,
            label,
            primary,
            mark,
            focused,
            over && !focused && !self.controller,
        );
    }
    pub fn primary(&mut self, y: f32, k: &str, label: &str, a: Action) {
        self.cmd(632., y, 337., k, label, true, a);
    }
    pub fn alt(&mut self, y: f32, k: &str, label: &str, a: Action) {
        self.cmd(632., y, 337., k, label, false, a);
    }
    #[allow(clippy::too_many_arguments)]
    pub fn row(
        &mut self,
        r: Rect,
        icon: &str,
        title: &str,
        detail: &str,
        value: &str,
        i: usize,
        chosen: bool,
    ) {
        let hot = self.hit(r, digit(i), Action::Select(i));
        self.entry(r, icon, title, detail, value, chosen, hot);
    }
    pub fn row_back(&self, r: Rect, chosen: bool, hot: bool) {
        let (x, w, h) = (r.left(), r.width(), r.height());
        let c = if chosen {
            Ink::from_rgb(102, 69, 37)
        } else if hot {
            Ink::from_rgb(57, 66, 80)
        } else {
            Ink::from_rgb(32, 43, 59)
        };
        self.across(r, alpha(c, 193), alpha(c, 69));
        if chosen {
            self.flat(rect(x, r.top(), 2.5, h), GOLD);
            self.gem(x + 1., r.top() + 1., 2.6, GOLD);
            self.gem(x + 1., r.bottom() - 1., 2.6, GOLD);
            self.across(rect(x, r.top(), w, 0.75), alpha(GOLD, 200), CLEAR);
        }
        self.across(
            rect(x, r.bottom() - 0.9, w, 0.9),
            alpha(if chosen { GOLD } else { PALE }, 131),
            CLEAR,
        );
    }
    #[allow(clippy::too_many_arguments)]
    pub fn entry(
        &self,
        r: Rect,
        icon: &str,
        title: &str,
        detail: &str,
        value: &str,
        chosen: bool,
        hot: bool,
    ) {
        let (x, y, w, h) = (r.left(), r.center().y, r.width(), r.height());
        self.row_back(r, chosen, hot);
        // Every controller row reserves a real gutter for the focus badge.
        // Keep the icon and copy stationary when focus jumps between rows.
        let pad = self.controller && self.targets.last().is_some_and(|t| t.0 == r);
        let w = w - if pad { self.reserve(r) } else { 0. };
        let cx = x + 32.;
        let sz = (h - 7.).min(if pad { 41. } else { 50. });
        let left = if icon.is_empty() {
            x + 15.
        } else {
            if let Some(id) = icon.strip_prefix('@') {
                self.portrait(id, cx, y, sz);
            } else {
                self.seal(icon, cx, y, sz);
            }
            cx + if pad { 26. } else { 31. }
        };
        let right = if value.is_empty() {
            12.
        } else {
            (value.chars().count() as f32 * 7.3 + 23.).clamp(65., 153.)
        };
        let text_color = if chosen || hot { GOLD } else { WHITE };
        self.body(
            left,
            y - if detail.is_empty() { 0. } else { 10. },
            x + w - left - right,
            title,
            19.,
            text_color,
        );
        if !detail.is_empty() {
            self.small(left, y + 10.5, x + w - left - right, detail, PALE);
        }
        self.right(
            x + w - 12.,
            y,
            right - 16.,
            value,
            if chosen { GOLD } else { MINT },
        );
    }
    pub fn page_keys(&mut self, at: usize, total: usize, x: f32, y: f32) {
        if total <= 1 {
            return;
        }
        if at > 0 {
            self.link(x, y, 107., "Z", "Previous", Action::Flip(-1));
        }
        self.text(
            x + 137.,
            y,
            67.,
            &format!("{} / {total}", at + 1),
            LABEL,
            15.,
            GOLD,
            MID,
        );
        if at + 1 < total {
            self.link(x + 183., y, 99., "X", "Next", Action::Flip(1));
        }
    }
    pub fn frame(&self, id: &str, r: Rect) {
        self.art(id, r);
        self.edge(r, alpha(GOLD, 170), 0.8);
        for x in [r.left() + 3., r.right() - 3.] {
            for y in [r.top() + 3., r.bottom() - 3.] {
                self.gem(x, y, 3., GOLD);
            }
        }
    }
    pub fn aside(&self, art: &str, tag: &str, title: &str, text: &str) {
        let r = rect(546., 137., 426., 235.);
        self.frame(art, r);
        self.vertical(rect(547., 236., 424., 135.), CLEAR, alpha(NIGHT, 242));
        self.label(564., 310., 378., tag, GOLD);
        self.title(563., 341., 390., title, 30.);
        self.prose(rect(551., 387., 421., 98.), text, 18., WHITE);
    }

    #[allow(clippy::too_many_arguments)]
    pub fn card(
        &mut self,
        r: Rect,
        i: usize,
        tag: &str,
        art: &str,
        icon: &str,
        name: &str,
        desc: &str,
        note: &str,
        selected: bool,
        act: Action,
    ) {
        let x = r.left();
        let y = r.top();
        let w = r.width();
        let h = r.height();
        let cut = r.bottom() - 99.;
        let reading = act == Action::Read;
        let hot = !reading && self.hit(r, digit(i), act);
        // Red belongs to the card that the primary action will use.
        let lit = selected || hot;
        self.vertical(r, NAVY, NIGHT);
        self.art(art, rect(x, y, w, h - 98.));
        self.vertical(rect(x, cut - 96., w, 98.), CLEAR, NAVY);
        self.grad(
            rect(x - 7., y + 5., w * 0.62, 29.),
            [if selected {
                Ink::from_rgb(177, 31, 47)
            } else if hot {
                Ink::from_rgb(31, 78, 90)
            } else {
                NIGHT
            }; 4],
            9.,
        );
        self.label(x + 10., y + 19., w * 0.62 - 35., tag, WHITE);
        if !reading {
            self.keycap(digit(i), r.right() - 40., y + 27., lit);
        }
        self.seal(icon, x + 39., cut - 13., 51.);
        self.title(x + 69., cut - 15., w - 81., name, 24.);
        self.prose(rect(x + 18., cut + 15., w - 36., 43.), desc, 15.5, PALE);
        self.label(
            x + 18.,
            r.bottom() - 23.,
            w - 36.,
            note,
            if selected { GOLD } else { MINT },
        );
        self.edge(
            r,
            alpha(
                if hot && !selected { MINT } else { GOLD },
                if lit { 239 } else { 102 },
            ),
            if lit { 1.35 } else { 0.8 },
        );
        if selected {
            self.across(rect(x, y, w, 5.), RED, Ink::from_rgb(241, 84, 69));
            for a in [r.left() + 3., r.right() - 3.] {
                self.gem(a, r.bottom() - 3., 3., GOLD);
            }
        }
    }
    pub fn supplies(&self, g: &Game, x: f32, y: f32) {
        self.icon("drop", x, y, 17.);
        self.small(x + 14., y, 88., &format!("{} wax", g.amount("wax")), WHITE);
    }
}
