//! Non-shipping editor. All preview and playtest requests use the game's loader.
mod canvas;
mod check;
mod inspector;
#[cfg(test)]
mod tests;
mod workspace;

use crate::{
    cards::{self, Current},
    grove::terrain,
    map::{
        self, Atlas, BLUE, Chart, DEEP, GOLD, LINE, MUTED, NIGHT, PAPER, PINK, SKY, button, region,
        tag,
    },
    player::View,
    runtime::{Game, Page},
    validation::Run,
};
use anemoia::{
    author::{self, History},
    story::{Condition, Effect, Progress},
    world::{
        self, Address, Asset as Kind, Card, CardId, Catalog, Destination, Entry, Exit, Hotspot,
        Point, Prop, Rect as Bounds, Scene as Setting, Source, Trigger,
    },
};
use bevy::{
    prelude::*,
    window::{FileDragAndDrop, WindowCloseRequested},
};
use bevy_egui::{
    EguiContexts, EguiPrimaryContextPass,
    egui::{
        self, Align2, Color32 as Ink, FontId, Pos2, Rect as Box2, RichText, Stroke, StrokeKind, Ui,
        pos2, vec2,
    },
};
use std::{
    collections::HashMap,
    path::{Path, PathBuf},
    sync::Arc,
    time::{Duration, Instant},
};

pub fn plugin(app: &mut App) {
    let run = app.world().resource::<Run>();
    if !run.editor() {
        return;
    }
    let check = run.editor_check();
    let source = app.world().resource::<Game>().catalog.source().clone();
    let studio = Studio::new(source, run.world_path());
    app.insert_resource(studio)
        .add_systems(Update, (drop_asset, close_studio))
        .add_systems(
            EguiPrimaryContextPass,
            (workspace::draw, confirm_close).chain(),
        );
    if check {
        app.add_systems(Last, check::exercise);
    }
}

#[derive(PartialEq, Eq, Clone, Copy, Debug, Default)]
enum Tab {
    #[default]
    Stack,
    Floor,
    Layout,
    Scene,
}
impl Tab {
    fn map(self) -> bool {
        matches!(self, Self::Floor | Self::Stack)
    }
}

/// A selected part of the card, or the tool that adds one.
#[derive(PartialEq, Eq, Hash, Clone, Copy, Debug, Default)]
enum Item {
    #[default]
    Card,
    Bounds,
    Entry(usize),
    Block(usize),
    Prop(usize),
    Hotspot(usize),
    Exit(usize),
}
impl Item {
    /// Everything with a position, in drawing order.
    fn all(c: &Card) -> impl Iterator<Item = Self> {
        let list = |count: usize, item: fn(usize) -> Self| (0..count).map(item);
        list(c.blockers.len(), Self::Block)
            .chain(list(c.props.len(), Self::Prop))
            .chain(list(c.entries.len(), Self::Entry))
            .chain(list(c.hotspots.len(), Self::Hotspot))
            .chain(list(c.exits.len(), Self::Exit))
    }
    fn kind(self) -> &'static str {
        match self {
            Self::Card => "Card",
            Self::Bounds => "Walkable bounds",
            Self::Entry(_) => "Entry",
            Self::Block(_) => "Blocker",
            Self::Prop(_) => "Prop",
            Self::Hotspot(_) => "Hotspot",
            Self::Exit(_) => "Exit",
        }
    }
    fn title(self, c: &Card) -> String {
        match self {
            Self::Card => c.name.clone(),
            Self::Bounds => self.kind().into(),
            Self::Entry(i) => c.entries[i].title().into(),
            Self::Block(i) => format!("Blocker {}", i + 1),
            Self::Prop(i) => c.props[i].name.clone(),
            Self::Hotspot(i) => c.hotspots[i].label.clone(),
            Self::Exit(i) => c.exits[i].label.clone(),
        }
    }
    fn valid(self, c: &Card) -> bool {
        matches!(self, Self::Card | Self::Bounds) || self.point(c).is_some()
    }
    fn point(self, c: &Card) -> Option<Point> {
        Some(match self {
            Self::Card | Self::Bounds => return None,
            Self::Entry(i) => c.entries.get(i)?.at,
            Self::Prop(i) => c.props.get(i)?.at,
            Self::Hotspot(i) => c.hotspots.get(i)?.at,
            Self::Exit(i) => c.exits.get(i)?.at,
            Self::Block(i) => {
                let [x, z] = c.blockers.get(i)?.center();
                [x, 0., z]
            }
        })
    }
    fn place(self, c: &mut Card, [x, z]: [f32; 2]) {
        let at = match self {
            Self::Card | Self::Bounds => return,
            Self::Entry(i) => &mut c.entries[i].at,
            Self::Prop(i) => &mut c.props[i].at,
            Self::Hotspot(i) => &mut c.hotspots[i].at,
            Self::Exit(i) => &mut c.exits[i].at,
            Self::Block(i) => {
                let [w, d] = c.blockers[i].size();
                c.blockers[i] = Bounds {
                    min: [x - w / 2., z - d / 2.],
                    max: [x + w / 2., z + d / 2.],
                };
                return;
            }
        };
        (at[0], at[2]) = (x, z);
    }
    fn remove(self, c: &mut Card) {
        match self {
            Self::Card | Self::Bounds => {}
            Self::Entry(i) => drop(c.entries.remove(i)),
            Self::Block(i) => drop(c.blockers.remove(i)),
            Self::Prop(i) => drop(c.props.remove(i)),
            Self::Hotspot(i) => drop(c.hotspots.remove(i)),
            Self::Exit(i) => drop(c.exits.remove(i)),
        }
    }
}

