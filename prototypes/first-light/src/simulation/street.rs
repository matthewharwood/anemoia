//! One authored decision per clearing, one optional response per decision.
//! Walking away or falling before a clear does not consume the story.
//! This layer never samples the fight, loot, harvest or catch streams.
use super::{ensure, *};

impl Game {
    pub(super) fn check_memories(&self, c: &Data) -> Result {
        for (i, m) in self.memories.iter().enumerate() {
            ensure(
                c.wood.at(i) == Some(m.stop)
                    && m.trip > 0
                    && m.trip <= self.trips
                    && m.floor > 0
                    && (i == 0 || self.memories[i - 1].trip <= m.trip),
                "A street record cannot be matched to this edition.",
            )?;
        }
        if let Some(t) = &self.expedition
            && let Some(node) = t.trail.last()
            && let Some(path) = node.story
        {
            let expected = if node.cleared {
                self.memories.last().map(|m| m.stop)
            } else {
                self.next_memory(c)
            };
            ensure(
                expected == Some(path.stop),
                "The expedition and the window roads disagree.",
            )?;
        }
        Ok(())
    }
    pub(super) fn new_street(&self, c: &Data, t: &mut Expedition) {
        if t.survey.is_none() {
            return;
        }
        // A guest may replace an ordinary foe, never a leader,
        // the keeper's entrance or a scheduled ambush.
        let leg = &t.forest[t.step];
        if leg.foe == "marrow"
            || leg.side(t.depth()) == ArrivalSide::Surprise
            || t.landmark(c, t.step).is_some()
        {
            return;
        }
        let guest = if let Some(stop) = self.next_memory(c) {
            c.wood
                .read(stop)
                .map(|v| v.0)
                .filter(|street| stop.step % 4 == 1 || street.last(stop))
        } else if !self.memories.is_empty()
            && (t.step == 1 || (t.wins == 0 && t.id.is_multiple_of(3)))
        {
            // Finishing a story must never make mastery or capture impossible.
            // Least-seen wins, with authored order breaking ties. Replaying
            // after a load consumes neither RNG nor another journal entry.
            c.wood
                .0
                .iter()
                .min_by_key(|b| self.seen.get(&b.resident).copied().unwrap_or_default())
        } else {
            None
        };
        if let Some(street) = guest {
            t.forest[t.step].foe.clone_from(&street.resident);
        }
    }
    pub(super) fn name_street(&self, c: &Data, t: &mut Expedition) {
        let Some(stop) = self.next_memory(c) else {
            return;
        };
        let Some((street, fork)) = c.wood.read(stop) else {
            return;
        };
        let prior = self.memories.last().map(|m| m.way);
        let (trigger, offered) = street.rule_at(usize::from(stop.step));
        // Resolve once, before the player sees the goal. A saved fork keeps
        // its displayed terms even if the roster or the book changes later.
        let reward = t.available_bonus(offered);
        let call = t.reachable_light(c, trigger, prior);
        let offers = Some(fork.offers(t.can_cast_now(), reward));
        let Some(here) = t.trail.last_mut() else {
            return;
        };
        here.story = Some(TrailStory {
            stop,
            blows: 0,
            offers,
            benefit: None,
            call,
            reward,
            lit: false,
            prior,
        });
        t.note(format!(
            "{}  ·  {} for {}",
            street.title,
            call.with_history(prior),
            reward.short()
        ));
    }
    pub(super) fn remember(&mut self, c: &Data, t: &mut Expedition) {
        let Some(story) = t.path() else { return };
        let Some((street, fork)) = c.wood.read(story.stop) else {
            return;
        };
        let node = t.trail.last().unwrap();
        let way = node.turn;
        self.memories.push(Memory {
            stop: story.stop,
            rule: Some((story.call, story.reward)),
            offers: story.offers,
            benefit: story.benefit,
            way,
            chosen: node.chosen,
            lit: story.lit,
            trip: t.id,
            floor: node.floor,
        });
        t.note(format!("{}  ·  {}", street.title, fork.by_turn(way).0));
        if street.last(story.stop) {
            self.record(format!("{}  ·  {}", street.title, fork.by_turn(way).2));
        }
    }
}

