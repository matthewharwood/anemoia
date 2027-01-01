use super::{add, ensure};
use crate::{
    content::{Creature, Wave},
    *,
};
use anemoia::story::Effect;

// Number of equally likely damage rolls on an ordinary hit.
const HIT_ROLLS: u32 = 3;

impl Game {
    /// Compare the unmodified solo Warrior's opening options. Other classes,
    /// road effects, Echo and packs can change damage between hits.
    pub fn strike_outlook(&self, c: &Data) -> Option<StrikeOutlook> {
        let t = self.expedition.as_ref()?;
        let [f] = t.party.as_slice() else { return None };
        if t.route != Route::FirstLight
            || t.depth() != 1
            || t.window_seen
            || t.seam_in().is_none()
            || !t.opponents.is_empty()
            || t.path().is_some()
            || f.actor != Person::Hero
            || f.class != Class::Warden
            || f.drake_edge
            || t.pack.contains_key("coil")
        {
            return None;
        }
        let mastery = self.seen.get(t.foe_key(c)).copied().unwrap_or(0) >= 6;
        let low = Expedition::attack_base(f) + u32::from(mastery) * 2;
        let high = low + HIT_ROLLS - 1;
        let limit = t.catch_limit(c, 0);
        let opening = |hp: u32| {
            if hp == 0 || low == 0 {
                return None;
            }
            if hp <= limit {
                return Some((0, 0));
            }
            // After n hits, every total between n*low and n*high is
            // reachable. Can any such total leave HP above the catch line
            // but low enough for the next hit to defeat the foe outright?
            let first_danger = hp.saturating_sub(high).div_ceil(high);
            let last_above = (hp - limit - 1) / low;
            if limit < high && first_danger <= last_above {
                return None;
            }
            Some(((hp - limit).div_ceil(high), (hp - limit).div_ceil(low)))
        };
        let (auto, latest) = opening(t.foe_hp)?;
        let strike = t.assist_base();
        let timed = opening(t.foe_hp.saturating_sub(strike + strike / 4));
        let Some((after, latest_after)) = timed else {
            return Some(StrikeOutlook::MaySkip);
        };
        if auto != latest || after >= auto {
            return None;
        }
        Some(StrikeOutlook::Earlier {
            auto,
            after,
            timed_only: opening(t.foe_hp.saturating_sub(strike)) != timed,
            certain: after == latest_after,
        })
    }