/// Story state that a preview starts from.
#[derive(Default)]
struct Trial {
    arrival: usize,
    visits: u32,
    item: String,
    flag: String,
}

#[derive(Resource, Default)]
struct Studio {
    source: Source,
    history: History,
    path: PathBuf,
    /// The file as last read or written, to notice edits made elsewhere.
    saved: Option<String>,
    dirty: bool,

    // Derived from the document by `refresh`.
    indexed: HashMap<CardId, usize>,
    chart: Chart,
    catalog: Option<Arc<Catalog>>,
    diagnostics: Vec<String>,
    filter: String,
    filtered: Vec<usize>,
    route_from: Option<CardId>,

    selected: CardId,
    item: Item,
    tab: Tab,
    tool: Option<Item>,
    /// The exit waiting for a destination.
    picking: Option<usize>,
    /// A drag in progress, shown before it is committed.
    draft: Option<Card>,
    return_entry: String,
    atlas: Atlas,
    layout: canvas::Layout,
    cam: canvas::Rig,
    markers: bool,
    library: Vec<String>,
    status: String,
    ask_delete: bool,
    ask_close: bool,

    trial: Trial,
    /// When the live scene should catch up with the document.
    reload: Option<Instant>,
}

fn library(dir: &Path, base: &Path, items: &mut Vec<String>) {
    for item in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let path = item.path();
        if path.is_symlink() {
            continue;
        }
        if path.is_dir() {
            library(&path, base, items);
        } else if let Ok(rel) = path.strip_prefix(base) {
            let name = rel.to_string_lossy();
            if world::valid_asset(&name, "glb") || world::valid_asset(&name, "ogg") {
                items.push(name.into_owned());
            }
        }
    }
}

impl Studio {
    fn new(source: Source, path: PathBuf) -> Self {
        let grove = source.cards.iter().find(|c| c.scene == Setting::Grove);
        let first = grove.unwrap_or(&source.cards[0]);
        let mut atlas = Atlas::default();
        atlas.focus(first.address);
        let root = author::assets_root();
        let mut assets = vec![];
        library(&root, &root, &mut assets);
        assets.sort();
        let mut studio = Self {
            selected: first.id,
            source,
            atlas,
            saved: std::fs::read_to_string(&path).ok(),
            path,
            library: assets,
            status: "Select a card or switch to Floor to draw a new one.".into(),
            trial: Trial {
                visits: 1,
                ..default()
            },
            markers: true,
            ..default()
        };
        studio.refresh();
        studio
    }
    /// The index can lag behind an edit in progress, so its answer is checked.
    fn find(&self, id: CardId) -> Option<&Card> {
        let cards = &self.source.cards;
        let indexed = self.indexed.get(&id).and_then(|&i| cards.get(i));
        indexed
            .filter(|c| c.id == id)
            .or_else(|| cards.iter().find(|c| c.id == id))
    }
    /// Whether the game starts here or any exit leads here.
    fn linked(&self, arrival: &Destination) -> bool {
        let mut exits = self.source.cards.iter().flat_map(|c| &c.exits);
        self.source.start == *arrival || exits.any(|e| e.to == *arrival)
    }
    fn card(&self) -> &Card {
        self.find(self.selected).expect("Editor selection")
    }
    fn filter_sites(&mut self) {
        let filter = self.filter.to_lowercase();
        let sites = &self.chart.sites;
        self.filtered = (0..sites.len())
            .filter(|&i| filter.is_empty() || sites[i].name.to_lowercase().contains(&filter))
            .collect();
        self.filtered
            .sort_unstable_by_key(|&i| sites[i].address.key());
    }
    /// Validate and compile once per edit. Previews reuse the result.
    fn refresh(&mut self) {
        let numbered = self.source.cards.iter().enumerate();
        self.indexed = numbered.map(|(i, c)| (c.id, i)).collect();
        self.chart = Chart::build(&self.source, None);
        self.filter_sites();
        let compiled = Catalog::compile(self.source.clone());
        self.diagnostics = compiled.as_ref().err().cloned().unwrap_or_default();
        self.diagnostics
            .extend(cards::validate_assets(&self.source, false));
        self.catalog = compiled
            .ok()
            .filter(|_| self.diagnostics.is_empty())
            .map(Arc::new);
        if let Some(catalog) = &self.catalog {
            self.chart.disconnected = catalog.disconnected().into_iter().collect();
            let route = self
                .route_from
                .and_then(|from| catalog.route(from, self.selected, None));
            self.chart.set_route(route.unwrap_or_default());
        }
    }