impl Track {
    pub(super) fn story_valid(&self, c: &Data) -> bool {
        self.story.is_none_or(|s| {
            c.wood.read(s.stop).is_some()
                && self.committed == s.benefit.is_some()
                && (!s.lit || self.committed)
        })
    }
}
impl Expedition {
    fn can_cast_now(&self) -> bool {
        self.party.iter().any(|a| a.hp > 0 && a.mp >= a.mp_cost())
    }

    fn available_bonus(&self, offered: Boon) -> Boon {
        if offered == Boon::Spark && !self.can_cast_now() {
            Boon::Fleet
        } else {
            offered
        }
    }

    /// Use an attainable alternative for a sealed edge, a party without
    /// the necessary resources, or a leg with no gathering interval.
    fn reachable_light(&self, c: &Data, call: Signal, prior: Option<Turn>) -> Signal {
        use Signal::*;
        let alive = self.party.iter().filter(|a| a.hp > 0);
        let possible = match call {
            Pick => self.has_stop(),
            Storm => self.enemy(c).trick == Trick::Surge,
            Group => alive.count() >= 3,
            Alone => alive.count() == 1,
            Escort => self.party.iter().all(|a| a.hp > 0),
            Cast => self.can_cast_now(),
            Left | Right | Straight | Repeat | Change => Turn::ALL
                .into_iter()
                .any(|way| call.accepts_turn(prior, way) && self.possible(way)),
            _ => true,
        };
        if possible { call } else { Lantern }
    }
    /// Keep optional instructions accurate if a player lets a window
    /// expire, commits a different route or opens the guide in combat.
    pub fn light_expired(&self) -> bool {
        use Signal::*;
        let Some(p) = self.path() else {
            return false;
        };
        if p.lit || p.benefit.is_none() {
            return false;
        }
        if !matches!(
            self.phase,
            Phase::Trail { .. } | Phase::Forage { .. } | Phase::Fight
        ) {
            return true;
        }
        match p.call {
            Left | Right | Straight | Repeat | Change | Group | Alone => true,
            Lantern => {
                matches!(self.phase, Phase::Fight)
                    || matches!(self.phase,Phase::Trail{remaining} if remaining < self.forest[self.step].ticks/4)
            }
            Pick => {
                self.trail.last().is_some_and(|n| n.collected)
                    || matches!(
                        self.phase,
                        Phase::Fight | Phase::Forage { remaining: 0..=HZ }
                    )
            }
            Cast => !self.can_cast_now(),
            Escort => self.party.iter().any(|a| a.hp == 0),
            Catch => self.window_seen && self.weak_for == 0,
            Strike | Seam => self.helped,
            _ => false,
        }
    }
    pub fn path(&self) -> Option<TrailStory> {
        self.trail.last()?.story
    }
    pub fn has_boon(&self, b: Boon) -> bool {
        self.path()
            .is_some_and(|p| p.benefit == Some(b) || p.lit && p.reward == b)
    }
    pub(super) fn commit_path(&mut self, c: &Data) {
        let Some(node) = self.trail.last_mut() else {
            return;
        };
        let Some(story) = node.story.as_mut() else {
            return;
        };
        if story.benefit.is_some() {
            return;
        }
        let Some((street, fork)) = c.wood.read(story.stop) else {
            return;
        };
        let way = node.turn;
        let selected = fork.by_turn(way);
        let benefit = fork.effect(way, story.offers);
        story.benefit = Some(benefit);
        let call = story.call;
        let prior = story.prior;
        self.note(format!(
            "{}  ·  {}  ·  {}",
            street.title,
            selected.0,
            benefit.short()
        ));
        self.apply_boon(benefit);
        let group = self.party.iter().filter(|p| p.hp > 0).count();
        let achieved = match call {
            Signal::Alone => group == 1,
            Signal::Group => group >= 3,
            _ => call.accepts_turn(prior, way),
        };
        if achieved {
            self.answer(call);
        }
    }
    pub(super) fn answer(&mut self, event: Signal) {
        let Some(story) = self.trail.last_mut().and_then(|v| v.story.as_mut()) else {
            return;
        };
        if story.call != event || story.lit || story.benefit.is_none() {
            return;
        }
        story.lit = true;
        let gift = story.reward;
        self.note(format!("{}  ·  {}", event.hint(), gift.short()));
        self.apply_boon(gift);
    }
    fn apply_boon(&mut self, b: Boon) {
        use Boon::*;
        let mut live = self.party.iter_mut().filter(|f| f.hp > 0);
        let guard = |f: &mut Fighter, n: u32| f.guard += n.min(60_u32.saturating_sub(f.guard));
        match b {
            Mantle => live.for_each(|p| guard(p, 5)),
            Rampart => {
                if let Some(p) = live.next() {
                    guard(p, 14);
                }
            }
            Cover => {
                if let Some(p) = live.next_back() {
                    guard(p, 14);
                }
            }
            Spring => live.for_each(|p| p.hp = p.max_hp.min(p.hp.saturating_add(5))),
            Tonic => self.soothe(Self::TONIC_HP),
            Root => self.attack_in += HZ,
            Fleet => live.for_each(|p| p.next = p.next.saturating_sub(HZ / 2).max(1)),
            Spark => live.for_each(|p| p.special_in = p.special_in.saturating_sub(HZ).max(1)),
            // Applied at strike, cast or catch time. A tag expires with
            // this Track and cannot affect the next clearing or a receipt.
            Opening | Fire | Pursuit | Snare | Volley | Might | Mercy | Aegis | Veil | Bloom => {}
        }
    }
    const TONIC_HP: u32 = 18;