    pub fn route_open(&self, c: &Data, route: Route) -> Result {
        ensure(self.here() == c.home(), "Depart from the meadow stair.")?;
        ensure(
            !self.rescue_due || route == Route::FirstLight,
            "Two travellers need help at the first lantern.",
        )?;
        let trail = &c.road.routes[&route];
        if route == Route::Gutter {
            ensure(self.has("sun_seen"), "Read the sun in the Orrery first.")?;
        }
        ensure(
            trail.needs.is_empty() || self.has(&trail.needs),
            match route {
                Route::Orrery => "Build the glassworks to see the high gate.",
                Route::Arcade => "Visit the Orrery twice to read the sun.",
                Route::Gutter => "Build the tinker’s stall.",
                Route::School => "Open the sluice at the cistern.",
                _ => "The light is missing.",
            },
        )?;
        // The chart never authorizes movement. Try each real exit against an
        // isolated progress snapshot; visiting in this preflight leaves no trace.
        let mut probe = self.progress.clone();
        for key in trail
            .waves
            .iter()
            .map(|w| &w.door)
            .chain(trail.back.iter())
            .filter(|k| !k.is_empty())
        {
            probe = probe
                .travel(&c.world, key)
                .ok_or_else(|| format!("The {key} passage is closed."))?;
        }
        Ok(())
    }
    pub fn fighter(&self, c: &Data, actor: Person) -> Fighter {
        self.fighter_with(c, actor, &self.members[&actor].kit, true)
    }
    /// Legacy commands use the primary position. The wardrobe supplies the
    /// exact finger and intent so a matching spare need not mean removal.
    pub fn compare(&self, c: &Data, actor: Person, key: &str) -> Option<Fighter> {
        let slot = c.rules.items.get(key)?.slot?;
        let remove = self
            .members
            .get(&actor)?
            .kit
            .get(&slot)
            .is_some_and(|k| k == key);
        self.preview_fit(c, actor, key, slot, remove)
            .map(|(f, _)| f)
    }
    pub fn preview_fit(
        &self,
        c: &Data,
        actor: Person,
        key: &str,
        slot: Slot,
        remove: bool,
    ) -> Option<(Fighter, u32)> {
        if !self.joined(actor) || !slot.accepts(c.rules.items.get(key)?.slot) {
            return None;
        }
        let mut kit = self.members.get(&actor)?.kit.clone();
        let same = kit.get(&slot).is_some_and(|id| id == key);
        if remove && same {
            kit.remove(&slot);
        } else if !remove && !same && self.amount(key) > 0 {
            kit.insert(slot, key.into());
        } else {
            return None;
        }
        let speed =
            self.stats(c, actor)[2] + kit.values().map(|id| c.rules.items[id].speed).sum::<u32>();
        Some((self.fighter_with(c, actor, &kit, slot != Slot::Tool), speed))
    }
    fn fighter_with(
        &self,
        c: &Data,
        actor: Person,
        kit: &std::collections::BTreeMap<Slot, String>,
        preserve_socket: bool,
    ) -> Fighter {
        let [mut hp, mut mp, speed, pow, mag] = self.stats(c, actor);
        let mut guard_gear = 0;
        let mut attack = pow;
        let mut armor = 0;
        let mut magic = mag;
        let mut pace = speed;
        let class = self.role(c, actor);
        for k in kit.values() {
            let gear = &c.rules.items[k];
            hp += gear.life;
            mp += gear.mana;
            guard_gear += gear.guard;
            attack += gear.power;
            armor += gear.armor;
            magic += gear.magic;
            pace += gear.speed;
        }
        let talent = self
            .captures
            .values()
            .find(|s| preserve_socket && s.fitted == Some(actor))
            .map(|s| s.talent);
        if talent == Some(Talent::Reach) {
            attack += 7;
        }
        let guard = guard_gear
            + if class == Class::Warden && actor != Person::Copper {
                12
            } else {
                0
            }
            + if talent == Some(Talent::Guard) { 21 } else { 0 };
        let interval = 170u32.saturating_sub(pace * 5).max(48);
        Fighter {
            downed_at: None,
            actor,
            class,
            hp,
            max_hp: hp,
            mp,
            guard,
            lantern_gain: None,
            armor,
            attack,
            magic,
            interval,
            next: 0,
            special_in: 0,
            last_special: None,
            slot: self.position(actor).unwrap_or(0) as u8,
            drake_edge: kit.get(&Slot::Tool).is_some_and(|k| k == "coil"),
            talent,
        }
    }
    pub(super) fn depart(
        &mut self,
        c: &Data,
        route: Route,
        repeats: bool,
        continuous: bool,
    ) -> Result {
        self.route_open(c, route)?;
        let party = self
            .group
            .iter()
            .map(|p| self.fighter(c, *p))
            .collect::<Vec<_>>();
        self.trips += 1;
        self.auto_talk = false;
        self.paused = false;
        let mut trip = Expedition {
            jump_start: None,
            opponents: Vec::new(),
            selected_enemy: 0,
            enemy_falls: [None; 6],
            enemy_turns: [0; 6],
            enemy_blow: None,
            trail: vec![],
            forest: vec![],
            survey: None,
            parried: false,
            guided: false,
            fell_at: None,
            report: Some(BattleReport::default()),
            skirmish: Default::default(),
            finds: Default::default(),
            caught_here: false,
            began: 0,
            id: self.trips,
            route,
            step: 0,
            tick: 0,
            phase: Phase::Fight,
            party,
            foe_hp: 0,
            foe_max: 0,
            attack_in: 0,
            turn: 0,
            weak_for: 0,
            window_seen: false,
            misses: 0,
            cooldown: 0,
            helped: false,
            flash: false,
            aiming: 0,
            interrupt: false,
            pack: Stacks::new(),
            catches: vec![],
            wins: 0,
            repeats,
            choice: None,
            automatic: false,
            action: None,
            last_hit: 0,
            cues: Default::default(),
            log: Default::default(),
        };
        if route == Route::FirstLight {
            let origin = if continuous {
                Some(
                    c.world
                        .get(c.door(c.home(), &c.road.routes[&route].waves[0].door)?)
                        .ok_or("Missing Grove")?
                        .address,
                )
            } else {
                None
            };
            trip.lay_floor(c, self.seed, 1, origin);
        } else if route == Route::Orrery {
            trip.forest = Expedition::dial_path(c);
        }
        self.enter_wave(c, &mut trip)?;
        self.record(format!(
            "Expedition {}  ·  {}",
            trip.id, c.road.routes[&route].title
        ));
        self.expedition = Some(trip);
        Ok(())
    }
    fn enter_wave(&mut self, c: &Data, t: &mut Expedition) -> Result {
        self.new_street(c, t);
        let w = t.wave(c);
        let enemy = t.enemy(c);
        if !w.door.is_empty() && t.depth() <= 1 {
            self.progress = self
                .progress
                .travel(&c.world, &w.door)
                .ok_or("Broken expedition")?;
        }
        t.skirmish = Default::default();
        t.finds.clear();
        t.caught_here = false;
        t.jump_start = None;
        t.began = t.tick;
        t.phase = if let Some(leg) = t.forest.get(t.step) {
            t.began += leg.ticks;
            Phase::Trail {
                remaining: leg.ticks,
            }
        } else {
            Phase::Fight
        };
        t.foe_hp = t.foe_life(c);
        t.foe_max = t.foe_hp;
        t.guided = false;
        t.parried = false;
        t.fell_at = None;
        t.weak_for = 0;
        t.window_seen = false;
        t.cooldown = 0;
        t.misses = 0;
        t.turn = 0;
        t.helped = false;
        t.interrupt = false;
        t.action = None;
        t.aiming = 0;
        t.last_hit = 0;
        t.cues.clear();
        t.flash = t
            .party
            .iter()
            .any(|a| a.hp > 0 && a.talent == Some(Talent::Flash));
        t.attack_in = t.foe_interval(c);
        for (i, p) in t.party.iter_mut().enumerate() {
            p.lantern_gain = None;
            p.next = 42 + i as u32 * 20;
            p.special_in = p.opening_charge();
            p.last_special = None;
            if p.hp > 0 {
                p.guard = self.fighter(c, p.actor).guard;
            }
        }
        let brace =
            t.route == Route::Gutter && t.party.iter().any(|p| p.actor == Person::Sela && p.hp > 0);
        if brace {
            for a in &mut t.party {
                a.guard += 24;
            }
        }
        if t.forest.get(t.step).is_some_and(|l| l.turn.is_some()) {
            t.begin_track();
            self.name_street(c, t);
            if t.has_stop() {
                t.began += HZ * 2;
            }
            t.note(format!(
                "{}  ·  Choose a path or follow the lantern.",
                w.name
            ));
        } else if let Some(leg) = t.forest.get(t.step) {
            t.note(format!(
                "{}  ·  Take the {} path",
                w.name,
                if leg.left { "left" } else { "right" }
            ));
        } else {
            t.note(format!("{}  ·  {}", w.name, enemy.name));
        }
        t.form_opponents();
        if brace {
            t.note("Sela braced the ladder. Everyone gained 24 guard.");
        }
        Ok(())
    }
    pub(super) fn fight_command(&mut self, c: &Data, cmd: Command) -> Result {
        let mut t = self.expedition.take().unwrap();
        use Command::*;
        if matches!(cmd, Retreat) {
            if matches!(t.phase, Phase::Offer { .. }) {
                self.auto_pick(c, &mut t);
            }
            return self.settle(c, t, Reason::Retreat);
        }
        match cmd {
            Pause => self.paused = !self.paused,
            Repeat(on) => t.repeats = on,
            // A visible fork stays actionable while reading. Only a valid
            // choice commits the route and lifts the pause.
            Steer(direction) if !self.paused || t.fork_left().is_some() => {
                t.steer(direction)?;
                t.commit_path(c);
                self.paused = false;
            }
            _ if self.paused => return Err("Resume the expedition first.".into()),
            Continue if matches!(t.phase, Phase::Crossing { .. }) => {
                // Consume no ticks from the following fight on direct input.
                if t.at_exit(c) {
                    return self.settle(c, t, Reason::Passage);
                }
                t.next_clearing(c, self.seed);
                self.enter_wave(c, &mut t)?;
            }
            Gather if t.harvest_window() => {
                t.assist_gather();
                t.answer(Signal::Pick);
            }
            Jump if t.jump_window().is_some() => t.queue_jump(),
            Follow if t.lantern_window().is_some() => {
                t.guided = true;
                for fighter in t.party.iter_mut().filter(|p| p.hp > 0) {
                    let before = fighter.guard;
                    fighter.guard = before.saturating_add(8).min(60);
                    fighter.lantern_gain = Some(fighter.guard.saturating_sub(before));
                }
                t.note("Lantern lit  ·  Up to 8 guard each for this clearing.");
                t.answer(Signal::Lantern);
            }
            Parry if t.parry_window() => {
                t.parried = true;
                t.answer(Signal::Parry);
                t.note("On the beat  ·  Brace for half damage on the next blow.");
            }
            Assist if t.phase == Phase::Fight && !t.helped => {
                let perfect = t.seam_in() == Some(0);
                t.helped = true;
                t.answer(Signal::Strike);
                if perfect {
                    t.answer(Signal::Seam);
                }
                let base = t.assist_base();
                let extra = if perfect { t.seam_bonus() } else { 0 };
                t.strike(c, base + extra, None);
                if extra > 0 {
                    t.cue(None, FieldEffect::Seam(extra));
                    t.note(format!("Seam timed  ·  +{extra} damage in that strike"));
                }
                if t.foe_hp == 0 {
                    self.win(c, &mut t, false);
                }
            }
            Snare if t.can_catch() => {
                t.answer(Signal::Catch);
                let species = t.foe_key(c).to_owned();
                let foe = t.enemy(c);
                let roll = self.rng.catch.percent() as u32;
                let chance = t.snare_chance(c);
                if t.snare_peak(c) {
                    t.cue(None, FieldEffect::SnareFocus);
                    t.note(format!("Net centered  ·  {chance}% chance"));
                }
                if roll <= chance {
                    let talent = foe.powers[self.rng.catch.below(foe.powers.len() as u32) as usize];
                    let id = self.identity();
                    let specimen = Specimen {
                        id,
                        species,
                        talent,
                        trip: t.id,
                        fitted: None,
                        parents: None,
                    };
                    t.catches.push(specimen);
                    t.cue(None, FieldEffect::Capture);
                    // A legacy visit may have an open net with several bodies.
                    // Close only the specimen under the net.
                    t.hit_one(t.target_rank(), u32::MAX);
                    t.weak_for = 0;
                    if t.foe_hp == 0 {
                        self.win(c, &mut t, true);
                    }
                    t.note(format!(
                        "Caught {} #{id} · {talent:?}. In the pack.",
                        foe.name
                    ));
                } else {
                    t.misses += 1;
                    t.cue(None, FieldEffect::Slip);
                    t.cooldown = HZ / 2;
                    t.note(format!("{} slipped free. {chance}% chance.", foe.name));
                }
            }
            Flash if t.phase == Phase::Fight && t.flash => {
                t.flash = false;
                t.interrupt = true;
                t.note(if t.enemy(c).trick == Trick::Surge {
                    "Flash primed. It will stop the next Guard sweep."
                } else {
                    "Flash primed. It will stop the next attack."
                });
            }
            Gather if matches!(t.phase, Phase::Wax { .. }) => {
                t.collect("wax", 2);
                t.note("You lifted a warm curl of wax. +2");
                t.phase = Phase::Crossing { remaining: 4 * HZ };
            }
            Choose(i) if matches!(t.phase, Phase::Offer { .. }) && i < c.road.offers.len() => {
                t.pick(c, i, false)
            }
            LetAuto if matches!(t.phase, Phase::Offer { .. }) => self.auto_pick(c, &mut t),
            LetAuto if matches!(t.phase, Phase::Wax { .. }) => {
                t.phase = Phase::Crossing { remaining: 4 * HZ }
            }
            _ => return Err("That opening has passed.".into()),
        }
        self.expedition = Some(t);
        Ok(())
    }
    fn auto_pick(&mut self, c: &Data, t: &mut Expedition) {
        let i = self.rng.finds.below(c.road.offers.len() as u32);
        t.pick(c, i as usize, true);
    }
    pub(super) fn tick_expedition(&mut self, c: &Data) -> Result {
        let mut t = self.expedition.take().unwrap();
        t.tick += 1;
        match &mut t.phase {
            Phase::Trail { remaining } => {
                *remaining -= 1;
                let left = *remaining;
                let span = t.forest[t.step].ticks;
                t.cross_obstacle(left, span);
                if left == span - span / 3
                    && let Some(visit) = t.trail.last_mut()
                    && !visit.committed
                {
                    visit.committed = true;
                    let turn = visit.turn.label();
                    t.note(format!("Auto chose {turn}"));
                    t.commit_path(c);
                }
                if left == 0 {
                    if let Some(node) = t.trail.last_mut() {
                        node.reached = true;
                    }
                    t.phase = Phase::Fight;
                    let side = t.trail.last().map(|s| s.side);
                    if side == Some(ArrivalSide::Surprise) {
                        // Only the base interval accelerates. A road promising
                        // one second of delay still grants all sixty ticks.
                        let base = t.foe_interval(c);
                        let delay = t.attack_in.saturating_sub(base);
                        t.attack_in = (base * 2 / 3).max(30) + delay;
                    }
                    t.note(format!(
                        "{}  ·  {}",
                        t.enemy(c).name,
                        side.map_or("appears", ArrivalSide::text)
                    ));
                } else if left == t.forest[t.step].ticks / 3 && t.has_stop() {
                    t.phase = Phase::Forage { remaining: HZ * 2 };
                    t.note(format!("Gathering  ·  {}", t.stop_name()));
                }
            }
            Phase::Forage { remaining } => {
                *remaining -= 1;
                if *remaining
                    == if t.trail.last().is_some_and(|n| n.verge.is_some()) {
                        30
                    } else {
                        HZ
                    }
                {
                    t.gather_verge(self.seed);
                } else if *remaining == 0 {
                    t.phase = Phase::Trail {
                        remaining: t.forest[t.step].ticks / 3,
                    };
                }
            }
            Phase::Offer { remaining } => {
                *remaining -= 1;
                if *remaining == 0 {
                    self.auto_pick(c, &mut t);
                }
            }
            Phase::Wax { remaining } => {
                *remaining -= 1;
                if *remaining == 0 {
                    t.phase = Phase::Crossing { remaining: 4 * HZ };
                }
            }
            Phase::Crossing { remaining } => {
                *remaining -= 1;
                if *remaining == 0 {
                    if t.at_exit(c) {
                        return self.settle(c, t, Reason::Passage);
                    }
                    t.next_clearing(c, self.seed);
                    self.enter_wave(c, &mut t)?;
                }
            }
            Phase::Fight => {
                t.cooldown = t.cooldown.saturating_sub(1);
                for i in 0..t.party.len() {
                    if t.party[i].hp == 0 {
                        continue;
                    }
                    let f = &mut t.party[i];
                    f.special_in = f.special_in.saturating_sub(1);
                    if f.special_in == 0 && f.support_skill() && f.mp >= f.mp_cost() {
                        t.support(c, i);
                    }
                }
                if t.weak_for > 0 {
                    t.weak_for -= 1;
                } else {
                    let mastery = self.seen.get(t.foe_key(c)).copied().unwrap_or(0) >= 6;
                    for i in 0..t.party.len() {
                        if t.party[i].hp == 0 {
                            continue;
                        }
                        t.party[i].next = t.party[i].next.saturating_sub(1);
                        if t.party[i].next == 0 {
                            t.ally_hits(c, i, mastery, self.rng.battle.below(HIT_ROLLS));
                            if t.foe_hp == 0 || t.weak_for > 0 {
                                break;
                            }
                        }
                    }
                }
                if t.foe_hp == 0 {
                    self.win(c, &mut t, false);
                } else {
                    t.attack_in = t.attack_in.saturating_sub(1);
                    if t.attack_in == 0 {
                        t.foe_hits(c);
                    }
                    if t.party.iter().all(|p| p.hp == 0) {
                        return self.settle(c, t, Reason::Defeat);
                    }
                }
            }
        }
        self.expedition = Some(t);
        Ok(())
    }
    fn win(&mut self, c: &Data, t: &mut Expedition, caught: bool) {
        let wave = t.wave(c);
        t.wins += 1;
        if let Some(node) = t.trail.last_mut() {
            node.cleared = true;
        }
        t.fell_at = Some(t.tick);
        t.caught_here = caught;
        self.remember(c, t);
        add(&mut self.seen, t.foe_key(c), 1);
        let mut immediate = wave.loot.clone();
        if t.tower_cache() {
            immediate.remove("wrap");
        }
        for (k, n) in &immediate {
            t.collect(k, *n);
        }
        t.weak_for = 0;
        t.note(format!(
            "{}  ·  {}",
            if caught { "Snared" } else { "Cleared" },
            c.goods(&immediate)
        ));
        t.award_chest(c, self.seed);
        // A separate rotation keeps authored encounters, random offers,
        // catches and combat rolls invariant. Only real forest runs qualify.
        let shelves = &c.rules.trail_gear;
        if !shelves.is_empty() && self.built(Project::Home) && t.survey.is_some() && t.step == 1 {
            let index =
                t.id.wrapping_add(u64::from(t.depth())).wrapping_sub(3) % shelves.len() as u64;
            let key = &shelves[index as usize];
            t.collect(key, 2);
            t.note(format!("Trail kit   ·   {} ×2", c.rules.items[key].name));
        }
        if self.built(Project::Home) && t.survey.is_some() && t.step == 2 {
            // Old chapters without these finds keep their original loot.
            let trinket = if (t.id ^ u64::from(t.depth())) & 1 == 0 {
                "chip"
            } else {
                "oldkey"
            };
            if c.rules.pond.values.contains_key(trinket)
                && c.rules.items[trinket].kind == crate::content::LootKind::Junk
            {
                t.collect(trinket, 2);
                t.note(format!(
                    "Wishing pond   ·   {} ×2",
                    c.rules.items[trinket].name
                ));
            }
        }
        if self.rescue_due && t.route == Route::FirstLight && t.wins == 1 {
            t.note("Two travellers escaped. A shield and a staff are heading for your light.");
        }
        if t.route == Route::Orrery && c.world.get(self.here()).unwrap().address.y() == 2 {
            let id = self.here();
            let card = c.world.get(id).unwrap();
            if let Some(dial) = card
                .hotspots
                .iter()
                .find(|s| self.progress.allows(id, &s.when))
            {
                self.progress.apply(id, &dial.effects);
                t.note(dial.message.clone());
            }
        }
        if t.step + 1 == t.stages(c) {
            self.progress.apply(
                self.here(),
                &[Effect::Set(c.road.routes[&t.route].clear.clone())],
            );
        }
        t.phase = if t.with_offer(c) {
            Phase::Offer {
                remaining: c.road.offer_time * HZ,
            }
        } else if wave.gather {
            Phase::Wax {
                remaining: c.road.gather_time * HZ,
            }
        } else {
            Phase::Crossing { remaining: 4 * HZ }
        };
    }
    fn settle(&mut self, c: &Data, mut t: Expedition, reason: Reason) -> Result {
        let trail = &c.road.routes[&t.route];
        let complete = t.wins as usize >= t.stages(c);
        let depth = t.depth();
        // Finishing the first floor earns the rest of a rank once. Retreating
        // at the gate and opening an archived report cannot grant this.
        let first_light_xp = if complete && depth > 0 && t.id == 1 {
            c.rules.xp_per_level.saturating_sub(t.stages(c) as u32)
        } else {
            0
        };
        self.best_floor = self.best_floor.max(depth);
        let before = self.store.clone();
        let mut levels = std::collections::BTreeMap::new();
        ensure(
            self.receipts.front().is_none_or(|r| r.id < t.id),
            "Expedition already settled.",
        )?;
        // A retreat may start on an earlier card. Find the correct suffix of
        // the authored descent; never teleport by assigning a destination.
        let mut node = c.home();
        for w in &trail.waves {
            if !w.door.is_empty() {
                node = c.door(node, &w.door)?;
            }
        }
        let mut returning = false;
        let mut next = self.progress.clone();
        for door in &trail.back {
            if node == self.here() {
                returning = true;
            }
            node = c.door(node, door)?;
            if returning {
                next = next
                    .travel(&c.world, door)
                    .ok_or("The return door is closed.")?;
            }
        }
        ensure(
            next.location.as_ref().unwrap().card == c.home(),
            "Missing descent.",
        )?;
        self.progress = next;
        if t.wins > 0 {
            self.city_income(&mut t.pack);
        }
        let mut kept = Stacks::new();
        for (k, n) in &t.pack {
            let count = if reason == Reason::Retreat {
                *n
            } else {
                *n / 2
            };
            add(&mut self.store, k, count);
            add(&mut kept, k, count);
        }
        if t.route == Route::FirstLight
            && t.forest.is_empty()
            && complete
            && !self.built(Project::Home)
        {
            self.recover_foundation(c);
        }
        let mut catches = vec![];
        for specimen in t.catches {
            let roll = (reason == Reason::Defeat).then(|| self.rng.fate.percent());
            let lost = roll.is_some_and(|n| n <= 50);
            if !lost {
                self.captures.insert(specimen.id, specimen.clone());
            }
            catches.push(CatchRoll {
                specimen,
                roll,
                lost,
            });
        }
        for member in &t.party {
            let start = self.level(c, member.actor);
            let a = self.members.get_mut(&member.actor).unwrap();
            a.xp = a.xp.saturating_add(t.wins).saturating_add(first_light_xp);
            let end = self.level(c, member.actor);
            if end > start {
                levels.insert(member.actor, (start, end));
                self.record(format!("{} reached level {end}.", c.name(member.actor)));
            }
            if t.wins > 0
                && let Some(resident) = c.people.get(&member.actor)
                && self.trust(c, member.actor, &resident.homecoming, 1)
            {
                self.record(format!(
                    "{}  ·  Trust rose on the climb.",
                    c.name(member.actor)
                ));
            }
        }
        // Young family members study at home. No recruitment or romance is
        // implied by age-independent level and growth records.
        if t.wins > 0 {
            for child in &mut self.children {
                if child.received {
                    child.level = (child.level + 1).min(c.rules.level_cap);
                }
            }
        }
        let path_return = !self.proof_of_path
            && t.route == Route::FirstLight
            && complete
            && self
                .first_companion
                .is_some_and(|first| t.party.iter().any(|m| m.actor == first));
        if path_return {
            self.proof_of_path = true;
            self.record(self.path_story(true));
        }
        self.discover_jobs();
        // Rescue belongs to the first clearing, independent of whether
        // the rest of the expedition is won, interrupted or lost.
        let rescued = self.rescue_due && t.route == Route::FirstLight && t.wins > 0;
        if rescued {
            self.rescue_due = false;
            self.record("Two travellers reached the house by the pond.");
        }
        let found_sela = self.sela_due && t.route == Route::FirstLight && t.wins > 0;
        if found_sela {
            self.sela_due = false;
            self.record("Sela walked home beside the cart. At her new stall, she hung the bent bell above the door.");
        }
        let summary = match reason {
            _ if found_sela => "Sela followed your lantern out of the wood. Meet the rain-drake tinker at the new stall.".into(),
            _ if self.sela_due => "The stall stands empty. Win a fight in Lantern Wood to bring Sela home.".into(),
            _ if rescued=>"You cleared the road. The traveller with the staff is inside. Her companion is guarding the path.".into(),
            _ if self.rescue_due=>"The road is still blocked. Win the first fight in Lantern Wood to help the travellers.".into(),
            // A receipt describes the discovery, including when the player
            // climbed before hearing the other traveller's request. The hint
            // and dialogue, separately, decide when to reveal its purpose.
            _ if path_return => match self.first_companion {
                Some(Person::Nella) => "Nella traced an unfamiliar turn in the dew.",
                Some(Person::Venn) => "Venn sheltered a blue flame in the hollow of her shield.",
                _ => unreachable!("A first companion witnessed the last lantern"),
            }
            .into(),
            Reason::Defeat if depth > 0 && complete && !self.built(Project::Home) => {
                trail.lesson.clone()
            }
            Reason::Defeat => trail.obstacle.clone(),
            Reason::Retreat => {
                "You called them home. Everything from completed encounters is safe.".into()
            }
            Reason::Passage if t.route == Route::Orrery && !self.has("sun_seen") => {
                "The lunar dial remembers you. Return to read its other face.".into()
            }
            Reason::Passage if t.route == Route::FirstLight && self.built(Project::Home) => {
                "The house is warm. Spend the next light on someone you know.".into()
            }
            Reason::Passage => trail.lesson.clone(),
        };
        self.record(format!(
            "{}  /  {reason:?}  ·  {}",
            trail.title,
            c.goods(&kept)
        ));
        if let Some(entry) = self.journal.front_mut() {
            entry.expedition = Some(t.id);
        }
        self.receipts.push_front(Receipt {
            trail: t.trail,
            depth,
            before: Some(before),
            levels,
            first_light_xp,
            rescued: rescued || found_sela,
            id: t.id,
            route: t.route,
            reason,
            report: t.report,
            earned: t.pack,
            kept,
            catches,
            wins: t.wins,
            ticks: t.tick,
            choice: t.choice,
            automatic: t.automatic,
            party: t.party,
            summary,
            log: t.log,
        });
        self.receipts.truncate(64);
        self.paused = false;
        self.reading = true;
        self.again =
            (reason != Reason::Retreat && t.repeats).then_some((t.route, c.road.repeat_time * HZ));
        Ok(())
    }
}
impl Expedition {
    pub fn landmark(&self, c: &Data, step: usize) -> Option<Chest> {
        let leaders = c.road.leaders.as_ref()?;
        self.survey.as_ref()?;
        let foe = &self.forest.get(step)?.foe;
        if foe == &leaders.mid {
            Some(Chest::Dragon)
        } else if foe == &leaders.finale {
            Some(Chest::Vesper)
        } else {
            None
        }
    }
    fn award_chest(&mut self, c: &Data, seed: u64) {
        let (Some(node), Some(leaders)) = (self.trail.last(), c.road.leaders.as_ref()) else {
            return;
        };
        if node.chest.is_some() {
            return;
        }
        let pick = self.landmark(c, self.step).or_else(|| {
            let key =
                u64::from(node.floor).wrapping_mul(0x5610_427f_155c_9895) ^ node.section as u64;
            let mut draw = Stream::forest(seed ^ key, self.id);
            (draw.below(100) < leaders.cache_percent).then_some(Chest::Wayside)
        });
        if let Some(chest) = pick {
            let id = chest.prize();
            self.collect(id, 1);
            self.note(format!(
                "{}  ·  {}{}",
                chest.title(),
                c.rules.items[id].name,
                match chest {
                    Chest::Dragon => "  ·  Echo cut unlocked this trip",
                    Chest::Vesper => "  ·  Rare",
                    Chest::Wayside => "",
                }
            ));
            self.trail.last_mut().unwrap().chest = Some(chest);
        }
    }
    pub fn clearing_number(&self) -> usize {
        if self.trail.is_empty() {
            self.step + 1
        } else {
            self.trail.len()
        }
    }
    pub fn stages(&self, c: &Data) -> usize {
        if self.route == Route::FirstLight && self.forest.is_empty() {
            1
        } else {
            c.road.routes[&self.route].waves.len()
        }
    }
    pub fn wave<'a>(&self, c: &'a Data) -> &'a Wave {
        if self.route == Route::FirstLight && self.forest.is_empty() {
            &c.road.legacy_opening
        } else {
            &c.road.routes[&self.route].waves[self.step]
        }
    }
    pub fn foe_key<'a>(&'a self, c: &'a Data) -> &'a str {
        self.forest
            .get(self.step)
            .map_or(&self.wave(c).foe, |leg| &leg.foe)
    }
    pub fn enemy<'a>(&self, c: &'a Data) -> &'a Creature {
        // Resolve by stable species ID, independent of the door or loot order.
        &c.road.species[self.foe_key(c)]
    }
    pub(super) fn collect(&mut self, key: &str, n: u32) {
        if let Some(node) = self.trail.last_mut() {
            add(&mut node.finds, key, n);
        }
        add(&mut self.pack, key, n);
        add(&mut self.finds, key, n);
    }
    fn pick(&mut self, c: &Data, i: usize, auto: bool) {
        let key = &c.road.offers[i];
        self.choice = Some(key.clone());
        self.automatic = auto;
        self.collect(key, c.road.offer_count);
        self.note(format!(
            "{} took {} × {}.",
            if auto { "Auto" } else { "You" },
            c.road.offer_count,
            c.rules.items[key].name
        ));
        self.phase = if self.wave(c).gather {
            Phase::Wax {
                remaining: c.road.gather_time * HZ,
            }
        } else {
            Phase::Crossing { remaining: 4 * HZ }
        };
    }
    fn assist_base(&self) -> u32 {
        (self.foe_max / 6).clamp(8, 60)
    }

    /// The quarter bonus can only use HP left after the ordinary Strike.
    pub fn seam_bonus(&self) -> u32 {
        let base = self.assist_base();
        (base / 4).min(self.enemy_health(self.target_rank()).saturating_sub(base))
    }

    fn attack_base(fighter: &Fighter) -> u32 {
        fighter.attack + fighter.magic / 2
    }

    /// The last survivor's own HP defines the catch range, even in a pack.
    pub fn catch_limit(&self, c: &Data, rank: u8) -> u32 {
        (u64::from(self.enemy_limit(rank)) * u64::from(c.road.catch_below) / 100) as u32
    }

    /// Remaining HP for a Strike now and on gold at the same target health.
    /// Never sample an Auto hit or a throw.
    pub fn strike_remainders(&self) -> Option<(u32, u32)> {
        if self.window_seen || self.remaining_enemies() != 1 {
            return None;
        }
        let gold = self.seam_in()? == 0;
        let early = self.foe_hp.saturating_sub(self.assist_base());
        let timed = early.saturating_sub(self.seam_bonus());
        Some((if gold { timed } else { early }, timed))
    }

    fn weak_enough(&self, c: &Data, rank: u8, hp: u32) -> bool {
        hp <= self.catch_limit(c, rank)
    }

    /// A conservative bound, not an Auto prediction. Bonuses can only
    /// increase a hit. A previously weakened survivor can still open a
    /// window when another target falls, even if every new hit is lethal.
    pub fn too_frail_to_catch(&self, c: &Data) -> bool {
        if self.window_seen || self.phase != Phase::Fight || self.foe_hp == 0 {
            return false;
        }
        let Some(mut least) = self
            .party
            .iter()
            .filter(|f| f.hp > 0)
            .map(Self::attack_base)
            .min()
        else {
            return false;
        };
        if !self.helped {
            least = least.min(self.assist_base());
        }
        (0..self.approach().bodies()).all(|r| {
            let hp = self.enemy_health(r);
            hp == 0 || (hp <= least && !self.weak_enough(c, r, hp))
        })
    }

    fn strike(&mut self, c: &Data, amount: u32, source: Option<Person>) {
        let who = source
            .map(|p| {
                let f = self.party.iter().find(|a| a.actor == p).unwrap();
                format!(
                    "{}  ·  {}",
                    c.name(p),
                    if p == Person::Copper {
                        "Wing cut"
                    } else {
                        &c.rules.classes[&f.class].attack
                    }
                )
            })
            .unwrap_or_else(|| "Assist".into());
        let rank = self.target_rank();
        let dealt = self.hit_one(rank, amount);
        if self.foe_hp * 2 < self.foe_max {
            self.answer(Signal::Finish);
        }
        for r in std::iter::once(&mut self.skirmish).chain(self.report.iter_mut()) {
            r.best = r.best.max(dealt);
            if let Some(p) = source {
                let v = r.party.entry(p).or_default();
                v.hits += 1;
                v.damage += dealt;
            } else {
                r.assist += dealt;
            }
        }
        self.last_hit = self.tick;
        self.cue_at_enemy(rank, None, FieldEffect::Strike(source, dealt));
        self.note(format!(
            "{who} dealt {dealt} damage to {}{}",
            self.enemy(c).name,
            if self.opponents.is_empty() {
                String::new()
            } else {
                format!(" · {}", rank + 1)
            }
        ));
        if !self.window_seen
            && self.remaining_enemies() == 1
            && self.weak_enough(c, self.target_rank(), self.foe_hp)
        {
            self.window_seen = true;
            self.weak_for = c.road.catch_time * HZ;
            self.note("Snare ready. Your party holds fire.");
        }
    }
    fn restore(&mut self, c: &Data, actor: Person, amount: u32) -> u32 {
        let Some(a) = self
            .party
            .iter_mut()
            .filter(|p| p.hp > 0)
            .max_by_key(|p| p.max_hp - p.hp)
        else {
            return 0;
        };
        let gain = amount.min(a.max_hp - a.hp);
        a.hp += gain;
        let target = a.actor;
        if gain > 0 {
            for r in std::iter::once(&mut self.skirmish).chain(self.report.iter_mut()) {
                r.party.entry(actor).or_default().healed += gain;
            }
            self.cue(Some(target), FieldEffect::Mend(gain));
            self.note(format!(
                "{} restored {gain} HP to {}",
                c.name(actor),
                c.name(target)
            ));
        }
        gain
    }
    fn support(&mut self, c: &Data, i: usize) {
        let f = &self.party[i];
        let name = c.name(f.actor);
        let actor = f.actor;
        let class = f.class;
        let skill = &c.rules.classes[&class].special;
        let cost = f.mp_cost();
        let text = match class {
            Class::Warden | Class::Guard => {
                let target = if class == Class::Warden {
                    i
                } else {
                    self.party.iter().position(|p| p.hp > 0).unwrap()
                };
                let first = &mut self.party[target];
                let gain =
                    (60 - first.guard.min(60)).min(if class == Class::Warden { 4 } else { 7 });
                first.guard += gain;
                format!("{}  +{gain} guard", c.name(first.actor))
            }
            Class::Chimeguard => {
                let mut added = 0;
                for member in self.party.iter_mut().filter(|p| p.hp > 0) {
                    let amount = (60 - member.guard.min(60)).min(6);
                    member.guard += amount;
                    added += amount;
                }
                format!("+{added} guard across the party")
            }
            Class::Lensmaker => {
                let amount = f.magic / 2 + 4;
                if self.restore(c, actor, amount) == 0 {
                    return;
                }
                format!("Restored up to {amount} HP")
            }
            _ => return,
        };
        self.party[i].cast(self.tick);
        self.road_cast();
        self.note(format!("{name}  ·  {skill}  ·  {text}  ·  −{cost} MP"));
    }
    /// Each weapon counts its own hits in this fight. Echo is primed
    /// before the roll, but only adds damage the target can still take.
    pub fn echo_ready(&self, fighter: &Fighter) -> bool {
        (fighter.drake_edge || self.pack.contains_key("coil"))
            && self
                .skirmish
                .party
                .get(&fighter.actor)
                .is_some_and(|v| v.hits % 3 == 2)
    }

    fn ally_hits(&mut self, c: &Data, i: usize, mastery: bool, variance: u32) {
        let edge = self.road_hit(i);
        let echo = self.echo_ready(&self.party[i]);
        let fighter = &mut self.party[i];
        let actor = fighter.actor;
        fighter.next = fighter.interval;
        let mut damage = Self::attack_base(fighter) + variance + u32::from(mastery) * 2 + edge;
        let mut heal = if fighter.talent == Some(Talent::Mend) {
            6
        } else {
            0
        };
        if !fighter.support_skill() && fighter.special_in == 0 && fighter.mp >= fighter.mp_cost() {
            let bonus = if actor == Person::Copper {
                Some(5)
            } else {
                match fighter.class {
                    Class::Ranger if fighter.last_special.is_none() => Some(10),
                    Class::Rogue if self.foe_hp * 2 < self.foe_max => Some(8),
                    Class::Mage => Some(fighter.magic / 2),
                    Class::Bellweaver => {
                        heal += fighter.magic / 2 + 4;
                        Some(fighter.magic / 2)
                    }
                    _ => None,
                }
            };
            if let Some(bonus) = bonus {
                damage += bonus;
                let label = fighter.special_name(c);
                let cost = fighter.mp_cost();
                fighter.cast(self.tick);
                self.road_cast();
                let mana = if cost > 0 {
                    format!("   −{cost} MP")
                } else {
                    String::new()
                };
                self.note(format!(
                    "{}  ·  {label}   +{bonus} damage{mana}",
                    c.name(actor)
                ));
            }
        }
        if heal > 0 {
            self.restore(c, actor, heal);
        }
        if echo {
            let extra = self
                .enemy_health(self.target_rank())
                .saturating_sub(damage)
                .min(8);
            if extra > 0 {
                damage += extra;
                self.note(format!(
                    "{}  ·  Echo cut  +{extra} damage in this hit",
                    c.name(actor)
                ));
                self.cue(None, FieldEffect::Echo(extra));
            }
        }
        self.action = Some((actor, self.tick));
        self.strike(c, damage, Some(actor));
    }
    /// The marker and the actual strike share the next living target. A
    /// surge also hits the others, but the lead fighter anchors its warning.
    pub fn next_target(&self, c: &Data) -> Option<Person> {
        let mut live = self.party.iter().filter(|a| a.hp > 0);
        let count = live.clone().count();
        if count == 0 {
            return None;
        }
        // Tie-break on formation order, so a tie can't silently depend on
        // actor IDs. The same query drives the wind-up and the hit.
        match self.enemy(c).aim(self.turn) {
            Mark::Rear => live.next_back(),
            Mark::Line => live.nth(self.turn as usize % count),
            Mark::Guarded => live.rev().max_by_key(|a| a.guard),
            Mark::Open => live.min_by_key(|a| a.guard),
            Mark::Strong => live.rev().max_by_key(|a| a.hp),
            Mark::Front | Mark::Sweep => live.next(),
        }
        .map(|f| f.actor)
    }
    /// Read before advancing the enemy turn. Non-surge creatures spend
    /// Flash on their next attack, even if it would be an ordinary hit.
    pub fn flash_stops_next(&self, c: &Data) -> bool {
        let foe = self.enemy(c);
        self.interrupt && (foe.trick != Trick::Surge || foe.aim(self.turn) == Mark::Sweep)
    }
    fn foe_hits(&mut self, c: &Data) {
        let enemy = self.enemy(c);
        let Some(target) = self.next_target(c) else {
            return;
        };
        let surge = enemy.aim(self.turn) == Mark::Sweep;
        let clearing = self.clearing_number();
        let (name, strong) = self.enemy_move(c);
        let stopped = self.flash_stops_next(c);
        let rank = self.next_attacker();
        self.enemy_blow = Some((rank, self.tick, strong, target));
        self.enemy_turns[rank as usize] = self.enemy_turns[rank as usize].saturating_add(1);
        self.turn += 1;
        self.attack_in = self.foe_interval(c);
        let parry = std::mem::take(&mut self.parried);
        let power = self.foe_attack(c);
        if stopped {
            self.interrupt = false;
            self.cue(None, FieldEffect::Repel);
            self.note(format!("Flash  ·  {name} broke against the glass."));
            return;
        }
        let alive = self
            .party
            .iter()
            .enumerate()
            .filter(|(_, v)| v.hp > 0)
            .map(|(i, _)| i)
            .collect::<Vec<_>>();
        if parry {
            self.cue(Some(target), FieldEffect::Parry);
        }
        // Flash returned before this point. Leave both protection and
        // the two-blow challenge intact until an attack really lands.
        let first = if let Some(path) = self.trail.last_mut().and_then(|n| n.story.as_mut()) {
            path.blows += 1;
            path.blows == 1
        } else {
            false
        };
        let veil = first && self.has_boon(Boon::Veil);
        let aegis = first && self.has_boon(Boon::Aegis);
        // Summarize this impact before Mend or a later action can change HP.
        let mut hp_lost = 0_u64;
        let mut guard_swept = 0_u64;
        for idx in alive {
            if !surge && self.party[idx].actor != target {
                continue;
            }
            let a = &mut self.party[idx];
            let swept = if surge {
                std::mem::take(&mut a.guard)
            } else {
                0
            };
            let raw = power + if surge { 6 } else { 0 };
            let wards = (if veil { raw / 2 } else { 0 } + if aegis { 8 } else { 0 }).min(raw);
            let parried = if parry { (raw - wards) / 2 } else { 0 };
            let hit = raw - wards - parried;
            // A return thrust reaches past up to two armour, never existing guard.
            let pierce = if strong && !surge { 2 } else { 0 };
            let blocked = hit.saturating_sub(1).min(a.armor.saturating_sub(pierce));
            let absorbed = (hit - blocked).min(a.guard);
            a.guard -= absorbed;
            let damage = (hit - blocked - absorbed).min(a.hp);
            a.hp -= damage;
            hp_lost += u64::from(damage);
            guard_swept += u64::from(swept);
            let who = c.name(a.actor);
            let mut line = format!("{} · {name} dealt {damage} damage to {who}", enemy.name);
            if wards > 0 {
                line += &format!("  ·  path stopped {wards}");
            }
            if parried > 0 {
                line += &format!("  ·  parried {parried}");
            }
            if swept > 0 {
                line += &format!("  ·  {swept} swept");
            }
            if blocked > 0 {
                line += &format!("  ·  coat stopped {blocked}");
            }
            if absorbed > 0 {
                line += &format!("  ·  {absorbed} guard");
            }
            if a.hp == 0 {
                a.downed_at = Some((self.tick, clearing));
                line += "  ·  down";
            }
            let victim = a.actor;
            for r in std::iter::once(&mut self.skirmish).chain(self.report.iter_mut()) {
                let v = r.party.entry(victim).or_default();
                v.taken += damage;
                v.stopped += blocked + absorbed + parried + wards;
            }
            self.cue_at_enemy(rank, Some(victim), FieldEffect::Harm(damage));
            self.note(line);
        }
        self.after_blow(surge);
        if surge {
            self.note(if guard_swept == 0 {
                format!("Surge  ·  {hp_lost} HP lost in total.")
            } else {
                format!("Surge  ·  {hp_lost} HP lost  ·  {guard_swept} Guard swept away.")
            });
        }
    }
}

