//! Windows shell. This is the only writer of prototype profiles. Input is
//! translated to domain commands once, even when egui performs multiple passes.
use crate::presentation::land::{self, plots};
pub mod payment;
use bevy::{input::mouse::AccumulatedMouseMotion, prelude::*};
use first_light::{
    content::{Item, LootKind},
    domain, *,
};
use std::{
    path::PathBuf,
    time::{SystemTime, UNIX_EPOCH},
};

/// Shared camera and text clock. The frame first appears after the walk
/// camera has settled, and is entirely gone before the narrator enters.
pub const LAND_AT: f32 = 4.55;
pub const NARRATE_AT: f32 = 8.0;
pub fn clock() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}
#[derive(Clone, PartialEq, Debug, Default)]
pub enum Panel {
    #[default]
    World,
    Title,
    Board,
    Pond,
    Projects,
    Companions,
    Profile(Person),
    Compare(Person, Person),
    Talk(Person),
    Answer(Person, String),
    Visit(Person, Bond),
    Crew,
    Gear(Person),
    Tower,
    Case,
    Keeper,
    Book,
    Craft,
    Stores,
    Family,
    Arrival(u64),
    Classes,
    Chart,
    Plots,
    Survey(Route, Option<u64>),
    Journal,
    WindowRoads,
    Chronicles,
    Trace(u64, bool),
    Results(u64, bool),
    Archive(u64),
    Bestiary,
    Growth(u64),
    ConfirmInvite(Person),
    ConfirmBreed(u64, u64),
    ConfirmBuild(Project),
    Leave,
    Help,
}
impl Panel {
    pub fn confirmation(&self) -> bool {
        matches!(
            self,
            Self::ConfirmBreed(..) | Self::ConfirmBuild(_) | Self::ConfirmInvite(_) | Self::Leave
        )
    }
    pub fn remembers_focus(&self) -> bool {
        // Show full line can disappear while a reply or purchase still has focus.
        self.confirmation() || self.guide() || self.conversation().is_some()
    }
    pub fn guide(&self) -> bool {
        matches!(
            self,
            Self::Journal | Self::Chart | Self::Bestiary | Self::Chronicles
        )
    }
    pub fn conversation(&self) -> Option<Person> {
        match self {
            Self::Talk(p) | Self::Answer(p, _) | Self::Visit(p, _) => Some(*p),
            _ => None,
        }
    }
    pub fn modal(&self) -> bool {
        self.confirmation()
            || matches!(
                self,
                Self::Title | Self::Help | Self::Visit(..) | Self::Answer(..)
            )
    }
}
#[derive(Clone, Copy, Debug)]
pub struct FormationShift {
    pub old: [Option<Person>; 6],
    pub began: f32,
}

impl FormationShift {
    pub const SECONDS: f32 = 0.46;
    /// Compute an offset in grid space, independent of the viewport.
    /// Reversing the edge also reverses its normal so swaps pass on
    /// opposite sides. An unrelated card gets exactly zero offset.
    pub fn offset(self, p: Person, to: usize, now: f32) -> Vec2 {
        let Some(from) = self.old.iter().position(|v| *v == Some(p)) else {
            return Vec2::ZERO;
        };
        if from == to {
            return Vec2::ZERO;
        }
        let t = ((now - self.began) / Self::SECONDS).clamp(0., 1.);
        let space = |n: usize| Vec2::new((n % 3) as f32, (n / 3) as f32);
        let delta = space(from) - space(to);
        let bend = if t > 0. && t < 1. {
            (t * std::f32::consts::PI).sin() * 0.25
        } else {
            0.
        };
        delta * (1. - t * t * (3. - 2. * t)) + delta.perp().normalize() * bend
    }
}

/// A conversation is a sequence of speakers, independent of the
/// irreversible trust, gift, outing and recruitment transactions.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Line {
    Welcome,
    AskName,
    Introduced,
    Hurt,
    Hear,
    Promise,
    Ask,
    #[default]
    Choices,
    Outing(u8),
}

impl Line {
    pub fn hero(self) -> bool {
        matches!(
            self,
            Self::AskName | Self::Hear | Self::Ask | Self::Outing(1)
        )
    }
}

#[derive(Clone, Copy, PartialEq)]
pub enum FamilyRow<'a> {
    Parent(Person),
    Child(&'a Child),
}

impl FamilyRow<'_> {
    fn bookmark(self) -> BookmarkedItem {
        match self {
            Self::Parent(p) => BookmarkedItem::Parent(p),
            Self::Child(child) => BookmarkedItem::Child(child.id),
        }
    }
}

pub struct BagRows<'a> {
    pub items: Vec<(&'a String, &'a Item)>,
    pub categories: Vec<Option<LootKind>>,
    pub filter: Option<LootKind>,
}

/// These lists can change while a detail or confirmation is open.
#[derive(PartialEq)]
enum BookmarkedItem {
    Traveller(Person),
    Loose(String),
    Gear(Person, String),
    Parent(Person),
    Child(u64),
    Recipe(String),
    Specimen(u64),
    Discovery(u64),
}

/// Information panels can be opened from a conversation, recipe or battle.
/// Preserve the calling page and selection when switching among guide tabs.
struct Bookmark {
    pane: Panel,
    line: Line,
    topic: usize,
    basket: Option<Stacks>,
    socket: Option<Slot>,
    ring_hand: Option<Slot>,
    page: usize,
    row: usize,
    lost: bool,
    filter: Option<first_light::content::LootKind>,
    item: Option<BookmarkedItem>,
    marks: Vec<u64>,
    target: Person,
    focus: Option<Action>,
    focus_key: Option<String>,
    point_world: bool,
    keyboard: Option<usize>,
    moving: Option<Person>,
}
#[derive(Debug, Clone, PartialEq)]
pub enum WishSize {
    One,
    Fewer,
    More,
    All,
    Stack(String),
}
#[derive(Debug, Clone, PartialEq)]
pub enum Action {
    NewGame,
    ContinueVisit,
    SkipIntro,
    Go(Panel),
    OpenAt(Panel, usize),
    InspectFit(Person, u64),
    Back,
    Do(domain::Command),
    Then(domain::Command, Panel),
    Reply(Person, usize),
    Read,
    AdvanceLine,
    Ask,
    Inspect(usize),
    BuildTab(bool),
    TogglePortrait,
    Give(Person),
    Select(usize),
    Ally(Person),
    CompareSide(bool, Person),
    Arrange(Person),
    GearSlot(Person, Slot),
    RingHand(Slot),
    SortBag,
    Wearer(Person),
    Explain,
    Offset(usize),
    Highlight(usize),
    Haul(bool),
    Filter(Option<first_light::content::LootKind>),
    Flip(i32),
    Target(Person),
    Approach(Person),
    WalkStair,
    WalkPond,
    Inventory,
    WalkSite,
    WalkPlot(usize),
    Tip(Person),
    WalkExit(String),
    Mark(u64),
    Faster,
    Reload,
    ToggleRepeat,
    ToggleWater,
    SetThrow(ThrowArc),
    PlanWish(WishSize),
    Quit,
}
#[derive(Clone)]
pub struct Passage {
    pub time: f32,
    instruction: Option<domain::Command>,
    resume_tick: bool,
    after: Option<Panel>,
}
impl Passage {
    pub fn preview(time: f32) -> Self {
        Self {
            time,
            instruction: None,
            resume_tick: false,
            after: None,
        }
    }
    pub fn coverage(&self) -> f32 {
        let t = ((0.54 - (self.time - 0.54).abs()) / 0.43).clamp(0., 1.);
        t * t * (3. - 2. * t)
    }
}
#[derive(Clone)]
pub struct Walker {
    geometry: anemoia::world::Card,
    pub eye: Vec3,
    pub yaw: f32,
    pub pitch: f32,
    pub stride: f32,
    pub path: std::collections::VecDeque<Vec3>,
    pub target: Option<Person>,
    pub stair: bool,
    pub shore: bool,
    pub site: bool,
    pub plot: Option<usize>,
    pub door: Option<String>,
}
impl Walker {
    #[cfg(test)]
    pub(crate) fn at_safe_spawn(&self) -> bool {
        self.geometry.valid_spawn(self.eye.to_array())
    }
    pub fn orient(&self) -> Quat {
        Quat::from_rotation_y(-self.yaw) * Quat::from_rotation_x(self.pitch)
    }
    pub fn new(c: &Data, g: &Game) -> Self {
        let (card, entry) = c
            .world
            .resolve(g.progress.location.as_ref().unwrap())
            .unwrap();
        Self {
            geometry: Self::geometry(c, g),
            eye: Vec3::from_array(entry.at),
            yaw: if g.foundation_ready(c) && card.id == c.home() {
                -0.30
            } else {
                entry.yaw.to_radians()
            },
            pitch: if g.foundation_ready(c) && card.id == c.home() {
                -0.39
            } else {
                entry.pitch_radians(&card.scene)
            },
            stride: 0.,
            path: Default::default(),
            target: None,
            stair: false,
            shore: false,
            site: false,
            plot: None,
            door: None,
        }
    }
    /// Derive a collision card only at arrival or construction. The authored
    /// graph remains immutable, and both controls use Card::slide on this card.
    fn geometry(c: &Data, g: &Game) -> anemoia::world::Card {
        use anemoia::world::Rect;
        let mut card = c.world.get(g.here()).unwrap().clone();
        let mut wall = |x: f32, z: f32, rx: f32, rz: f32| {
            card.blockers.push(Rect {
                min: [x - rx, z - rz],
                max: [x + rx, z + rz],
            });
        };
        if card.id == c.home() {
            if g.built(Project::Home) {
                for (_, pos, h) in plots::trees() {
                    wall(pos.x, pos.z, 0.065 * h, 0.065 * h);
                }
                for (i, slot) in plots::LOTS.iter().enumerate() {
                    if i == plots::CENTER {
                        continue;
                    }
                    let p = plots::site(i);
                    let c = plots::center(i);
                    for s in [-1., 1.] {
                        wall(c.x + 1.94 * s, c.z + 3.21, 0.16, 0.16);
                    }
                    if slot.project.is_some_and(|k| g.built(k)) {
                        wall(p.x, p.z, 2.15, 1.81);
                        wall(p.x + 2.3, p.z + 2.05, 0.16, 0.16);
                    } else {
                        wall(p.x, p.z - 0.06, 2.29, 1.78);
                    }
                }
            } else {
                card.bounds = Rect::default();
            }
            wall(land::SIGN.x, land::SIGN.z + 0.1, 1.38, 0.23);
            if g.built(Project::Home) {
                let (x, z, s) = (land::HOUSE.x, land::HOUSE.z, land::HOUSE_SCALE);
                for side in [-1., 1.] {
                    wall(x + side * 2. * s, z, 0.083 * s, 1.5 * s);
                    wall(x + side * 1.465 * s, z + 1.45 * s, 0.61 * s, 0.19 * s);
                }
                wall(x, z - 1.42 * s, 2. * s, 0.08 * s);
                wall(x - 0.88 * s, z + 2.24 * s, 0.06 * s, 0.74 * s);
                wall(x, z - 1.19 * s, 1.89 * s, 0.27 * s);
            }
            wall(0., -13.5, 1.76, 2.15);
        } else if card.address.is_city() && card.address.x() == 128 {
            if card.address.z() == 127 {
                wall(0., -2.1, 3.34, 2.27);
                wall(-1., 0., 3., 0.6);
            } else {
                for x in [-2., 1., 4.] {
                    wall(x, -2., 1., 1.);
                }
            }
        }
        for (x, z, _) in land::TREES {
            wall(x, z, 0.46, 0.46);
        }
        card
    }
    pub fn stop(&mut self) {
        self.cancel();
    }
    fn cancel(&mut self) {
        self.path.clear();
        self.stair = false;
        self.shore = false;
        self.site = false;
        self.plot = None;
        self.target = None;
        self.door = None;
    }
    pub fn face(&mut self, p: Vec3) {
        let d = p - self.eye;
        self.yaw = d.x.atan2(-d.z);
        self.pitch = d.y.atan2(d.xz().length()).clamp(-1.05, 1.05);
    }
    /// Half-metre A* with an octile lower bound and stable ties. Both possible axis orders must be
    /// clear on diagonal links, allowing any subdivision of a leg into frames.
    fn route(&mut self, target: Vec3) -> bool {
        self.route_near(target, 1.65)
    }
    fn route_near(&mut self, target: Vec3, radius: f32) -> bool {
        let card = &self.geometry;
        use std::{
            cmp::Reverse,
            collections::{BTreeMap, BinaryHeap},
        };
        let key = |p: Vec3| ((p.x * 2.).round() as i32, (p.z * 2.).round() as i32);
        let point = |(x, z): (i32, i32)| Vec3::new(x as f32 * 0.5, 1.6, z as f32 * 0.5);
        let start = key(self.eye);
        let end = key(target);
        let heuristic = |(x, z): (i32, i32)| {
            let (x, z) = ((end.0 - x).abs(), (end.1 - z).abs());
            10 * x.max(z) + 4 * x.min(z)
        };
        let mut q = BinaryHeap::from([Reverse((heuristic(start), 0, start))]);
        let mut prev = BTreeMap::from([(start, (0, start))]);
        let gate = card
            .exits
            .iter()
            .find(|e| e.key == "grove" && target != land::GATE);
        while let Some(Reverse((_, dist, v))) = q.pop() {
            if prev[&v].0 != dist {
                continue;
            }
            let p = if v == start { self.eye } else { point(v) };
            if p.xz().distance(target.xz()) < radius {
                let mut n = v;
                while n != start {
                    self.path.push_front(point(n));
                    n = prev[&n].1;
                }
                return true;
            }
            for (dx, dz) in [
                (0, -1),
                (1, 0),
                (-1, 0),
                (0, 1),
                (1, -1),
                (-1, -1),
                (1, 1),
                (-1, 1),
            ] {
                let next = (v.0 + dx, v.1 + dz);
                let to = point(next);
                let cost = dist + if dx != 0 && dz != 0 { 14 } else { 10 };
                if prev.get(&next).is_some_and(|&(old, _)| old <= cost)
                    || !card.valid_spawn(to.to_array())
                    || gate.is_some_and(|e| e.crossed(p.xz().to_array(), to.xz().to_array()))
                {
                    continue;
                }
                if card.slide(p.xz().to_array(), to.xz().to_array()) != to.xz().to_array()
                    || card.slide(to.xz().to_array(), p.xz().to_array()) != p.xz().to_array()
                {
                    continue;
                }
                prev.insert(next, (cost, v));
                q.push(Reverse((cost + heuristic(next), cost, next)));
            }
        }
        false
    }
}

