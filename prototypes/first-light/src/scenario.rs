//! A controller for regression playthroughs. No scene jumps, synthetic victories,
//! inventory grants or save patches. Each input is a normal domain operation.
use crate::*;
use std::collections::BTreeMap;

pub struct Walk<'a> {
    pub c: &'a Data,
    pub game: Game,
    pub replay: Replay,
    pub stops: BTreeMap<&'static str, Game>,
}
impl<'a> Walk<'a> {
    pub fn start(c: &'a Data, seed: u64) -> Self {
        let now = 1_800_000_000;
        Self {
            c,
            game: Game::new(c, seed, now),
            replay: Replay {
                seed,
                now,
                inputs: vec![],
            },
            stops: BTreeMap::new(),
        }
    }
    pub fn stop(&mut self, k: &'static str) -> Result {
        self.game
            .validate(self.c)
            .map_err(|e| format!("{k}: {e}"))?;
        self.stops.insert(k, self.game.clone());
        Ok(())
    }
    pub fn input(&mut self, i: Input) -> Result {
        self.game
            .step(self.c, i.clone())
            .map_err(|e| format!("Input {} · {i:?} · {e}", self.replay.inputs.len()))?;
        self.replay.inputs.push(i);
        Ok(())
    }
    pub fn act(&mut self, cmd: Command) -> Result {
        self.input(Input::Act(cmd))
    }
    pub fn wait(&mut self, seconds: u64) -> Result {
        self.input(Input::Clock(self.game.time + seconds))
    }
    pub fn ticks(&mut self, n: u32) -> Result {
        self.input(Input::Ticks(n))
    }
    pub fn series(&mut self, cmds: impl IntoIterator<Item = Command>) -> Result {
        for k in cmds {
            self.act(k)?;
        }
        Ok(())
    }
    pub fn talk(&mut self, p: Person, level: u32) -> Result {
        self.act(Command::Focus(p))?;
        for _ in 0..64 {
            if self.game.people[&p].trust >= level {
                return Ok(());
            }
            let reply = self.c.people[&p].scenes[self.game.scene(self.c, p)].trust;
            self.act(Command::Reply(reply))?;
        }
        Err("Trust never reached".into())
    }
    pub fn run(&mut self, r: Route) -> Result<Reason> {
        self.act(Command::Depart(r, false))?;
        if r == Route::Orrery && !self.game.has("read_dial") {
            self.stop("orrery-entry")?;
        }
        for _ in 0..600 {
            let Some(run) = &self.game.expedition else {
                break;
            };
            let mark = match run.wave(self.c).foe.as_str() {
                "dial" if r == Route::Orrery => Some(if self.game.has("read_dial") {
                    "sun-dial"
                } else {
                    "moon-dial"
                }),
                "moth" => Some("east-roof"),
                "school" => Some("roll-call"),
                _ => None,
            };
            if let Some(name) = mark
                && run.phase == Phase::Fight
                && !self.stops.contains_key(name)
            {
                self.stop(name)?;
            }
            self.ticks(HZ / 2)?;
        }
        if self.game.expedition.is_some() {
            return Err("Auto could not complete a crossing.".into());
        }
        let reason = self.game.receipts.front().unwrap().reason;
        if r == Route::Arcade && reason == Reason::Defeat {
            self.stop("defeat")?;
        }
        if r == Route::School {
            self.stop("bell-return")?;
        }
        self.act(Command::Dismiss)?;
        Ok(reason)
    }
    pub fn rescue(&mut self) -> Result {
        use Command::*;
        self.act(Delve(false))?;
        for _ in 0..HZ * 90 {
            let t = self.game.expedition.as_ref().ok_or("Rescue ended early")?;
            if t.wins != 0 {
                break;
            }
            if t.phase == Phase::Fight && !self.stops.contains_key("search") {
                self.stop("search")?;
            }
            self.ticks(1)?;
        }
        self.ticks(HZ)?;
        self.stop("saved-two")?;
        self.act(Retreat)?;
        self.stop("rescue-return")?;
        self.act(Dismiss)?;
        if self.game.rescue_due {
            return Err("The travellers are still in the wood".into());
        }
        Ok(())
    }
    pub fn opening(&mut self) -> Result {
        use Command::*;
        self.stop("meadow")?;
        self.act(Depart(Route::FirstLight, false))?;
        self.ticks(HZ * 2)?;
        self.stop("trail")?;
        self.ticks(HZ * 4)?;
        self.stop("solo")?;
        while self
            .game
            .expedition
            .as_ref()
            .is_some_and(|run| run.wins == 0)
        {
            self.ticks(5)?;
        }
        self.stop("clearing")?;
        while self
            .game
            .expedition
            .as_ref()
            .is_some_and(|run| run.step == 0)
        {
            self.ticks(5)?;
        }
        self.ticks(2 * HZ)?;
        self.stop("birches")?;
        self.ticks(HZ * 90)?;
        self.stop("return")?;
        self.act(Dismiss)?;
        self.stop("foundation")?;
        self.act(Build(Project::Home))?;
        self.stop("empty-house")?;
        self.rescue()?;
        self.stop("lantern")?;
        self.act(Focus(Person::Nella))?;
        self.stop("nella")?;
        let reply = self.c.people[&Person::Nella].scenes[0].trust;
        self.act(Reply((reply + 1) % 3))?;
        self.stop("neutral")?;
        let next = self.game.scene(self.c, Person::Nella);
        self.act(Reply(self.c.people[&Person::Nella].scenes[next].trust))?;
        self.stop("trust")?;
        self.talk(Person::Nella, self.c.rules.threshold)?;
        self.act(Recruit(Person::Nella))?;
        self.talk(Person::Venn, self.c.rules.threshold)?;
        self.stop("left-behind")?;
        self.act(Listen(Person::Venn))?;
        self.stop("heard-venn")?;
        self.run(Route::FirstLight)?;
        self.act(Focus(Person::Venn))?;
        self.stop("return-proof")?;
        self.act(Recruit(Person::Venn))?;
        self.act(Lead(Person::Venn))?;
        self.act(Build(Project::Glassworks))?;
        self.act(Equip(Person::Nella, "lens".into()))?;
        self.stop("party")?;
        self.run(Route::Orrery)?;
        self.stop("moon")?;
        self.run(Route::Orrery)?;
        if !self.game.has("sun_seen") {
            return Err("The high gate did not open".into());
        }
        self.stop("sun")
    }
    pub fn hunt(&mut self, r: Route) -> Result {
        use Command::*;
        self.act(Depart(r, false))?;
        for _ in 0..1600 {
            let Some(t) = self.game.expedition.as_ref() else {
                break;
            };
            match t.phase {
                Phase::Offer { .. } => {
                    self.stop("loot")?;
                    self.act(Choose(0))?;
                }
                Phase::Wax { .. } => {
                    self.stop("wax")?;
                    self.act(Gather)?;
                }
                Phase::Fight if t.wave(self.c).foe == "tortoise" => {
                    self.stop("cistern")?;
                    self.act(Retreat)?;
                }
                Phase::Fight if t.can_catch() => {
                    if t.wave(self.c).foe == "louse" {
                        self.stop("catch")?;
                    }
                    self.act(Snare)?;
                }
                Phase::Fight if t.wave(self.c).foe == "louse" && t.foe_hp * 2 > t.foe_max => {
                    if !self.stops.contains_key("market") {
                        self.stop("market")?;
                    }
                    self.ticks(15)?;
                }
                _ => self.ticks(15)?,
            }
        }
        if self.game.expedition.is_some() {
            return Err("Hunt didn't settle".into());
        }
        self.stop("manual")?;
        self.act(Dismiss)
    }
    /// Branch off the field case checkpoint without rewriting the main input tape.
    /// The keeper and fitted Nella stay home while the two remaining fighters
    /// try to take new catches past the tortoise without armour.
    pub fn alternate_return(&mut self) -> Result {
        let mut g = self
            .stops
            .get("case")
            .ok_or("Reach the field case first.")?
            .clone();
        g.apply(self.c, Command::Seat(Person::Nella))?;
        g.apply(self.c, Command::Depart(Route::Arcade, false))?;
        for _ in 0..1800 {
            let Some(t) = &g.expedition else { break };
            if t.can_catch() && t.step < 3 {
                g.apply(self.c, Command::Snare)?;
            }
            g.advance(self.c, 6)?;
        }
        if !g.reading {
            return Err("The alternative climb did not settle.".into());
        }
        g.validate(self.c)?;
        self.stops.insert("risk", g);
        Ok(())
    }
    pub fn full(&mut self) -> Result {
        use Command::*;
        use Person::*;
        self.opening()?;
        self.run(Route::Arcade)?;
        self.stop("wall")?;
        for _ in 0..12 {
            self.hunt(Route::Arcade)?;
            let count = |k: &str| {
                self.game
                    .captures
                    .values()
                    .filter(|s| s.species == k)
                    .count()
            };
            if count("louse") >= 2 && count("snail") >= 1 && self.game.amount("brass") >= 105 {
                break;
            }
        }
        self.act(Build(Project::Stall))?;
        self.stop("stall-empty")?;
        if self.game.sela_due {
            self.act(Delve(false))?;
            for _ in 0..HZ * 90 {
                if self.game.expedition.as_ref().is_some_and(|t| t.wins > 0) {
                    break;
                }
                self.ticks(1)?;
            }
            self.act(Retreat)?;
            self.stop("sela-home")?;
            self.act(Dismiss)?;
        }
        self.act(Build(Project::Keeper))?;
        self.act(Refine)?;
        let ids = self
            .game
            .captures
            .values()
            .filter(|s| s.species == "louse")
            .map(|s| s.id)
            .collect::<Vec<_>>();
        let snail = self
            .game
            .captures
            .values()
            .find(|s| s.species == "snail")
            .ok_or("No free snail")?
            .id;
        if ids.len() < 2 {
            return Err("No second lamp louse".into());
        }
        self.act(Fit(ids[0], Some(Nella)))?;
        self.stop("case")?;
        self.stop("pair")?;
        self.act(Breed(ids[1], snail))?;
        self.stop("book")?;
        self.act(Travel("street".into()))?;
        self.stop("find-sela")?;
        self.talk(Sela, 2)?;
        self.act(Recruit(Sela))?;
        self.stop("stall")?;
        self.act(Visit(Sela, Bond::Friends))?;
        self.stop("cups")?;
        self.act(Travel("latch".into()))?;
        self.stop("balcony")?;
        self.act(Travel("balcony".into()))?;
        self.stop("lamps")?;
        self.act(Travel("arch".into()))?;
        self.series([Focus(Nella), Gift(Nella), Visit(Nella, Bond::Friends)])?;
        self.stop("bird")?;
        self.act(Visit(Nella, Bond::Date))?;
        self.stop("date")?;
        self.act(Build(Project::Bedroom))?;
        self.talk(Nella, self.c.rules.maximum)?;
        self.act(Invite(Nella))?;
        self.stop("waiting")?;
        self.series([Equip(Venn, "mantle".into()), Equip(Hero, "mantle".into())])?;
        if self.game.amount("mantle") > 0 {
            self.act(Equip(Nella, "mantle".into()))?;
        }
        self.act(Depart(Route::Arcade, false))?;
        for _ in 0..1200 {
            let Some(t) = &self.game.expedition else {
                break;
            };
            match t.phase {
                Phase::Offer { .. } => self.act(Choose(2))?,
                Phase::Wax { .. } => {
                    self.stop("wax")?;
                    self.act(Gather)?;
                }
                Phase::Fight if t.enemy(self.c).trick == Trick::Surge && t.flash => {
                    self.act(Flash)?;
                    self.stop("flash")?;
                }
                Phase::Fight if !t.helped && t.foe_hp > t.foe_max / 2 => self.act(Assist)?,
                Phase::Crossing { .. } if t.wave(self.c).foe == "tortoise" => self.act(Retreat)?,
                _ => self.ticks(15)?,
            }
        }
        self.stop("sluice")?;
        if !self.game.has("sluice") {
            return Err(format!(
                "Boss still stands · {:?}",
                self.game.receipts.front()
            ));
        }
        self.act(Dismiss)?;
        self.wait(WAIT)?;
        self.stop("iris")?;
        self.act(Welcome(self.game.children[0].id))?;
        self.act(Practice(Class::Bellweaver))?;
        self.ticks(2 * HZ)?;
        self.stop("study")?;
        self.ticks(2 * HZ)?;
        self.stop("counter")?;
        self.ticks(HZ * 60)?;
        self.act(Switch(Class::Bellweaver))?;
        self.act(Focus(Venn))?;
        self.act(Craft("tracing".into()))?;
        self.act(Gift(Venn))?;
        self.act(Visit(Venn, Bond::Date))?;
        self.stop("long-way")?;
        self.talk(Venn, self.c.rules.maximum)?;
        self.stop("venn")?;
        self.act(Invite(Venn))?;
        self.wait(WAIT)?;
        self.act(Welcome(self.game.children[1].id))?;
        self.stop("rowan")?;
        self.act(Practice(Class::Chimeguard))?;
        self.ticks(HZ * 60)?;
        self.act(Switch(Class::Chimeguard))?;
        self.stop("mastery")?;
        self.run(Route::School)?;
        self.stop("school")?;
        self.run(Route::Gutter)?;
        self.stop("gutter")?;
        Ok(())
    }
}