#[cfg(test)]
mod pack_tests;
#[cfg(test)]
mod cadence {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn flash_is_rechecked_for_living_bearers_at_each_fight_start() {
        let c = Data::bundled().unwrap();
        let mut w = scenario::Walk::start(&c, 7);
        w.full().unwrap();
        let home = &w.stops["case"];
        let mut g = home.clone();
        g.apply(&c, Command::Depart(Route::Arcade, false)).unwrap();
        g.apply(&c, Command::Flash).unwrap();
        let mut t = g.expedition.unwrap();
        assert!(!t.flash && t.interrupt);
        for hp in [0, 1] {
            t.party
                .iter_mut()
                .find(|a| a.talent == Some(Talent::Flash))
                .unwrap()
                .hp = hp;
            home.clone().enter_wave(&c, &mut t).unwrap();
            assert_eq!(t.flash, hp > 0);
            assert!(!t.interrupt);
        }
    }

    #[test]
    fn coat_descriptions_match_defense_pierce_and_the_last_point_before_guard() {
        let c = Data::bundled().unwrap();
        let mut w = scenario::Walk::start(&c, 7);
        w.opening().unwrap();
        let mut g = w.stops["party"].clone();
        g.apply(&c, Command::Delve(false)).unwrap();
        let mut base = g.expedition.unwrap();
        base.forest[base.step].foe = "rime".into();
        base.party.truncate(1);
        base.opponents.clear();
        for (key, armor, magic) in [
            ("wrap", 3, 0),
            ("mantle", 12, 0),
            ("twilight", 15, 5),
            ("cuff", 22, 0),
        ] {
            let item = &c.rules.items[key];
            assert_eq!((item.armor, item.magic), (armor, magic));
            assert!(item.use_text.contains(&format!("+{armor} Defense")));
            assert!(item.use_text.contains("Pierce bypasses up to 2"));
            if magic > 0 {
                assert!(item.use_text.contains("+5 Magic"));
            }
            for (floor, power) in [(1, 11_u32), (5, 41)] {
                for (turn, pierce) in [(0, 0), (1, 2)] {
                    for (parry, guard) in [(false, 0), (true, 0), (false, 4), (true, 4)] {
                        let mut t = base.clone();
                        t.survey.as_mut().unwrap().number = floor;
                        t.turn = turn;
                        t.party[0].hp = 100;
                        t.party[0].armor = armor;
                        t.party[0].guard = guard;
                        t.parried = parry;
                        assert_eq!(t.foe_attack(&c), power);
                        t.foe_hits(&c);
                        let hit = if parry { power.div_ceil(2) } else { power };
                        let blocked = (armor - pierce).min(hit - 1);
                        let damage = (hit - blocked).saturating_sub(guard);
                        assert_eq!(t.party[0].hp, 100 - damage);
                        assert_eq!(t.party[0].guard, guard.saturating_sub(hit - blocked));
                        assert!(t.log[0].contains(&format!("coat stopped {blocked}")));
                    }
                }
            }
        }
    }

