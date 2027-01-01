//! First Light's native controls. Every variant shares the same target, focus
//! and pointer pass. Measurements are in Pad's 1024 × 640 reference space.
use super::*;
use egui::{Rect, pos2, vec2};
use first_light::content::LootKind;

pub const GUTTER: f32 = 6.;
pub const GLYPH_SPACE: f32 = 34.;
pub const INSET: f32 = 18.;
pub const LABELS: [&str; 8] = [
    "Health", "Mana", "Attack", "Magic", "Defense", "Guard", "Speed", "Hits / s",
];
pub const SHORT: [&str; 8] = ["HP", "MP", "ATK", "MAG", "DEF", "Guard", "SPD", "Hit/s"];
pub const TONES: [Ink; 8] = [ROSE, MINT, ROSE, MINT, GOLD, GOLD, PALE, PALE];

/// Equal tracks share the same two outer edges, even when a panel resizes.
pub fn cell(strip: Rect, n: usize, i: usize) -> Rect {
    let step = (strip.width() + GUTTER) / n as f32;
    rect(
        strip.left() + step * i as f32,
        strip.top(),
        step - GUTTER,
        strip.height(),
    )
}
pub fn socket(r: Rect) -> egui::Pos2 {
    pos2(r.right() - INSET.min(r.width() * 0.5), r.center().y)
}

/// The final pointer pass knows where a directional step actually landed.
/// These controls use a focus mark instead of parking a glove on their copy.
pub(super) enum Prompt {
    Caption,
    Preview,
    Contact {
        portrait: &'static str,
        name: &'static str,
        verb: &'static str,
        ready: bool,
    },
    Tab {
        icon: &'static str,
        tone: Ink,
    },
    Command {
        primary: bool,
        label: String,
        mark: Option<String>,
    },
}

pub struct Tab<'a> {
    pub icon: &'a str,
    pub label: &'a str,
    pub help: &'a str,
    pub selected: bool,
    pub tone: Ink,
}