    /// Commit one card, or say why not.
    fn put(&mut self, c: Card) -> bool {
        let result = self.history.put(&mut self.source, c);
        result.map_err(|e| self.status = e).is_ok()
    }
    /// Follow up on any change to the document.
    fn changed(&mut self) {
        if self.find(self.selected).is_none() {
            self.selected = self.source.start.card;
            self.item = Item::Card;
            self.atlas.focus(self.card().address);
        }
        if !self.item.valid(self.card()) {
            self.item = Item::Card;
        }
        self.trial.arrival = self.trial.arrival.min(self.card().entries.len() - 1);
        self.dirty = true;
        self.ask_delete = false;
        self.reload = Some(Instant::now() + Duration::from_millis(230));
        self.refresh();
    }
    fn modify(&mut self, c: Card) {
        if self.card() == &c {
            return;
        }
        let moved = self.card().address != c.address;
        if self.put(c) {
            if moved {
                self.atlas.focus(self.card().address);
            }
            self.changed();
        }
    }
    fn undo(&mut self, redo: bool) {
        let changed = if redo {
            self.history.redo(&mut self.source)
        } else {
            self.history.undo(&mut self.source)
        };
        if changed {
            self.item = Item::Card;
            self.picking = None;
            self.draft = None;
            self.atlas.empty = None;
            self.tool = None;
            self.changed();
            self.atlas.focus(self.card().address);
            self.status = if redo { "Redid edit" } else { "Undid edit" }.into();
        }
    }

    fn select(&mut self, id: CardId) {
        let Some(chosen) = self.find(id) else {
            return;
        };
        let (to, name) = (chosen.destination(), chosen.name.clone());
        if let Some(i) = self.picking.take() {
            let mut c = self.card().clone();
            if let Some(exit) = c.exits.get_mut(i) {
                exit.to = to;
                self.item = Item::Exit(i);
                self.status =
                    format!("Linked to {name}. Choose the arrival point in the inspector.");
                self.modify(c);
            }
            self.atlas.focus(self.card().address);
            self.switch(Tab::Layout);
            return;
        }
        self.selected = id;
        self.item = Item::Card;
        self.tool = None;
        self.draft = None;
        self.ask_delete = false;
        self.trial.arrival = 0;
        self.trial.visits = 1;
        self.return_entry.clear();
        self.layout = default();
        self.cam = default();
        self.atlas.empty = None;
        self.atlas.focus(self.card().address);
        self.reload = Some(Instant::now());
        if self.route_from.is_some() {
            self.refresh();
        }
    }
    fn switch(&mut self, t: Tab) {
        self.tab = t;
        self.atlas.stacked = t == Tab::Stack;
        self.tool = None;
        self.draft = None;
        self.layout.drag = None;
        if !t.map() {
            self.atlas.empty = None;
            self.picking = None;
        }
        if t == Tab::Scene {
            self.reload = Some(Instant::now());
        }
    }
    fn change_level(&mut self, y: i16) {
        let a = self.card().address;
        let Some(next) = Address::at(a.x() as i32, y as i32, a.z() as i32) else {
            return;
        };
        self.atlas.level = y;
        let site = self.chart.at(next).map(|site| site.id);
        self.atlas.empty = site.is_none().then_some(next);
        if let Some(id) = site.filter(|id| self.picking.is_none() && *id != self.selected) {
            self.select(id);
        }
        if !self.tab.map() {
            self.switch(Tab::Floor);
        }
    }