    #[test]
    fn surge_recap_counts_only_the_guard_taken_from_live_travellers() {
        let c = Data::bundled().unwrap();
        let mut visit = scenario::Walk::start(&c, 7);
        visit.opening().unwrap();
        let mut g = visit.stops["party"].clone();
        g.apply(&c, Command::Delve(false)).unwrap();
        let mut base = g.expedition.unwrap();
        base.forest[base.step].foe = "crown".into();
        assert_eq!(base.party.len(), 3);
        for count in 1..=3 {
            for protected in 0..(1 << count) {
                for hp in [[54, 29, 66], [88, 71, 99], [2, 1, 3], [51, 0, 15]] {
                    for (turn, parry, flash) in [
                        (1, false, false),
                        (1, true, false),
                        (1, false, true),
                        (0, false, false),
                    ] {
                        let mut t = base.clone();
                        t.turn = turn;
                        t.party.truncate(count);
                        t.interrupt = flash;
                        t.parried = parry;
                        for (i, member) in t.party.iter_mut().enumerate() {
                            member.hp = hp[i];
                            member.guard = if protected & (1 << i) != 0 {
                                [5, 9, 12][i]
                            } else {
                                0
                            };
                        }
                        t.log.clear();
                        let before = t.party.clone();
                        t.foe_hits(&c);
                        let recap = t.log.front().unwrap();
                        if flash {
                            assert!(recap.contains("Flash"));
                            assert_eq!(t.party, before);
                            continue;
                        }
                        if turn == 0 {
                            assert!(!recap.contains("Surge") && !recap.contains("swept"));
                            assert_eq!(before[1..], t.party[1..]);
                            if before[0].guard > 0 {
                                assert!(
                                    t.party[0].guard < before[0].guard && recap.contains("guard")
                                );
                            }
                            continue;
                        }
                        let mut swept = 0;
                        let mut lost = 0;
                        for (prior, after) in before.iter().zip(&t.party) {
                            if prior.hp == 0 {
                                assert_eq!(prior, after);
                                continue;
                            }
                            let damage = prior.hp - after.hp;
                            assert_eq!(after.guard, 0);
                            assert_eq!(t.skirmish.party[&prior.actor].taken, damage);
                            let who = c.name(prior.actor);
                            let line = t
                                .log
                                .iter()
                                .find(|s| s.contains(&format!("dealt {damage} damage to {who}")))
                                .unwrap();
                            assert_eq!(line.contains("swept"), prior.guard > 0);
                            if prior.guard > 0 {
                                assert!(line.contains(&format!("{} swept", prior.guard)));
                            }
                            swept += prior.guard;
                            lost += damage;
                        }
                        assert!(recap.contains(&format!("Surge  ·  {lost} HP lost")));
                        if swept == 0 {
                            assert!(!recap.contains("Guard") && !recap.contains("swept"));
                        } else {
                            assert!(recap.ends_with(&format!("{swept} Guard swept away.")));
                        }
                    }
                }
            }
        }
    }

