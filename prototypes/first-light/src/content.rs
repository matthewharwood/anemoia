//! A bundle is compiled as a unit. Readers see the last accepted bundle while
//! editing, never a mixture of a new encounter and an old inventory table.
use crate::domain::*;
use anemoia::{
    author,
    world::{Address, CardId, Catalog, Source},
};
use serde::Deserialize;
use std::{
    collections::{BTreeMap, BTreeSet},
    path::Path,
};

#[derive(Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct Vignette {
    #[serde(default)]
    pub tag: String,
    pub title: String,
    pub text: String,
}
#[derive(Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct Rules {
    pub id: String,
    pub seats: usize,
    pub threshold: u32,
    pub maximum: u32,
    pub conversation: u32,
    pub study_beats: u32,
    pub beat_seconds: u32,
    pub xp_per_level: u32,
    pub level_cap: u32,
    pub growth_bonus: [u32; 5],
    pub costs: BTreeMap<Project, Building>,
    pub items: BTreeMap<String, Item>,
    /// Ordered supply drops. Empty keeps older custom chapters playable.
    #[serde(default)]
    pub trail_gear: Vec<String>,
    pub classes: BTreeMap<Class, Job>,
    pub stat_icons: [String; 8],
    pub families: Vec<(Class, Class, Vec<Class>)>,
    pub recipes: BTreeMap<String, Recipe>,
    pub rim: Stacks,
    pub pond: PondRules,
}
#[derive(Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct PondRules {
    pub values: Stacks,
    pub silver_percent: u8,
    pub gold_percent: u8,
    pub gold_by: u32,
    pub tip: u32,
    pub jokes: BTreeMap<Person, String>,
}
#[derive(Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct Building {
    pub raised: String,
    pub title: String,
    pub detail: String,
    pub cost: Stacks,
    pub requires: Vec<Project>,
    pub flag: String,
    pub icon: String,
}
/// One inventory for packs, city stores, recipes and the pond. Item IDs stay
/// stable in old receipts. The classification is part of the editable bundle.
#[derive(Deserialize, Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum LootKind {
    Junk,
    Equipment,
    Ore,
    Building,
    Gift,
    Material,
    Money,
}
impl LootKind {
    pub fn label(self) -> &'static str {
        match self {
            Self::Junk => "Junk",
            Self::Equipment => "Equipment",
            Self::Ore => "Ores",
            Self::Building => "Building",
            Self::Gift => "Keepsake",
            Self::Material => "Material",
            Self::Money => "Currency",
        }
    }
}
#[derive(Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct Item {
    pub kind: LootKind,
    pub name: String,
    #[serde(default)]
    pub plural: String,
    pub use_text: String,
    pub icon: String,
    #[serde(default)]
    pub slot: Option<Slot>,
    #[serde(default)]
    pub life: u32,
    #[serde(default)]
    pub mana: u32,
    #[serde(default)]
    pub guard: u32,
    #[serde(default)]
    pub power: u32,
    #[serde(default)]
    pub armor: u32,
    #[serde(default)]
    pub speed: u32,
    #[serde(default)]
    pub magic: u32,
}
#[derive(Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct Job {
    pub title: String,
    pub weapon: String,
    pub attack: String,
    pub special: String,
    pub symbols: [String; 3],
    pub base: Stats,
    pub per_level: Stats,
    pub style: String,
    pub icon: String,
    pub opponent: String,
    pub lesson: String,
}
#[derive(Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct Recipe {
    /// Optional processes taught by the artisan when their station opens.
    #[serde(default)]
    pub show_after_build: bool,
    pub cost: Stacks,
    pub workshop: Project,
    pub count: u32,
}
#[derive(Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct Resident {
    pub name: String,
    pub class: Class,
    pub role: String,
    pub project: Project,
    pub avatar: String,
    pub greeting: String,
    pub introduction: String,
    pub together: [String; 2],
    pub outing: [String; 2],
    pub departure: String,
    pub homecoming: String,
    pub favorite: String,
    pub clue: String,
    pub thanks: String,
    pub scenes: Vec<Scene>,
    pub friend: String,
    pub date: String,
    pub echo: [String; 2],
    pub adult_woman: bool,
}
#[derive(Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct Scene {
    pub ask: String,
    pub line: String,
    pub stage: String,
    pub replies: [String; 3],
    pub trust: usize,
    pub answer: String,
    pub neutral: String,
}
#[derive(Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct Travel {
    /// Preserve the original encounter for a save made mid-crossing in v1.
    pub legacy_opening: Wave,
    /// Challenger per clearing, used beyond the first three lanterns.
    pub deeper: Vec<String>,
    #[serde(default)]
    pub scouts: Vec<String>,
    #[serde(default)]
    pub lantern_rest: u32,
    #[serde(default)]
    pub leaders: Option<Leaders>,
    pub routes: BTreeMap<Route, Trail>,
    pub species: BTreeMap<String, Creature>,
    pub offers: Vec<String>,
    pub offer_count: u32,
    pub offer_time: u32,
    pub catch_below: u32,
    pub catch_chance: u32,
    pub catch_time: u32,
    pub gather_time: u32,
    pub repeat_time: u32,
    pub pairings: Vec<(String, String, Vec<String>)>,
}
#[derive(Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct Leaders {
    pub mid: String,
    pub finale: String,
    pub cache_percent: u32,
}
#[derive(Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct Trail {
    pub title: String,
    pub detail: String,
    pub needs: String,
    pub waves: Vec<Wave>,
    pub back: Vec<String>,
    pub clear: String,
    pub lesson: String,
    pub obstacle: String,
}
#[derive(Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct Wave {
    pub door: String,
    pub name: String,
    pub foe: String,
    pub loot: Stacks,
    #[serde(default)]
    pub offer: bool,
    #[serde(default)]
    pub gather: bool,
}
#[derive(Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct Creature {
    pub name: String,
    pub hp: u32,
    pub attack: u32,
    pub interval: u32,
    pub trick: Trick,
    /// An optional authored sequence over the original attack family.
    /// No extra mutable counter is needed. Existing saves carry the turn.
    #[serde(default)]
    pub beats: Vec<Mark>,
    pub hint: String,
    pub powers: Vec<Talent>,
    pub avatar: String,
}
impl Creature {
    pub fn aim(&self, turn: u32) -> Mark {
        if !self.beats.is_empty() {
            return self.beats[turn as usize % self.beats.len()];
        }
        match self.trick {
            Trick::Echo => Mark::Rear,
            Trick::RollCall => Mark::Line,
            Trick::Surge if turn % 2 == 1 => Mark::Sweep,
            _ => Mark::Front,
        }
    }
}
#[derive(Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct Look {
    pub forms: BTreeMap<String, Form>,
}
#[derive(Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct Form {
    pub shape: String,
    pub tint: [u8; 3],
    pub accent: [u8; 3],
    #[serde(default)]
    pub model: Option<String>,
}

