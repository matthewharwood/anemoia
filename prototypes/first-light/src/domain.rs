//! Values that can outlive any one Bevy scene, frame, or session.
use anemoia::{story::Progress, world::CardId};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet, VecDeque};

pub const HZ: u32 = 60;
pub const PARRY_WINDOW: u32 = 38;
pub const WAIT: u64 = 600;
pub const STATS: [&str; 5] = ["HP", "MP", "Speed", "Physical attack", "Magick attack"];
pub type Stats = [u32; 5];
pub type Stacks = BTreeMap<String, u32>;
pub type Result<T = ()> = std::result::Result<T, String>;

/// A guaranteed Auto opening compared with one Strike before the next hit.
/// This is a view of public damage bounds, never a saved or sampled roll.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StrikeOutlook {
    MaySkip,
    Earlier {
        auto: u32,
        after: u32,
        timed_only: bool,
        certain: bool,
    },
}

macro_rules! keys {
    ($name:ident { $($id:ident),+ }) => {
        #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
        pub enum $name { $($id),+ }
        impl $name {
            pub const ALL:&'static [Self] = &[$(Self::$id),+];
            pub const fn key(self)->&'static str{match self { $(Self::$id=>stringify!($id)),+ }}
        }
    };
}
// Stable keys of the streets reflected in the forest. Saves store the
// street and the authored stop, never an offset into a menu or a mesh.
keys!(Street {
    Post,
    Mill,
    Apiary,
    Ferry,
    Orchard,
    Inn,
    Laundry,
    Kiln,
    Train,
    Weaver,
    Bridge,
    Bakery,
    Tower,
    Chime,
    Canal,
    Stage,
    Archive,
    Hothouse,
    Crane,
    Quarry,
    Clock,
    Rookery,
    Clinic,
    Harbor,
    Observatory,
    Harp,
    Lock,
    Windmill,
    Foundry,
    Theatre,
    Aqueduct,
    Carousel,
    Mirror,
    Lighthouse,
    School,
    Window
});
keys!(Boon {
    Mantle,
    Rampart,
    Cover,
    Spring,
    Tonic,
    Fire,
    Opening,
    Pursuit,
    Root,
    Aegis,
    Fleet,
    Spark,
    Snare,
    Volley,
    Veil,
    Might,
    Bloom,
    Mercy
});
keys!(Signal {
    Lantern,
    Pick,
    Parry,
    Strike,
    Seam,
    Catch,
    Cast,
    Block,
    Wound,
    Flank,
    Second,
    Opening,
    Finish,
    Under,
    Left,
    Right,
    Straight,
    Repeat,
    Change,
    Group,
    Alone,
    Storm,
    Escort
});

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Stop {
    pub street: Street,
    pub step: u8,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Memory {
    pub stop: Stop,
    // A fork can substitute a reachable objective. The journal must show
    // what the traveller actually had, even after a later content reload.
    #[serde(default)]
    pub rule: Option<(Signal, Boon)>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub offers: Option<[Boon; 3]>,
    #[serde(default)]
    pub benefit: Option<Boon>,
    pub way: Turn,
    pub chosen: bool,
    pub lit: bool,
    pub trip: u64,
    pub floor: u32,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TrailStory {
    pub stop: Stop,
    /// Resolved attacks, unlike the enemy's turn counter which includes
    /// attacks that Flash cancels outright. A surge is still just one blow.
    #[serde(default)]
    pub blows: u32,
    // Save the offers as shown. MP can change before the journal is opened.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub offers: Option<[Boon; 3]>,
    // Freeze the effect on commitment so neither reload nor content
    // hot-swap can apply it twice or silently exchange the active boon.
    pub benefit: Option<Boon>,
    pub call: Signal,
    pub reward: Boon,
    pub lit: bool,
    pub prior: Option<Turn>,
}

keys!(Moment {
    Foundation,
    Reflection,
    Travelers,
    DryCounter,
    StreetRain,
    Tea,
    Garden,
    Homeward,
    NewArrival,
    FindNella,
    FindVenn,
    Recruit,
    FundedWheel,
    NeedWax,
    ReturnDial,
    FirstDial,
    FitLivingLight,
    DryStall,
    FindSela,
    DressForFlood,
    UnderRoof,
    SchoolOpens,
    SpareRoom,
    LifeTogether,
    WindowCloses
});
keys!(Person {
    Hero,
    Nella,
    Venn,
    Sela,
    Copper,
    Kiva
});
keys!(Class {
    Warden,
    Lensmaker,
    Guard,
    Bellweaver,
    Chimeguard,
    Ranger,
    Rogue,
    Mage
});
keys!(Project {
    Home,
    Glassworks,
    Stall,
    Keeper,
    Bedroom,
    Apiary,
    Weavery,
    Orchard,
    Stable,
    Herbary
});
keys!(Slot {
    Tool,
    Coat,
    Head,
    Boots,
    Ring,
    Band
});
impl Slot {
    /// Items specify compatibility, the kit records the physical position.
    /// Both fingers take the same rings. Existing Tool and Coat keys stay put.
    pub fn accepts(self, kind: Option<Self>) -> bool {
        kind == Some(self) || self == Self::Band && kind == Some(Self::Ring)
    }
    pub fn label(self) -> &'static str {
        match self {
            Self::Head => "Head",
            Self::Coat => "Coat",
            Self::Boots => "Boots",
            Self::Tool => "Hand",
            Self::Ring => "Left ring",
            Self::Band => "Right ring",
        }
    }
}
keys!(Route {
    FirstLight,
    Orrery,
    Arcade,
    Gutter,
    School
});
// One step in a creature’s repeating attack pattern. Front and rear
// follow living party order, even if someone fell between two attacks.
keys!(Mark {
    Front,
    Rear,
    Line,
    Guarded,
    Open,
    Strong,
    Sweep
});
impl Mark {
    pub const fn label(self) -> &'static str {
        match self {
            Self::Guarded => "High Guard",
            Self::Open => "Low Guard",
            Self::Strong => "High HP",
            _ => self.key(),
        }
    }
}
keys!(Trick {
    Shell,
    Sting,
    Surge,
    RollCall,
    Echo,
    Rust
});
keys!(Talent {
    Flash,
    Guard,
    Mend,
    Reach
});
keys!(Reason {
    Retreat,
    Defeat,
    Passage
});
keys!(Bond { Friends, Date });
keys!(Tier {
    Common,
    Uncommon,
    Rare,
    Legendary,
    Mythical
});
impl Tier {
    pub fn of(roll: u8) -> Self {
        match roll {
            1..=50 => Self::Common,
            51..=75 => Self::Uncommon,
            76..=90 => Self::Rare,
            91..=98 => Self::Legendary,
            99..=100 => Self::Mythical,
            _ => panic!("growth roll outside 1–100"),
        }
    }
}
pub fn pair(a: Class, b: Class) -> (Class, Class) {
    if a <= b { (a, b) } else { (b, a) }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq, Default)]