impl Pad<'_> {
    pub fn prompt(&mut self, prompt: Prompt) {
        if self.controller && !self.roam {
            self.prompts.insert(self.targets.len() - 1, prompt);
        }
    }

    /// Reserve the glyph even while idle. A focus change never reflows a label.
    pub fn reserve(&self, r: Rect) -> f32 {
        if self.controller {
            self.pin(Some(socket(r)));
            GLYPH_SPACE
        } else {
            0.
        }
    }

    /// Preview and commit are separate targets. Keep the action word
    /// in the badge gutter so stepping down the list never moves the type.
    pub fn preview_cue(&mut self, row: Rect) {
        if self.controller && !self.roam {
            self.prompt(Prompt::Preview);
            self.pin(Some(socket(row) - vec2(0., 9.)));
        }
    }

    /// Both sizes of fork use the same three directions and fresh inputs.
    /// A cliff occupies its normal position but has no focus or shortcut.
    pub fn turn_hit(&mut self, r: Rect, i: usize, open: bool) -> bool {
        if !open {
            return false;
        }
        let action = Action::Do(Cmd::Steer(Turn::ALL[i]));
        let hot = self.hit(r, digit(i), action.clone());
        if self.down(["ArrowLeft", "ArrowUp", "ArrowRight"][i]) {
            self.next = Some(action);
            self.fired = Some(r);
        }
        hot
    }

    pub fn turn_key(&self, x: f32, y: f32, i: usize, open: bool, hot: bool) {
        if !open {
            self.icon("locked", x, y, 19.);
            return;
        }
        if self.controller {
            for (j, (a, b)) in [(-1., 0.), (0., -1.), (1., 0.), (0., 1.), (0., 0.)]
                .into_iter()
                .enumerate()
            {
                self.flat(
                    rect(x + a * 10. - 4.5, y + b * 10. - 4.5, 9., 9.),
                    if j == i { GOLD } else { alpha(WHITE, 90) },
                );
            }
        } else {
            self.keycap(digit(i), x - 12.5, y, hot);
        }
    }

    pub fn harvest_icons(&self, way: Turn, x: f32, y: f32) {
        if way != Turn::Right {
            self.mark("ore", x, y, 17., Ink::from_rgb(171, 214, 245));
        }
        if way != Turn::Left {
            let dx = if way == Turn::Straight { 16. } else { 0. };
            self.mark("mint", x + dx, y, 17., MINT);
        }
    }

    pub fn tab(&mut self, r: Rect, key: &str, a: Action, t: Tab<'_>) -> bool {
        let over = self.tab_hit(r, key, a);
        // The focus outline and reserved cue identify this tab. Do not
        // cover its name with the body of a snapped controller hand.
        self.prompt(Prompt::Caption);
        self.tab_face(r, &t, over, false);
        self.tip(t.label, t.help);
        over
    }

    fn tab_face(&self, r: Rect, t: &Tab<'_>, over: bool, gear: bool) {
        let y = r.center().y;
        let fg = if t.selected || over { WHITE } else { PALE };
        self.vertical(
            r,
            if t.selected {
                RED
            } else if over {
                alpha(t.tone, 80)
            } else {
                alpha(NAVY, 237)
            },
            if t.selected {
                Ink::from_rgb(137, 27, 46)
            } else {
                alpha(NIGHT, 210)
            },
        );
        if gear && self.controller {
            self.tab_name(r.shrink2(vec2(4., 0.)), t.label, fg);
        } else {
            let right = self.reserve(r);
            let dense = r.width() - right < 95.;
            let x = r.left() + if dense { 11. } else { 17. };
            self.mark(
                t.icon,
                x,
                y,
                if dense { 15. } else { 19. },
                if t.selected { WHITE } else { t.tone },
            );
            let start = x + if dense { 10. } else { 15. };
            let width = r.right() - right - start - 3.;
            if gear {
                self.tab_name(rect(start, r.top(), width, r.height()), t.label, fg);
            } else {
                self.text(start, y, width, t.label, LABEL, 15.7, fg, LEFT);
            }
        }
        if t.selected {
            self.flat(rect(r.left(), r.bottom() - 2., r.width(), 2.), GOLD);
            self.gem(r.center().x, r.bottom() - 1., 3., GOLD);
        }
    }

    /// Use the normal cap height first. Give back the label style's extra
    /// tracking when 'Equipment' needs the last few pixels of a sixth tab.
    fn tab_name(&self, lane: Rect, label: &str, ink: Ink) {
        let area = self.area(lane);
        let size = 15.7 * self.scale;
        let set = |n, spacing| {
            let mut job = egui::text::LayoutJob::simple_singleline(
                label.to_string(),
                egui::FontId::new(n, egui::FontFamily::Name(LABEL.into())),
                ink,
            );
            job.sections[0].format.extra_letter_spacing = n * spacing;
            self.painter.layout_job(job)
        };
        let mut galley = set(size, 0.081);
        if galley.size().x > area.width() {
            let lost = (galley.size().x - area.width()) / size;
            let gaps = label.chars().count().saturating_sub(1).max(1) as f32;
            galley = set(size, (0.078 - lost / gaps).max(0.));
        }
        if galley.size().x > area.width() {
            galley = set(size * area.width() / galley.size().x * 0.98, 0.);
        }
        self.painter
            .galley(area.center() - galley.size() * 0.5, galley, ink);
    }

    /// Choosing a row changes the preview, never the game. Reserve room
    /// for the section controls separately from the preview instruction.
    pub fn preview_heading(
        &self,
        left: f32,
        y: f32,
        width: f32,
        subject: &str,
        triggers: Option<&str>,
    ) {
        let gap = match triggers {
            Some("") => 82.,
            Some(_) => 154.,
            None => 0.,
        };
        let room = if self.controller { width - gap } else { width };
        self.label(left, y, room, &format!("Preview {subject}"), GOLD);
        if let Some(label) = triggers {
            self.tabs_hint(left + width - gap, y, label);
        }
    }

    pub fn category(
        &mut self,
        r: Rect,
        kind: Option<LootKind>,
        current: Option<LootKind>,
        gear: bool,
    ) {
        use LootKind::*;
        let (icon, label, help) = match kind {
            None if !gear => (
                "bag",
                "All items",
                "Everything in storage. Equipped gear stays with its owner.",
            ),
            Some(Junk) => (
                "scraps",
                "Junk",
                "Toss spare finds in the wishing pond for brass.",
            ),
            Some(Ore) => ("ore", "Ores", "Ore from the trail supplies the workbench."),
            Some(Building) => (
                "gate",
                "Building",
                "Wood and stone pay for construction in the ward.",
            ),
            Some(Gift) => (
                "heart",
                "Gifts",
                "Keepsakes can help you get closer to someone.",
            ),
            Some(Material) => ("feather", "Material", "Supplies for making or using items."),
            Some(Money) => ("coin", "Currency", "Brass is shared across the party."),
            _ => (
                "helm",
                "Equipment",
                "Inspect a piece of gear to see who can use it.",
            ),
        };
        let tab = Tab {
            icon,
            label,
            help,
            selected: kind == current,
            tone: kind.map_or(GOLD, bag::tint),
        };
        let over = self.tab_hit(r, "", Action::Filter(kind));
        if gear && self.controller {
            self.pin(None);
            self.prompt(Prompt::Tab {
                icon,
                tone: tab.tone,
            });
        }
        self.tab_face(r, &tab, over, gear);
        self.tip(label, help);
    }

    /// Supplemental help only. Draw after scene content, adjacent to its
    /// target. Uses the final focus selection, including gamepad navigation.
    pub fn tip(&mut self, title: &str, body: &str) {
        if let Some(i) = self.targets.len().checked_sub(1)
            && !body.is_empty()
        {
            self.tips.insert(i, (title.to_owned(), body.to_owned()));
        }
    }

    pub fn help_at(&self, i: usize, now: f32) {
        let Some((title, text)) = self.tips.get(&i) else {
            return;
        };
        let r = self.targets[i].0;
        let id = egui::Id::new(("first-light-help", title, text, i));
        let since = self.ctx.data_mut(|mem| {
            let slot = egui::Id::new("first-light-hover");
            let start = mem
                .get_temp::<(egui::Id, f32, f32)>(slot)
                .filter(|(prev, _, last)| *prev == id && now - *last < 0.24)
                .map_or(now, |(_, since, _)| since);
            mem.insert_temp(slot, (id, start, now));
            start
        });
        if now - since < 0.48 {
            return;
        }
        // Some screens can reserve a free strip for focus help. Never
        // conceal their numeric comparison or another interactive row.
        if let Some(band) = self.help_band.filter(|b| {
            self.viewport.contains_rect(*b)
                && !self
                    .targets
                    .iter()
                    .any(|(target, _, _)| target.intersects(*b))
        }) {
            self.vertical(band, NAVY, NIGHT);
            self.edge(band, alpha(GOLD, 139), 1.);
            self.label(band.left() + 11., band.center().y, 96., title, GOLD);
            self.line(
                band.left() + 107.,
                band.top() + 8.,
                band.left() + 107.,
                band.bottom() - 8.,
                alpha(GOLD, 105),
                1.,
            );
            self.paragraph(
                rect(
                    band.left() + 119.,
                    band.top() + 4.,
                    band.width() - 130.,
                    band.height() - 7.,
                ),
                text,
                15.6,
                WHITE,
                true,
            );
            return;
        }
        // A report tab has a second line of binding text below its button.
        // Keep the help card below that line without enlarging the hit area.
        let anchor = if matches!(self.targets[i].2, Action::Haul(_)) {
            r.expand2(vec2(0., 16.))
        } else {
            r
        };
        let bounds = tip_box(self.viewport, anchor);
        let x = bounds.left() + 15.;
        let y = bounds.top();
        self.flat(bounds.translate(vec2(1., 4.)), alpha(NIGHT, 151));
        self.vertical(bounds, NAVY, NIGHT);
        self.edge(bounds, alpha(GOLD, 157), 1.);
        self.label(x, y + 17., bounds.width() - 30., title, GOLD);
        self.prose(
            rect(x, y + 30., bounds.width() - 30., 46.),
            text,
            16.4,
            WHITE,
        );
    }

    pub fn stats(&self, c: &Data, bounds: Rect, cols: usize, values: &[String; 8]) {
        let row = bounds.height() / (8 / cols) as f32;
        for i in 0..8 {
            let r = cell(
                rect(
                    bounds.left(),
                    bounds.top() + row * (i / cols) as f32,
                    bounds.width(),
                    row - 1.,
                ),
                cols,
                i % cols,
            );
            let y = r.center().y;
            self.flat(
                r,
                alpha(
                    NAVY,
                    if (i / cols).is_multiple_of(2) {
                        180
                    } else {
                        105
                    },
                ),
            );
            self.mark(&c.rules.stat_icons[i], r.left() + 10., y, 15.5, TONES[i]);
            let full = r.width() >= 117.;
            let stop = if full {
                r.right() - 43.
            } else {
                r.left() + if i == 5 { 51. } else { 47. }
            };
            self.text(
                r.left() + 21.,
                y,
                stop - r.left() - 22.,
                if full { LABELS[i] } else { SHORT[i] },
                if full { SANS } else { LABEL },
                if full { 14. } else { 13. },
                PALE,
                LEFT,
            );
            self.text(
                r.right() - 5.,
                y,
                r.right() - stop - 5.,
                &values[i],
                SANS,
                15.,
                WHITE,
                RIGHT,
            );
        }
    }
}

fn tip_box(bounds: Rect, r: Rect) -> Rect {
    let w = 294.;
    let h = 82.;
    let top = if r.bottom() + h + 20. < bounds.bottom() {
        r.bottom() + 10.
    } else {
        r.top() - h - 10.
    };
    rect(
        (r.center().x - w * 0.5).clamp(bounds.left() + 9., bounds.right() - 9. - w),
        top,
        w,
        h,
    )
}

#[test]
fn active_controls_have_a_separate_right_socket_and_inset_help() {
    let screen = rect(0., 0., 1024., 640.);
    for n in [3, 5, 8] {
        for top in [12., 562.] {
            let strip = rect(32., top, 960., 48.);
            for i in 0..n {
                let r = cell(strip, n, i);
                let at = socket(r);
                assert_eq!(at.y, r.center().y);
                assert!(at.x - 12. > r.right() - GLYPH_SPACE);
                assert!(r.shrink(11.).contains(at));
                assert!(screen.contains_rect(tip_box(screen, r)));
                assert!(!r.intersects(tip_box(screen, r)));
            }
        }
    }
}
