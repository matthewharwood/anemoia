//! Travel is a transaction. The old scene and its save survive a bad destination.
use crate::{
    cards::{self, Current, Prepared},
    player::View,
    validation::Run,
};
use anemoia::{
    author,
    story::{Effect, Progress},
    world::{Card, CardId, Catalog, Destination, Scene, Trigger},
};
use bevy::{
    input::InputSystems,
    prelude::*,
    window::{CursorGrabMode, CursorOptions},
};
use std::{path::PathBuf, sync::Arc, time::Instant};

/// Travel and page changes, before input reaches the player.
#[derive(SystemSet, Debug, Clone, Hash, Eq, PartialEq)]
pub struct Advance;

pub fn plugin(app: &mut App) {
    app.add_systems(
        PreUpdate,
        (travel, modal).chain().in_set(Advance).after(InputSystems),
    )
    .add_systems(Update, (interact, cards::layers).chain());
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Page {
    #[default]
    Play,
    Map,
    Editor,
}

#[derive(Resource, Default)]
pub struct Game {
    pub catalog: Arc<Catalog>,
    pub state: Progress,
    pub page: Page,
    /// Opacity of the black cover between cards.
    pub fade: f32,
    pub prompt: String,
    pub hint: String,
    pub notice: String,
    pub error: String,
    pub message_time: f32,
    /// Counts arrivals in this session.
    pub generation: u64,
    /// Presses the use key without a keyboard.
    pub input: bool,
    next: Option<Progress>,
    // A replacement graph stays private until its root can be committed.
    staging: Option<Arc<Catalog>>,
    prepared: Option<Prepared>,
    failed: Option<CardId>,
    prefetch: Option<CardId>,
    previous: Option<Vec2>,
    save_path: Option<PathBuf>,
    /// Frames to hide while temporal effects settle.
    settle: u8,
    /// Unattended captures skip fades, saves and messages.
    fast: bool,
    requested: Option<Instant>,
}
pub fn free(game: Res<Game>) -> bool {
    game.free()
}

/// Captures open the grove. Otherwise use the card named on the command line, or the start.
fn opening(catalog: &Catalog, run: &Run) -> Result<Destination, String> {
    let name = match &run.initial {
        _ if run.automatic() => "grove",
        Some(name) => name,
        None => return Ok(catalog.source().start.clone()),
    };
    let named = |c: &&Card| {
        c.id.to_string() == name
            || c.name.eq_ignore_ascii_case(name)
            || (name.eq_ignore_ascii_case("grove") && c.scene == Scene::Grove)
    };
    let card = catalog.cards().iter().find(named);
    Ok(card
        .ok_or_else(|| format!("No card named {name}"))?
        .destination())
}

impl Game {
    pub fn open(catalog: Catalog, run: &Run) -> Result<Self, String> {
        let save_path = run.save_path();
        let mut state = Progress::default();
        if let Some(path) = save_path.as_ref().filter(|p| p.exists()) {
            state = author::read(path)?;
            state.restore(&catalog)?;
        } else {
            let start = opening(&catalog, run)?;
            let card = start.card;
            state.arrive(start);
            if run.equipped {
                state.apply(card, &[Effect::Equip("Viewing glass".into())]);
            }
        }
        Ok(Self {
            catalog: catalog.into(),
            page: if run.editor() {
                Page::Editor
            } else {
                Page::Play
            },
            fade: 1.,
            next: Some(state),
            save_path,
            fast: run.automatic(),
            requested: Some(Instant::now()),
            ..default()
        })
    }
    pub fn ready(&self) -> bool {
        self.generation > 0 && self.next.is_none() && self.fade == 0.
    }
    pub(crate) fn request_elapsed(&self) -> std::time::Duration {
        self.requested.map(|at| at.elapsed()).unwrap_or_default()
    }
    pub fn free(&self) -> bool {
        self.page == Page::Play && self.ready()
    }
    pub fn say(&mut self, msg: impl Into<String>) {
        self.notice = msg.into();
        self.message_time = 4.25;
    }
    pub fn current(&self) -> Option<CardId> {
        self.state.location.as_ref().map(|p| p.card)
    }
    pub(crate) fn persist(&mut self) {
        if let Some(path) = &self.save_path
            && let Err(e) = author::write(path, &self.state)
        {
            self.error = format!("Could not save · {e}");
            error!("{}", self.error);
        }
    }
    fn request(&mut self, p: Progress) {
        self.prompt.clear();
        self.notice.clear();
        self.hint.clear();
        self.error.clear();
        self.input = false;
        self.next = Some(p);
        self.prefetch = None;
        self.previous = None;
        self.requested = Some(Instant::now());
    }
    #[cfg(feature = "editor")]
    pub fn preview_card(&mut self, catalog: Arc<Catalog>, state: Progress, play: bool) {
        assert!(self.save_path.is_none(), "Previews never save");
        self.staging = Some(catalog);
        self.page = if play { Page::Play } else { Page::Editor };
        self.request(state);
        // Editor edits may replace resources under the same stable card ID.
        if let Some(p) = &mut self.prepared {
            p.id = CardId::nil();
        }
        self.fade = 1.;
    }

    fn tick(&mut self, world: &mut World) {
        let dt = world.resource::<Time<Real>>().delta_secs().min(0.05);
        if self.next.is_none() {
            if self.settle > 0 {
                self.settle -= 1;
            } else {
                self.fade = (self.fade - dt / 0.22).max(0.);
            }
            self.message_time = (self.message_time - dt).max(0.);
        }
        if let Err(message) = self.advance(world, dt) {
            self.abort(world, message);
        }
    }

    /// Prepare the requested card, or a likely one, and enter it once it is black and loaded.
    fn advance(&mut self, world: &mut World, dt: f32) -> Result<(), String> {
        let requested = self.next.as_ref().and_then(|s| s.location.clone());
        let target = requested.as_ref().map(|d| d.card).or(self.prefetch);
        if let Some(stale) = self.prepared.take_if(|p| Some(p.id) != target) {
            stale.cancel(world);
        }
        let Some(target) = target else {
            return Ok(());
        };
        let catalog = self.staging.as_ref().unwrap_or(&self.catalog).clone();
        let card = catalog.get(target).ok_or("Unknown destination")?;
        let prepared = self
            .prepared
            .get_or_insert_with(|| Prepared::load(world, card));
        let Some(destination) = requested else {
            return Ok(());
        };
        self.fade = (self.fade + dt / 0.16).min(1.);
        if !prepared.ready(world)? || self.fade < 1. {
            return Ok(());
        }
        let entry = card.entry(&destination.entry).ok_or("Missing arrival")?;
        if !cards::allow_spawn(card, entry) {
            return Err("Arrival is obstructed".into());
        }

        let start = Instant::now();
        self.prepared.take().unwrap().activate(world, card, entry);
        self.state = self.next.take().unwrap();
        if world.resource::<Run>().exercise() {
            println!(
                "ARRIVE {} [{}] · load and fade {:.1?} · activation {:.1?}",
                card.name,
                self.state.visits(card.id),
                self.request_elapsed(),
                start.elapsed()
            );
        }
        let mut hints = card.hints.iter();
        let hint = hints.find(|hint| self.state.allows(card.id, &hint.when));
        self.hint = hint.map(|hint| hint.text.clone()).unwrap_or_default();
        if self.page == Page::Play && !self.fast && !world.resource::<Run>().lesson_only {
            self.say(format!("{}    /    {}", card.address.label(), card.name));
        }
        self.catalog = catalog;
        self.staging = None;
        self.failed = None;
        self.previous = None;
        self.generation += 1;
        self.persist();
        if self.fast {
            self.fade = 0.;
        } else {
            self.settle = 6;
        }
        Ok(())
    }
    fn abort(&mut self, world: &mut World, message: String) {
        error!("{message}");
        if self.generation == 0 && self.fast {
            crate::fail(&message);
        }
        if let Some(p) = self.prepared.take() {
            self.failed = Some(p.id);
            p.cancel(world);
        }
        self.error = message;
        self.next = None;
        self.staging = None;
        self.prefetch = None;
        self.previous = None;
        self.fade = 0.;
    }
}

fn travel(world: &mut World) {
    world.resource_scope(|world, mut g: Mut<Game>| g.tick(world));
}

fn modal(
    mut g: ResMut<Game>,
    mut view: ResMut<View>,
    keys: Res<ButtonInput<KeyCode>>,
    run: Res<Run>,
    mut cursor: Single<&mut CursorOptions>,
    mut was_modal: Local<bool>,
) {
    if g.ready() && !run.automatic() && !run.lesson_only && view.replay.is_none() {
        let atlas = keys.just_pressed(KeyCode::KeyM);
        let escape = keys.just_pressed(KeyCode::Escape);
        if escape {
            g.error.clear();
        }
        g.page = match g.page {
            Page::Play if atlas => Page::Map,
            Page::Map if atlas || escape => Page::Play,
            page => page,
        };
    }
    let modal = g.page != Page::Play;
    if modal {
        cursor.grab_mode = CursorGrabMode::None;
        cursor.visible = true;
        view.touch = false;
        g.previous = None;
    } else if *was_modal && !(run.exercise() && std::env::var_os("ANEMOIA_HIDE_CHECK").is_some()) {
        cursor.grab_mode = CursorGrabMode::Locked;
        cursor.visible = false;
        view.cut = true;
    }
    *was_modal = modal;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Focus {
    Crossing(usize),
    Passage { index: usize, open: bool },
    Hotspot(usize),
}
#[derive(Default)]
struct Scan {
    focus: Option<Focus>,
    prefetch: Option<CardId>,
    found: bool,
}

/// Resolve the prompt and its action in one pass. A crossed walk threshold
/// always wins. Otherwise, the closest eligible target owns the use key.
fn scan(card: &Card, state: &mut Progress, view: &View, previous: Option<Vec2>) -> Scan {
    let pos = view.position.xz();
    let prev = previous.filter(|_| !view.cut).unwrap_or(pos);
    let mut result = Scan::default();
    let mut best = f32::MAX;
    let mut closest = 6.;
    for (index, e) in card.exits.iter().enumerate() {
        let open = state.allows(card.id, &e.when);
        if !open && e.secret {
            continue;
        }
        let offset = Vec3::from_array(e.at) - view.position;
        // A threshold is a doorway, so eye height does not matter.
        let walk = e.trigger == Trigger::Walk;
        let d = if walk { offset.with_y(0.) } else { offset }.length();
        let dot = offset.normalize_or_zero().dot(view.forward);
        if d < closest && open && dot > -0.25 {
            result.prefetch = Some(e.to.card);
            closest = d;
        }
        if d < e.radius + 1. && (dot > 0.29 || d < e.radius) {
            result.found |= state.discover(card.id, e);
        }
        if open && walk && e.crossed(prev.to_array(), pos.to_array()) {
            result.focus = Some(Focus::Crossing(index));
            return result;
        }
        let reach = e.radius + if walk { 1.3 } else { 0. };
        if d < reach && (dot > 0.25 || d < 0.5) && d < best {
            best = d;
            result.focus = Some(Focus::Passage { index, open });
        }
    }
    for (index, h) in card.hotspots.iter().enumerate() {
        if !state.allows(card.id, &h.when) {
            continue;
        }
        let offset = Vec3::from_array(h.at) - view.position;
        let d = offset.length();
        if d < h.radius && d < best && (offset.dot(view.forward) > 0.38 * d || d < 0.45) {
            best = d;
            result.focus = Some(Focus::Hotspot(index));
        }
    }
    result
}

pub fn interact(
    mut game: ResMut<Game>,
    current: If<Res<Current>>,
    view: Res<View>,
    keys: Res<ButtonInput<KeyCode>>,
    run: Res<Run>,
) {
    game.prompt.clear();
    if !game.free() || view.replay.is_some() || run.automatic() || run.lesson_only {
        game.previous = None;
        if game.next.is_none() {
            game.prefetch = None;
        }
        return;
    }
    let card = &current.card;
    let previous = game.previous.replace(view.position.xz());
    let Scan {
        focus,
        prefetch,
        mut found,
    } = scan(card, &mut game.state, &view, previous);
    game.prefetch = prefetch.filter(|id| Some(*id) != game.failed);
    let use_it = std::mem::take(&mut game.input) || keys.just_pressed(KeyCode::KeyE);
    let passage = match focus {
        Some(Focus::Crossing(index)) => Some(&card.exits[index]),
        Some(Focus::Passage { index, open }) => {
            let e = &card.exits[index];
            let verb = if !open {
                "Locked   ·"
            } else if e.trigger == Trigger::Walk {
                "Walk through   ·"
            } else {
                "E    /   "
            };
            game.prompt = format!("{verb} {}", e.label);
            (open && use_it && e.trigger == Trigger::Use).then_some(e)
        }
        Some(Focus::Hotspot(index)) => {
            let h = &card.hotspots[index];
            if use_it {
                game.state.apply(card.id, &h.effects);
                game.hint.clear();
                game.say(h.message.clone());
                found = true;
            } else {
                game.prompt = format!("E    /    {}", h.label);
            }
            None
        }
        None => None,
    };
    if let Some(exit) = passage
        && let Some(next) = game.state.travel(&game.catalog, &exit.key)
    {
        game.request(next);
    } else if found {
        game.persist();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use anemoia::world::Source;
    #[test]
    fn overlap_prompts_and_vertical_reach_share_one_target() {
        let s: Source = ron::from_str(include_str!("../tests/first-route.ron")).unwrap();
        let mut c = s.cards[0].clone();
        let mut state = Progress::default();
        state.arrive(c.destination());
        let view = View::default();
        c.exits[0].trigger = Trigger::Use;
        c.exits[0].at = [0., 1.35, -1.];
        c.hotspots[0].at = [0., 1.35, -0.85];
        let mut near = c.hotspots[0].clone();
        near.at[2] = -0.65;
        c.hotspots.push(near);
        assert_eq!(
            scan(&c, &mut state, &view, None).focus,
            Some(Focus::Hotspot(2))
        );
        c.hotspots[2].at[1] = 8.;
        assert_eq!(
            scan(&c, &mut state, &view, None).focus,
            Some(Focus::Hotspot(0))
        );
        c.hotspots[0].at[1] = 8.;
        assert_eq!(
            scan(&c, &mut state, &view, None).focus,
            Some(Focus::Passage {
                index: 0,
                open: true
            })
        );
    }
    #[test]
    fn resetting_camera_does_not_walk_through_a_gate() {
        let s: Source = ron::from_str(include_str!("../tests/first-route.ron")).unwrap();
        let mut c = s.cards[0].clone();
        let mut state = Progress::default();
        state.arrive(c.destination());
        let mut view = View::default();
        c.exits[0].at = [0., 1.35, 2.];
        let previous = Some(Vec2::new(0., 4.));
        assert_ne!(
            scan(&c, &mut state, &view, previous).focus,
            Some(Focus::Crossing(0))
        );
        view.cut = false;
        assert_eq!(
            scan(&c, &mut state, &view, previous).focus,
            Some(Focus::Crossing(0))
        );
    }
}