pub struct Relationship {
    /// Older saves can have a complete bond without either transcript beat.
    #[serde(default)]
    pub knows_name: bool,
    #[serde(default)]
    pub heard_promise: bool,
    pub trust: u32,
    pub met: bool,
    pub joined: bool,
    pub gift: bool,
    #[serde(default)]
    pub tipped: bool,
    pub ending: Option<Bond>,
    pub scene: u32,
    pub talks: u32,
    pub memory: String,
    pub expecting: Option<Waiting>,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Waiting {
    pub id: u64,
    pub hero: Class,
    pub partner: Class,
    pub due: u64,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Child {
    pub id: u64,
    pub name: String,
    pub parent: Person,
    pub hero: Class,
    pub partner: Class,
    pub class: Class,
    pub level: u32,
    pub rolls: [u8; 5],
    pub received: bool,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Specimen {
    pub id: u64,
    pub species: String,
    pub talent: Talent,
    pub trip: u64,
    pub fitted: Option<Person>,
    pub parents: Option<(u64, u64)>,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Discovery {
    pub first: Specimen,
    pub second: Specimen,
    pub offspring: u64,
    pub species: String,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq, Default)]
pub struct Member {
    pub xp: u32,
    pub kit: BTreeMap<Slot, String>,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Fighter {
    /// Simulation tick and one-based clearing at the lethal impact.
    /// Survey entries use their trail ordinal, authored rooms the wave number.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub downed_at: Option<(u32, usize)>,
    pub actor: Person,
    pub class: Class,
    pub hp: u32,
    pub max_hp: u32,
    pub mp: u32,
    pub guard: u32,
    /// Actual increase at this clearing's lantern. Old mid-journey saves
    /// only know the total, so leave them unmeasured instead of guessing.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lantern_gain: Option<u32>,
    pub armor: u32,
    pub attack: u32,
    pub magic: u32,
    pub interval: u32,
    pub next: u32,
    /// Separate per-combat action clocks. A value of zero is ready.
    #[serde(default)]
    pub special_in: u32,
    #[serde(default)]
    pub last_special: Option<u32>,
    #[serde(default)]
    pub slot: u8,
    pub talent: Option<Talent>,
    #[serde(default)]
    pub drake_edge: bool,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum Phase {
    Forage { remaining: u32 },
    Trail { remaining: u32 },
    Fight,
    Offer { remaining: u32 },
    Wax { remaining: u32 },
    Crossing { remaining: u32 },
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum FieldEffect {
    Strike(Option<Person>, u32),
    Harm(u32),
    Seam(u32),
    Echo(u32),
    SnareFocus,
    Mend(u32),
    Repel,
    Parry,
    Capture,
    Slip,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Cue {
    #[serde(default)]
    pub foe: u8,
    pub at: u32,
    pub target: Option<Person>,
    pub effect: FieldEffect,
}
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum Turn {
    Left,
    Straight,
    Right,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ArrivalSide {
    Left,
    Right,
    Surprise,
    Front,
    Pincer,
    Circle,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Chest {
    Wayside,
    Dragon,
    Vesper,
}
impl Chest {
    pub const fn prize(&self) -> &'static str {
        match self {
            Self::Wayside => "polish",
            Self::Dragon => "coil",
            Self::Vesper => "twilight",
        }
    }
    pub const fn title(&self) -> &'static str {
        match self {
            Self::Wayside => "Wayside chest",
            Self::Dragon => "Dragon chest",
            Self::Vesper => "Vesper chest",
        }
    }
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Track {
    /// None preserves the single-contact contract on older stops.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub verge: Option<Verge>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub log: Option<LogCrossing>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub story: Option<TrailStory>,
    pub floor: u32,
    pub section: usize,
    pub from: anemoia::world::Address,
    pub to: anemoia::world::Address,
    pub turn: Turn,
    pub chosen: bool,
    #[serde(default)]
    pub committed: bool,
    #[serde(default)]
    pub reached: bool,
    pub foe: String,
    pub side: ArrivalSide,
    pub collected: bool,
    /// Only a fresh press in the gathering window arms an extra draw.
    #[serde(default)]
    pub timed_pick: bool,
    #[serde(default)]
    pub extra_pick: bool,
    #[serde(default)]
    pub chest: Option<Chest>,
    pub harvest: Stacks,
    pub cleared: bool,
    pub finds: Stacks,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum LogCrossing {
    Ahead,
    Passed,
    Jumped,
}

#[derive(Default, Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Verge {
    /// One bit per assisted tool contact. Input only arms the coming contact.
    pub taps: u8,
    /// Settled amount, including the first timed roll, or zero before payout.
    pub pieces: u8,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Floor {
    pub number: u32,
    /// Cardinal heading at the stair. Older saves faced north at every stair.
    #[serde(default)]
    pub entry_heading: u8,
    /// Entry followed by the three destinations, in the Grove's local stack.
    pub cells: Vec<anemoia::world::Address>,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct ForestLeg {
    /// None denotes the fixed Orrery path or a journey saved before crossroads.
    #[serde(default)]
    pub turn: Option<Turn>,
    pub foe: String,
    pub left: bool,
    pub seed: u32,
    pub ticks: u32,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct Contribution {
    pub hits: u32,
    pub damage: u32,
    pub taken: u32,
    pub stopped: u32,
    pub healed: u32,
}
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct BattleReport {
    pub party: BTreeMap<Person, Contribution>,
    pub assist: u32,
    pub best: u32,
}
impl BattleReport {
    pub fn damage(&self) -> u32 {
        self.assist + self.party.values().map(|v| v.damage).sum::<u32>()
    }
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Expedition {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub jump_start: Option<u32>,
    /// Enemy life by physical formation slot. Empty for pre-formation visits.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub opponents: Vec<u32>,
    #[serde(default)]
    pub selected_enemy: u8,
    #[serde(default)]
    pub enemy_falls: [Option<u32>; 6],
    #[serde(default)]
    pub enemy_turns: [u32; 6],
    /// Rank, impact tick, piercing / sweep, and the warned ally.
    #[serde(default)]
    pub enemy_blow: Option<(u8, u32, bool, Person)>,
    #[serde(default)]
    pub trail: Vec<Track>,
    /// Absent for the original authored short crossing and other tower routes.
    #[serde(default)]
    pub survey: Option<Floor>,
    #[serde(default)]
    pub guided: bool,
    #[serde(default)]
    pub parried: bool,
    #[serde(default)]
    pub fell_at: Option<u32>,
    /// Only the live floor is materialized. Empty on original one-fight visits.
    #[serde(default)]
    pub forest: Vec<ForestLeg>,
    #[serde(default)]
    pub report: Option<BattleReport>,
    #[serde(default)]
    pub skirmish: BattleReport,
    #[serde(default)]
    pub finds: Stacks,
    #[serde(default)]
    pub caught_here: bool,
    #[serde(default)]
    pub began: u32,
    pub id: u64,
    pub route: Route,
    pub step: usize,
    pub tick: u32,
    pub phase: Phase,
    pub party: Vec<Fighter>,
    pub foe_hp: u32,
    pub foe_max: u32,
    pub attack_in: u32,
    pub turn: u32,
    pub weak_for: u32,
    pub window_seen: bool,
    pub misses: u32,
    pub cooldown: u32,
    pub helped: bool,
    pub flash: bool,
    pub aiming: u32,
    pub interrupt: bool,
    pub pack: Stacks,
    pub catches: Vec<Specimen>,
    pub wins: u32,
    pub repeats: bool,
    pub choice: Option<String>,
    pub automatic: bool,
    pub action: Option<(Person, u32)>,
    pub last_hit: u32,
    #[serde(default)]
    pub cues: VecDeque<Cue>,
    pub log: VecDeque<String>,
}
impl Expedition {
    pub const JUMP_TICKS: u32 = 54;
    pub fn jump_age(&self) -> Option<u32> {
        self.tick
            .checked_sub(self.jump_start?)
            .filter(|&t| t < Self::JUMP_TICKS)
    }
    pub fn target_rank(&self) -> u8 {
        if self.enemy_alive(self.selected_enemy) {
            self.selected_enemy
        } else {
            self.opponents.iter().position(|&hp| hp > 0).unwrap_or(0) as u8
        }
    }
    pub fn enemy_alive(&self, rank: u8) -> bool {
        self.enemy_health(rank) > 0
    }
    pub fn cue(&mut self, target: Option<Person>, effect: FieldEffect) {
        self.cue_at_enemy(self.target_rank(), target, effect)
    }
    pub fn cue_at_enemy(&mut self, foe: u8, target: Option<Person>, effect: FieldEffect) {
        self.cues.push_front(Cue {
            foe,
            at: self.tick,
            target,
            effect,
        });
        self.cues.truncate(12);
    }
    pub fn note(&mut self, s: impl Into<String>) {
        // Retain the simulation time, independent of frame rate and speed.
        let secs = self.tick / HZ;
        self.log.push_front(format!(
            "{:02}:{:02}.{}\t{}",
            secs / 60,
            secs % 60,
            (self.tick % HZ) * 10 / HZ,
            s.into()
        ));
        self.log.truncate(16)
    }
    pub fn can_catch(&self) -> bool {
        self.phase == Phase::Fight && self.weak_for > 0 && self.cooldown == 0 && self.foe_hp > 0
    }
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct CatchRoll {
    pub specimen: Specimen,
    pub roll: Option<u8>,
    pub lost: bool,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Receipt {
    #[serde(default)]
    pub trail: Vec<Track>,
    #[serde(default)]
    pub depth: u32,
    /// Inventory before this particular settlement. None for historic receipts.
    #[serde(default)]
    pub before: Option<Stacks>,
    #[serde(default)]
    pub levels: BTreeMap<Person, (u32, u32)>,
    /// First completed floor on the introductory expedition only.
    #[serde(default)]
    pub first_light_xp: u32,
    #[serde(default)]
    pub rescued: bool,
    #[serde(default)]
    pub report: Option<BattleReport>,
    pub id: u64,
    pub route: Route,
    pub reason: Reason,
    pub earned: Stacks,
    pub kept: Stacks,
    pub catches: Vec<CatchRoll>,
    pub wins: u32,
    pub ticks: u32,
    pub choice: Option<String>,
    pub automatic: bool,
    pub party: Vec<Fighter>,
    pub summary: String,
    pub log: VecDeque<String>,
}
impl Receipt {
    pub fn xp_each(&self) -> u32 {
        self.wins.saturating_add(self.first_light_xp)
    }
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Practice {
    pub class: Class,
    pub next: u32,
    pub counters: u32,
}

/// All inputs that affect play are typed and serializable. Looking around, opening a
/// menu or changing the camera never changes an encounter or consumes a draw.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum Command {
    Travel(String),
    Build(Project),
    Focus(Person),
    Introduce(Person),
    Listen(Person),
    Reply(usize),
    AutoTalk(bool),
    Recruit(Person),
    Gift(Person),
    Tip(Person),
    Toss {
        item: String,
        landing: [i16; 2],
    },
    Handful {
        count: u8,
        landing: [i16; 2],
    },
    /// Interactive casts reserve the batch until its landing is recovered.
    Launch(ShoreCast),
    CollectShore,
    /// Pre-shore replays settle their already accepted water target at once.
    Wish {
        items: Stacks,
        landing: [i16; 2],
        arc: ThrowArc,
    },
    Visit(Person, Bond),
    Invite(Person),
    Welcome(u64),
    Practice(Class),
    Counter,
    StopStudy,
    Switch(Class),
    Seat(Person),
    Lead(Person),
    Place(Person, u8),
    Equip(Person, String),
    EquipAt(Person, String, Slot),
    Remove(Person, Slot),
    Craft(String),
    Refine,
    Fit(u64, Option<Person>),
    Breed(u64, u64),
    Depart(Route, bool),
    Delve(bool),
    Steer(Turn),
    Follow,
    Parry,
    Repeat(bool),
    Pause,
    Assist,
    Snare,
    Flash,
    Gather,
    Jump,
    Choose(usize),
    LetAuto,
    Continue,
    Retreat,
    Dismiss,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum Input {
    Act(Command),
    Ticks(u32),
    Clock(u64),
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Replay {
    pub seed: u64,
    pub now: u64,
    pub inputs: Vec<Input>,
}

/// A separately seeded stream per concern prevents conversation from perturbing loot.
/// Fixed-width SplitMix64 makes transcripts independent of hash table iteration and OS.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Stream(u64);
impl Stream {
    pub(crate) fn water(seed: u64, cast: u64) -> Self {
        Self(seed ^ cast.wrapping_mul(0x99893d29de613ee9) ^ 0x1b03738712fad5c9)
    }
    pub(crate) fn forest(seed: u64, trip: u64) -> Self {
        Self(seed ^ trip.wrapping_mul(0x75d9543e163c6acf) ^ 0xd1fd9bad72c201c9)
    }
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e3779b97f4a7c15);
        let mut x = self.0;
        x = (x ^ (x >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        x = (x ^ (x >> 27)).wrapping_mul(0x94d049bb133111eb);
        x ^ (x >> 31)
    }
    pub fn below(&mut self, n: u32) -> u32 {
        assert!(n > 0);
        let n = u64::from(n);
        let threshold = n.wrapping_neg() % n;
        loop {
            let x = self.next();
            if x >= threshold {
                return (x % n) as u32;
            }
        }
    }
    pub fn percent(&mut self) -> u8 {
        1 + self.below(100) as u8
    }
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Streams {
    pub battle: Stream,
    pub finds: Stream,
    pub social: Stream,
    pub catch: Stream,
    pub fate: Stream,
    pub growth: Stream,
    pub pairing: Stream,
    pub breeding: Stream,
}
impl Streams {
    pub fn new(seed: u64) -> Self {
        let mut mixer = Stream(seed);
        let mut stream = || Stream(mixer.next());
        Self {
            battle: stream(),
            finds: stream(),
            social: stream(),
            catch: stream(),
            fate: stream(),
            growth: stream(),
            pairing: stream(),
            breeding: stream(),
        }
    }
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Event {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expedition: Option<u64>,
    pub sequence: u64,
    pub text: String,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Game {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub memories: Vec<Memory>,
    #[serde(default)]
    pub pond: PondState,
    #[serde(default)]
    pub first_companion: Option<Person>,
    #[serde(default)]
    pub proof_of_path: bool,
    /// Old houses already have residents. New houses light a way home first.
    #[serde(default)]
    pub rescue_due: bool,
    #[serde(default)]
    pub sela_due: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub construction: Option<(Project, u64)>,
    pub version: u32,
    pub chapter: String,
    pub seed: u64,
    pub rng: Streams,
    pub time: u64,
    pub progress: Progress,
    pub buildings: BTreeSet<Project>,
    pub store: Stacks,
    pub people: BTreeMap<Person, Relationship>,
    pub members: BTreeMap<Person, Member>,
    pub focus: Option<Person>,
    pub auto_talk: bool,
    pub talk_in: u32,
    pub group: Vec<Person>,
    /// Stable empty positions are meaningful. Older visits have compact ranks.
    #[serde(default)]
    pub formation: Option<[Option<Person>; 6]>,
    #[serde(default)]
    pub best_floor: u32,
    pub hero: Class,
    pub proficiency: BTreeMap<Class, u32>,
    pub practice: Option<Practice>,
    pub children: Vec<Child>,
    pub captures: BTreeMap<u64, Specimen>,
    pub book: Vec<Discovery>,
    pub seen: Stacks,
    pub refined: bool,
    pub serial: u64,
    pub trips: u64,
    pub expedition: Option<Expedition>,
    pub receipts: VecDeque<Receipt>,
    pub reading: bool,
    pub again: Option<(Route, u32)>,
    pub paused: bool,
    pub journal: VecDeque<Event>,
    pub sequence: u64,
}
impl Game {
    pub fn here(&self) -> CardId {
        self.progress
            .location
            .as_ref()
            .expect("validated arrival")
            .card
    }
    pub fn amount(&self, k: &str) -> u32 {
        self.store.get(k).copied().unwrap_or(0)
    }
    pub fn built(&self, b: Project) -> bool {
        self.buildings.contains(&b)
    }
    pub fn has(&self, k: &str) -> bool {
        self.progress.flags.contains(k)
    }
    pub fn record(&mut self, text: impl Into<String>) {
        self.sequence += 1;
        self.journal.push_front(Event {
            expedition: None,
            sequence: self.sequence,
            text: text.into(),
        });
        self.journal.truncate(120);
    }
    pub fn last(&self) -> Option<&str> {
        self.journal.front().map(|e| e.text.as_str())
    }
    pub(crate) fn identity(&mut self) -> u64 {
        self.serial += 1;
        self.serial
    }
}

/// The uncollected batch can be recovered after leaving or saving. Animation
/// time is local to the view. The stores never include a pending payout.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct PondState {
    pub throws: u64,
    pub since_gold: u32,
    pub last: Option<PondReturn>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shore: Option<ShoreCast>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct ShoreCast {
    pub items: Stacks,
    /// First aim on the water plane in cm, from the pond centre.
    pub aim: [i16; 2],
    pub arc: ThrowArc,
    pub drop: bool,
}
impl ShoreCast {
    /// Same ellipse as the meadow water mesh. The old timed wish uses
    /// a smaller safe target, which remains legal for old input replays.
    pub fn water([x, z]: [i16; 2]) -> bool {
        let (x, z) = (i64::from(x), i64::from(z));
        (x * 258).pow(2) + (z * 367).pow(2) <= (367_i64 * 258).pow(2)
    }
    pub fn reachable([x, z]: [i16; 2]) -> bool {
        (-505..=505).contains(&x) && (-432..=372).contains(&z)
    }
    /// Tangential speed remaining after grass contact. An incoming skim
    /// can bounce in. A vertical drop has no forward momentum.
    pub fn bounce(&self) -> [i16; 2] {
        let mut out = self.aim;
        if !self.drop {
            for (p, start) in out.iter_mut().zip([-14i16, 322]) {
                let offset = (p.saturating_sub(start) / 3).clamp(-32, 32);
                *p = p.saturating_add(offset);
            }
        }
        out
    }
    pub fn landing(&self) -> [i16; 2] {
        if Self::water(self.aim) {
            self.aim
        } else {
            self.bounce()
        }
    }
    pub fn accepted(&self) -> bool {
        Self::water(self.landing())
    }
}
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
pub enum Glint {
    Brass,
    Silver,
    Gold,
}
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub enum ThrowArc {
    Low,
    #[default]
    Skip,
    Loft,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct PondReturn {
    pub item: String,
    /// Centimetres relative to the centre of the pond, on the horizontal plane.
    pub landing: [i16; 2],
    pub glint: Glint,
    pub brass: u32,
    pub gift: Option<String>,
    #[serde(default = "one_offer")]
    pub count: u32,
    /// An empty table denotes an earlier individual / handful receipt.
    #[serde(default)]
    pub contents: Stacks,
    #[serde(default)]
    pub arc: ThrowArc,
    #[serde(default)]
    pub other_gifts: Vec<String>,
}
const fn one_offer() -> u32 {
    1
}
pub const HANDFUL: u8 = 5;
impl PondReturn {
    pub fn gifts(&self) -> impl Iterator<Item = &String> {
        self.gift.iter().chain(&self.other_gifts)
    }
    pub fn base_value(&self, c: &crate::Data) -> u32 {
        if self.contents.is_empty() {
            return c.rules.pond.values.get(&self.item).copied().unwrap_or(0) * self.count;
        }
        self.contents
            .iter()
            .map(|(id, n)| c.rules.pond.values[id] * n)
            .sum()
    }
    pub fn gift_stacks(&self) -> Stacks {
        let mut counts = Stacks::new();
        for gift in self.gifts() {
            *counts.entry(gift.clone()).or_default() += 1;
        }
        counts
    }
    pub fn on_light(p: [i16; 2]) -> bool {
        let [x, z] = p.map(i64::from);
        x * x + z * z <= 52 * 52
    }
    pub fn in_water(p: [i16; 2]) -> bool {
        let [x, z] = p.map(i64::from);
        (x * 211).pow(2) + (z * 298).pow(2) <= (211_i64 * 298).pow(2)
    }
}