    // Use the same living recipient, tie order and cap for the preview and payment.
    fn road_heal(&self, n: u32) -> Option<(usize, u32)> {
        self.party
            .iter()
            .enumerate()
            .filter(|(_, p)| p.hp > 0)
            .max_by_key(|(_, p)| p.max_hp - p.hp)
            .map(|(i, p)| (i, n.min(p.max_hp - p.hp)))
    }

    /// Healing from a Tonic applied to the current party, before any further effects.
    pub fn tonic_preview(&self) -> Option<(Person, u32)> {
        let (i, gained) = self.road_heal(Self::TONIC_HP)?;
        Some((self.party[i].actor, gained))
    }

    fn soothe(&mut self, n: u32) {
        let Some((i, gained)) = self.road_heal(n) else {
            return;
        };
        let f = &mut self.party[i];
        f.hp += gained;
        if gained > 0 {
            let target = f.actor;
            self.cue(Some(target), FieldEffect::Mend(gained));
            self.note(format!(
                "The road restored {gained} HP to {}.",
                target.key()
            ));
        }
    }
    pub(super) fn road_cast(&mut self) {
        self.answer(Signal::Cast);
        if self.has_boon(Boon::Bloom) {
            self.soothe(6);
        }
    }
    pub(super) fn road_hit(&mut self, i: usize) -> u32 {
        if self.path().is_none() {
            return 0;
        }
        let last = self.party.iter().rposition(|p| p.hp > 0) == Some(i);
        let first = self.party.iter().position(|p| p.hp > 0) == Some(i);
        let opening = self.skirmish.party.values().all(|v| v.hits == 0);
        if opening {
            self.answer(Signal::Opening);
        }
        if last {
            self.answer(Signal::Flank);
        }
        use Boon::*;
        let mut bonus = 0;
        if self.has_boon(Opening) && opening {
            bonus += 12;
        }
        if self.has_boon(Fire) {
            bonus += 2;
        }
        if self.has_boon(Pursuit) && self.foe_hp * 2 < self.foe_max {
            bonus += 6;
        }
        if self.has_boon(Might) && first {
            bonus += 4;
        }
        if self.has_boon(Volley) && last {
            bonus += 5;
        }
        let f = &self.party[i];
        if self.has_boon(Mercy) && f.hp * 2 < f.max_hp {
            bonus += 6;
        }
        bonus
    }
    pub(super) fn after_blow(&mut self, surge: bool) {
        if self.path().is_none() || !self.party.iter().any(|v| v.hp > 0) {
            return;
        }
        if self.path().is_some_and(|p| p.blows == 2) {
            self.answer(Signal::Second);
        }
        if surge {
            self.answer(Signal::Storm);
        }
        if self.party.iter().all(|p| p.hp > 0) {
            self.answer(Signal::Escort);
        }
        if self.party.iter().any(|p| p.hp > 0 && p.hp * 2 < p.max_hp) {
            self.answer(Signal::Under);
        }
        if self.skirmish.party.values().any(|r| r.stopped > 0) {
            self.answer(Signal::Block);
        }
        if self.skirmish.party.values().any(|r| r.taken > 0) {
            self.answer(Signal::Wound);
        }
    }
}

#[cfg(test)]
mod tests;
