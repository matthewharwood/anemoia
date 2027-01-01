//! Transaction boundary shared by the desktop and headless player.
mod battle;
mod bonds;
mod city;
mod forest;
mod opponents;
mod pond;
mod street;
mod track;
mod verge;
use crate::*;
use anemoia::{author, story::Progress};
use std::{
    collections::{BTreeMap, BTreeSet, VecDeque},
    path::Path,
};

pub(super) fn ensure(ok: bool, m: impl Into<String>) -> Result {
    if ok { Ok(()) } else { Err(m.into()) }
}
pub(super) fn add(s: &mut Stacks, id: &str, n: u32) {
    if n > 0 {
        let count = s.entry(id.into()).or_default();
        *count = count.saturating_add(n);
    }
}
pub(super) fn spend(store: &mut Stacks, cost: &Stacks) -> Result {
    ensure(
        cost.iter()
            .all(|(k, n)| store.get(k).copied().unwrap_or(0) >= *n),
        "The city store is short of materials.",
    )?;
    for (k, n) in cost {
        let a = store.get_mut(k).unwrap();
        *a -= n;
        if *a == 0 {
            store.remove(k);
        }
    }
    Ok(())
}
pub(super) fn take_one(store: &mut Stacks, id: &str) -> Result {
    spend(store, &BTreeMap::from([(id.to_string(), 1)]))
}
impl Game {
    pub fn new(c: &Data, seed: u64, now: u64) -> Self {
        let mut progress = Progress::default();
        progress.arrive(c.world.source().start.clone());
        Self {
            version: 2,
            memories: vec![],
            pond: PondState::default(),
            first_companion: None,
            rescue_due: false,
            sela_due: false,
            construction: None,
            proof_of_path: false,
            chapter: c.rules.id.clone(),
            seed,
            rng: Streams::new(seed),
            time: now,
            progress,
            buildings: BTreeSet::new(),
            store: Stacks::new(),
            people: c
                .people
                .keys()
                .map(|p| (*p, Relationship::default()))
                .collect(),
            members: Person::ALL
                .iter()
                .copied()
                .map(|p| (p, Member::default()))
                .collect(),
            focus: None,
            auto_talk: false,
            talk_in: 0,
            group: vec![Person::Hero],
            formation: None,
            best_floor: 0,
            hero: Class::Warden,
            proficiency: BTreeMap::from([(Class::Warden, c.rules.study_beats)]),
            practice: None,
            children: vec![],
            captures: BTreeMap::new(),
            book: vec![],
            seen: Stacks::new(),
            refined: false,
            serial: 0,
            trips: 0,
            expedition: None,
            receipts: VecDeque::new(),
            reading: false,
            again: None,
            paused: false,
            journal: VecDeque::new(),
            sequence: 0,
        }
    }
    pub fn save(&self, file: &Path) -> Result {
        author::write(file, self)
    }
    pub fn load(data: &Data, file: &Path) -> Result<Self> {
        let mut g: Self = author::read(file)?;
        // Add new residents and their equipment records to older saves.
        if data.people.contains_key(&Person::Kiva) {
            g.people.entry(Person::Kiva).or_default();
            g.members.entry(Person::Kiva).or_default();
        }
        let legacy = g.version == 1;
        if legacy {
            // Never infer a choice between two companions who already joined.
            // A lone recruit keeps credit for a completed shared outing.
            g.version = 2;
            let joined: Vec<_> = [Person::Nella, Person::Venn]
                .into_iter()
                .filter(|p| g.people.get(p).is_some_and(|v| v.joined))
                .collect();
            if let [first] = joined.as_slice() {
                g.first_companion = Some(*first);
                g.proof_of_path = g.receipts.iter().any(|r| {
                    r.reason == Reason::Passage && r.party.iter().any(|f| f.actor == *first)
                });
            }
            if joined.len() == 2 {
                g.proof_of_path = true;
            }
            g.discover_jobs();
        }
        // A visitor returning from the old one-room opening already earned
        // the right to build. Preserve their currency and original receipt.
        if legacy && g.has("first_light") && !g.built(Project::Home) {
            g.recover_foundation(data);
        }
        // Older visits saved the active party in marching order, before the
        // six optional positions existed. Rebuild those lanes only in memory.
        if g.formation.is_none()
            && let Some(t) = &mut g.expedition
        {
            for (index, fighter) in t.party.iter_mut().enumerate() {
                fighter.slot = index as u8;
            }
        }
        if let Some(t) = &mut g.expedition
            && t.opponents.is_empty()
            && t.approach().bodies() > 1
        {
            t.form_opponents();
        }
        g.validate(data)?;
        Ok(g)
    }
    pub fn apply(&mut self, c: &Data, cmd: Command) -> Result {
        // Clone at player decisions, never on a simulation tick. Multi-item
        // purchases and destructive operations either commit completely or fail.
        let mut next = self.clone();
        next.command(c, cmd)?;
        *self = next;
        Ok(())
    }
    fn command(&mut self, c: &Data, cmd: Command) -> Result {
        use Command::*;
        if self.expedition.is_some() {
            return self.fight_command(c, cmd);
        }
        if self.reading {
            match cmd {
                Dismiss => {
                    self.reading = false;
                    self.again = None;
                }
                Repeat(false) => self.again = None,
                Repeat(true) => {
                    let receipt = self.receipts.front().ok_or("No receipt")?;
                    self.again = Some((receipt.route, c.road.repeat_time * HZ));
                }
                _ => return Err("Read the return before continuing.".into()),
            }
            return Ok(());
        }
        if self.practice.is_some() {
            return match cmd {
                StopStudy => {
                    self.practice = None;
                    self.record("Practice stopped. Proficiency kept.");
                    Ok(())
                }
                Counter => self.practice_beat(c, true),
                _ => Err("Finish practice or step out.".into()),
            };
        }
        match cmd {
            Focus(p) => self.focus_on(c, p),
            Introduce(p) => {
                ensure(
                    self.focus == Some(p) && self.people.get(&p).is_some_and(|r| r.met),
                    "Speak to this person first.",
                )?;
                self.people.get_mut(&p).unwrap().knows_name = true;
                Ok(())
            }
            Listen(p) => {
                ensure(
                    self.focus == Some(p) && self.other_traveller() == Some(p) && !self.joined(p),
                    "Hear the traveller who stayed behind.",
                )?;
                self.people.get_mut(&p).unwrap().heard_promise = true;
                Ok(())
            }
            Reply(n) => self.reply(c, n, false),
            AutoTalk(on) => {
                ensure(!on || self.focus.is_some(), "Choose a companion first.")?;
                self.auto_talk = on;
                self.talk_in = c.rules.conversation * HZ;
                Ok(())
            }
            Recruit(p) => self.recruit(c, p),
            Gift(p) => self.gift(c, p),
            Tip(p) => self.tip(c, p),
            Launch(batch) => self.launch(c, batch),
            CollectShore => self.collect_shore(c),
            Toss { item, landing } => self.toss(c, &item, landing, 1),
            Handful { count, landing } => self.toss(c, "pebble", landing, count),
            Wish {
                items,
                landing,
                arc,
            } => self.wish(c, &items, landing, arc),
            Visit(p, b) => self.visit(c, p, b),
            Invite(p) => self.invite(c, p),
            Welcome(id) => self.welcome(c, id),
            Practice(cl) => self.study(c, cl),
            Switch(cl) => self.switch(c, cl),
            Depart(r, repeat) => self.depart(c, r, repeat, false),
            Delve(repeat) => self.depart(c, Route::FirstLight, repeat, true),
            Travel(k) => self.travel(c, &k),
            Build(b) => self.build(c, b),
            Seat(p) => self.seat(c, p),
            Lead(p) => self.lead(c, p),
            Place(p, i) => self.place(c, p, i),
            Equip(p, key) => self.equip(c, p, &key, None),
            EquipAt(p, key, slot) => self.equip(c, p, &key, Some(slot)),
            Remove(p, s) => self.unequip(c, p, s),
            Refine => self.refine(c),
            Craft(key) => self.craft(c, &key),
            Fit(id, p) => self.fit(c, id, p),
            Breed(a, b) => self.breed(c, a, b),
            _ => Err("That action is not available here.".into()),
        }
    }
    pub fn step(&mut self, c: &Data, input: Input) -> Result {
        match input {
            Input::Clock(now) => {
                self.sync_clock(c, now);
                Ok(())
            }
            Input::Act(cmd) => self.apply(c, cmd),
            Input::Ticks(t) => self.advance(c, t),
        }
    }
    pub fn advance(&mut self, c: &Data, ticks: u32) -> Result {
        for _ in 0..ticks {
            if self.paused {
                break;
            }
            if self.expedition.is_some() {
                self.tick_expedition(c)?;
            } else if let Some((route, remaining)) = self.again {
                if remaining <= 1 {
                    self.again = None;
                    self.reading = false;
                    let continuous = route == Route::FirstLight
                        && self.receipts.front().is_some_and(|r| r.depth > 0);
                    if let Err(e) = self.depart(c, route, true, continuous) {
                        self.reading = true;
                        self.record(format!("Repeat stopped. {e}"));
                    }
                } else {
                    self.again = Some((route, remaining - 1));
                }
            } else if let Some(p) = &mut self.practice {
                p.next = p.next.saturating_sub(1);
                if p.next == 0 {
                    self.practice_beat(c, false)?;
                }
            } else if self.auto_talk && !self.reading {
                self.talk_in = self.talk_in.saturating_sub(1);
                if self.talk_in == 0 {
                    let n = self.rng.social.below(3);
                    self.reply(c, n as usize, true)?;
                }
            } else {
                break;
            }
        }
        Ok(())
    }
    pub fn validate(&self, c: &Data) -> Result {
        self.validate_construction(c)?;
        ensure(
            self.version == 2 && self.chapter == c.rules.id,
            "This save belongs to a different chapter or version.",
        )?;
        self.progress.restore(&c.world)?;
        self.check_memories(c)?;
        for (id, rec) in &self.progress.history {
            let card = c
                .world
                .get(*id)
                .ok_or("A visited place has been removed.")?;
            ensure(
                rec.known
                    .iter()
                    .chain(rec.crossed.iter())
                    .all(|k| card.exits.iter().any(|e| &e.key == k)),
                "A known exit has been removed.",
            )?;
        }
        ensure(
            self.people.keys().eq(c.people.keys())
                && self.members.keys().copied().eq(Person::ALL.iter().copied()),
            "The roster changed.",
        )?;
        ensure(
            self.group.len() <= c.rules.seats
                && self.ranks().iter().flatten().eq(self.group.iter())
                && self.ranks()[c.rules.seats..].iter().all(Option::is_none)
                && self.group.contains(&Person::Hero)
                && self.group.iter().all(|p| self.joined(*p))
                && self.group.iter().collect::<BTreeSet<_>>().len() == self.group.len(),
            "Invalid formation",
        )?;
        ensure(
            self.proficiency
                .get(&self.hero)
                .is_some_and(|v| *v >= c.rules.study_beats),
            "Active class isn't mastered.",
        )?;
        ensure(
            self.focus
                .is_none_or(|p| self.people.get(&p).is_some_and(|r| r.met))
                && (!self.auto_talk || self.focus.is_some()),
            "Missing companion",
        )?;
        ensure(
            self.buildings.iter().all(|p| {
                c.rules.costs[p].requires.iter().all(|q| self.built(*q))
                    && self.has(&c.rules.costs[p].flag)
            }),
            "A project changed while occupied.",
        )?;
        ensure(
            !self.rescue_due
                || (self.built(Project::Home)
                    && [Person::Nella, Person::Venn]
                        .into_iter()
                        .all(|p| self.people.get(&p).is_some_and(|r| !r.joined && !r.met))),
            "Rescue pending for a resident who already arrived.",
        )?;
        ensure(
            self.people.iter().all(|(p, r)| {
                r.trust <= c.rules.maximum
                    && (!r.joined || r.met)
                    && (!r.met || self.built(c.people[p].project))
            }),
            "A resident no longer matches this save.",
        )?;
        ensure(
            self.first_companion
                .is_none_or(|p| matches!(p, Person::Nella | Person::Venn) && self.joined(p)),
            "Invalid first companion",
        )?;
        ensure(
            self.pond.last.as_ref().is_none_or(|v| {
                ShoreCast::water(v.landing)
                    && c.rules.items.contains_key(&v.item)
                    && v.count > 0
                    && u64::from(v.count) <= self.pond.throws
                    && if v.contents.is_empty() {
                        v.count <= u32::from(HANDFUL) && (v.count == 1 || v.item == "pebble")
                    } else {
                        v.contents.contains_key(&v.item)
                            && v.contents.values().map(|n| u64::from(*n)).sum::<u64>()
                                == u64::from(v.count)
                            && v.contents.iter().all(|(k, n)| {
                                *n > 0
                                    && c.rules.pond.values.contains_key(k)
                                    && c.rules.items[k].kind == crate::content::LootKind::Junk
                            })
                    }
                    && v.gifts().count() <= v.count as usize
                    && v.gifts().all(|k| c.rules.items.contains_key(k))
            }) && (self.pond.throws == 0) == self.pond.last.is_none(),
            "Invalid pond receipt",
        )?;
        ensure(self.valid_shore(c), "Invalid item at the waterline")?;
        let stacks_ok = |s: &Stacks| s.keys().all(|k| c.rules.items.contains_key(k));
        ensure(
            stacks_ok(&self.store)
                && self.members.values().all(|m| {
                    m.kit
                        .iter()
                        .all(|(slot, k)| c.rules.items.get(k).is_some_and(|v| slot.accepts(v.slot)))
                }),
            "Unknown equipment or inventory",
        )?;
        ensure(
            self.seen.keys().all(|k| c.road.species.contains_key(k)),
            "A creature in the field notes has been removed.",
        )?;
        ensure(
            !(self.reading && self.practice.is_some()),
            "Practice cannot overlap a return",
        )?;
        let mut ids = BTreeSet::new();
        let mut fitted = BTreeSet::new();
        let valid_spec = |s: &Specimen| {
            c.road.species.contains_key(&s.species) && s.id > 0 && s.id <= self.serial
        };
        for (&id, v) in &self.captures {
            ensure(
                valid_spec(v)
                    && id == v.id
                    && ids.insert(id)
                    && v.fitted.is_none_or(|p| {
                        self.refined
                            && fitted.insert(p)
                            && self.members[&p].kit.contains_key(&Slot::Tool)
                    }),
                "Invalid field case",
            )?;
        }
        let mut descendants = BTreeSet::new();
        for entry in &self.book {
            ensure(
                valid_spec(&entry.first)
                    && valid_spec(&entry.second)
                    && [entry.first.id, entry.second.id]
                        .into_iter()
                        .all(|p| p < entry.offspring && ids.insert(p))
                    && entry.offspring <= self.serial
                    && descendants.insert(entry.offspring)
                    && c.road.species.contains_key(&entry.species),
                "The keeper’s book has a missing creature or repeated identity.",
            )?;
        }
        ensure(
            descendants.is_subset(&ids),
            "A discovery no longer leads to a living or recorded creature.",
        )?;
        for child in &self.children {
            ensure(
                ids.insert(child.id)
                    && child.id > 0
                    && self.proficiency.contains_key(&child.class)
                    && child.id <= self.serial
                    && child.rolls.iter().all(|r| (1..=100).contains(r))
                    && self.people.contains_key(&child.parent),
                "Invalid family record",
            )?;
        }
        for relationship in self.people.values() {
            if let Some(wait) = &relationship.expecting {
                ensure(
                    ids.insert(wait.id) && wait.id > 0 && wait.id <= self.serial,
                    "Duplicate pending arrival",
                )?;
            }
        }
        if let Some(p) = &self.practice {
            ensure(
                self.proficiency
                    .get(&p.class)
                    .is_some_and(|n| *n < c.rules.study_beats),
                "Practice no longer available",
            )?;
        }
        let valid_party = |members: &[Fighter]| {
            !members.is_empty()
                && members
                    .iter()
                    .all(|f| f.max_hp > 0 && f.hp <= f.max_hp && f.interval > 0 && f.slot < 6)
        };
        let choice_ok = |key: &Option<String>| {
            key.as_ref()
                .is_none_or(|key| c.rules.items.contains_key(key))
        };
        ensure(
            self.receipts.iter().all(|v| {
                stacks_ok(&v.earned)
                    && track::consistent(&v.trail, c, v.depth, v.wins, &v.earned)
                    && v.before.as_ref().is_none_or(&stacks_ok)
                    && stacks_ok(&v.kept)
                    && valid_party(&v.party)
                    && choice_ok(&v.choice)
                    && v.id <= self.trips
                    && v.catches.iter().all(|s| {
                        valid_spec(&s.specimen)
                            && match (v.reason, s.roll) {
                                (Reason::Defeat, Some(n)) => {
                                    (1..=100).contains(&n) && (n <= 50) == s.lost
                                }
                                (Reason::Defeat, None) => false,
                                (_, None) => !s.lost,
                                (_, Some(_)) => false,
                            }
                    })
            }),
            "Return record has an invalid item, party or catch",
        )?;
        ensure(
            !self.reading || !self.receipts.is_empty(),
            "Missing receipt",
        )?;
        ensure(
            self.again.is_none() || self.reading,
            "Repeat outside settlement",
        )?;
        ensure(
            !self.paused || self.expedition.is_some(),
            "Hold outside combat",
        )?;
        if let Some(run) = &self.expedition {
            let trail = &c.road.routes[&run.route];
            ensure(
                run.id == self.trips
                    && !self.reading
                    && self.practice.is_none()
                    && run.step < run.stages(c)
                    && run.survey.as_ref().is_none_or(|v| v.valid(run))
                    && track::consistent(&run.trail, c, run.depth(), run.wins, &run.pack)
                    && run.track_matches_leg()
                    && run
                        .fell_at
                        .is_none_or(|tick| tick <= run.tick && run.foe_hp == 0)
                    && (run.forest.is_empty()
                        || (run.walks_dial()
                            && run.forest == Expedition::dial_path(c)
                            && run.survey.is_none()
                            && run.trail.is_empty())
                        || (run.route == Route::FirstLight
                            && run.forest.len() == trail.waves.len()
                            && run.forest.iter().all(|leg| {
                                c.road.species.contains_key(&leg.foe)
                                    && (1..=20 * HZ).contains(&leg.ticks)
                            })))
                    && valid_party(&run.party)
                    && run
                        .party
                        .iter()
                        .all(|f| self.position(f.actor) == Some(usize::from(f.slot)))
                    && run.party.iter().any(|p| p.hp > 0)
                    && choice_ok(&run.choice)
                    && run
                        .party
                        .iter()
                        .map(|f| f.actor)
                        .eq(self.group.iter().copied())
                    && stacks_ok(&run.pack)
                    && stacks_ok(&run.finds)
                    && run
                        .finds
                        .iter()
                        .all(|(k, n)| run.pack.get(k).is_some_and(|v| v >= n))
                    && (!run.caught_here
                        || run
                            .catches
                            .last()
                            .is_some_and(|s| s.species == run.foe_key(c)))
                    && run.skirmish.party.keys().all(|p| self.group.contains(p))
                    && run
                        .report
                        .as_ref()
                        .is_none_or(|r| r.party.keys().all(|p| self.group.contains(p))),
                "Incompatible climb",
            )?;
            let mut loc = c.home();
            for w in &trail.waves[..=run.step] {
                if !w.door.is_empty() {
                    loc = c.door(loc, &w.door)?;
                }
            }
            let phase_ok = match run.phase {
                Phase::Fight => run.foe_hp > 0,
                Phase::Forage { remaining } => {
                    run.has_stop() && (1..=2 * HZ).contains(&remaining) && run.foe_hp > 0
                }
                Phase::Trail { remaining } => {
                    run.forest
                        .get(run.step)
                        .is_some_and(|leg| remaining > 0 && remaining <= leg.ticks)
                        && run.foe_hp > 0
                }
                Phase::Wax { remaining }
                | Phase::Crossing { remaining }
                | Phase::Offer { remaining } => remaining > 0 && run.foe_hp == 0,
            };
            ensure(
                self.here() == loc
                    && phase_ok
                    && run
                        .action
                        .is_none_or(|(p, t)| t <= run.tick && self.group.contains(&p))
                    && run.cues.iter().all(|q| {
                        q.at <= run.tick && q.target.is_none_or(|p| self.group.contains(&p))
                    })
                    && run.formation_ok()
                    && run.foe_max > 0
                    && run.foe_hp <= run.foe_max
                    && run
                        .catches
                        .iter()
                        .all(|s| valid_spec(s) && ids.insert(s.id)),
                "Check the saved encounter",
            )?;
        } else {
            ensure(
                c.world
                    .get(self.here())
                    .is_some_and(|card| card.address.is_city()),
                "Save is stranded in the tower.",
            )?;
        }
        Ok(())
    }
}
impl Replay {
    pub fn play(&self, c: &Data) -> Result<Game> {
        let mut game = Game::new(c, self.seed, self.now);
        for (n, input) in self.inputs.iter().enumerate() {
            game.step(c, input.clone())
                .map_err(|e| format!("Input {n} {input:?} — {e}"))?;
        }
        game.validate(c)?;
        Ok(game)
    }
}
