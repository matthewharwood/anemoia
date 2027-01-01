//! The window roads. Authored choices occupy real junctions. The stair
//! number can reset between dives, while the party remembers each answer.
use crate::{Boon, Data, Game, Result, Signal, Stop, Street, Turn};
use serde::Deserialize;
use std::{collections::BTreeSet, path::Path};

#[derive(Debug, Deserialize)]
/// Action text, immediate field effect and the consequence kept in the journal.
pub struct PathChoice(pub String, pub Boon, pub String);
#[derive(Debug, Deserialize)]
pub struct Fork(pub String, pub PathChoice, pub PathChoice, pub PathChoice);

impl Fork {
    /// Preserve all three directions and their authored answers. If a whole
    /// party is out of casting range, offer a related effect that works now.
    /// Four alternatives suffice for two neighbours and one optional reward.
    pub fn offers(&self, can_cast: bool, bonus: Boon) -> [Boon; 3] {
        use Boon::*;
        let mut choices = Turn::ALL.map(|turn| self.by_turn(turn).1);
        if !can_cast {
            for i in 0..3 {
                let replacements = match choices[i] {
                    Spark => [Fleet, Root, Fire, Might],
                    Bloom => [Mantle, Spring, Cover, Rampart],
                    _ => continue,
                };
                choices[i] = replacements
                    .into_iter()
                    .find(|&v| v != bonus && !choices.contains(&v))
                    .expect("at most three excluded choices");
            }
        }
        choices
    }
    pub fn effect(&self, way: Turn, offers: Option<[Boon; 3]>) -> Boon {
        offers.map_or_else(
            || self.by_turn(way).1,
            |choices| choices[(way.delta() + 1) as usize],
        )
    }
    pub fn by_turn(&self, way: Turn) -> &PathChoice {
        match way {
            Turn::Left => &self.1,
            Turn::Straight => &self.2,
            Turn::Right => &self.3,
        }
    }
}
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StreetStory {
    pub street: Street,
    pub title: String,
    pub intro: String,
    pub resident: String,
    pub rule: (Signal, Boon),
    /// New optional goal at each subsequent group of three clearings.
    /// An earlier book with a single rule keeps it throughout.
    #[serde(default)]
    pub changes: Vec<(Signal, Boon)>,
    pub forks: Vec<Fork>,
}
impl StreetStory {
    const GOAL_SPAN: usize = 3;
    pub fn rule_at(&self, step: usize) -> (Signal, Boon) {
        match step / Self::GOAL_SPAN {
            0 => self.rule,
            block => self.changes.get(block - 1).copied().unwrap_or(self.rule),
        }
    }
    pub fn last(&self, stop: Stop) -> bool {
        stop.step as usize + 1 == self.forks.len()
    }
}
#[derive(Default)]
pub struct Wood(pub Vec<StreetStory>);
impl Wood {
    pub(crate) fn load(root: &Path) -> Result<Self> {
        let path = root.join("wood.ron");
        // Older complete content packs predate the window roads.
        if !path.try_exists().map_err(|e| e.to_string())? {
            return Ok(Self::default());
        }
        anemoia::author::read(&path).map(Self)
    }
    pub(crate) fn validate(&self, c: &Data) -> Result {
        let mut streets = BTreeSet::new();
        let mut prompts = BTreeSet::new();
        let mut answers = BTreeSet::new();
        for book in &self.0 {
            let valid = |s: &str| !s.trim().is_empty();
            if !streets.insert(book.street)
                || !valid(&book.title)
                || !valid(&book.intro)
                || book.forks.is_empty()
                // The journal page and evolving dioramas support four rows of three.
                || book.forks.len() > 12
                || (!book.changes.is_empty() && book.changes.len()+1 != book.forks.len().div_ceil(StreetStory::GOAL_SPAN))
                || !c.road.species.contains_key(&book.resident)
            {
                return Err(format!(
                    "Check the street, keeper or crossing count for {:?}",
                    book.street
                ));
            }
            for (i, q) in book.forks.iter().enumerate() {
                let mut gifts = BTreeSet::new();
                let mut choices = BTreeSet::new();
                if !valid(&q.0)
                    || !prompts.insert(q.0.trim())
                    || !Turn::ALL.into_iter().all(|w| {
                        let option = q.by_turn(w);
                        valid(&option.0)
                            && valid(&option.2)
                            && answers.insert(option.2.trim())
                            && choices.insert(option.0.trim())
                            && gifts.insert(option.1)
                    })
                {
                    return Err(format!(
                        "Repeated or missing fork, outcome or effect at {} {}",
                        book.title,
                        i + 1
                    ));
                }
            }
        }
        Ok(())
    }
    pub fn len(&self) -> usize {
        self.0.iter().map(|v| v.forks.len()).sum()
    }
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
    pub fn at(&self, mut i: usize) -> Option<Stop> {
        for v in &self.0 {
            if i < v.forks.len() {
                return Some(Stop {
                    street: v.street,
                    step: i as u8,
                });
            }
            i -= v.forks.len();
        }
        None
    }
    pub fn read(&self, at: Stop) -> Option<(&StreetStory, &Fork)> {
        let book = self.0.iter().find(|b| b.street == at.street)?;
        Some((book, book.forks.get(usize::from(at.step))?))
    }
    pub fn rank(&self, stop: Stop) -> usize {
        self.0
            .iter()
            .position(|v| v.street == stop.street)
            .unwrap_or(0)
            + 1
    }
}
impl Game {
    pub fn next_memory(&self, c: &Data) -> Option<Stop> {
        if self.memories.is_empty() && self.best_floor < 2 {
            return None;
        }
        c.wood.at(self.memories.len())
    }
}