const SAVE_INVALID: &str =
    "Could not save. This journey failed a safety check. Keep the game open.";
const SAVE_RETRY: &str = "Could not save. Check disk space and write access. We’ll retry.";
pub(super) const CLOSE_RETRY: &str =
    "Could not save. Check disk space and write access, then try closing again.";

#[derive(Resource)]
pub struct Play {
    pub shift: Option<FormationShift>,
    pub data: Data,
    pub game: Game,
    pub content: PathBuf,
    pub file: Option<PathBuf>,
    pub shelf: Option<crate::visits::Shelf>,
    pub panel: Panel,
    pub line: Line,
    pub topic: usize,
    pub socket: Option<Slot>,
    pub ring_hand: Option<Slot>,
    pub bag_sorted: bool,
    pub show_portrait: bool,
    pub visit_at: f32,
    pub payments: Vec<payment::Payment>,
    pub walker: Walker,
    pub selected: usize,
    pub page: usize,
    pub target: Person,
    pub marks: Vec<u64>,
    pub pending: Option<Action>,
    pub warning: String,
    pub toast: String,
    pub toast_for: f32,
    pub repeat: bool,
    pub rate: u32,
    pub dirty: bool,
    pub since_save: f32,
    pub fractional: f64,
    /// Exclusive end tick and visible length. Never part of a save.
    lantern_focus: Option<(u32, u32)>,
    pub real_time: f32,
    /// Only the offscreen proof selector sets this, never a save file.
    pub proof_clock: Option<(u8, u8)>,
    pub intro: f32,
    pub panel_age: f32,
    pub warmth: f32,
    pub gained: u32,
    pub trust_recipient: Option<Person>,
    pub moving: Option<Person>,
    pub lost: bool,
    pub filter: Option<first_light::content::LootKind>,
    pub joined_at: Option<(Person, f32)>,
    pub cast_age: Option<f32>,
    /// Heading at pickup. The receipt and bag settle independently of the look back.
    pub shore_return: Option<(Quat, f32)>,
    pub arc: ThrowArc,
    pub basket: Option<Stacks>,
    pub water_sound: bool,
    pub selected_for: f32,
    pub rehearsal_start: Option<u64>,
    pub arrivals: f32,
    pub revision: u32,
    pub proof: bool,
    pub quit: bool,
    pub hotkey: Option<usize>,
    pub passage: Option<Passage>,
    pub report_fade: f32,
    /// Presentation only. The receipt is already durable. A resume opens it
    /// directly, and Back from a detail never replays the ending.
    pub curtain: Option<f32>,
    /// A report intentionally opened for reading stays fully dealt on Resume.
    /// Key by journey and total wins, since step resets at each new floor.
    pub read_report: Option<(u64, u32)>,
    trail: Vec<Bookmark>,
    pub activated: Option<Action>,
    pub activated_key: Option<String>,
    pub controls: crate::controls::Controls,
}
impl Play {
    pub fn new(data: Data, game: Game, content: PathBuf, file: Option<PathBuf>) -> Self {
        let walker = Walker::new(&data, &game);
        let intro = 10.;
        Self {
            data,
            game,
            content,
            file,
            shelf: None,
            shift: None,
            panel: Panel::World,
            line: Line::Choices,
            topic: 2,
            socket: None,
            ring_hand: None,
            bag_sorted: false,
            show_portrait: true,
            visit_at: 0.,
            payments: Vec::new(),
            walker,
            selected: 0,
            page: 0,
            target: Person::Hero,
            marks: vec![],
            pending: None,
            warning: String::new(),
            toast: String::new(),
            toast_for: 0.,
            repeat: false,
            rate: 1,
            dirty: false,
            since_save: 0.,
            fractional: 0.,
            lantern_focus: None,
            real_time: 0.,
            proof_clock: None,
            intro,
            panel_age: 1.,
            warmth: 0.,
            gained: 0,
            trust_recipient: None,
            moving: None,
            lost: false,
            filter: None,
            joined_at: None,
            cast_age: None,
            shore_return: None,
            arc: ThrowArc::Skip,
            basket: None,
            water_sound: true,
            selected_for: 1.,
            rehearsal_start: None,
            arrivals: 10.,
            revision: 0,
            proof: false,
            quit: false,
            hotkey: None,
            passage: None,
            report_fade: 0.,
            curtain: None,
            read_report: None,
            trail: vec![],
            activated: None,
            activated_key: None,
            controls: Default::default(),
        }
    }
    pub fn title(data: Data, content: PathBuf, shelf: crate::visits::Shelf) -> Self {
        let g = Game::new(&data, 0, clock());
        let mut p = Self::new(data, g, content, None);
        p.panel = Panel::Title;
        p.panel_age = 0.;
        p.shelf = Some(shelf);
        p.controls.enter();
        p
    }
    pub fn opening(&self) -> bool {
        self.panel == Panel::World
            && self.game.trips == 0
            && !self.in_field()
            && self.intro < NARRATE_AT
    }
    fn launch_visit(&mut self, fresh: bool) -> domain::Result {
        if self.panel != Panel::Title {
            return Err("Open the title first.".into());
        }
        let shelf = self
            .shelf
            .as_ref()
            .ok_or("Use the title from a playable build.")?;
        let (game, file) = shelf.start(&self.data, (!fresh).then_some(self.page))?;
        self.game = game;
        self.file = Some(file);
        self.shelf = None;
        self.dirty = false;
        self.intro = if fresh { 0. } else { 10. };
        self.walker = Walker::new(&self.data, &self.game);
        self.go(Panel::World);
        Ok(())
    }
    pub fn back_to_shore(&self) -> bool {
        self.trail
            .last()
            .is_none_or(|entry| entry.pane == Panel::World)
    }
    /// A named return must not push its own detail onto history.
    pub fn back_or_open(&self, pane: Panel) -> Action {
        if self.trail.last().is_some_and(|m| m.pane == pane) {
            Action::Back
        } else {
            Action::Go(pane)
        }
    }
    pub fn can_study(&self) -> bool {
        self.game.proficiency.len() > 1
            && (self.game.proof_of_path
                || self.game.built(Project::Glassworks)
                || !self.game.children.is_empty()
                || self.game.practice.is_some())
    }
    pub fn family_rows(&self) -> Vec<FamilyRow<'_>> {
        use FamilyRow::*;
        let g = &self.game;
        let mut rows = g.children.iter().rev().map(Child).collect::<Vec<_>>();
        rows.extend(
            self.data
                .people
                .keys()
                .copied()
                .filter(|p| g.present(&self.data, *p))
                .map(Parent),
        );
        rows.sort_by_key(|row| match row {
            Child(kid) if !kid.received => 0,
            Parent(p) if g.people[p].expecting.is_some() => 1,
            Parent(_) => 2,
            Child(_) => 3,
        });
        rows
    }
    fn select_family(&mut self, key: BookmarkedItem) {
        let rows = self.family_rows();
        let index = rows.iter().position(|row| row.bookmark() == key);
        self.restore_book_row(index, rows.len());
    }
    pub fn family_open(&self) -> bool {
        self.game.built(Project::Bedroom)
            || !self.game.children.is_empty()
            || self.game.people.values().any(|p| p.expecting.is_some())
    }
    pub fn display_site(&self, b: Project) -> bool {
        let g = &self.game;
        if g.built(b) {
            return true;
        }
        match b {
            Project::Home => true,
            Project::Glassworks => g.built(Project::Home),
            Project::Stall => g.built(Project::Glassworks) || g.proof_of_path,
            Project::Keeper => g.built(Project::Glassworks) && g.captures.len() >= 2,
            Project::Apiary
            | Project::Weavery
            | Project::Stable
            | Project::Orchard
            | Project::Herbary => self.data.rules.costs[&b]
                .requires
                .iter()
                .all(|&r| g.built(r)),
            Project::Bedroom => {
                g.proof_of_path
                    && g.people
                        .values()
                        .any(|r| r.joined && r.trust >= self.data.rules.maximum)
            }
        }
    }
    pub fn sites(&self) -> Vec<Project> {
        // Keep the catalogue in a stable order as work finishes behind a menu.
        let mut v = Project::ALL.to_vec();
        if self.game.built(Project::Home) {
            v.rotate_left(1);
        }
        v
    }
    fn refresh_walker(&mut self) {
        self.walker.geometry = Walker::geometry(&self.data, &self.game);
        if !self.walker.geometry.valid_spawn(self.walker.eye.to_array()) {
            self.walker = Walker::new(&self.data, &self.game);
        }
    }
    fn open_plot(&mut self, index: usize) {
        let project = plots::project(index);
        if let Some(i) = self.sites().iter().position(|p| *p == project)
            && let Err(e) = self.perform(Action::OpenAt(Panel::Projects, i))
        {
            self.notice(e);
        }
    }
    pub fn field_case_open(&self) -> bool {
        !self.game.captures.is_empty() || !self.game.book.is_empty()
    }
    pub fn bench(&self, key: &str) -> (Project, &Stacks) {
        if key == "rim" {
            return (Project::Glassworks, &self.data.rules.rim);
        }
        let recipe = &self.data.rules.recipes[key];
        (recipe.workshop, &recipe.cost)
    }
    pub fn introduced(&self, key: &str) -> bool {
        let (station, _) = self.bench(key);
        let g = &self.game;
        g.built(station)
            || g.amount(key) > 0
            || g.members
                .values()
                .any(|m| m.kit.values().any(|id| id == key))
            || (g.proof_of_path
                && self.display_site(station)
                && matches!(key, "lens" | "rim" | "blade"))
    }
    pub fn ready(&self, key: &str) -> bool {
        let (site, cost) = self.bench(key);
        self.game.built(site)
            && self.game.afford(cost)
            && !(key == "rim" && self.game.refined)
            && !(site == Project::Stall && self.game.sela_due)
    }
    fn select_recipe(&mut self, key: &str) {
        if let Some(i) = self.work_recipes().iter().position(|&v| v == key) {
            self.page = i / 6;
            self.selected = i % 6;
        }
    }
    pub fn work_recipes(&self) -> Vec<&str> {
        let mut list = Vec::new();
        if self.field_case_open() || self.game.refined {
            list.push("rim");
        }
        list.extend(
            self.data
                .rules
                .recipes
                .iter()
                .filter(|(_, recipe)| !recipe.show_after_build || self.game.built(recipe.workshop))
                .map(|(key, _)| key.as_str()),
        );
        list.sort_by_key(|&key| {
            if self.ready(key) {
                0
            } else if !self.introduced(key) {
                4
            } else if key == "rim" && self.game.refined {
                3
            } else if self.game.built(self.bench(key).0) {
                1
            } else {
                2
            }
        });
        list
    }
    /// The current item determines both the visible Bag command and the
    /// destination eligible to receive focus on return from the workbench.
    pub fn bag_command(&self, k: &str) -> (&'static str, Action) {
        use Action::Go;
        use Panel::*;
        let (g, c) = (&self.game, &self.data);
        let item = &c.rules.items[k];
        if self.inspecting_bag() {
            ("Close bag & return", Action::Back)
        } else if item.slot.is_some() {
            let i = self
                .gear_rows(Person::Hero)
                .iter()
                .position(|(key, _)| *key == k)
                .unwrap_or(0);
            ("Choose who wears it", Action::OpenAt(Gear(Person::Hero), i))
        } else if !g.built(Project::Home) {
            if g.foundation_ready(c) {
                ("Walk to the house site", Action::WalkSite)
            } else {
                ("Back to the meadow", Action::Back)
            }
        } else if self.at_pond() && item.kind == LootKind::Junk && g.spare(c, k) > 0 {
            ("Visit the wishing pond", Action::WalkPond)
        } else if g.here() != c.home() {
            ("Find the way home", Go(Chart))
        } else if k == "herb"
            && let Some(i) = self.work_recipes().iter().position(|key| *key == "polish")
        {
            ("View Fern polish recipe", Action::OpenAt(Craft, i))
        } else if item.kind == LootKind::Gift && !g.rescue_due {
            ("Visit a friend", Go(Companions))
        } else if g.proof_of_path || g.built(Project::Glassworks) {
            if item.kind == LootKind::Building {
                ("View construction", Go(Projects))
            } else {
                ("View workbench recipes", Go(Craft))
            }
        } else {
            ("Close bag & return", Action::Back)
        }
    }
    /// Owned objects only. The equipped object can remain selected via
    /// its body slot after the last free copy leaves the inventory grid.
    pub fn on_trail(&self, id: &str) -> Option<u32> {
        self.game
            .expedition
            .as_ref()?
            .pack
            .get(id)
            .copied()
            .filter(|&n| n > 0)
    }
    pub fn bag_rows(&self) -> BagRows<'_> {
        let mut items = self
            .data
            .rules
            .items
            .iter()
            .filter(|(key, _)| self.game.amount(key) > 0 || self.on_trail(key).is_some())
            .collect::<Vec<_>>();
        items.sort_by_key(|(_, item)| item.kind);
        let mut categories = vec![None];
        for (_, item) in &items {
            if !categories.contains(&Some(item.kind)) {
                categories.push(Some(item.kind));
            }
        }
        let filter = self.filter.filter(|kind| categories.contains(&Some(*kind)));
        if let Some(kind) = filter {
            items.retain(|(_, item)| item.kind == kind);
        }
        BagRows {
            items,
            categories,
            filter,
        }
    }
    pub fn gear_rows(&self, p: Person) -> Vec<(&String, &Item)> {
        let kit = &self.game.members[&p].kit;
        let kind = if matches!(self.panel, Panel::Gear(_)) {
            self.filter
        } else {
            None
        }
        .unwrap_or(first_light::content::LootKind::Equipment);
        let mut rows = self
            .data
            .rules
            .items
            .iter()
            .filter(|(key, it)| {
                it.kind == kind && (self.game.amount(key) > 0 || kit.values().any(|k| k == *key))
            })
            .collect::<Vec<_>>();
        rows.sort_by_key(|(key, it)| {
            (
                !kit.values().any(|k| k == *key),
                // Group owned gear by body slot. On the cleric keep her
                // stair lens first rather than depending on item ID spelling.
                !self.bag_sorted && p == Person::Nella && key.as_str() != "lens",
                if self.bag_sorted { None } else { it.slot },
                std::cmp::Reverse(if self.bag_sorted {
                    self.game.amount(key)
                } else {
                    0
                }),
                if self.bag_sorted {
                    it.name.as_str()
                } else {
                    key.as_str()
                },
            )
        });
        rows
    }
    pub fn clothing_tabs(&self) -> Vec<Option<first_light::content::LootKind>> {
        use first_light::content::LootKind::*;
        let mut tabs = vec![None];
        for k in [Junk, Ore, Building, Material, Gift] {
            if self
                .data
                .rules
                .items
                .iter()
                .any(|(key, it)| it.kind == k && self.game.amount(key) > 0)
            {
                tabs.push(Some(k));
            }
        }
        tabs
    }
    pub fn roster(&self) -> Vec<Person> {
        let g = &self.game;
        let mut order = g.group.clone();
        order.extend(
            Person::ALL
                .iter()
                .copied()
                .filter(|p| g.joined(*p) && !g.group.contains(p)),
        );
        order
    }
    /// A contact is a comparison candidate, never a party or gear target.
    pub fn candidates(&self) -> Vec<Person> {
        let mut order = self.roster();
        for who in Person::ALL.iter().copied() {
            if !order.contains(&who) && self.game.present(&self.data, who) {
                order.push(who);
            }
        }
        order
    }
    pub fn in_field(&self) -> bool {
        self.game.expedition.is_some() || self.game.practice.is_some() || self.game.reading
    }
    pub fn portrait(&self) -> Option<Person> {
        match self.panel {
            Panel::Talk(p) | Panel::Answer(p, _) | Panel::Visit(p, _) | Panel::ConfirmInvite(p) => {
                Some(p)
            }
            _ => None,
        }
    }
    pub fn actor_at(&self, p: Person) -> Option<Vec3> {
        let g = &self.game;
        let card = self.data.world.get(g.here())?;
        if !g.present(&self.data, p) || !card.address.is_city() {
            return None;
        }
        let t = (self.arrivals / 3.6).clamp(0., 1.);
        let settle = t * t * (3. - 2. * t);
        match p {
            Person::Nella if g.here() == self.data.home() => {
                Some(land::NELLA + Vec3::Z * (1. - settle) * 0.32)
            }
            Person::Venn if g.here() == self.data.home() => {
                Some(land::VENN.lerp(Vec3::new(6.8, 0., 1.65), 1. - settle))
            }
            Person::Kiva if g.here() == self.data.home() => Some(land::KIVA),
            Person::Sela if card.address.x() == 128 && card.address.z() == 127 => Some(land::SELA),
            _ => None,
        }
    }
    pub fn notice(&mut self, line: impl Into<String>) {
        self.toast = line.into();
        self.toast_for = 4.8;
    }
    fn bookmark(&self) -> Bookmark {
        let index = self.page * 6 + self.selected;
        Bookmark {
            pane: self.panel.clone(),
            line: self.line,
            topic: self.topic,
            basket: self.basket.clone(),
            socket: self.socket,
            ring_hand: self.ring_hand,
            page: self.page,
            row: self.selected,
            lost: self.lost,
            filter: self.filter,
            item: match self.panel {
                Panel::Crew => self
                    .roster()
                    .get(self.page * 3 + self.selected)
                    .copied()
                    .map(BookmarkedItem::Traveller),
                Panel::Stores => self
                    .bag_rows()
                    .items
                    .get(self.page * 10 + self.selected)
                    .map(|(key, _)| BookmarkedItem::Loose((*key).clone())),
                Panel::Gear(p) => match self.socket {
                    Some(slot) => self.game.members[&p].kit.get(&slot).cloned(),
                    None => self
                        .gear_rows(p)
                        .get(self.selected)
                        .map(|(key, _)| (*key).clone()),
                }
                .map(|key| BookmarkedItem::Gear(p, key)),
                Panel::Family => self.family_rows().get(index).map(|row| row.bookmark()),
                Panel::Craft => self
                    .work_recipes()
                    .get(index)
                    .map(|k| BookmarkedItem::Recipe(k.to_string())),
                Panel::Case | Panel::Keeper => self
                    .game
                    .captures
                    .keys()
                    .nth(index)
                    .copied()
                    .map(BookmarkedItem::Specimen),
                Panel::Book => self
                    .game
                    .book
                    .iter()
                    .rev()
                    .nth(index)
                    .map(|d| BookmarkedItem::Discovery(d.offspring)),
                _ => None,
            },
            marks: self.marks.clone(),
            focus: self.activated.clone(),
            focus_key: self.activated_key.clone(),
            point_world: self.controls.point_world,
            keyboard: self.hotkey,
            moving: self.moving,
            target: self.target,
        }
    }
    fn resume_panel(&mut self, mark: Option<Bookmark>) {
        if let Some(m) = mark {
            self.replace(m.pane);
            self.line = m.line;
            self.topic = m.topic;
            self.basket = m.basket;
            self.socket = m.socket;
            self.ring_hand = m.ring_hand;
            self.controls.restore = m.focus;
            self.controls.restore_key = m.focus_key;
            if self.controls.pad
                && self.panel == Panel::World
                && !self.in_field()
                && self.controls.restore == Some(Action::Go(Panel::Tower))
            {
                // Back brings back the hand only if it opened the picker.
                // A walking shortcut must not snap to T on a later hand toggle.
                self.controls.point_world = m.point_world && self.controls.restore_key.is_some();
                if !self.controls.point_world {
                    self.controls.restore = None;
                    self.controls.restore_key = None;
                }
            }
            self.target = m.target;
            self.hotkey = m.keyboard;
            self.page = m.page;
            self.selected = m.row;
            self.lost = m.lost;
            self.filter = m.filter;
            self.marks = m.marks;
            // Cancel keeps both parents. A finished pairing consumes them even
            // in older callers below the discovery book.
            self.marks.retain(|id| {
                self.game
                    .captures
                    .get(id)
                    .is_some_and(|s| s.fitted.is_none())
            });
            match m.item {
                Some(BookmarkedItem::Traveller(person)) => {
                    // A nested Expedition → Party visit can move somebody
                    // between ranks and reserve without changing membership.
                    let roster = self.roster();
                    let i = roster
                        .iter()
                        .position(|p| *p == person)
                        .or_else(|| roster.iter().position(|p| *p == Person::Hero))
                        .unwrap_or(0);
                    self.page = i / 3;
                    self.selected = i % 3;
                    self.moving = m.moving.filter(|p| roster.contains(p));
                }
                Some(BookmarkedItem::Loose(key)) => self.restore_loose(&key),
                Some(BookmarkedItem::Gear(p, key)) => self.restore_gear(p, &key),
                Some(key @ (BookmarkedItem::Child(_) | BookmarkedItem::Parent(_))) => {
                    self.select_family(key)
                }
                Some(BookmarkedItem::Recipe(key)) => self.select_recipe(&key),
                Some(BookmarkedItem::Specimen(id)) => {
                    let index = self.game.captures.keys().position(|key| *key == id);
                    self.restore_book_row(index, self.game.captures.len());
                }
                Some(BookmarkedItem::Discovery(id)) => {
                    let index = self.game.book.iter().rev().position(|d| d.offspring == id);
                    self.restore_book_row(index, self.game.book.len());
                }
                None => {}
            }
            self.panel_age = 8.;
        } else {
            self.go(Panel::World);
        }
    }
    fn restore_loose(&mut self, key: &str) {
        let bag = self.bag_rows();
        let index = bag.items.iter().position(|(item, _)| *item == key);
        let len = bag.items.len();
        self.filter = bag.filter;
        self.restore_row(index, len, 10);
        // The Bag opens the currently selected item on the hero's sheet.
        // A nested sort or equip can move it independently in both grids.
        if let Some(Action::OpenAt(Panel::Gear(p), _)) = self.controls.restore {
            self.controls.restore = self
                .gear_rows(p)
                .iter()
                .position(|(item, _)| *item == key)
                .map(|i| Action::OpenAt(Panel::Gear(p), i));
        }
    }
    fn restore_gear(&mut self, p: Person, key: &str) {
        if self.filter.is_some() && !self.clothing_tabs().contains(&self.filter) {
            self.filter = None;
        }
        let rows = self.gear_rows(p);
        let index = rows.iter().position(|(item, _)| *item == key);
        let len = rows.len();
        let selected = rows
            .get(index.unwrap_or_else(|| self.selected.min(len.saturating_sub(1))))
            .map(|(id, _)| *id);
        // Preserve a worn socket only while it holds this exact item. An
        // exhausted stack can still be inspected on this traveller's body.
        let kit = &self.game.members[&p].kit;
        let worn = selected.and_then(|id| {
            self.socket
                .filter(|slot| index.is_some() && kit.get(slot) == Some(id))
                .or_else(|| {
                    if self.game.amount(id) > 0 {
                        return None;
                    }
                    kit.iter().find_map(|(&slot, k)| (k == id).then_some(slot))
                })
        });
        if index.is_none() || self.game.amount(key) == 0 {
            self.ring_hand = None;
        }
        self.socket = worn;
        self.restore_row(index, len, len.max(1));
        if let Some(slot) = worn
            && matches!(self.controls.restore, Some(Action::Select(_)))
        {
            self.controls.restore = Some(Action::GearSlot(p, slot));
        }
    }
    fn restore_book_row(&mut self, index: Option<usize>, len: usize) {
        self.restore_row(index, len, 6);
    }
    fn restore_row(&mut self, index: Option<usize>, len: usize, per_page: usize) {
        let previous = self.page * per_page + self.selected;
        let row = index.unwrap_or_else(|| previous.min(len.saturating_sub(1)));
        self.page = row / per_page;
        self.selected = row % per_page;
        // The last copy can disappear. Match the replacement's exact
        // destination, never E alone or a shortcut to a specific recipe.
        if index.is_none()
            && self.panel == Panel::Stores
            && let Some(old @ Action::Go(Panel::Craft)) = &self.controls.restore
            && let Some((item, _)) = self.bag_rows().items.get(row)
            && self.bag_command(item).1 == *old
        {
            return;
        }
        // Spending a stack can move the selection while the same Bag
        // control survives. The detail command only exists for supplies.
        if matches!(self.panel, Panel::Gear(_))
            && (matches!(self.controls.restore, Some(Action::Inventory))
                || self.filter.is_some()
                    && matches!(self.controls.restore, Some(Action::Go(Panel::Stores))))
        {
            return;
        }
        if index.is_none() || matches!(self.controls.restore, Some(Action::Select(_))) {
            self.controls.restore = (len > 0).then_some(Action::Select(self.selected));
            self.hotkey = None;
        }
    }
    pub fn go(&mut self, panel: Panel) {
        if self.arrivals < 3.6 && panel != Panel::World {
            self.arrivals = 4.;
        }
        let tabs = self.panel.guide() && panel.guide()
            || matches!((&self.panel, &panel), (Panel::Gear(_), Panel::Gear(_)));
        let changing_line = panel.conversation().is_some()
            && self.panel.conversation() == panel.conversation()
            && !matches!(panel, Panel::Visit(..));
        if panel == Panel::World || panel == Panel::Title {
            self.trail.clear();
        } else if panel != self.panel && !tabs && !changing_line {
            // Help and details return to the exact caller. Never create
            // history entries for selection changes or committed answers.
            self.trail.push(self.bookmark());
        }
        self.replace(panel);
    }
    fn replace(&mut self, panel: Panel) {
        if self.panel != panel {
            self.shift = None;
            self.controls.glide = self.controls.cursor.map(|v| (v, self.real_time));
            self.controls.enter();
            self.controls.ripple = None;
        }
        self.activated = None;
        self.activated_key = None;
        self.line = if matches!(panel, Panel::Visit(..)) {
            self.visit_at = self.real_time;
            Line::Outing(0)
        } else {
            Line::Choices
        };
        self.topic = 2;
        self.socket = None;
        self.ring_hand = None;
        self.filter = None;
        self.lost = false;
        self.moving = None;
        self.walker.cancel();
        self.toast_for = 0.;
        self.panel_age = 0.;
        self.selected_for = 0.;
        let roster_index = if panel == Panel::Crew
            && let Panel::Gear(p) = self.panel
        {
            self.roster().iter().position(|&q| q == p).unwrap_or(0)
        } else if panel == Panel::Crew {
            self.roster()
                .iter()
                .position(|p| *p == Person::Hero)
                .unwrap_or(0)
        } else {
            0
        };
        // The save stores the outcome, never theatre time. Opening the pond
        // after a restart finds exactly the same batch on the grass.
        if panel != Panel::Pond {
            self.shore_return = None;
        }
        self.cast_age = if self.game.pond.shore.is_some() {
            Some(self.cast_age.unwrap_or(4.))
        } else {
            None
        };
        self.basket = None;
        self.panel = panel;
        if let Panel::Gear(p) = self.panel {
            self.controls.restore = self.gear_rows(p).first().map(|(key, _)| {
                if let Some(slot) = self.game.members[&p]
                    .kit
                    .iter()
                    .find_map(|(slot, id)| (id == *key).then_some(*slot))
                {
                    Action::GearSlot(p, slot)
                } else {
                    Action::Select(0)
                }
            });
        }
        self.selected = roster_index % 3;
        self.page = roster_index / 3;
        if self.panel == Panel::WindowRoads
            && let Some(stop) = self
                .game
                .next_memory(&self.data)
                .or_else(|| self.game.memories.last().map(|m| m.stop))
        {
            self.page = self.data.wood.rank(stop) - 1;
            self.selected = usize::from(stop.step);
            self.controls.restore = Some(Action::Select(self.selected));
        }
        self.hotkey = None;
        if self.panel != Panel::Keeper && !matches!(self.panel, Panel::ConfirmBreed(..)) {
            self.marks.clear();
        }
    }
    // Reorder by availability without moving the cursor off the class the
    // player chose when a counter, Auto or a switch changes its category.
    pub fn study_rows(&self) -> Vec<Class> {
        let g = &self.game;
        let c = &self.data;
        let mut rows = g.proficiency.keys().copied().collect::<Vec<_>>();
        let n = c.rules.study_beats;
        rows.sort_by_key(|cl| {
            if g.children.iter().any(|a| a.class == *cl) && g.proficiency[cl] < n {
                0
            } else if *cl != g.hero && g.proficiency[cl] == n {
                1
            } else if g.hero == *cl {
                2
            } else {
                3
            }
        });
        rows
    }
    fn show_class(&mut self, cl: Class) {
        self.go(Panel::Classes);
        let i = self.study_rows().iter().position(|v| *v == cl).unwrap_or(0);
        self.selected = i % 5;
        self.page = i / 5;
    }
    pub fn save_blocked(&self) -> bool {
        matches!(
            self.warning.as_str(),
            SAVE_INVALID | SAVE_RETRY | CLOSE_RETRY
        )
    }
    pub fn save(&mut self) {
        if !self.dirty {
            return;
        }
        if let Some(path) = &self.file {
            let outcome = self
                .game
                .validate(&self.data)
                .map_err(|error| (error, SAVE_INVALID))
                .and_then(|_| self.game.save(path).map_err(|error| (error, SAVE_RETRY)));
            if let Err((detail, message)) = outcome {
                self.since_save = 0.;
                if !self.save_blocked() {
                    // The system detail can contain a private path. Keep it off the HUD.
                    eprintln!("Could not save. {detail}");
                    self.controls.enter();
                }
                // Autosaves must not replace a close-specific remedy with the raw OS error.
                if self.warning != CLOSE_RETRY || message == SAVE_INVALID {
                    self.warning = message.into();
                }
                return;
            }
        }
        if self.save_blocked() {
            self.warning.clear();
            self.controls.enter();
        }
        self.dirty = false;
        self.since_save = 0.;
    }
    fn ready_to_close(&mut self) -> bool {
        self.save();
        if self.dirty && self.warning == SAVE_RETRY {
            self.warning = CLOSE_RETRY.into();
        }
        !self.dirty
    }
    fn trust_change(&mut self, p: Person, before: u32) {
        self.gained = self.game.people[&p].trust.saturating_sub(before);
        self.trust_recipient = (self.gained > 0).then_some(p);
        self.warmth = if self.gained > 0 { 1.8 } else { 0. };
    }

    pub fn trust_heat(&self, p: Person) -> f32 {
        if self.trust_recipient == Some(p) {
            (self.warmth / 1.8).clamp(0., 1.)
        } else {
            0.
        }
    }

    fn transact(&mut self, cmd: domain::Command) -> domain::Result {
        use domain::Command::*;
        let crossing = cmd == Continue
            && !self.game.paused
            && self
                .game
                .expedition
                .as_ref()
                .is_some_and(|t| matches!(t.phase, domain::Phase::Crossing { .. }));
        let new_stage = crossing
            && self
                .game
                .expedition
                .as_ref()
                .is_some_and(|t| t.forest.is_empty() && !t.at_exit(&self.data));
        if crossing && !new_stage {
            // A direct continue fades the paper away over the *same* scene.
            // Do not accidentally take ticks from the next encounter.
            self.report_fade = 0.23;
            return Ok(());
        }
        if new_stage || matches!(cmd, Travel(_) | Depart(..) | Delve(_) | Dismiss) {
            // A command is committed exactly once, behind the opaque frame.
            // While closing, the old stage and walker's transform remain live.
            if self.passage.is_some() {
                return Ok(());
            }
            self.walker.cancel();
            self.passage = Some(Passage {
                time: 0.,
                instruction: Some(cmd),
                resume_tick: false,
                after: None,
            });
            return Ok(());
        }
        self.commit(cmd)
    }
    fn commit(&mut self, cmd: domain::Command) -> domain::Result {
        use domain::Command::*;
        let gear = match &cmd {
            Equip(p, key) => Some((
                *p,
                key.clone(),
                self.data.rules.items.get(key).and_then(|it| it.slot),
            )),
            EquipAt(p, key, slot) => Some((*p, key.clone(), Some(*slot))),
            Remove(p, slot) => self.game.members[p]
                .kit
                .get(slot)
                .map(|k| (*p, k.clone(), None)),
            _ => None,
        };
        let prev = self.game.sequence;
        let studying = self.game.practice.as_ref().map(|p| p.class);
        let ranks = self.game.ranks();
        let spent = self.spending(&cmd);
        let mut recovered = None;
        if cmd == CollectShore {
            let Some(batch) = self.game.pond.shore.as_ref() else {
                return Err("Nothing to pick up.".into());
            };
            if self.panel != Panel::Pond
                || !self
                    .cast_age
                    .is_some_and(|age| age >= crate::presentation::pond::ready(batch))
            {
                return Err("Wait for it to land.".into());
            }
            if !batch.accepted() {
                recovered = Some(batch.items.clone());
            }
        }
        let person = match cmd {
            Gift(p) | Tip(p) | Visit(p, _) => Some(p),
            Reply(_) => self.game.focus,
            _ => None,
        };
        let trust = person.and_then(|p| self.game.people.get(&p).map(|r| (p, r.trust)));
        let was_reading = self.game.reading;
        let was_paused = self.game.paused;
        let pickup =
            (cmd == CollectShore).then(|| crate::presentation::pond::camera(self).rotation);
        self.game.apply(&self.data, cmd.clone())?;
        if self.game.paused != was_paused {
            // A held button cannot confirm a cue that disappeared on pause.
            self.controls.cancel_press();
        }
        if let Some(heading) = pickup {
            self.shore_return = Some((heading, self.real_time));
        }
        if cmd == Pause
            && let Some(t) = &self.game.expedition
            && matches!(t.phase, domain::Phase::Crossing { .. })
        {
            self.read_report = Some((t.id, t.wins));
        }
        if let Some(payment) = spent {
            self.settle(payment);
        }
        if let Some((p, old)) = trust {
            self.trust_change(p, old);
        }
        self.dirty = true;
        match cmd {
            Travel(_) => {
                self.walker = Walker::new(&self.data, &self.game);
                self.go(Panel::World);
            }
            Build(Project::Home) => {
                self.arrivals = 0.;
                self.walker = Walker::new(&self.data, &self.game);
                if self.game.here() == self.data.home() {
                    // Finish outside the footprint, looking back across
                    // the pond. Never reuse a position in a new wall.
                    self.walker.face(land::HOUSE + Vec3::Y * 1.42);
                }
                self.go(Panel::World);
            }
            Build(b) => {
                self.refresh_walker();
                if matches!(self.panel, Panel::ConfirmBuild(_)) {
                    if self.trail.last().is_some_and(|m| m.pane == Panel::Projects) {
                        self.trail.pop();
                    }
                    self.replace(Panel::Projects);
                } else {
                    self.go(Panel::Projects);
                }
                self.selected = self.sites().iter().position(|&v| v == b).unwrap_or(0);
            }
            Depart(_, repeat) | Delve(repeat) => {
                self.repeat = repeat;
                self.go(Panel::World);
            }
            Repeat(repeat) => self.repeat = repeat,
            Retreat => {
                self.repeat = false;
                self.go(Panel::World);
            }
            Practice(_) => self.go(Panel::World),
            CollectShore => {
                self.hotkey = None;
                self.controls.enter();
                if let Some(batch) = recovered {
                    self.basket = Some(batch);
                    self.cast_age = None;
                    self.notice("Back in your hand. The whole wish is safe.");
                } else {
                    self.cast_age = Some(crate::presentation::pond::BANK + 0.5);
                }
            }
            Toss { .. } | Handful { .. } | Wish { .. } | Launch(_) => {
                self.basket = None;
                self.cast_age = Some(0.);
                self.hotkey = None;
                self.toast_for = 0.;
            }
            StopStudy | Counter if self.game.practice.is_none() => {
                if let Some(cl) = studying {
                    self.show_class(cl);
                }
            }
            Switch(cl) => self.show_class(cl),
            Dismiss => {
                self.repeat = false;
                self.walker = Walker::new(&self.data, &self.game);
                self.go(Panel::World);
            }
            Focus(p) => {
                self.warmth = 0.;
                self.gained = 0;
                self.trust_recipient = None;
                self.go(Panel::Talk(p));
                let r = &self.game.people[&p];
                if self.game.needs_to_listen(p) {
                    self.line = Line::Hurt;
                } else if !r.knows_name && r.talks == 0 && !r.joined {
                    self.line = Line::Welcome;
                }
            }
            Recruit(p) | Seat(p) | Lead(p) | Place(p, _) => {
                // A move made deeper in the stack supersedes an unfinished
                // choice for either participant, even if a later swap undoes it.
                for caller in &mut self.trail {
                    caller.moving = caller.moving.filter(|&source| {
                        source != p
                            && self.game.position(source)
                                == ranks.iter().position(|who| *who == Some(source))
                    });
                }
                if matches!(cmd, Recruit(_)) {
                    self.joined_at = Some((p, self.real_time));
                }
                if matches!(cmd, Recruit(_)) {
                    self.trail.retain(|m| m.pane.conversation().is_none());
                    self.replace(Panel::Crew);
                } else if self.panel == Panel::Crew {
                    self.shift = Some(FormationShift {
                        old: ranks,
                        began: self.real_time,
                    });
                    self.panel_age = self.panel_age.max(1.);
                    self.moving = None;
                    self.hotkey = None;
                    self.activated = None;
                    self.activated_key = None;
                    self.controls.enter();
                    self.controls.restore = Some(Action::Ally(p));
                } else {
                    self.go(Panel::Crew);
                }
                if !matches!(cmd, Recruit(_))
                    && let Some(i) = self.roster().iter().position(|who| *who == p)
                {
                    self.selected = i % 3;
                    self.page = i / 3;
                }
            }
            Craft(ref item) => self.select_recipe(item),
            Refine => self.select_recipe("rim"),
            Invite(person) => {
                if self.back_or_open(Panel::Family) == Action::Back {
                    let caller = self.trail.pop();
                    self.resume_panel(caller);
                } else {
                    self.replace(Panel::Family);
                }
                self.select_family(BookmarkedItem::Parent(person));
                self.controls.restore = Some(Action::Select(self.selected));
            }
            Breed(..) => self.replace(Panel::Book),
            Welcome(id) => {
                // Welcome has just moved this entry below the waiting families.
                // Remember its new position and the action that now opens it.
                if self.panel == Panel::Family {
                    self.select_family(BookmarkedItem::Child(id));
                    self.activated = Some(Action::Go(Panel::Arrival(id)));
                }
                self.go(Panel::Arrival(id));
            }
            _ => {}
        }
        if let Some((person, key, fitted)) = gear
            && let Some(i) = self
                .gear_rows(person)
                .iter()
                .position(|(name, _)| **name == key)
        {
            self.page = 0;
            self.selected = i;
            self.socket = fitted;
            self.ring_hand = None;
            self.hotkey = None;
            if self.controls.pad {
                self.controls.glide = self.controls.cursor.map(|at| (at, self.real_time));
                self.controls.enter();
                self.controls.restore = Some(
                    self.socket
                        .map_or(Action::Select(i), |slot| Action::GearSlot(person, slot)),
                );
            }
        }
        if prev != self.game.sequence
            && !self.in_field()
            && !matches!(
                cmd,
                Reply(_)
                    | Focus(_)
                    | Introduce(_)
                    | Listen(_)
                    | Travel(_)
                    | Visit(..)
                    | Build(Project::Home)
                    | Recruit(_)
                    | Place(..)
                    | Lead(_)
                    | Seat(_)
                    | Depart(..)
                    | Delve(_)
                    | Practice(_)
                    | Toss { .. }
                    | Handful { .. }
                    | Wish { .. }
                    | Launch(_)
                    | CollectShore
                    | Tip(_)
            )
        {
            self.notice(self.game.last().unwrap_or_default().to_string());
        }
        if !was_reading && self.game.reading {
            self.begin_ending();
        }
        self.save();
        Ok(())
    }
    fn begin_ending(&mut self) {
        self.go(Panel::World);
        self.controls.enter();
        self.hotkey = None;
        self.curtain = Some(0.);
        self.fractional = 0.;
    }
    pub fn ending_time(&self) -> f32 {
        if self
            .game
            .receipts
            .front()
            .is_some_and(|r| r.reason == Reason::Defeat)
        {
            2.65
        } else {
            1.45
        }
    }
    fn reload(&mut self) -> domain::Result {
        if self.in_field() || self.game.auto_talk || self.inspecting_bag() {
            return Err("Finish the current activity before reloading.".into());
        }
        let next = Data::load(&self.content)?;
        self.game.validate(&next)?;
        self.data = next;
        self.revision += 1;
        self.walker = Walker::new(&self.data, &self.game);
        self.go(Panel::World);
        self.notice("Content reloaded. Your visit is intact.");
        Ok(())
    }
    fn approach(&mut self, person: Option<Person>) -> domain::Result {
        self.arrivals = self.arrivals.max(4.);
        let goal = match person {
            Some(p) => self
                .actor_at(p)
                .ok_or("Meet her in person. Sela works at the stall on the east street.")?,
            None => land::GATE,
        };
        self.go(Panel::World);
        self.intro = 10.;
        // Nella is inside. Route to the threshold *inside* the room so a
        // nearby exterior wall cannot count as reaching her.
        let found = if person == Some(Person::Nella) {
            self.walker.route_near(land::HOUSE + Vec3::Z * 1.22, 0.33)
        } else {
            self.walker.route(goal)
        };
        if !found {
            return Err("The path is obstructed.".into());
        }
        self.walker.target = person;
        self.walker.stair = person.is_none();
        Ok(())
    }
    fn advance_line(&mut self) -> domain::Result {
        use Line::*;
        let p = self.panel.conversation().ok_or("No one is speaking.")?;
        self.line = match self.line {
            Welcome => AskName,
            AskName => {
                self.transact(domain::Command::Introduce(p))?;
                Introduced
            }
            Hurt => Hear,
            Hear => {
                self.transact(domain::Command::Listen(p))?;
                Promise
            }
            Promise if self.game.can_recruit(&self.data, p).is_ok() => Choices,
            Promise | Introduced => Ask,
            Ask => Choices,
            Outing(n) if n < 2 => Outing(n + 1),
            Outing(_) => {
                let caller = self.trail.pop();
                self.resume_panel(caller);
                return Ok(());
            }
            Choices => return Err("Choose a reply.".into()),
        };
        self.panel_age = 0.;
        self.hotkey = None;
        self.controls.enter();
        Ok(())
    }

    pub fn perform(&mut self, action: Action) -> domain::Result {
        use Action::*;
        use Panel::*;
        // Page-relative actions such as Select(1) and ContinueVisit can
        // name a different record even when the control hasn't moved.
        if matches!(action, Flip(_) | Offset(_) | Haul(_)) {
            self.controls.cancel_press();
        }
        match action {
            NewGame => self.launch_visit(true)?,
            ContinueVisit => self.launch_visit(false)?,
            SkipIntro => self.intro = NARRATE_AT,
            Back if self.panel == Title => {}
            Go(Classes) if self.panel == Family => {
                let index = self.page * 6 + self.selected;
                if let Some(FamilyRow::Child(kid)) = self.family_rows().get(index) {
                    self.show_class(kid.class);
                } else {
                    self.go(Classes);
                }
            }
            Go(Classes) if matches!(self.panel, Arrival(_)) => {
                let Arrival(id) = self.panel else {
                    unreachable!()
                };
                let cl = self
                    .game
                    .children
                    .iter()
                    .find(|child| child.id == id)
                    .ok_or("Open a family entry first.")?
                    .class;
                self.show_class(cl);
            }
            Inventory if self.panel == Stores => self.perform(Back)?,
            Inventory => self.go(Stores),
            Go(p) => self.go(p),
            InspectFit(wearer, id) => {
                let index = self
                    .game
                    .captures
                    .values()
                    .position(|v| v.id == id && v.fitted == Some(wearer))
                    .ok_or("That creature is no longer fitted to this tool.")?;
                self.go(Case);
                self.target = wearer;
                self.page = index / 6;
                self.selected = index % 6;
                self.controls.restore = Some(Select(self.selected));
            }
            OpenAt(Plots, i) if i < plots::LOTS.len() && self.at_pond() => {
                self.go(Plots);
                self.selected = i;
                self.controls.restore = Some(Action::Select(i));
            }
            OpenAt(Gear(who), i) => {
                self.go(Gear(who));
                self.selected = i;
                self.controls.restore = Some(Action::Select(i));
            }
            OpenAt(p, i) => {
                let paged = p == Craft;
                // Following an ingredient link opens a detail inside the
                // recipe list. Regular row selection stays at the same depth.
                if paged && self.panel == Craft && self.page * 6 + self.selected != i {
                    self.trail.push(self.bookmark());
                }
                self.go(p);
                // Deep links should arrive on the indicated row. Only the
                // workbench paginates its rows, in groups of six.
                (self.page, self.selected) = if paged { (i / 6, i % 6) } else { (0, i) };
                self.controls.restore = Some(Action::Select(self.selected));
            }
            Back if self.moving.is_some() => self.moving = None,
            Back if self.panel == World
                && (self.game.reading || self.game.expedition.is_some()) =>
            {
                self.go(Leave)
            }
            Back if self.panel == World && !self.in_field() => {
                if !self.walker.path.is_empty() {
                    self.walker.stop();
                } else if self.game.built(Project::Home) {
                    self.go(Board)
                } else {
                    self.go(Help)
                }
            }
            Back => {
                let origin = self.trail.pop();
                self.resume_panel(origin);
            }
            Do(cmd) => self.transact(cmd)?,
            Then(cmd, p) => {
                self.transact(cmd)?;
                if let Some(door) = &mut self.passage {
                    door.after = Some(p);
                } else {
                    self.go(p);
                }
            }
            Read => {
                self.panel_age = self.panel_age.max(8.);
                if self.panel.conversation().is_some() {
                    self.controls.enter();
                    self.hotkey = None;
                }
            }
            AdvanceLine => self.advance_line()?,
            Ask => {
                let p = self.panel.conversation().ok_or("Visit a resident first.")?;
                self.go(Talk(p));
                self.line = Line::Ask;
            }
            Inspect(i) => self.topic = i.min(2),
            BuildTab(gear) => {
                self.page = usize::from(gear);
                self.selected = 0;
                self.hotkey = None;
                self.controls.restore = Some(BuildTab(gear));
            }
            TogglePortrait => {
                self.show_portrait = !self.show_portrait;
                // P is a reversible presentation preference. Leave Enter
                // available for the next spoken line after toggling it.
                self.hotkey = None;
            }
            Reply(p, i) => {
                self.warmth = 0.;
                self.transact(domain::Command::Reply(i))?;
                let line = self.game.last().unwrap_or_default().to_string();
                self.go(Answer(p, line));
            }
            Tip(p) => {
                self.transact(domain::Command::Tip(p))?;
                let line = self.game.last().unwrap_or_default().to_owned();
                self.go(Answer(p, line));
            }
            Give(p) => {
                self.transact(domain::Command::Gift(p))?;
                let line = self.game.last().unwrap_or_default().to_string();
                self.toast_for = 0.;
                self.go(Answer(p, line));
            }
            CompareSide(left, p) => {
                let Compare(a, b) = self.panel else {
                    return Err("Choose two people to compare.".into());
                };
                if !self.candidates().contains(&p) {
                    return Err("That traveller has not arrived.".into());
                }
                // Selecting the other portrait trades sides. This preserves
                // a meaningful difference and never pushes another screen.
                self.panel = match (left, p) {
                    (true, q) if q == b => Compare(b, a),
                    (false, q) if q == a => Compare(b, a),
                    (true, q) => Compare(q, b),
                    (false, q) => Compare(a, q),
                };
                self.selected_for = 0.;
            }
            Ally(p) => {
                // The lead and reserve links can move every card's Tab index.
                // Resolve a keyboard selection by traveller on the next paint.
                if self.panel == Crew
                    && !self.controls.pad
                    && self.hotkey.is_some()
                    && self.activated == Some(Ally(p))
                {
                    self.controls.restore = Some(Ally(p));
                    self.controls.restore_key = None;
                }
                if let Some(index) = self.roster().iter().position(|&v| v == p) {
                    self.page = index / 3;
                    self.selected = index % 3;
                    self.selected_for = 0.;
                }
            }
            Arrange(p) => self.moving = if self.moving.is_some() { None } else { Some(p) },
            Wearer(person) => {
                if !self.roster().contains(&person) {
                    return Err("Choose a recruited companion.".into());
                }
                let current = if let Gear(who) = self.panel {
                    self.gear_rows(who)
                        .get(self.selected)
                        .map(|(k, _)| (*k).clone())
                } else {
                    None
                };
                let filter = self.filter;
                self.go(Gear(person));
                self.filter = filter;
                self.selected = self
                    .gear_rows(person)
                    .iter()
                    .position(|(k, _)| Some(*k) == current.as_ref())
                    .unwrap_or(0);
                self.controls.restore = Some(Action::Wearer(person));
            }
            RingHand(hand) => {
                if !matches!(self.panel, Gear(_)) || !matches!(hand, Slot::Ring | Slot::Band) {
                    return Err("Select a finger on this equipment sheet.".into());
                }
                self.ring_hand = Some(hand);
                self.controls.restore = Some(Action::RingHand(hand));
            }
            GearSlot(person, slot) => {
                self.filter = None;
                let equipped = self.game.members[&person].kit.get(&slot);
                let index = self.gear_rows(person).iter().position(|(id, item)| {
                    equipped.map_or(slot.accepts(item.slot) && self.game.amount(id) > 0, |k| {
                        k == *id
                    })
                });
                self.ring_hand = matches!(slot, Slot::Ring | Slot::Band).then_some(slot);
                self.socket = if index.is_none() || equipped.is_some() {
                    Some(slot)
                } else {
                    None
                };
                self.page = 0;
                self.selected = index.unwrap_or(0);
                self.selected_for = 0.;
            }
            SortBag => {
                if let Gear(p) = self.panel {
                    let current = self
                        .gear_rows(p)
                        .get(self.selected)
                        .map(|(k, _)| (*k).clone());
                    self.bag_sorted = !self.bag_sorted;
                    self.selected = self
                        .gear_rows(p)
                        .iter()
                        .position(|(k, _)| Some(*k) == current.as_ref())
                        .unwrap_or(0);
                }
            }
            Explain => self.topic = if self.topic == 1 { 2 } else { 1 },
            Highlight(kind) => {
                self.topic = if self.topic == kind + 10 {
                    2
                } else {
                    kind + 10
                };
            }
            Offset(page) => {
                self.page = page;
                self.hotkey = None;
            }
            Haul(lost) => {
                if lost != self.lost {
                    self.lost = lost;
                    self.page = 0;
                    self.selected = 0;
                    self.selected_for = 0.;
                }
            }
            Filter(kind) => {
                // Changing categories retires the source tile, even if a
                // second trigger press brings it back before release.
                if self.filter != kind && matches!(self.panel, Gear(_)) {
                    self.controls.cancel_press();
                }
                self.ring_hand = None;
                self.filter = kind;
                self.socket = None;
                self.page = 0;
                self.selected = 0;
                self.hotkey = None;
            }
            Select(i) => {
                self.ring_hand = None;
                self.socket = None;
                self.selected = i;
                self.selected_for = 0.;
            }
            Flip(dir) => {
                self.page = self.page.saturating_add_signed(dir as isize);
                self.selected = 0;
                self.hotkey = None;
                if self.panel == WindowRoads && self.controls.pad {
                    // Keep scroll capture across a quick right-stick reversal.
                    self.controls.cursor = None;
                    self.controls.pressed_target = None;
                    self.controls.snap = true;
                    self.controls.restore.get_or_insert(Select(0));
                }
            }
            Target(p) => self.target = p,
            Approach(p) => self.approach(Some(p))?,
            WalkStair => self.approach(None)?,
            WalkSite => {
                if !self.game.foundation_ready(&self.data)
                    || self.game.here() != self.data.home()
                    || self.in_field()
                {
                    return Err("Return with wood and stone first.".into());
                }
                self.go(World);
                if !self.walker.route_near(land::SITE, 0.48) {
                    return Err("Approach the gold light by the water.".into());
                }
                self.walker.site = true;
            }
            WalkPlot(i) => {
                if !self.at_pond() || i >= plots::LOTS.len() {
                    return Err("Return to Lantern Ward first.".into());
                }
                self.go(World);
                if !self.walker.route_near(plots::landing(i), 0.51) {
                    return Err("Step into the open and try again.".into());
                }
                self.walker.plot = Some(i);
            }
            WalkPond => {
                if !self.at_pond() {
                    return Err("Return to the meadow first.".into());
                }
                self.go(World);
                if !self.walker.route_near(land::SHORE, 0.38) {
                    return Err("Walk around to the near side of the pond.".into());
                }
                self.walker.shore = true;
            }
            WalkExit(key) => {
                self.go(World);
                let g = &self.game;
                let card = self.data.world.get(g.here()).unwrap();
                let exit = card
                    .exits
                    .iter()
                    .find(|e| e.key == key && g.progress.allows(card.id, &e.when))
                    .ok_or("The door is closed.")?;
                if !self.walker.route(Vec3::from(exit.at)) {
                    return Err("The path is obstructed.".into());
                }
                self.walker.door = Some(key);
            }
            Mark(id) => {
                if self.marks.contains(&id) {
                    self.marks.retain(|x| *x != id);
                } else if self.marks.len() < 2 {
                    self.marks.push(id);
                } else {
                    return Err("Unmark one of the two creatures first.".into());
                }
            }
            Faster => {
                self.rate = match self.rate {
                    1 => 2,
                    2 => 4,
                    _ => 1,
                };
            }
            Reload => self.reload()?,
            ToggleRepeat => self.repeat = !self.repeat,
            ToggleWater => self.water_sound = !self.water_sound,
            SetThrow(style) => self.arc = style,
            PlanWish(measure) => {
                if self.panel != Pond || self.cast_age.is_some() {
                    return Err("Return to the shore to choose a wish.".into());
                }
                self.basket = Some(self.plan_junk(measure));
            }
            Quit => self.quit = self.ready_to_close(),
        }
        Ok(())
    }
    pub fn stair(&mut self) -> domain::Result {
        self.walker.cancel();
        if !self.game.built(Project::Home) {
            self.transact(domain::Command::Delve(false))
        } else {
            self.go(Panel::Tower);
            Ok(())
        }
    }
    /// Opening the bag must not create a shortcut out of an active decision,
    /// change a battle loadout or turn an unbanked find into an owned item.
    pub fn inspecting_bag(&self) -> bool {
        if self.panel != Panel::Stores {
            return false;
        }
        self.in_field()
            || self.game.again.is_some()
            || self.trail.iter().any(|m| {
                m.pane.modal()
                    || m.pane.conversation().is_some()
                    || matches!(m.pane, Panel::Pond | Panel::Profile(_) | Panel::Compare(..))
            })
    }
    pub fn wish_items(&self) -> Stacks {
        self.basket
            .clone()
            .unwrap_or_else(|| self.plan_junk(WishSize::One))
    }
    fn plan_junk(&self, choice: WishSize) -> Stacks {
        let stock = self.game.junk(&self.data);
        let mut order = stock.keys().collect::<Vec<_>>();
        order.sort_by_key(|k| k.as_str() != "pebble");
        let mut chosen = if choice == WishSize::One {
            Stacks::new()
        } else {
            self.wish_items()
        };
        match choice {
            WishSize::All => return stock,
            WishSize::One | WishSize::More => {
                if let Some(k) = order
                    .into_iter()
                    .find(|k| chosen.get(*k).copied().unwrap_or(0) < stock[*k])
                {
                    *chosen.entry(k.clone()).or_default() += 1;
                }
            }
            WishSize::Fewer => {
                if let Some(k) = order.into_iter().rev().find(|k| chosen.contains_key(*k)) {
                    let n = chosen[k];
                    if n == 1 {
                        chosen.remove(k);
                    } else {
                        chosen.insert(k.clone(), n - 1);
                    }
                }
            }
            WishSize::Stack(id) => {
                if let Some(&amount) = stock.get(&id) {
                    if chosen.get(&id) == Some(&amount) {
                        chosen.remove(&id);
                    } else {
                        chosen.insert(id, amount);
                    }
                }
            }
        }
        chosen
    }
    pub fn at_pond(&self) -> bool {
        self.game.here() == self.data.home() && self.game.built(Project::Home) && !self.in_field()
    }
    pub fn inside(&self) -> bool {
        let d = self.walker.eye - land::HOUSE;
        self.game.here() == self.data.home()
            && self.game.built(Project::Home)
            && d.x.abs() < 1.95 * land::HOUSE_SCALE
            && d.z > -1.4 * land::HOUSE_SCALE
            && d.z < 1.34 * land::HOUSE_SCALE
    }
    pub fn nearby(&self) -> Option<(String, Action)> {
        let g = &self.game;
        let card = self.data.world.get(g.here())?;
        let at = self.walker.eye.xz();
        // Overlapping talk ranges keep roster order only on an exact tie.
        let nearest = [Person::Nella, Person::Venn, Person::Sela, Person::Kiva]
            .into_iter()
            .filter(|&p| p != Person::Nella || self.inside())
            .filter_map(|p| {
                let distance = at.distance(self.actor_at(p)?.xz());
                (distance < 2.9).then_some((p, distance))
            })
            .min_by(|a, b| a.1.total_cmp(&b.1));
        if let Some((p, _)) = nearest {
            return Some((
                format!("Talk to {}", self.data.name(p)),
                Action::Do(domain::Command::Focus(p)),
            ));
        }
        for e in &card.exits {
            if at.distance(Vec3::from(e.at).xz()) <= e.radius
                && g.progress.allows(g.here(), &e.when)
            {
                return Some(if e.key == "grove" {
                    ("Choose an expedition".into(), Action::Go(Panel::Tower))
                } else {
                    (
                        e.label.clone(),
                        Action::Do(domain::Command::Travel(e.key.clone())),
                    )
                });
            }
        }
        if g.here() == self.data.home() {
            if !g.built(Project::Home) && g.has("first_light") {
                if g.foundation_ready(&self.data) {
                    if at.distance(land::SITE.xz()) > land::WELL_RADIUS {
                        return Some(("Walk to the light".into(), Action::WalkSite));
                    }
                    return Some((
                        "Review house plans".into(),
                        Action::Go(Panel::ConfirmBuild(Project::Home)),
                    ));
                }
                return Some((
                    "Check materials".into(),
                    Action::Go(Panel::ConfirmBuild(Project::Home)),
                ));
            }
            if !g.built(Project::Home) {
                return Some(("Follow the glint".into(), Action::WalkStair));
            }
            if at.distance(land::SHORE.xz()) < 1.45 {
                let action = match self.game.pond.shore.as_ref() {
                    Some(b) if b.accepted() => "Collect your brass",
                    Some(_) => "Recover your wish",
                    None => "Make a wish",
                };
                return Some((action.into(), Action::Go(Panel::Pond)));
            }
            let i = plots::index(self.walker.eye);
            if i != plots::CENTER {
                if at.distance(plots::site(i).xz()) < 7. {
                    if let Some(project) = plots::LOTS[i].project.filter(|b| self.display_site(*b))
                    {
                        if !g.built(project) {
                            return Some((
                                "Review construction".into(),
                                Action::Go(Panel::ConfirmBuild(project)),
                            ));
                        }
                        if project == Project::Keeper {
                            return Some(("Visit the keeper".into(), Action::Go(Panel::Keeper)));
                        }
                        if let Some(r) = self
                            .work_recipes()
                            .iter()
                            .position(|&key| self.bench(key).0 == project)
                        {
                            return Some((
                                "Use the workbench".into(),
                                Action::OpenAt(Panel::Craft, r),
                            ));
                        }
                    }
                    return Some((
                        "Read the plot survey".into(),
                        Action::OpenAt(Panel::Plots, i),
                    ));
                }
                return Some((
                    format!("Walk to {}", plots::LOTS[i].name),
                    Action::WalkPlot(i),
                ));
            }
            if g.rescue_due {
                return Some(("Follow the calls into the wood".into(), Action::WalkStair));
            }
            if let Some(near) = [Person::Nella, Person::Venn].into_iter().find(|&who| {
                let where_to = if who == Person::Nella && !self.inside() {
                    land::HOUSE + Vec3::Z * 1.99
                } else if let Some(place) = self.actor_at(who) {
                    place
                } else {
                    return false;
                };
                at.distance(where_to.xz()) <= 3.9
            }) {
                return Some((
                    format!("Walk to {}", self.data.name(near)),
                    Action::Approach(near),
                ));
            }
            if self.game.proof_of_path
                && let Some(other) = g.other_traveller()
                && !g.joined(other)
            {
                let label = if g.needs_to_listen(other) {
                    format!("Hear {} out", self.data.name(other))
                } else if g.can_recruit(&self.data, other).is_err() {
                    format!("Talk to {}", self.data.name(other))
                } else if other == Person::Nella {
                    "Show Nella the flame".into()
                } else {
                    "Bring Venn the missing turn".into()
                };
                return Some((label, Action::Approach(other)));
            }
            if at.distance(land::HOUSE.xz()) < 4. {
                return Some(("Go inside to Nella".into(), Action::Approach(Person::Nella)));
            }
            for p in [Person::Nella, Person::Venn] {
                if !g.people[&p].met {
                    return Some((
                        format!("Suggested   /   Meet {}", self.data.name(p)),
                        Action::Approach(p),
                    ));
                }
            }
            return Some(("Open the city menu".into(), Action::Go(Panel::Board)));
        }
        if card.address.x() == 128 && card.address.z() == 127 {
            if g.present(&self.data, Person::Sela) {
                return Some(("Approach Sela".into(), Action::Approach(Person::Sela)));
            }
            if g.sela_due {
                return Some((
                    "Return to Lantern Wood to find Sela".into(),
                    Action::Go(Panel::Chart),
                ));
            }
            let index = self.sites().iter().position(|p| *p == Project::Stall)?;
            return Some((
                "Review stall plans".into(),
                Action::OpenAt(Panel::Projects, index),
            ));
        }
        None
    }
    /// Convert simulation ticks to remaining player-facing seconds. Receipts
    /// and battle logs keep their original tick times even if speed changed.
    pub fn climb_seconds(&self, ticks: u32) -> u32 {
        ticks.div_ceil(HZ * self.rate)
    }
    /// Start the visible ring where the player actually entered this
    /// segment. A late turn can reveal just the last tick before Jump.
    pub fn lantern_window(&self, t: &Expedition) -> Option<(u32, u32)> {
        let (left, span) = t.lantern_window()?;
        let length = self
            .lantern_focus
            .filter(|(end, _)| *end == t.tick.saturating_add(left))
            .map_or(left, |(_, length)| length);
        Some((left, length.clamp(left, span)))
    }
    /// Slow only the decision beat. Auto still commits on the same tick as
    /// headless simulation and a choice immediately restores travel speed.
    pub fn field_rate(&self) -> f64 {
        let Some(t) = &self.game.expedition else {
            return f64::from(self.rate);
        };
        if let Some((_, len)) = self.lantern_window(t) {
            return t.lantern_rate(self.rate, len);
        }
        t.field_rate(self.rate)
    }
    // The field guide temporarily holds the expedition, even for a repeat.
    // Auto talk can keep running on another resident's page.
    fn clock_held(&self) -> bool {
        self.game.paused
            || self.panel == Panel::Stores
            || self.panel != Panel::World
                && (self.game.expedition.is_some()
                    || self.game.again.is_some()
                    || self.game.practice.is_some())
    }
    pub fn progress(&mut self, dt: f32, now: u64) -> domain::Result {
        self.real_time += dt;
        if let Some(age) = self.curtain {
            // The report and Repeat both get their whole reading interval.
            // A press during the closing shot is never a click on the report.
            self.pending = None;
            if age + dt >= self.ending_time() {
                self.curtain = None;
                self.panel_age = 0.;
                self.controls.enter();
            } else {
                self.curtain = Some(age + dt);
            }
            return Ok(());
        }
        self.payments
            .retain(|v| self.real_time - v.at < payment::VISIBLE);
        if self.panel == Panel::World && !self.proof {
            self.intro += dt;
        }
        if !self.proof
            && let Some(age) = &mut self.cast_age
        {
            *age += dt;
        }
        self.panel_age += dt;
        self.selected_for += dt;
        self.warmth = (self.warmth - dt).max(0.);
        self.arrivals += dt;
        self.toast_for = (self.toast_for - dt).max(0.);
        let was_held = self.clock_held();
        let choosing = matches!(&self.pending, Some(Action::Do(domain::Command::Steer(_))));
        if let Some(a) = self.pending.take()
            && let Err(e) = self.perform(a)
        {
            self.notice(e);
        }
        if self.proof || self.shelf.is_some() {
            return Ok(());
        }
        if self.report_fade > 0. {
            self.report_fade = (self.report_fade - dt).max(0.);
            if self.report_fade == 0. {
                self.commit(domain::Command::Continue)?;
            }
            return Ok(());
        }
        if let Some(mut door) = self.passage.take() {
            door.time += dt.min(0.095);
            if door.time >= 0.54 && std::mem::take(&mut door.resume_tick) {
                let was_reading = self.game.reading;
                self.game.advance(&self.data, 1)?;
                if self.game.reading != was_reading {
                    self.go(Panel::World);
                }
                self.dirty = true;
                self.save();
            }
            if door.time >= 0.54
                && let Some(cmd) = door.instruction.take()
            {
                match self.commit(cmd) {
                    Ok(()) => {
                        if let Some(panel) = door.after.take() {
                            self.go(panel);
                        }
                    }
                    Err(msg) => self.notice(msg),
                }
            }
            if door.time < 1.08 {
                self.passage = Some(door);
            }
            return Ok(());
        }
        let before = self.game.sequence;
        let studying = self.game.practice.as_ref().map(|p| p.class);
        let practice = studying.is_some();
        let reading = self.game.reading;
        let count = self.game.children.len();
        let building = self.game.construction;
        self.game.sync_clock(&self.data, now);
        if building != self.game.construction {
            self.dirty = true;
            self.refresh_walker();
        }
        let climbing = self.game.expedition.is_some() || self.game.again.is_some();
        // Manual actions already know their recipient. Auto can answer
        // while the player reads a different resident's page.
        let talking = self.game.focus.filter(|_| self.game.auto_talk).map(|p| {
            let person = &self.game.people[&p];
            (p, person.talks, person.trust)
        });
        if !self.clock_held() && (climbing || self.game.auto_talk || practice) {
            // Timing a class counter or a reply must not depend on the
            // speed the player chose in their previous crossing.
            let focus = self.game.expedition.as_ref().and_then(|t| {
                let (left, span) = self.lantern_window(t)?;
                Some((t.tick.saturating_add(left), span))
            });
            let rate = if climbing { self.field_rate() } else { 1. };
            // The interval before a turn belongs to the fork. The light it
            // just revealed has not been drawn, even on a delayed frame.
            let entering =
                focus.is_some() && focus != self.lantern_focus && rate < f64::from(self.rate);
            if entering {
                self.fractional = 0.;
            }
            self.lantern_focus = focus;
            // Resume can reveal a new light, but the elapsed frame still
            // belongs to the pause or guide that was on screen.
            if !(was_held || entering && choosing) {
                self.fractional += f64::from(dt) * f64::from(HZ) * rate;
            }
            let steps = self.fractional.floor() as u32;
            self.fractional -= f64::from(steps);
            // The forest streams into the next clearing. Tower doors and
            // automatic repeats change stages, so cross precisely their last
            // tick behind the portal, even if an entire frame was delayed.
            let gate_in = self.game.again.map(|(_, n)| n).or_else(|| {
                let t = self.game.expedition.as_ref()?;
                if let domain::Phase::Crossing { remaining } = t.phase
                    && t.forest.is_empty()
                    && !t.at_exit(&self.data)
                {
                    return Some(remaining);
                }
                None
            });
            if let Some(n) = gate_in
                && n <= steps
            {
                self.game.advance(&self.data, n.saturating_sub(1))?;
                self.passage = Some(Passage {
                    resume_tick: true,
                    ..Passage::preview(0.)
                });
                self.controls.enter();
            } else if focus.is_none()
                && steps > 0
                && self.game.expedition.as_ref().is_some_and(|t| {
                    !t.guided
                        && !t.forest.is_empty()
                        && matches!(
                            t.phase,
                            domain::Phase::Trail { .. } | domain::Phase::Forage { .. }
                        )
                })
            {
                // A long travel frame can cross the entire pre-jump cue.
                // Stop on its first slowed tick, then use its own clock.
                for _ in 0..steps {
                    self.game.advance(&self.data, 1)?;
                    if self.game.expedition.as_ref().is_some_and(|t| {
                        t.lantern_window().is_some_and(|(left, _)| {
                            t.lantern_rate(self.rate, left) < f64::from(self.rate)
                        })
                    }) {
                        self.fractional = 0.;
                        break;
                    }
                }
            } else {
                self.game.advance(&self.data, steps)?;
            }
            self.dirty = true;
        }
        if let Some((who, n, old)) = talking
            && self.game.people[&who].talks > n
        {
            if self.panel == Panel::Talk(who) {
                self.panel_age = 0.;
            }
            self.trust_change(who, old);
        }
        if count != self.game.children.len() {
            self.notice("A new voice at home. Open the family book.");
        }
        if let Some(cl) = studying
            && self.game.practice.is_none()
        {
            self.show_class(cl);
        } else if self.game.reading && !reading {
            self.begin_ending();
        } else if self.game.reading != reading {
            self.go(Panel::World);
        }
        self.since_save += dt;
        if before != self.game.sequence || self.since_save >= 2. {
            self.dirty |= before != self.game.sequence;
            self.save();
        }
        Ok(())
    }
}
pub fn advance(
    mut play: ResMut<Play>,
    clock_res: Res<Time<Real>>,
    mut exit: MessageWriter<AppExit>,
) {
    let delta = clock_res.delta_secs().min(0.5);
    let now = play
        .rehearsal_start
        .map(|start| start + play.real_time as u64)
        .unwrap_or_else(clock);
    if let Err(e) = play.progress(delta, now) {
        play.warning = e;
        play.game.paused = play.game.expedition.is_some();
    }
    if play.quit {
        // The last simulation step may have changed the journey again.
        play.quit = play.ready_to_close();
        if play.quit {
            exit.write(AppExit::Success);
        }
    }
}

