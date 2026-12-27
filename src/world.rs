//! A sparse, directed graph embedded in two independent maps.
use crate::story::{Condition, Effect, Progress};
use serde::{Deserialize, Serialize};
use std::{
    collections::{HashMap, HashSet, VecDeque},
    num::NonZeroU8,
    path::{Component, Path},
};
use uuid::Uuid;

pub type CardId = Uuid;
pub type Point = [f32; 3];
pub type Cell = (u8, i16, u8);
pub const WORLD_VERSION: u16 = 1;

/// Validated 0..=254.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Axis(u8);
impl TryFrom<u8> for Axis {
    type Error = &'static str;
    fn try_from(x: u8) -> Result<Self, Self::Error> {
        (x < 255)
            .then_some(Self(x))
            .ok_or("X and Z must be in 0..=254")
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum TowerFloor {
    Basement,
    Above(NonZeroU8),
}

/// City and tower cells are separate stacks, so the city has no floor to get wrong.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(try_from = "Cell", into = "Cell")]
pub enum Address {
    City { x: Axis, z: Axis },
    Tower { x: Axis, floor: TowerFloor, z: Axis },
}
impl TryFrom<Cell> for Address {
    type Error = &'static str;
    fn try_from((x, y, z): Cell) -> Result<Self, Self::Error> {
        let (x, z) = (x.try_into()?, z.try_into()?);
        let floor = match y {
            0 => return Ok(Self::City { x, z }),
            -1 => TowerFloor::Basement,
            1..=254 => TowerFloor::Above(NonZeroU8::new(y as u8).unwrap()),
            _ => return Err("Y must be city 0, basement -1, or tower +1..=+254"),
        };
        Ok(Self::Tower { x, floor, z })
    }
}
impl From<Address> for Cell {
    fn from(a: Address) -> Self {
        (a.x(), a.y(), a.z())
    }
}
impl Address {
    pub fn at(x: i32, y: i32, z: i32) -> Option<Self> {
        Self::try_from((x.try_into().ok()?, y.try_into().ok()?, z.try_into().ok()?)).ok()
    }
    pub fn x(self) -> u8 {
        let (Self::City { x, .. } | Self::Tower { x, .. }) = self;
        x.0
    }
    pub fn z(self) -> u8 {
        let (Self::City { z, .. } | Self::Tower { z, .. }) = self;
        z.0
    }
    pub fn y(self) -> i16 {
        match self {
            Self::City { .. } => 0,
            Self::Tower { floor, .. } => match floor {
                TowerFloor::Basement => -1,
                TowerFloor::Above(n) => n.get().into(),
            },
        }
    }
    pub fn is_city(self) -> bool {
        matches!(self, Self::City { .. })
    }
    /// Stack, floor slot, Z and X, one byte each. The basement takes the tower's slot zero.
    pub fn key(self) -> u32 {
        let floor = self.y().max(0) as u8;
        u32::from_be_bytes([u8::from(!self.is_city()), floor, self.z(), self.x()])
    }
    pub fn label(self) -> String {
        match self.y() {
            0 => "City".to_owned(),
            -1 => "Basement".to_owned(),
            y => format!("Tower {y:02}"),
        }
    }
}

#[derive(Debug, Default, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Source {
    pub version: u16,
    pub start: Destination,
    pub cards: Vec<Card>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Card {
    pub id: CardId,
    pub name: String,
    pub address: Address,
    pub scene: Scene,
    #[serde(default)]
    pub bounds: Rect,
    #[serde(default)]
    pub look: Look,
    pub entries: Vec<Entry>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub hints: Vec<Hint>,
    #[serde(default)]
    pub blockers: Vec<Rect>,
    #[serde(default)]
    pub props: Vec<Prop>,
    #[serde(default)]
    pub hotspots: Vec<Hotspot>,
    #[serde(default)]
    pub exits: Vec<Exit>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Scene {
    Grove,
    Studio,
    Glb(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Rect {
    pub min: [f32; 2],
    pub max: [f32; 2],
}
impl Default for Rect {
    fn default() -> Self {
        Self {
            min: [-15.; 2],
            max: [15.; 2],
        }
    }
}
impl Rect {
    pub fn contains(self, x: f32, z: f32) -> bool {
        x >= self.min[0] && x <= self.max[0] && z >= self.min[1] && z <= self.max[1]
    }
    pub fn valid(self) -> bool {
        (0..2).all(|i| {
            self.min[i].is_finite() && self.max[i].is_finite() && self.max[i] - self.min[i] >= 0.01
        })
    }
    pub fn expanded(self, margin: f32) -> Self {
        Self {
            min: self.min.map(|x| x - margin),
            max: self.max.map(|x| x + margin),
        }
    }
    pub fn clamp(self, [mut x, mut z]: [f32; 2]) -> [f32; 2] {
        x = x.clamp(self.min[0], self.max[0]);
        z = z.clamp(self.min[1], self.max[1]);
        [x, z]
    }
    pub fn center(self) -> [f32; 2] {
        std::array::from_fn(|i| (self.min[i] + self.max[i]) * 0.5)
    }
    pub fn size(self) -> [f32; 2] {
        std::array::from_fn(|i| self.max[i] - self.min[i])
    }
    /// Sweep a point along the segment using intersection of X and Z slabs.
    pub fn crosses(self, from: [f32; 2], to: [f32; 2]) -> bool {
        let (mut lo, mut hi) = (0.0_f32, 1.0_f32);
        for i in 0..2 {
            let d = to[i] - from[i];
            if d.abs() < 1e-7 {
                if from[i] < self.min[i] || from[i] > self.max[i] {
                    return false;
                }
            } else {
                let a = (self.min[i] - from[i]) / d;
                let b = (self.max[i] - from[i]) / d;
                lo = lo.max(a.min(b));
                hi = hi.min(a.max(b));
            }
        }
        lo <= hi
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Look {
    pub sky: Point,
    pub ambient: Point,
    pub brightness: f32,
    pub ev: f32,
    pub fov: f32,
    pub fog: [f32; 2],
    pub grade: f32,
    pub aperture: f32,
}
impl Default for Look {
    fn default() -> Self {
        Self {
            sky: [0.08, 0.10, 0.16],
            ambient: [0.85, 0.87, 1.0],
            brightness: 210.,
            ev: 6.6,
            fov: 1.12,
            fog: [8., 32.],
            grade: 0.,
            aperture: 6.3,
        }
    }
}
impl Look {
    fn valid(&self) -> bool {
        let positive = |f: f32| f.is_finite() && f >= 0.;
        (0.2..=2.6).contains(&self.fov)
            && (0.5..=64.).contains(&self.aperture)
            && (0.0..=1.).contains(&self.grade)
            && self.ev.is_finite()
            && positive(self.brightness)
            && [self.sky, self.ambient]
                .as_flattened()
                .iter()
                .all(|f| positive(*f))
            && positive(self.fog[0])
            && self.fog[1].is_finite()
            && self.fog[0] < self.fog[1]
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Hint {
    pub text: String,
    #[serde(default)]
    pub when: Vec<Condition>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Entry {
    /// Link and save identity. Change the display name independently.
    pub key: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pitch: Option<f32>,
    /// Eye position in local metres, yaw in degrees clockwise from -Z.
    pub at: Point,
    #[serde(default)]
    pub yaw: f32,
}
impl Entry {
    pub fn title(&self) -> &str {
        if self.name.trim().is_empty() {
            &self.key
        } else {
            &self.name
        }
    }
    pub fn pitch_radians(&self, scene: &Scene) -> f32 {
        let level = if *scene == Scene::Grove {
            -0.09
        } else {
            -0.035
        };
        self.pitch.map_or(level, f32::to_radians)
    }
}
impl Default for Entry {
    fn default() -> Self {
        Self {
            key: "arrival".into(),
            name: String::new(),
            pitch: None,
            at: [0., 1.35, 0.],
            yaw: 0.,
        }
    }
}
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Destination {
    pub card: CardId,
    pub entry: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Asset {
    Glb(String),
    Block,
    Orb,
    PointLight { lumens: f32, reach: f32 },
    Sound { path: String, volume: f32 },
}
fn one() -> Point {
    [1.; 3]
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Prop {
    pub name: String,
    pub asset: Asset,
    pub at: Point,
    #[serde(default)]
    pub rotation: Point,
    #[serde(default = "one")]
    pub scale: Point,
    #[serde(default = "one")]
    pub tint: Point,
    #[serde(default)]
    pub glow: f32,
    #[serde(default)]
    pub shadows: bool,
    /// Local angular velocity (degrees / second) and vertical amplitude in metres.
    #[serde(default)]
    pub spin: Point,
    #[serde(default)]
    pub bob: f32,
    #[serde(default)]
    pub when: Vec<Condition>,
}
impl Default for Prop {
    fn default() -> Self {
        Self {
            name: "Object".into(),
            asset: Asset::Block,
            at: [0., 0.5, 0.],
            rotation: [0.; 3],
            scale: one(),
            tint: one(),
            glow: 0.,
            shadows: false,
            spin: [0.; 3],
            bob: 0.,
            when: vec![],
        }
    }
}
impl Prop {
    fn valid(&self) -> bool {
        let asset = match &self.asset {
            Asset::Glb(path) => valid_asset(path, "glb"),
            Asset::Sound { path, volume } => {
                valid_asset(path, "ogg") && (0.0..=4.0).contains(volume)
            }
            Asset::PointLight { lumens, reach } => {
                *lumens >= 0. && *reach > 0. && lumens.is_finite() && reach.is_finite()
            }
            Asset::Block | Asset::Orb => true,
        };
        let vectors = [self.at, self.rotation, self.scale, self.tint, self.spin];
        asset
            && vectors.as_flattened().iter().all(|f| f.is_finite())
            && self.glow.is_finite()
            && self.bob.is_finite()
            && self.scale.iter().all(|s| *s > 0.)
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Hotspot {
    pub label: String,
    pub at: Point,
    pub radius: f32,
    #[serde(default)]
    pub when: Vec<Condition>,
    pub effects: Vec<Effect>,
    #[serde(default)]
    pub message: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Trigger {
    Use,
    Walk,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Exit {
    pub key: String,
    pub label: String,
    pub at: Point,
    pub radius: f32,
    pub trigger: Trigger,
    pub to: Destination,
    #[serde(default)]
    pub when: Vec<Condition>,
    #[serde(default)]
    pub effects: Vec<Effect>,
    #[serde(default)]
    pub secret: bool,
}
impl Exit {
    /// An open passage with a fresh key.
    pub fn new(label: impl Into<String>, at: Point, to: Destination) -> Self {
        Self {
            key: Uuid::new_v4().to_string(),
            label: label.into(),
            at,
            radius: 1.6,
            trigger: Trigger::Use,
            to,
            when: vec![],
            effects: vec![],
            secret: false,
        }
    }
    pub fn crossed(&self, from: [f32; 2], to: [f32; 2]) -> bool {
        let d = [to[0] - from[0], to[1] - from[1]];
        let a = [self.at[0] - from[0], self.at[2] - from[1]];
        let t = ((a[0] * d[0] + a[1] * d[1]) / (d[0] * d[0] + d[1] * d[1]).max(f32::EPSILON))
            .clamp(0., 1.);
        (a[0].hypot(a[1]) > self.radius) && (a[0] - d[0] * t).hypot(a[1] - d[1] * t) <= self.radius
    }
}

pub const BODY: f32 = 0.2;
impl Card {
    pub fn blank(address: Address) -> Self {
        Self {
            id: Uuid::new_v4(),
            name: "Untitled".into(),
            address,
            scene: Scene::Studio,
            bounds: Rect::default(),
            look: Look::default(),
            entries: vec![Entry::default()],
            hints: vec![],
            blockers: vec![],
            props: vec![],
            hotspots: vec![],
            exits: vec![],
        }
    }
    pub fn arrival(&self, entry: &Entry) -> Destination {
        Destination {
            card: self.id,
            entry: entry.key.clone(),
        }
    }
    pub fn destination(&self) -> Destination {
        self.arrival(&self.entries[0])
    }
    pub fn entry(&self, key: &str) -> Option<&Entry> {
        self.entries.iter().find(|it| it.key == key)
    }
    pub fn assets(&self) -> impl Iterator<Item = &str> {
        let scene = match &self.scene {
            Scene::Glb(path) => Some(path.as_str()),
            _ => None,
        };
        let props = self.props.iter().filter_map(|it| match &it.asset {
            Asset::Glb(path) | Asset::Sound { path, .. } => Some(path.as_str()),
            _ => None,
        });
        scene.into_iter().chain(props)
    }
    pub fn valid_spawn(&self, [x, _, z]: Point) -> bool {
        let mut walls = self.blockers.iter().map(|r| r.expanded(BODY));
        self.bounds.contains(x, z) && !walls.any(|r| r.contains(x, z))
    }
    // Sweep each axis separately so the viewer can slide along an edge.
    pub fn slide(&self, from: [f32; 2], to: [f32; 2]) -> [f32; 2] {
        let mut point = from;
        let goal = self.bounds.clamp(to);
        for axis in 0..2 {
            let mut trial = point;
            trial[axis] = goal[axis];
            let mut walls = self.blockers.iter().map(|r| r.expanded(BODY));
            if !walls.any(|r| r.crosses(point, trial)) {
                point = trial;
            }
        }
        point
    }
}

pub fn valid_asset(path: &str, extension: &str) -> bool {
    let p = Path::new(path);
    !path.contains(['#', ':', '\\'])
        && p.components()
            .all(|part| matches!(part, Component::Normal(_)))
        && p.extension()
            .and_then(|s| s.to_str())
            .is_some_and(|s| s.eq_ignore_ascii_case(extension))
}

pub fn validate(source: &Source) -> Vec<String> {
    let mut errors = Vec::new();
    if source.version != WORLD_VERSION {
        errors.push(format!("Unsupported world version {}", source.version));
    }
    let cards: HashMap<_, _> = source.cards.iter().map(|c| (c.id, c)).collect();
    if cards.len() != source.cards.len() {
        errors.push("Duplicate card identity".to_string());
    }
    let reachable = |d: &Destination| {
        cards
            .get(&d.card)
            .is_some_and(|c| c.entry(&d.entry).is_some())
    };
    if !reachable(&source.start) {
        errors.push("Game start has no valid arrival".into());
    }
    let mut occupied = HashSet::new();
    for c in &source.cards {
        let mut issue = |msg: &str| errors.push(format!("{} · {}", c.name, msg));
        if c.id.is_nil() || c.name.trim().is_empty() {
            issue("Invalid name or identity");
        }
        if !occupied.insert(c.address.key()) {
            issue("Cell already occupied");
        }
        if !c.bounds.valid() || !c.blockers.iter().all(|r| r.valid()) {
            issue("Invalid boundary");
        }
        if matches!(&c.scene, Scene::Glb(p) if !valid_asset(p,"glb")) {
            issue("Expected a relative .glb path");
        }
        if !c.look.valid() {
            issue("Invalid camera or lighting");
        }
        let mut keys = HashSet::new();
        if c.entries.is_empty() {
            issue("An entry point is required");
        }
        for e in &c.entries {
            if e.key.trim().is_empty() || !keys.insert(&e.key) {
                issue("Missing or duplicate entry key");
            }
            if !c.valid_spawn(e.at)
                || !e.at.into_iter().all(f32::is_finite)
                || !e.yaw.is_finite()
                || e.pitch.is_some_and(|p| !(-88.0..=88.0).contains(&p))
            {
                issue(&format!("Blocked or invalid entry {}", e.key));
            }
        }
        keys.clear();
        let valid_zone = |p: Point, r: f32| {
            p.into_iter().all(f32::is_finite)
                && r > 0.
                && r.is_finite()
                && c.bounds.expanded(r).contains(p[0], p[2])
        };
        let valid_rules = |rules: &[Condition], effects: &[Effect]| {
            rules.iter().all(|r| r.valid(&cards)) && effects.iter().all(Effect::valid)
        };
        for hint in &c.hints {
            if hint.text.trim().is_empty() || !valid_rules(&hint.when, &[]) {
                issue("Invalid arrival hint");
            }
        }
        for e in &c.exits {
            if e.key.trim().is_empty() || !keys.insert(&e.key) {
                issue("Missing or duplicate exit key");
            }
            if !reachable(&e.to) {
                issue(&format!("Exit '{}' has no destination entry", e.label));
            }
            if !valid_zone(e.at, e.radius)
                || !valid_rules(&e.when, &e.effects)
                || e.label.trim().is_empty()
            {
                issue(&format!("Invalid exit '{}'", e.label));
            }
        }
        for h in &c.hotspots {
            if !valid_zone(h.at, h.radius)
                || !valid_rules(&h.when, &h.effects)
                || h.label.trim().is_empty()
            {
                issue(&format!("Invalid hotspot '{}'", h.label));
            }
        }
        for p in &c.props {
            if !p.valid() || !valid_rules(&p.when, &[]) {
                issue(&format!("Invalid prop '{}'", p.name));
            }
        }
    }
    errors
}

/// All references inside the catalog are indices into the immutable source snapshot.
#[derive(Debug, Default)]
pub struct Catalog {
    source: Source,
    by_id: HashMap<CardId, usize>,
    occupied: HashMap<u32, usize>,
    // CSR adjacency, in the same order as the corresponding authored exits.
    starts: Vec<usize>,
    targets: Vec<usize>,
}
impl Catalog {
    pub fn compile(source: Source) -> Result<Self, Vec<String>> {
        let errors = validate(&source);
        if !errors.is_empty() {
            return Err(errors);
        }
        let numbered = source.cards.iter().enumerate();
        let by_id: HashMap<_, _> = numbered.map(|(i, c)| (c.id, i)).collect();
        let mut occupied = HashMap::with_capacity(by_id.len());
        let mut starts = Vec::with_capacity(by_id.len() + 1);
        let mut targets = Vec::new();
        for (i, c) in source.cards.iter().enumerate() {
            occupied.insert(c.address.key(), i);
            starts.push(targets.len());
            targets.extend(c.exits.iter().map(|e| by_id[&e.to.card]));
        }
        starts.push(targets.len());
        Ok(Self {
            source,
            by_id,
            occupied,
            starts,
            targets,
        })
    }
    pub fn source(&self) -> &Source {
        &self.source
    }
    pub fn cards(&self) -> &[Card] {
        &self.source.cards
    }
    pub fn index(&self, id: CardId) -> Option<usize> {
        self.by_id.get(&id).copied()
    }
    pub fn get(&self, id: CardId) -> Option<&Card> {
        self.index(id).map(|i| &self.cards()[i])
    }
    pub fn at(&self, addr: Address) -> Option<&Card> {
        self.occupied.get(&addr.key()).map(|&i| &self.cards()[i])
    }
    pub fn resolve(&self, d: &Destination) -> Option<(&Card, &Entry)> {
        let c = self.get(d.card)?;
        Some((c, c.entry(&d.entry)?))
    }
    pub fn edge_count(&self) -> usize {
        self.targets.len()
    }

    fn search(&self, from: CardId, goal: Option<CardId>, state: Option<&Progress>) -> Vec<usize> {
        let mut parent = vec![usize::MAX; self.cards().len()];
        let Some(start) = self.index(from) else {
            return parent;
        };
        let mut queue = VecDeque::from([start]);
        parent[start] = start;
        while let Some(i) = queue.pop_front() {
            let c = &self.cards()[i];
            if Some(c.id) == goal {
                break;
            }
            for (exit, &j) in c
                .exits
                .iter()
                .zip(&self.targets[self.starts[i]..self.starts[i + 1]])
            {
                if parent[j] != usize::MAX || state.is_some_and(|s| !s.allows(c.id, &exit.when)) {
                    continue;
                }
                parent[j] = i;
                queue.push_back(j);
            }
        }
        parent
    }
    /// Freeze current puzzle state for this search. This is not a puzzle solver.
    pub fn route(&self, from: CardId, to: CardId, state: Option<&Progress>) -> Option<Vec<CardId>> {
        let mut i = self.index(to)?;
        let parent = self.search(from, Some(to), state);
        if parent[i] == usize::MAX {
            return None;
        }
        let mut path = vec![to];
        while parent[i] != i {
            i = parent[i];
            path.push(self.cards()[i].id);
        }
        path.reverse();
        Some(path)
    }
    pub fn disconnected(&self) -> Vec<CardId> {
        self.search(self.source.start.card, None, None)
            .iter()
            .zip(self.cards())
            .filter_map(|(&p, c)| (p == usize::MAX).then_some(c.id))
            .collect()
    }
}