    /// The chosen empty cell, or the nearest one on this floor. Ties go to the right.
    fn free_cell(&self) -> Option<Address> {
        let at = self.card().address;
        let vacant = |a: &Address| self.chart.at(*a).is_none();
        let cells = (0..255).flat_map(|x| (0..255).map(move |z| (x, z)));
        let nearest = cells
            .filter_map(|(x, z)| Address::at(x, self.atlas.level as i32, z))
            .filter(vacant)
            .min_by_key(|a| {
                let (dx, dz) = (a.x() as i32 - at.x() as i32, a.z() as i32 - at.z() as i32);
                (dx * dx + dz * dz, -dx)
            });
        self.atlas.empty.filter(vacant).or(nearest)
    }
    fn create(&mut self, duplicate: bool) {
        let Some(address) = self.free_cell() else {
            self.status = "This floor is full".into();
            return;
        };
        let mut c = Card::blank(address);
        let id = c.id;
        if duplicate {
            let original = self.card().clone();
            c = Card {
                id,
                address,
                name: format!("{} copy", original.name),
                exits: vec![],
                ..original
            };
        }
        if !self.put(c) {
            return;
        }
        self.picking = None;
        self.select(id);
        self.changed();
        self.status = if duplicate {
            "Duplicated the scene with a new identity and no outgoing links."
        } else {
            "New card. Choose a template or drop a Blender GLB."
        }
        .into();
    }
    /// Use a layout tool at a point on the floor.
    fn add(&mut self, tool: Item, [x, z]: [f32; 2]) {
        let mut c = self.card().clone();
        let floor = if c.scene == Setting::Grove {
            terrain::floor(x, z)
        } else {
            0.
        };
        let above = |height: f32| [x, floor + height, z];
        self.item = match tool {
            Item::Prop(_) => {
                let i = c.props.len();
                c.props.push(Prop {
                    name: format!("Prop {}", i + 1),
                    at: above(0.5),
                    ..default()
                });
                Item::Prop(i)
            }
            Item::Exit(_) => {
                // A new passage is invalid until its destination is chosen.
                let nowhere = Destination::default();
                c.exits.push(Exit::new("Passage", above(1.35), nowhere));
                Item::Exit(c.exits.len() - 1)
            }
            Item::Entry(_) => {
                let i = c.entries.len();
                let mut keys = (i + 1..).map(|n| format!("arrival-{n}"));
                c.entries.push(Entry {
                    key: keys.find(|key| c.entry(key).is_none()).unwrap(),
                    at: above(1.33),
                    ..default()
                });
                Item::Entry(i)
            }
            Item::Hotspot(_) => {
                let i = c.hotspots.len();
                c.hotspots.push(Hotspot {
                    label: "Examine".into(),
                    at: above(1.),
                    radius: 1.65,
                    when: vec![],
                    effects: vec![Effect::Remember(format!("examined-{i}"))],
                    message: String::new(),
                });
                Item::Hotspot(i)
            }
            Item::Card | Item::Bounds | Item::Block(_) => return,
        };
        self.tool = None;
        self.modify(c);
    }
    fn import(&mut self, path: &Path) -> Result<(), String> {
        let ext = path.extension().and_then(|s| s.to_str()).unwrap_or("");
        let ext = ext.to_ascii_lowercase();
        if !matches!(ext.as_str(), "glb" | "ogg") {
            return Err("Drop a self-contained GLB or Ogg sound".into());
        }
        let bytes = std::fs::read(path).map_err(|e| e.to_string())?;
        let stem = path.file_stem().unwrap_or_default().to_string_lossy();
        let stem = stem.replace(|c: char| !c.is_ascii_alphanumeric() && c != '-', "_");
        let id = CardId::new_v4().simple().to_string();
        let file = format!("imports/{stem}-{}.{ext}", &id[..8]);
        author::validate_media(&file, &bytes)?;
        author::atomic(&author::assets_root().join(&file), &bytes).map_err(|e| e.to_string())?;
        self.library.push(file.clone());
        self.library.sort();
        let mut c = self.card().clone();
        let volume = 0.35;
        let asset = match ext.as_str() {
            "ogg" => Kind::Sound { path: file, volume },
            _ => Kind::Glb(file),
        };
        match (self.item, asset) {
            (Item::Prop(i), asset) => c.props[i].asset = asset,
            (_, Kind::Glb(path)) => c.scene = Setting::Glb(path),
            (_, asset) => {
                self.item = Item::Prop(c.props.len());
                c.props.push(Prop {
                    name: stem.clone(),
                    asset,
                    ..default()
                });
            }
        }
        self.modify(c);
        self.status = format!("Imported {stem}");
        Ok(())
    }