pub fn walk(
    mut play: ResMut<Play>,
    buttons: Res<ButtonInput<MouseButton>>,
    keys: Res<ButtonInput<KeyCode>>,
    motion: Res<AccumulatedMouseMotion>,
    time: Res<Time<Real>>,
) {
    walk_frame(&mut play, &buttons, &keys, motion.delta, time.delta_secs());
}
pub fn walk_frame(
    state: &mut Play,
    buttons: &ButtonInput<MouseButton>,
    keys: &ButtonInput<KeyCode>,
    motion: Vec2,
    elapsed: f32,
) {
    use KeyCode::*;
    if state.proof
        || state.opening()
        || state.in_field()
        || state.panel != Panel::World
        || state.passage.is_some()
    {
        return;
    }
    let dt = elapsed.min(0.1);
    let axis = |pos, neg| f32::from(keys.pressed(pos) as u8) - f32::from(keys.pressed(neg) as u8);
    let drag = if buttons.pressed(MouseButton::Right) {
        motion * 0.0035
    } else {
        Vec2::ZERO
    };
    let look = state.controls.look;
    let walk = state.controls.walk;
    let w = &mut state.walker;
    w.yaw += look.x * dt * 2.48;
    w.pitch = (w.pitch + look.y * dt * 1.64).clamp(-1.25, 1.15);
    w.yaw += axis(ArrowRight, ArrowLeft) * dt * 2.05 + drag.x;
    w.pitch = (w.pitch + axis(ArrowUp, ArrowDown) * dt * 1.5 - drag.y).clamp(-1.25, 1.15);
    let step =
        Vec3::new(axis(KeyD, KeyA) + walk.x, 0., axis(KeyS, KeyW) - walk.y).clamp_length_max(1.);
    let dir = Quat::from_rotation_y(-w.yaw) * step;
    if dir != Vec3::ZERO
        || drag != Vec2::ZERO
        || look != Vec2::ZERO
        || [ArrowUp, ArrowDown, ArrowRight, ArrowLeft]
            .iter()
            .any(|k| keys.pressed(*k))
    {
        state.intro = 10.;
        state.arrivals = state.arrivals.max(4.0);
    }
    // Leave this path available to the UI's Escape handler. Clearing it
    // here would turn that same press into an idle Back and open a menu.
    if !w.path.is_empty() && keys.just_pressed(Escape) {
        return;
    }
    if dir != Vec3::ZERO {
        w.cancel();
    }
    if !w.path.is_empty() {
        // Carry unused distance through grid points. Looking ahead smooths
        // turns independently of rendering or the length of each grid leg.
        let target = w.path.get(3).or(w.path.back()).copied().unwrap();
        let toward = (target - w.eye).with_y(0.);
        let turn = toward.x.atan2(-toward.z) - w.yaw;
        w.yaw += turn.sin().atan2(turn.cos()) * (1. - (-dt * 6.).exp());
        w.pitch += (-0.065 - w.pitch) * (1. - (-dt * 5.).exp());
        let pace = if w.path.len() > 15 { 7.2 } else { 4.5 };
        let mut budget = pace * elapsed.min(0.35);
        while let Some(&next) = w.path.front() {
            let diff = (next - w.eye).with_y(0.);
            let leg = diff.length();
            if leg <= 0.0001 {
                w.path.pop_front();
                continue;
            }
            let d = budget.min(leg);
            if d <= 0. {
                break;
            }
            let from = w.eye.xz().to_array();
            let to = (w.eye + diff * (d / leg)).xz().to_array();
            let actual = w.geometry.slide(from, to);
            if actual != to {
                w.cancel();
                state.notice("The path is blocked. Walk around it or try again.");
                return;
            }
            w.eye.x = actual[0];
            w.eye.z = actual[1];
            w.stride += d;
            budget -= d;
            if leg <= d {
                w.path.pop_front();
            }
            if w.geometry
                .exits
                .iter()
                .any(|e| e.key == "grove" && e.crossed(from, actual))
            {
                if let Err(e) = state.stair() {
                    state.notice(e);
                }
                return;
            }
            if budget <= 0. {
                break;
            }
        }
        return;
    } else if let Some(i) = w.plot.take() {
        w.face(plots::site(i) + Vec3::Y * 1.12);
        state.open_plot(i);
        return;
    } else if w.site {
        w.face(land::HOUSE + Vec3::Y * 1.05);
        state.go(Panel::ConfirmBuild(Project::Home));
        return;
    } else if w.shore {
        w.face(Vec3::new(0., 0., 0.6));
        state.go(Panel::Pond);
        return;
    } else if w.stair {
        if let Err(e) = state.stair() {
            state.notice(e);
        }
        return;
    } else if let Some(door) = w.door.take() {
        let g = &state.game;
        let in_range = state
            .data
            .world
            .get(g.here())
            .unwrap()
            .exits
            .iter()
            .any(|e| e.key == door && Vec3::from(e.at).xz().distance(w.eye.xz()) <= e.radius);
        if in_range {
            if let Err(e) = state.transact(domain::Command::Travel(door)) {
                state.notice(e);
            }
        } else {
            state.notice("Move a little closer to the gate.");
        }
        return;
    } else if let Some(p) = w.target.take() {
        if let Some(pos) = state.actor_at(p) {
            state
                .walker
                .face(pos + Vec3::Y * if p == Person::Nella { 1.12 } else { 1.35 });
            if pos.xz().distance(state.walker.eye.xz()) < 2.9
                && (p != Person::Nella || state.inside())
            {
                if let Err(e) = state.transact(domain::Command::Focus(p)) {
                    state.notice(e);
                }
            } else if let Err(e) = state.approach(Some(p)) {
                state.notice(e);
            }
        }
        return;
    }
    if dir == Vec3::ZERO {
        return;
    }
    let card = &w.geometry;
    let from = w.eye.xz().to_array();
    let distance = if keys.pressed(ShiftLeft) || state.controls.run {
        7.2
    } else {
        4.5
    };
    let step = distance * dt;
    let point = card.slide(from, (w.eye + dir * step).xz().to_array());
    w.eye.x = point[0];
    w.eye.z = point[1];
    w.stride += Vec2::from(from).distance(point.into());
    if state.game.here() == state.data.home()
        && state.game.built(Project::Home)
        && land::entered(land::SHORE, from, point)
    {
        w.face(crate::presentation::pond::WATER);
        state.go(Panel::Pond);
        return;
    }
    if state.game.here() == state.data.home()
        && state.game.built(Project::Home)
        && let Some(index) = plots::entered(from, point)
    {
        state.open_plot(index);
        return;
    }
    if state.game.here() == state.data.home()
        && state.game.foundation_ready(&state.data)
        && land::entered(land::SITE, from, point)
    {
        w.face(land::HOUSE + Vec3::Y * 1.05);
        state.go(Panel::ConfirmBuild(Project::Home));
        return;
    }
    if card
        .exits
        .iter()
        .any(|e| e.key == "grove" && e.crossed(from, point))
        && let Err(e) = state.stair()
    {
        state.notice(e);
    }
}
/// Mirror Bevy's two-frame close, with a veto after all writers have run.
/// Recheck on the despawn frame too. Winit can deliver several requests per window.
pub fn save_on_close(
    mut commands: Commands,
    mut play: ResMut<Play>,
    mut closing: MessageReader<bevy::window::WindowCloseRequested>,
    windows: Query<
        (
            Entity,
            Has<bevy::window::PrimaryWindow>,
            Has<bevy::window::ClosingWindow>,
        ),
        With<Window>,
    >,
) {
    use bevy::window::ClosingWindow;
    let requests: Vec<_> = closing.read().map(|event| event.window).collect();
    for (window, primary, pending) in &windows {
        if !pending && !requests.contains(&window) {
            continue;
        }
        if primary && !play.ready_to_close() {
            if pending {
                commands.entity(window).remove::<ClosingWindow>();
            }
            continue;
        }
        if pending {
            commands.entity(window).despawn();
        } else {
            commands.entity(window).try_insert(ClosingWindow);
        }
    }
}

#[cfg(all(test, windows))]
mod close_tests;