impl Boon {
    /// The same effect descriptions appear at the junction and in the book.
    pub fn short(self) -> &'static str {
        use Boon::*;
        match self {
            Mantle => "All +5 Guard",
            Rampart => "Front +14 Guard",
            Cover => "Rear +14 Guard",
            Spring => "All heal 5",
            Tonic => "Most hurt · Up to 18 HP",
            Fire => "Auto hits +2",
            Opening => "Party’s first Auto +12",
            Pursuit => "Pursuit · Auto hits +6",
            Root => "Foe delay 1 s",
            Aegis => "Soak first 8",
            Fleet => "Act 0.5 s sooner",
            Spark => "Special −1 s",
            Snare => "Catch +10 pts",
            Volley => "Last in line · Auto +5",
            Veil => "First hit halved",
            Might => "First in line · Auto +4",
            Bloom => "Heal on special",
            Mercy => "Own HP <50% · Auto +6",
        }
    }
    pub fn icon(self) -> &'static str {
        use Boon::*;
        match self {
            Mantle | Rampart | Cover | Aegis | Veil => "shield",
            Spring | Tonic | Bloom => "heart",
            Fire | Opening | Pursuit | Might | Volley | Mercy => "sword",
            Root | Fleet | Spark => "time",
            Snare => "net",
        }
    }
    pub fn detail(self) -> &'static str {
        use Boon::*;
        match self {
            Mantle => "Up to 5 Guard for each living fighter.",
            Rampart => "Up to 14 Guard for the first living fighter in line.",
            Cover => "Up to 14 Guard for the last living fighter in line.",
            Spring => "Restore up to 5 HP to every living fighter.",
            Tonic => "Restore up to 18 HP to the most injured survivor.",
            Fire => "Party Auto hits deal 2 more damage. Strike is unchanged.",
            Opening => "The party’s first Auto hit deals 12 more damage. Strike is unchanged.",
            Pursuit => {
                "Pursuit · Party Auto hits +6 below half combined enemy HP. Strike is unchanged."
            }
            Root => "Delay the next enemy attack by one second.",
            Aegis => "Subtract up to 8 from the first enemy blow to each target.",
            Fleet => "Advance every living fighter’s next attack by half a second.",
            Spark => "Advance each living fighter’s special by one second.",
            Snare => "Raise catch chance by ten percentage points, up to 100%.",
            Volley => "Last living fighter in line · +5 damage per Auto hit. Strike is unchanged.",
            Veil => "Halve the first incoming blow before a possible parry.",
            Might => "First living fighter in line · +4 damage per Auto hit. Strike is unchanged.",
            Bloom => "A cast restores up to 6 HP to the most injured survivor.",
            Mercy => {
                "Below half the fighter’s own HP · +6 damage per Auto hit. Strike is unchanged."
            }
        }
    }
}
impl Signal {
    /// Only the chosen direction matters for these lights. A previous
    /// direction means the last cleared path, even when Auto chose it.
    pub fn accepts_turn(self, prior: Option<Turn>, way: Turn) -> bool {
        match self {
            Self::Left => way == Turn::Left,
            Self::Straight => way == Turn::Straight,
            Self::Right => way == Turn::Right,
            Self::Repeat => prior == Some(way),
            Self::Change => prior.is_some_and(|p| way != p),
            _ => false,
        }
    }

    pub fn with_history(self, previous: Option<Turn>) -> String {
        match (self, previous) {
            (Signal::Repeat, Some(last)) => format!("Last turn {} · Repeat it", last.label()),
            (Signal::Change, Some(last)) => {
                format!("Last turn {} · Change direction", last.label())
            }
            _ => self.hint().to_string(),
        }
    }
    pub fn hint(self) -> &'static str {
        use Signal::*;
        match self {
            Lantern => "Light the lantern",
            Pick => "Time a harvest",
            Parry => "Time a parry",
            Strike => "Use Strike",
            Seam => "Time a gold strike",
            Catch => "Try a catch",
            Cast => "Cast a special",
            Block => "Block damage",
            Wound => "Lose HP",
            Flank => "Rear fighter attacks",
            Second => "Weather two hits",
            Opening => "Land a party hit",
            Finish => "Combined enemy HP below half",
            Under => "Ally below half HP",
            Left => "Go left",
            Right => "Go right",
            Straight => "Go straight",
            Repeat => "Repeat last path",
            Change => "Change path",
            Group => "Three survivors",
            Alone => "One survivor",
            Storm => "Survive a surge",
            Escort => "All stand after a hit",
        }
    }
}