    /// Save the document and report the outcome in the status bar.
    fn save(&mut self) -> Result<(), String> {
        let result = self.write();
        self.status = match &result {
            Ok(()) => "Saved world.ron".into(),
            Err(e) => e.clone(),
        };
        result
    }
    fn write(&mut self) -> Result<(), String> {
        self.refresh();
        let strict = || {
            cards::validate_assets(&self.source, true)
                .into_iter()
                .next()
        };
        if let Some(e) = self.diagnostics.first().cloned().or_else(strict) {
            return Err(e);
        }
        if self.saved != std::fs::read_to_string(&self.path).ok() {
            return Err("World changed on disk. Reopen the editor to avoid overwriting it.".into());
        }
        author::write(&self.path, &self.source)?;
        self.saved = std::fs::read_to_string(&self.path).ok();
        self.dirty = false;
        Ok(())
    }
    /// Show the document in the live scene, or play from the selected card.
    fn load(&mut self, game: &mut Game, play: bool) {
        self.reload = None;
        let Some(catalog) = self.catalog.clone() else {
            self.status = self.diagnostics[0].clone();
            return;
        };
        let card = self.card();
        let entry = card.entries[self.trial.arrival].clone();
        let scene = card.scene.clone();
        let id = card.id;
        let mut progress = Progress::default();
        progress.arrive(card.arrival(&entry));
        progress.history.get_mut(&id).unwrap().visits = self.trial.visits;
        for (value, effect) in [
            (&self.trial.item, Effect::Equip as fn(String) -> Effect),
            (&self.trial.flag, Effect::Set),
        ] {
            if !value.trim().is_empty() {
                progress.apply(id, &[effect(value.clone())]);
            }
        }
        game.preview_card(catalog, progress, play);
        self.cam.reset_if_needed(id, &entry, &scene);
        self.status = if play {
            "Playtest sandbox"
        } else {
            "Preview updated"
        }
        .into();
    }
}

fn close_studio(
    mut close: MessageReader<WindowCloseRequested>,
    mut ed: ResMut<Studio>,
    mut game: ResMut<Game>,
    mut exit: MessageWriter<AppExit>,
) {
    if close.read().count() == 0 {
        return;
    }
    if !ed.dirty {
        exit.write(AppExit::Success);
        return;
    }
    if game.page != Page::Editor {
        ed.load(&mut game, false);
    }
    ed.ask_close = true;
}
fn confirm_close(
    mut contexts: EguiContexts,
    mut ed: ResMut<Studio>,
    mut exit: MessageWriter<AppExit>,
) -> Result {
    if !ed.ask_close {
        return Ok(());
    }
    let modal = egui::Modal::new("close studio".into()).show(contexts.ctx_mut()?, |ui| {
        ui.set_width(375.);
        ui.heading("Save your changes?");
        ui.label(format!(
            "Your edits to {} are still in Studio.",
            ed.path.file_name().unwrap_or_default().to_string_lossy()
        ));
        ui.add_space(9.);
        ui.horizontal(|ui| {
            if button(ui, "Keep editing", false).clicked() {
                ed.ask_close = false;
            }
            if button(ui, "Discard", false).clicked() {
                exit.write(AppExit::Success);
            }
            if button(ui, "Save and close", true).clicked() {
                if ed.save().is_ok() {
                    exit.write(AppExit::Success);
                } else {
                    ed.ask_close = false;
                }
            }
        });
    });
    if modal.should_close() {
        ed.ask_close = false;
    }
    Ok(())
}
fn drop_asset(
    mut events: MessageReader<FileDragAndDrop>,
    mut editor: ResMut<Studio>,
    game: Res<Game>,
) {
    for event in events.read() {
        if let FileDragAndDrop::DroppedFile { path_buf, .. } = event
            && game.page == Page::Editor
            && let Err(e) = editor.import(path_buf)
        {
            editor.status = e;
        }
    }
}