/// Build a repeatable equipment study from the three-person checkpoint.
/// Real clears and receipts supply every piece. Never grant stock to the player.
pub fn outfitted(c: &Data, mut g: Game) -> Result<Game> {
    use Command::*;
    use Person::*;
    for _ in 0..c.rules.trail_gear.len() {
        g.apply(c, Delve(false))?;
        for _ in 0..HZ * 100 {
            let Some(t) = g.expedition.as_ref() else {
                break;
            };
            if t.wins >= 2 {
                g.apply(c, Retreat)?;
                break;
            }
            g.advance(c, 1)?;
        }
        g.apply(c, Dismiss)?;
    }
    for item in &c.rules.trail_gear {
        if g.amount(item) < 2 {
            return Err(format!("Did not earn a pair of {item} on the trail."));
        }
    }
    g.apply(c, Craft("lens".into()))?;
    for (p, k) in [
        (Hero, "lens"),
        (Hero, "wrap"),
        (Hero, "hood"),
        (Hero, "stride"),
        (Hero, "basalt"),
        (Venn, "greaves"),
        (Nella, "bellcap"),
    ] {
        g.apply(c, Equip(p, k.into()))?;
    }
    g.apply(c, EquipAt(Hero, "ember".into(), Slot::Band))?;
    g.validate(c)?;
    Ok(g)
}

/// Gather all three junk types using two complete floors of alternating drops.
/// The resulting checkpoint also has real held and worn equipment to protect.
pub fn at_water(c: &Data, party: Game) -> Result<Game> {
    use Command::*;
    let mut g = outfitted(c, party)?;
    for _ in 0..2 {
        g.apply(c, Delve(false))?;
        for _ in 0..HZ * 120 {
            let Some(t) = g.expedition.as_ref() else {
                break;
            };
            if t.wins == 3 {
                g.apply(c, Retreat)?;
                break;
            }
            g.advance(c, 1)?;
        }
        g.apply(c, Dismiss)?;
    }
    g.validate(c)?;
    Ok(g)
}