    /// Fixtures vary only the visitor, ward and position to cover attacks
    /// that a fast party could skip entirely in a normal fight.
    #[test]
    fn visitor_warnings_match_who_is_hit() {
        let c = Data::bundled().unwrap();
        let mut visit = scenario::Walk::start(&c, 7);
        visit.opening().unwrap();
        let mut g = visit.stops["party"].clone();
        g.apply(&c, Command::Delve(false)).unwrap();
        let base = g.expedition.unwrap();
        let mut patterns = BTreeSet::new();
        let mut strikes = 0;
        for (id, foe) in &c.road.species {
            if foe.beats.is_empty() {
                continue;
            }
            assert!(patterns.insert(&foe.beats));
            for turn in 0..foe.beats.len() * 2 {
                let mut t = base.clone();
                t.forest[t.step].foe.clone_from(id);
                t.turn = turn as u32;
                for (i, f) in t.party.iter_mut().enumerate() {
                    f.hp = [51, 74, 59][i];
                    f.guard = [5, 0, 8][i];
                }
                let mark = foe.beats[turn % foe.beats.len()];
                let idx = match mark {
                    Mark::Rear | Mark::Guarded => 2,
                    Mark::Open | Mark::Strong => 1,
                    Mark::Front | Mark::Sweep => 0,
                    Mark::Line => turn % 3,
                };
                assert_eq!(t.next_target(&c), Some(t.party[idx].actor));
                let before = t.party.clone();
                t.foe_hits(&c);
                for (i, (then, now)) in before.iter().zip(&t.party).enumerate() {
                    assert_eq!(
                        (then.hp, then.guard) != (now.hp, now.guard),
                        i == idx || mark == Mark::Sweep,
                        "{id} {turn} {i}"
                    );
                }
                assert_eq!(t.turn, turn as u32 + 1);
                strikes += 1;
                // Live targeting must ignore a downed fighter, even if their
                // old shield is the strongest.
                t.turn = turn as u32;
                t.party[idx].hp = 0;
                assert_ne!(t.next_target(&c), Some(t.party[idx].actor));
                assert!(t.next_target(&c).is_some());
            }
        }
        assert_eq!(patterns.len(), 12);
        println!("{strikes} attacks and downed-target checks over 12 visitor patterns");
    }
}