pub struct Data {
    pub wood: crate::wood::Wood,
    pub world: Catalog,
    pub story: BTreeMap<Moment, Vignette>,
    pub rules: Rules,
    pub people: BTreeMap<Person, Resident>,
    pub road: Travel,
    pub look: Look,
    pub classes: BTreeMap<(Class, Class), Vec<Class>>,
    pub breeding: BTreeMap<(String, String), Vec<String>>,
}
fn require(ok: bool, message: impl Into<String>) -> Result {
    if ok { Ok(()) } else { Err(message.into()) }
}
pub fn species_pair(a: &str, b: &str) -> (String, String) {
    if a <= b {
        (a.to_owned(), b.to_owned())
    } else {
        (b.to_owned(), a.to_owned())
    }
}
impl Data {
    pub fn load(root: &Path) -> Result<Self> {
        let source: Source = author::read(&root.join("world.ron"))?;
        let world = Catalog::compile(source).map_err(|errors| errors.join("\n"))?;
        let rules: Rules = author::read(&root.join("chapter.ron"))?;
        let people = author::read(&root.join("residents.ron"))?;
        let road: Travel = author::read(&root.join("climbs.ron"))?;
        let look: Look = author::read(&root.join("visuals.ron"))?;
        let mut classes = BTreeMap::new();
        for (a, b, pool) in &rules.families {
            require(
                !pool.is_empty() && classes.insert(pair(*a, *b), pool.clone()).is_none(),
                format!("Empty or repeated class pair {a:?} + {b:?}"),
            )?;
        }
        let mut breeding = BTreeMap::new();
        for (a, b, pool) in &road.pairings {
            require(
                road.species.contains_key(a)
                    && road.species.contains_key(b)
                    && !pool.is_empty()
                    && pool.iter().all(|p| road.species.contains_key(p)),
                format!("Invalid creature recipe {a} + {b}"),
            )?;
            require(
                breeding.insert(species_pair(a, b), pool.clone()).is_none(),
                "Duplicate creature pairing",
            )?;
        }
        let out = Self {
            wood: crate::wood::Wood::load(root)?,
            world,
            story: author::read(&root.join("story.ron"))?,
            rules,
            people,
            road,
            look,
            classes,
            breeding,
        };
        out.validate()?;
        out.wood.validate(&out)?;
        Ok(out)
    }
    pub fn bundled() -> Result<Self> {
        Self::load(&std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("content"))
    }
    pub fn home(&self) -> CardId {
        self.world.source().start.card
    }
    pub fn role_name(&self, cl: Class) -> &str {
        &self.rules.classes[&cl].title
    }
    pub fn name(&self, p: Person) -> &str {
        match p {
            Person::Hero => "You",
            Person::Copper => "Copper",
            other => &self.people[&other].name,
        }
    }
    pub fn goods(&self, s: &Stacks) -> String {
        let names = s
            .iter()
            .filter(|(_, q)| **q > 0)
            .map(|(key, &n)| {
                let item = &self.rules.items[key];
                let noun = if n == 1 || item.plural.is_empty() {
                    &item.name
                } else {
                    &item.plural
                };
                format!("{n} {}", noun.to_lowercase())
            })
            .collect::<Vec<_>>();
        if names.is_empty() {
            "Empty".to_string()
        } else {
            names.join("  ·  ")
        }
    }
    fn check_stacks(&self, stacks: &Stacks) -> Result {
        for (k, q) in stacks {
            require(
                self.rules.items.contains_key(k) && *q > 0 && *q < 1_000_000,
                format!("Check stack {k} × {q}"),
            )?;
        }
        Ok(())
    }
    fn validate(&self) -> Result {
        use Project::*;
        let r = &self.rules;
        let t = &self.road;
        require(
            !r.id.is_empty()
                && (1..=6).contains(&r.seats)
                && r.threshold > 0
                && r.threshold <= r.maximum
                && r.maximum <= 1000,
            "Check party or trust thresholds",
        )?;
        for v in [
            r.conversation,
            r.study_beats,
            r.beat_seconds,
            r.xp_per_level,
            r.level_cap,
            t.offer_time,
            t.gather_time,
            t.catch_time,
            t.repeat_time,
            t.offer_count,
        ] {
            require(
                (1..=3600).contains(&v),
                "Duration, level or count outside 1…3600",
            )?;
        }
        require(
            (1..=99).contains(&t.catch_below) && (1..=100).contains(&t.catch_chance),
            "Invalid catch settings",
        )?;
        require(
            r.growth_bonus[0] > 0
                && r.growth_bonus.windows(2).all(|w| w[0] < w[1])
                && r.growth_bonus[4] <= 100,
            "Growth bonuses must increase",
        )?;
        let pond = &r.pond;
        require(
            pond.values.contains_key("pebble")
                && r.items
                    .get("pebble")
                    .is_some_and(|v| v.kind == LootKind::Junk)
                && pond.values.iter().all(|(k, n)| {
                    (1..=100).contains(n)
                        && r.items
                            .get(k)
                            .is_some_and(|it| !matches!(it.kind, LootKind::Money | LootKind::Ore))
                })
                && u16::from(pond.gold_percent) + u16::from(pond.silver_percent) <= 100
                && pond.gold_percent > 0
                && (2..=100).contains(&pond.gold_by)
                && (1..=1000).contains(&pond.tip)
                && self
                    .people
                    .keys()
                    .all(|p| pond.jokes.get(p).is_some_and(|s| !s.trim().is_empty())),
            "Check pond finds, odds and dialogue",
        )?;
        for &m in Moment::ALL {
            require(
                self.story
                    .get(&m)
                    .is_some_and(|v| !v.title.trim().is_empty() && !v.text.trim().is_empty()),
                format!("Supply text for {m:?}"),
            )?;
        }
        for &a in Class::ALL {
            let job = r
                .classes
                .get(&a)
                .ok_or_else(|| format!("Missing class {a:?}"))?;
            require(
                [
                    &job.weapon,
                    &job.attack,
                    &job.special,
                    &job.title,
                    &job.style,
                ]
                .iter()
                .all(|v| !v.trim().is_empty())
                    && job
                        .symbols
                        .iter()
                        .chain(r.stat_icons.iter())
                        .chain([&job.icon])
                        .all(|v| !v.trim().is_empty())
                    && job.base.iter().all(|v| *v > 0 && *v <= 10000)
                    && job.per_level.iter().all(|v| *v <= 100),
                "Invalid stats",
            )?;
            for &b in Class::ALL {
                require(
                    self.classes.contains_key(&pair(a, b)),
                    format!("Missing {a:?} + {b:?}"),
                )?;
            }
        }
        require(
            self.world.disconnected().is_empty(),
            "The world contains an unreachable card",
        )?;
        for model in ["moth", "dial"] {
            require(
                self.look.forms.contains_key(model),
                format!("Missing practice opponent {model}"),
            )?;
        }
        let mut reached = BTreeSet::new();
        for _ in Project::ALL {
            for (&k, p) in &r.costs {
                if p.requires.iter().all(|b| reached.contains(b)) {
                    reached.insert(k);
                }
                self.check_stacks(&p.cost)?;
            }
        }
        require(
            reached.len() == Project::ALL.len(),
            "Unreachable project or dependency cycle",
        )?;
        let flags: BTreeSet<_> = r.costs.values().map(|p| p.flag.as_str()).collect();
        require(
            flags.len() == r.costs.len()
                && !flags.contains("")
                && r.costs.values().all(|p| !p.raised.trim().is_empty()),
            "Projects require distinct completion flags and a line on completion",
        )?;
        require(
            r.costs[&Home].flag == "home" && r.costs[&Stall].flag == "stall_dry",
            "Street flags do not match world",
        )?;
        for key in [
            "wood", "rock", "herb", "ore", "pebble", "wrap", "wax", "brass", "glass", "lens",
            "tin", "tracing",
        ] {
            require(r.items.contains_key(key), format!("Missing item {key}"))?;
        }
        require(
            t.offers.len() == 3
                && t.offers.iter().all(|k| r.items.contains_key(k))
                && t.offers.iter().collect::<BTreeSet<_>>().len() == 3,
            "Offer needs three distinct items",
        )?;
        for (k, v) in &r.recipes {
            require(
                r.items.contains_key(k) && v.count > 0,
                format!("Missing craft result {k}"),
            )?;
            self.check_stacks(&v.cost)?;
        }
        require(
            r.costs[&Home]
                .cost
                .keys()
                .all(|k| r.items[k].kind == LootKind::Building)
                && ["wood", "rock"]
                    .into_iter()
                    .all(|k| r.costs[&Home].cost.contains_key(k)),
            "Use wood and stone for the house",
        )?;
        require(
            r.trail_gear
                .iter()
                .all(|k| r.items.get(k).is_some_and(|it| it.slot.is_some())),
            "Trail equipment must reference a wearable item",
        )?;
        for v in r.items.values() {
            require(
                v.slot != Some(Slot::Band),
                "Use Ring for a ring. Band is the right hand position.",
            )?;
            require(
                [v.life, v.mana, v.guard, v.power, v.armor, v.magic, v.speed]
                    .iter()
                    .all(|&n| n <= 10_000),
                "Equipment bonus is out of range",
            )?;
            require(
                (v.kind == LootKind::Equipment) == v.slot.is_some(),
                "Check the equipment slot and loot category",
            )?;
            require(
                [v.power, v.speed, v.armor, v.magic]
                    .iter()
                    .all(|k| *k < 1000),
                "Gear value too large",
            )?;
        }
        self.check_stacks(&r.rim)?;
        for p in [Person::Nella, Person::Venn, Person::Sela, Person::Kiva] {
            let resident = self
                .people
                .get(&p)
                .ok_or_else(|| format!("Missing resident {p:?}"))?;
            require(
                !resident.scenes.is_empty()
                    && resident.scenes.iter().all(|s| {
                        s.trust < 3
                            && !s.ask.trim().is_empty()
                            && s.replies.iter().all(|t| !t.is_empty())
                    })
                    && !resident.introduction.trim().is_empty()
                    && resident
                        .together
                        .iter()
                        .chain(resident.outing.iter())
                        .all(|v| !v.trim().is_empty())
                    && !resident.homecoming.trim().is_empty()
                    && r.items.contains_key(&resident.favorite),
                format!("Check conversation and gift for {p:?}"),
            )?;
        }
        require(self.people.len() == 4, "Check the social roster")?;
        for &p in Person::ALL {
            require(
                self.look.forms.contains_key(p.key()),
                format!("Missing visual for {p:?}"),
            )?;
        }
        for (id, form) in &self.look.forms {
            require(
                matches!(
                    form.shape.as_str(),
                    "warden"
                        | "guard"
                        | "lens"
                        | "smith"
                        | "moth"
                        | "snail"
                        | "louse"
                        | "tortoise"
                        | "bell"
                        | "hoursmith"
                        | "orb"
                        | "knell"
                        | "skeleton"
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
                        | "vesper"
                ),
                format!("Unknown visual at {id}"),
            )?;
            if let Some(path) = &form.model {
                require(
                    anemoia::world::valid_asset(path, "glb"),
                    "Invalid model binding",
                )?;
            }
        }
        require(
            t.routes
                .get(&Route::FirstLight)
                .is_some_and(|r| t.deeper.len() == r.waves.len() && t.deeper.len() == 3)
                && t.deeper.iter().all(|s| t.species.contains_key(s)),
            "The deep wood needs three valid opponents",
        )?;
        require(
            t.lantern_rest <= 100
                && (t.scouts.is_empty()
                    || (t.scouts.len() >= 2
                        && t.scouts.iter().enumerate().all(|(i, k)| {
                            t.species.contains_key(k)
                                && !t.scouts[..i].contains(k)
                                && k != &t.routes[&Route::FirstLight].waves[2].foe
                        }))),
            "Check lantern recovery and the pool of distinct forest scouts",
        )?;
        if let Some(leaders) = &t.leaders {
            require(
                t.species.contains_key(&leaders.mid)
                    && t.species.contains_key(&leaders.finale)
                    && leaders.mid != leaders.finale
                    && leaders.cache_percent <= 100
                    && ["coil", "twilight", "polish"]
                        .iter()
                        .all(|k| self.rules.items.contains_key(*k)),
                "Forest leaders must have distinct encounters, available prizes and valid chest odds",
            )?;
        }
        for (id, foe) in &t.species {
            require(
                (1..=1_000_000).contains(&foe.hp)
                    && foe.attack <= 10000
                    && (12..=3600).contains(&foe.interval)
                    && !foe.powers.is_empty()
                    && (foe.beats.is_empty()
                        || (foe.beats.len() <= 4
                            && foe.beats.contains(&Mark::Sweep) == (foe.trick == Trick::Surge)))
                    && self.look.forms.contains_key(id),
                format!("Invalid creature {id}"),
            )?;
        }
        require(
            self.world
                .get(self.home())
                .is_some_and(|c| c.address == Address::at(127, 0, 127).unwrap()),
            "Lantern Ward address changed",
        )?;
        for &route in Route::ALL {
            let trail = t
                .routes
                .get(&route)
                .ok_or_else(|| format!("Missing route {route:?}"))?;
            require(
                !trail.waves.is_empty() && trail.waves.len() <= 64,
                "Empty or overlong crossing",
            )?;
            let mut here = self.home();
            let mut stops = BTreeSet::new();
            for step in &trail.waves {
                require(
                    t.species.contains_key(&step.foe),
                    format!("Unknown foe {}", step.foe),
                )?;
                self.check_stacks(&step.loot)?;
                if !step.door.is_empty() {
                    here = self.door(here, &step.door)?;
                }
                stops.insert(here);
                require(
                    !self.world.get(here).unwrap().address.is_city(),
                    "Fight in town",
                )?;
                if route == Route::Orrery && self.world.get(here).unwrap().address.y() == 2 {
                    require(
                        self.world.get(here).unwrap().hotspots.len() >= 2,
                        "Missing dials",
                    )?;
                }
            }
            for door in &trail.back {
                stops.remove(&here);
                here = self.door(here, door)?;
            }
            require(
                stops.is_empty(),
                format!("{route:?} skips a possible retreat point"),
            )?;
            require(here == self.home(), format!("{route:?} does not lead home"))?;
        }
        for (route, path) in &t.routes {
            for kind in [LootKind::Junk, LootKind::Equipment, LootKind::Ore] {
                require(
                    path.waves.first().is_some_and(|w| {
                        w.loot
                            .iter()
                            .any(|(k, n)| r.items[k].kind == kind && *n >= 2)
                    }),
                    format!(
                        "{route:?} needs enough {} for an unattended return",
                        kind.label()
                    ),
                )?;
            }
        }
        let light = &t.routes[&Route::FirstLight];
        require(
            light.clear == "first_light"
                && light.needs.is_empty()
                && r.costs[&Home].requires.is_empty(),
            "The first climb must open the home without prerequisites",
        )?;
        require(
            light.waves.len() >= 3
                && light.waves[0].door == t.legacy_opening.door
                && light.waves[1..].iter().all(|w| w.door.is_empty())
                && t.species.contains_key(&t.legacy_opening.foe),
            "The forest needs an entrance, two bends and a compatible original crossing",
        )?;
        self.check_stacks(&t.legacy_opening.loot)?;
        let mut first = Stacks::new();
        for w in &light.waves {
            for (k, n) in &w.loot {
                *first.entry(k.clone()).or_default() += *n;
            }
        }
        for (k, n) in &r.costs[&Home].cost {
            require(
                first.get(k).copied().unwrap_or_default() / 2 >= *n,
                "Unattended first return must fund the first house",
            )?;
        }
        // Run the real first
        // crossing from a fresh profile before publishing a new data bundle.
        let mut start = Game::new(self, 7, 0);
        start.apply(self, Command::Depart(Route::FirstLight, false))?;
        start.advance(self, HZ * 300)?;
        require(
            start.reading && start.has("first_light"),
            "A fresh Warden could not finish the unattended first crossing within five minutes",
        )?;
        start.apply(self, Command::Dismiss)?;
        start.apply(self, Command::Build(Home))?;
        require(
            start.rescue_due
                && !start.present(self, Person::Nella)
                && !start.present(self, Person::Venn),
            "The first house must offer a rescue before the travellers arrive",
        )?;
        start.apply(self, Command::Delve(false))?;
        for _ in 0..crate::HZ * 90 {
            if start.expedition.as_ref().is_none_or(|e| e.wins > 0) {
                break;
            }
            start.advance(self, 1)?;
        }
        start.apply(self, Command::Retreat)?;
        require(
            start.receipts.front().is_some_and(|r| r.rescued)
                && start.present(self, Person::Nella)
                && start.present(self, Person::Venn),
            "Both travellers must arrive after the first rescue",
        )?;
        Ok(())
    }
    pub fn door(&self, from: CardId, key: &str) -> Result<CardId> {
        self.world
            .get(from)
            .and_then(|c| c.exits.iter().find(|e| e.key == key))
            .map(|e| e.to.card)
            .ok_or_else(|| format!("No exit {key} on {from}"))
    }
}
