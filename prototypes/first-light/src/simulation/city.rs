use super::{add, ensure, spend, take_one};
use crate::{content::species_pair, *};
use anemoia::story::Effect;

/// A specialist belongs to exactly one place. Their presence is derived from
/// that building, leaving travelling companions, trust and family gates alone.
impl Project {
    pub fn specialist(self) -> (&'static str, Class) {
        use Project::*;
        match self {
            Home => ("Venn", Class::Guard),
            Glassworks => ("Copper", Class::Warden),
            Stall => ("Sela", Class::Warden),
            Keeper => ("Marl", Class::Ranger),
            Bedroom => ("Nella", Class::Lensmaker),
            Apiary => ("Perrin", Class::Ranger),
            Weavery => ("Ida", Class::Bellweaver),
            Orchard => ("Rill", Class::Rogue),
            Stable => ("Tarn", Class::Guard),
            Herbary => ("Ysra", Class::Mage),
        }
    }
    pub fn trade(self) -> &'static str {
        use Project::*;
        match self {
            Home => "Lodging",
            Glassworks => "Optics",
            Stall => "Smithing",
            Keeper => "Husbandry",
            Bedroom => "Family",
            Apiary => "Beekeeping",
            Weavery => "Weaving",
            Orchard => "Orcharding",
            Stable => "Horsemanship",
            Herbary => "Herbalism",
        }
    }
    /// The original plans still resolve in a single command. The town's one
    /// construction crew works on specialist commissions in real seconds.
    pub fn build_seconds(self) -> u64 {
        use Project::*;
        match self {
            Apiary => 45,
            Weavery => 90,
            Orchard => 180,
            Herbary => 210,
            Stable => 270,
            Home | Glassworks | Stall | Keeper | Bedroom => 0,
        }
    }
}

