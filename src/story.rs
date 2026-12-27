//! Persistent player state. A successful arrival is the only event that increments visits.
use crate::world::{Card, CardId, Catalog, Destination, Exit};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet, HashMap};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Condition {
    Has(String),
    Equipped(String),
    Flag(String),
    Unset(String),
    Here(String),
    Visits(u32),
    Before(u32),
    Discovered(CardId),
}
impl Condition {
    pub(crate) fn valid(&self, cards: &HashMap<CardId, &Card>) -> bool {
        match self {
            Self::Has(s) | Self::Equipped(s) | Self::Flag(s) | Self::Unset(s) | Self::Here(s) => {
                !s.trim().is_empty()
            }
            Self::Discovered(id) => cards.contains_key(id),
            _ => true,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Effect {
    Give(String),
    Equip(String),
    Set(String),
    Clear(String),
    Remember(String),
}
impl Effect {
    /// The item, flag or fact to change.
    pub fn name(&mut self) -> &mut String {
        let (Self::Give(s) | Self::Equip(s) | Self::Set(s) | Self::Clear(s) | Self::Remember(s)) =
            self;
        s
    }
    pub(crate) fn valid(&self) -> bool {
        !self.clone().name().trim().is_empty()
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Record {
    pub visits: u32,
    pub known: BTreeSet<String>,
    pub crossed: BTreeSet<String>,
    pub facts: BTreeSet<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Progress {
    pub version: u16,
    pub location: Option<Destination>,
    pub inventory: BTreeSet<String>,
    pub equipped: Option<String>,
    pub flags: BTreeSet<String>,
    pub history: BTreeMap<CardId, Record>,
}
impl Default for Progress {
    fn default() -> Self {
        Self {
            version: 1,
            location: None,
            inventory: Default::default(),
            equipped: None,
            flags: Default::default(),
            history: Default::default(),
        }
    }
}
impl Progress {
    pub fn restore(&self, world: &Catalog) -> Result<Destination, String> {
        if self.version != 1 {
            return Err(format!("Unknown save format {}", self.version));
        }
        let loc = self.location.as_ref().ok_or("Missing checkpoint")?;
        if world.resolve(loc).is_none() || !self.visited(loc.card) {
            return Err("The saved arrival was removed from this world".into());
        }
        Ok(loc.clone())
    }
    pub fn visits(&self, id: CardId) -> u32 {
        self.history.get(&id).map_or(0, |r| r.visits)
    }
    pub fn visited(&self, id: CardId) -> bool {
        self.visits(id) > 0
    }
    pub fn allows(&self, id: CardId, rules: &[Condition]) -> bool {
        rules.iter().all(|r| match r {
            Condition::Has(s) => self.inventory.contains(s),
            Condition::Equipped(s) => self.equipped.as_ref() == Some(s),
            Condition::Flag(s) => self.flags.contains(s),
            Condition::Unset(s) => !self.flags.contains(s),
            Condition::Here(s) => self.history.get(&id).is_some_and(|h| h.facts.contains(s)),
            Condition::Visits(n) => self.visits(id) >= *n,
            Condition::Before(n) => self.visits(id) < *n,
            Condition::Discovered(other) => self.visited(*other),
        })
    }
    pub fn apply(&mut self, id: CardId, effects: &[Effect]) {
        for effect in effects {
            match effect {
                Effect::Give(item) => {
                    self.inventory.insert(item.clone());
                }
                Effect::Equip(item) => {
                    self.inventory.insert(item.clone());
                    self.equipped = Some(item.clone());
                }
                Effect::Set(s) => {
                    self.flags.insert(s.clone());
                }
                Effect::Clear(s) => {
                    self.flags.remove(s);
                }
                Effect::Remember(s) => {
                    self.history.entry(id).or_default().facts.insert(s.clone());
                }
            }
        }
    }
    pub fn arrive(&mut self, dest: Destination) {
        let rec = self.history.entry(dest.card).or_default();
        rec.visits = rec.visits.saturating_add(1);
        self.location = Some(dest);
    }
    pub fn discover(&mut self, id: CardId, e: &Exit) -> bool {
        if !self.visited(id) || (e.secret && !self.allows(id, &e.when)) {
            return false;
        }
        let known = &mut self.history.get_mut(&id).unwrap().known;
        !known.contains(&e.key) && known.insert(e.key.clone())
    }
    pub fn known(&self, id: CardId, e: &Exit) -> bool {
        self.history
            .get(&id)
            .is_some_and(|r| r.known.contains(&e.key))
    }
    pub fn linked(&self, id: CardId, e: &Exit) -> bool {
        self.visited(e.to.card)
            && self
                .history
                .get(&id)
                .is_some_and(|r| r.crossed.contains(&e.key))
    }
    /// Speculate without mutating the live save. The loader commits this only once ready.
    pub fn travel(&self, world: &Catalog, key: &str) -> Option<Self> {
        let src = self.location.as_ref()?.card;
        let e = world.get(src)?.exits.iter().find(|e| e.key == key)?;
        if !self.allows(src, &e.when) {
            return None;
        }
        world.resolve(&e.to)?;
        let mut next = self.clone();
        next.discover(src, e);
        next.history.get_mut(&src)?.crossed.insert(key.to_owned());
        next.apply(src, &e.effects);
        next.arrive(e.to.clone());
        Some(next)
    }
}