impl Game {
    /// Only pre-house visits can need this bridge. No old currency or kit is exchanged.
    pub(super) fn recover_foundation(&mut self, c: &Data) {
        for (k, n) in &c.rules.costs[&Project::Home].cost {
            let missing = n.saturating_sub(self.amount(k));
            add(&mut self.store, k, missing);
        }
    }
    pub(super) fn discover_jobs(&mut self) {
        for (open, cl) in [
            (self.proof_of_path, Class::Ranger),
            (self.built(Project::Stall), Class::Rogue),
            (self.has("read_dial"), Class::Mage),
        ] {
            if open {
                self.proficiency.entry(cl).or_insert(0);
            }
        }
    }
    pub fn joined(&self, p: Person) -> bool {
        match p {
            Person::Hero => true,
            Person::Copper => self.built(Project::Glassworks),
            other => self.people.get(&other).is_some_and(|r| r.joined),
        }
    }
    pub fn role(&self, c: &Data, p: Person) -> Class {
        match p {
            Person::Hero => self.hero,
            Person::Copper => Class::Warden,
            other => c.people[&other].class,
        }
    }
    pub fn level(&self, c: &Data, p: Person) -> u32 {
        (self.members[&p].xp / c.rules.xp_per_level).min(c.rules.level_cap)
    }
    pub fn stats(&self, c: &Data, p: Person) -> Stats {
        let job = &c.rules.classes[&self.role(c, p)];
        let lv = self.level(c, p);
        let mut v = std::array::from_fn(|i| job.base[i] + job.per_level[i] * lv);
        if p == Person::Copper {
            v = [74 + lv * 2, 10, 16, 16 + lv, 3];
        }
        // Fighter construction and kit comparisons both read these values.
        // A timer expiring mid-fight never mutates the deployed party.
        v[0] += u32::from(self.built(Project::Weavery)) * 9;
        v[1] += u32::from(self.built(Project::Herbary)) * 10;
        v[2] += u32::from(self.built(Project::Stable)) * 2;
        v
    }
    /// Called once at settlement after at least one win. City goods go
    /// through the same receipt and loss calculation as forest finds.
    pub(super) fn city_income(&self, pack: &mut Stacks) {
        if self.built(Project::Apiary) {
            add(pack, "wax", 2);
        }
        if self.built(Project::Orchard) {
            add(pack, "brass", 6);
        }
    }
    pub fn foundation_ready(&self, c: &Data) -> bool {
        !self.built(Project::Home)
            && self.has("first_light")
            && self.afford(&c.rules.costs[&Project::Home].cost)
    }
    pub fn afford(&self, cost: &Stacks) -> bool {
        cost.iter().all(|(k, q)| self.amount(k) >= *q)
    }
    pub(super) fn travel(&mut self, c: &Data, key: &str) -> Result {
        let next = self
            .progress
            .travel(&c.world, key)
            .ok_or("This passage is closed.")?;
        let dest = c
            .world
            .get(next.location.as_ref().unwrap().card)
            .ok_or("Missing destination.")?;
        ensure(dest.address.is_city(), "Choose an expedition at the stair.")?;
        self.progress = next;
        self.auto_talk = false;
        self.record(format!("You arrived at {}.", dest.name));
        Ok(())
    }
    pub(super) fn build(&mut self, c: &Data, b: Project) -> Result {
        let plan = &c.rules.costs[&b];
        ensure(!self.built(b), "Already built.")?;
        ensure(
            plan.requires.iter().all(|k| self.built(*k)),
            "Build the prerequisite first.",
        )?;
        if b == Project::Home {
            ensure(
                self.has("first_light"),
                "The first light is still above you.",
            )?;
        }
        if b.build_seconds() > 0 {
            ensure(
                self.construction.is_none(),
                "The builders are already at work.",
            )?;
            let due = self
                .time
                .checked_add(b.build_seconds())
                .ok_or("Invalid construction time.")?;
            spend(&mut self.store, &plan.cost)?;
            self.construction = Some((b, due));
            self.record(format!(
                "{}  ·  Work has begun. {} will arrive in {} seconds.",
                plan.title,
                b.specialist().0,
                b.build_seconds()
            ));
            return Ok(());
        }
        spend(&mut self.store, &plan.cost)?;
        self.raise(c, b);
        Ok(())
    }
    pub(super) fn validate_construction(&self, c: &Data) -> Result {
        ensure(
            self.construction.is_none_or(|(b, due)| {
                !self.built(b)
                    && due > self.time
                    && due - self.time <= b.build_seconds()
                    && c.rules.costs[&b].requires.iter().all(|&p| self.built(p))
            }),
            "The building under construction no longer matches its plans.",
        )?;
        ensure(
            !self.sela_due
                || self.built(Project::Stall)
                    && self
                        .people
                        .get(&Person::Sela)
                        .is_some_and(|r| !r.met && !r.joined),
            "The tinker’s arrival no longer matches the house.",
        )
    }
    pub(super) fn finish_construction(&mut self, c: &Data) {
        if let Some((b, due)) = self.construction
            && self.time >= due
        {
            self.construction = None;
            self.raise(c, b);
        }
    }
    fn raise(&mut self, c: &Data, b: Project) {
        let plan = &c.rules.costs[&b];
        self.buildings.insert(b);
        if b == Project::Home {
            self.rescue_due = true;
        } else if b == Project::Stall {
            self.sela_due = true;
        }
        self.discover_jobs();
        self.progress
            .apply(self.here(), &[Effect::Set(plan.flag.clone())]);
        if b == Project::Glassworks {
            self.progress.apply(
                self.here(),
                &[
                    Effect::Set("lens_taken".into()),
                    Effect::Equip("Viewing glass".into()),
                ],
            );
            add(&mut self.store, "lens", 1);
        }
        self.record(&plan.raised);
    }
    /// The engine reads living fighters in row-major order. Front, then rear.
    /// Keep the holes as well as that order across reloads and recruitment.
    pub fn ranks(&self) -> [Option<Person>; 6] {
        self.formation
            .unwrap_or_else(|| std::array::from_fn(|i| self.group.get(i).copied()))
    }
    pub fn position(&self, p: Person) -> Option<usize> {
        self.ranks().iter().position(|v| *v == Some(p))
    }
    fn commit_ranks(&mut self, slots: [Option<Person>; 6]) {
        self.group = slots.iter().flatten().copied().collect();
        self.formation = Some(slots);
    }
    pub(super) fn add_traveller(&mut self, c: &Data, p: Person) -> Result {
        let mut slots = self.ranks();
        let i = slots
            .iter()
            .take(c.rules.seats)
            .position(Option::is_none)
            .ok_or("Move a companion to reserve first.")?;
        slots[i] = Some(p);
        self.commit_ranks(slots);
        Ok(())
    }
    pub(super) fn seat(&mut self, c: &Data, p: Person) -> Result {
        ensure(
            self.joined(p) && p != Person::Hero,
            "The hero travels with the party. Recruit other residents first.",
        )?;
        if let Some(i) = self.position(p) {
            let mut slots = self.ranks();
            slots[i] = None;
            self.commit_ranks(slots);
            self.record(format!("{} waits in reserve.", c.name(p)));
        } else {
            self.add_traveller(c, p)?;
            self.record(format!("{} will travel with you.", c.name(p)));
        }
        Ok(())
    }
    pub(super) fn place(&mut self, c: &Data, p: Person, slot: u8) -> Result {
        let dest = usize::from(slot);
        ensure(
            dest < c.rules.seats && self.joined(p),
            "Choose an available traveller and a numbered space.",
        )?;
        let mut slots = self.ranks();
        if let Some(src) = self.position(p) {
            slots.swap(src, dest);
        } else {
            ensure(
                slots[dest] != Some(Person::Hero),
                "The hero must travel. Choose a different space.",
            )?;
            slots[dest] = Some(p);
        }
        self.commit_ranks(slots);
        self.record(format!(
            "{} · {} row  {}   /   {} takes the first blow.",
            c.name(p),
            if dest < 3 { "Front" } else { "Back" },
            dest % 3 + 1,
            c.name(self.group[0])
        ));
        Ok(())
    }
    pub(super) fn lead(&mut self, c: &Data, p: Person) -> Result {
        ensure(self.group.contains(&p), "Choose a travelling member.")?;
        self.place(c, p, 0)
    }
    pub(super) fn equip(&mut self, c: &Data, p: Person, k: &str, target: Option<Slot>) -> Result {
        ensure(self.joined(p), "This companion has not joined.")?;
        let item = c.rules.items.get(k).ok_or("Unknown item")?;
        let slot = target.or(item.slot).ok_or("No equipment slot")?;
        ensure(
            slot.accepts(item.slot),
            "This item does not fit the chosen slot.",
        )?;
        ensure(
            self.members[&p].kit.get(&slot).is_none_or(|old| old != k),
            "Already equipped in that slot.",
        )?;
        take_one(&mut self.store, k)?;
        if let Some(old) = self
            .members
            .get_mut(&p)
            .unwrap()
            .kit
            .insert(slot, k.to_string())
        {
            add(&mut self.store, &old, 1);
            if slot == Slot::Tool {
                self.unfit(p);
            }
        }
        self.record(format!("{}  /  {} equipped.", c.name(p), item.name));
        Ok(())
    }
    fn unfit(&mut self, p: Person) {
        for v in self.captures.values_mut() {
            if v.fitted == Some(p) {
                v.fitted = None;
            }
        }
    }
    pub(super) fn unequip(&mut self, c: &Data, p: Person, slot: Slot) -> Result {
        let old = self
            .members
            .get_mut(&p)
            .unwrap()
            .kit
            .remove(&slot)
            .ok_or("Empty slot")?;
        add(&mut self.store, &old, 1);
        if slot == Slot::Tool {
            self.unfit(p);
        }
        self.record(format!("{} returned to storage.", c.rules.items[&old].name));
        Ok(())
    }
    pub(super) fn craft(&mut self, c: &Data, k: &str) -> Result {
        let recipe = c.rules.recipes.get(k).ok_or("No recipe here.")?;
        ensure(
            self.built(recipe.workshop),
            format!("Requires {}.", c.rules.costs[&recipe.workshop].title),
        )?;
        ensure(
            recipe.workshop != Project::Stall || !self.sela_due,
            "Win a fight in Lantern Wood to bring Sela to the workbench.",
        )?;
        spend(&mut self.store, &recipe.cost)?;
        add(&mut self.store, k, recipe.count);
        self.record(format!(
            "Made {} × {}.",
            c.rules.items[k].name, recipe.count
        ));
        Ok(())
    }
    pub(super) fn refine(&mut self, c: &Data) -> Result {
        ensure(
            self.built(Project::Glassworks) && !self.refined,
            "The wheel is not available.",
        )?;
        spend(&mut self.store, &c.rules.rim)?;
        self.refined = true;
        self.record("Nella cut a second rim. Each equipped tool now has one socket.");
        Ok(())
    }
    pub(super) fn fit(&mut self, c: &Data, id: u64, p: Option<Person>) -> Result {
        ensure(self.refined, "Refine a rim at the glassworks first.")?;
        if let Some(actor) = p {
            ensure(
                self.joined(actor) && self.members[&actor].kit.contains_key(&Slot::Tool),
                "Equip a tool first.",
            )?;
            self.unfit(actor);
        }
        let s = self
            .captures
            .get_mut(&id)
            .ok_or("This creature is no longer among your captures.")?;
        s.fitted = p;
        let msg = match p {
            Some(a) => format!(
                "{} · {:?} fitted to {}’s tool.",
                c.road.species[&s.species].name,
                s.talent,
                c.name(a)
            ),
            None => format!("No. {id} has returned to your captured creatures."),
        };
        self.record(msg);
        Ok(())
    }
    pub fn compatible(&self, c: &Data, a: u64, b: u64) -> Result<(String, String)> {
        ensure(self.built(Project::Keeper), "Build the keeper’s house.")?;
        ensure(a != b, "Choose two different individuals.")?;
        let first = self.captures.get(&a).ok_or("First creature missing.")?;
        let second = self.captures.get(&b).ok_or("Second creature missing.")?;
        ensure(
            first.fitted.is_none() && second.fitted.is_none(),
            "Remove fitted creatures first.",
        )?;
        let key = species_pair(&first.species, &second.species);
        ensure(
            c.breeding.contains_key(&key),
            "The keeper knows no pairing for these two.",
        )?;
        Ok(key)
    }
    pub(super) fn breed(&mut self, c: &Data, a: u64, b: u64) -> Result {
        let key = self.compatible(c, a, b)?;
        let pool = &c.breeding[&key];
        let species = pool[self.rng.breeding.below(pool.len() as u32) as usize].clone();
        let info = &c.road.species[&species];
        let talent = info.powers[self.rng.breeding.below(info.powers.len() as u32) as usize];
        let id = self.identity();
        self.book.push(Discovery {
            first: self.captures.remove(&a).unwrap(),
            second: self.captures.remove(&b).unwrap(),
            offspring: id,
            species: species.clone(),
        });
        self.captures.insert(
            id,
            Specimen {
                id,
                species,
                talent,
                trip: 0,
                parents: Some((a, b)),
                fitted: None,
            },
        );
        self.record(format!(
            "The keeper inks a new line. {}  ·  No. {id}  ·  {talent:?}",
            info.name
        ));
        Ok(())
    }
}

#[cfg(test)]
mod tests;
