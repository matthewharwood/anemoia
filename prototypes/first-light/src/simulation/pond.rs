//! A launch reserves exactly one basket. On a hit the existing wish draw
//! is saved immediately, but bringing the return home takes a fresh input.
//! Earlier replay commands retain their original settlement semantics.
use super::{add, ensure, spend, take_one};
use crate::*;

enum Settlement {
    Legacy,
    Instant,
    Shore,
}
impl Game {
    pub(super) fn valid_shore(&self, c: &Data) -> bool {
        self.pond.shore.as_ref().is_none_or(|b| {
            self.built(Project::Home)
                && ShoreCast::reachable(b.aim)
                && !b.items.is_empty()
                && b.items.iter().all(|(k, n)| {
                    *n > 0
                        && c.rules.pond.values.contains_key(k)
                        && c.rules.items[k].kind == crate::content::LootKind::Junk
                })
                && (!b.accepted()
                    || self.pond.last.as_ref().is_some_and(|r| {
                        r.arc == b.arc
                            && r.landing == b.landing()
                            && r.contents == b.items
                            && u64::from(r.brass) >= u64::from(r.count)
                    }))
        })
    }
    pub(super) fn launch(&mut self, c: &Data, b: ShoreCast) -> Result {
        ensure(self.pond.shore.is_none(), "Pick up the last return first.")?;
        ensure(
            self.here() == c.home() && self.built(Project::Home),
            "Return to the pond.",
        )?;
        ensure(
            ShoreCast::reachable(b.aim),
            "Aim at the pond or the grass beside it.",
        )?;
        let stock = self.junk(c);
        ensure(
            !b.items.is_empty()
                && b.items
                    .iter()
                    .all(|(k, n)| *n > 0 && stock.get(k).is_some_and(|stored| stored >= n)),
            "Choose only loose junk from your bag.",
        )?;
        if b.accepted() {
            self.cast_batch(c, &b.items, b.landing(), b.arc, Settlement::Shore)?;
        } else {
            spend(&mut self.store, &b.items)?;
        }
        self.pond.shore = Some(b);
        Ok(())
    }
    pub(super) fn collect_shore(&mut self, c: &Data) -> Result {
        ensure(self.here() == c.home(), "Return to the pond.")?;
        let batch = self.pond.shore.take().ok_or("Nothing to pick up.")?;
        let payment = if batch.accepted() {
            let r = self
                .pond
                .last
                .as_ref()
                .ok_or("Missing return at the shore.")?;
            let values = r.payment();
            let message = r.description(c);
            self.record(message);
            values
        } else {
            batch.items
        };
        for (key, n) in payment {
            ensure(
                self.amount(&key).checked_add(n).is_some(),
                "Make room in this stack before collecting.",
            )?;
            add(&mut self.store, &key, n);
        }
        Ok(())
    }
    pub fn pond_name<'a>(c: &'a Data, key: &str) -> &'a str {
        &c.rules.items[key].name
    }
    /// The first copy of a keepsake or piece of gear is reserved. A spare
    /// worn by someone never enters the list. Only the store can be debited.
    pub fn spare(&self, c: &Data, k: &str) -> u32 {
        if !self.built(Project::Home) {
            return 0;
        }
        if !c.rules.pond.values.contains_key(k) {
            return 0;
        }
        let reserve = if k == "wax" && !self.built(Project::Glassworks) {
            c.rules.costs[&Project::Glassworks]
                .cost
                .get("wax")
                .copied()
                .unwrap_or(0)
        } else if c.rules.items[k].slot.is_some() {
            u32::from(
                !self
                    .members
                    .values()
                    .any(|m| m.kit.values().any(|v| v == k)),
            )
        } else {
            u32::from(
                c.people
                    .iter()
                    .any(|(p, d)| d.favorite == k && !self.people[p].gift),
            )
        };
        self.amount(k).saturating_sub(reserve)
    }
    pub fn offerings<'a>(&self, c: &'a Data) -> Vec<&'a str> {
        let mut items = c
            .rules
            .pond
            .values
            .keys()
            .filter(|id| self.spare(c, id) > 0)
            .map(String::as_str)
            .collect::<Vec<_>>();
        items.sort_by_key(|&k| (k != "pebble", c.rules.pond.values[k]));
        items
    }
    /// The public pond only offers unprotected junk. The previous individual
    /// commands remain readable for earlier replays.
    pub fn junk(&self, c: &Data) -> Stacks {
        c.rules
            .pond
            .values
            .keys()
            .filter_map(|id| {
                let n = self.spare(c, id);
                (n > 0 && c.rules.items[id].kind == crate::content::LootKind::Junk)
                    .then(|| (id.clone(), n))
            })
            .collect()
    }
    pub fn junk_count(&self, c: &Data) -> u32 {
        self.junk(c).values().copied().fold(0, u32::saturating_add)
    }
    pub fn handful(&self) -> u8 {
        self.amount("pebble").min(u32::from(HANDFUL)) as u8
    }
    pub(super) fn toss(&mut self, c: &Data, item: &str, landing: [i16; 2], count: u8) -> Result {
        ensure(
            self.built(Project::Home) && self.here() == c.home(),
            "Meet the reflection by your house.",
        )?;
        ensure(
            PondReturn::in_water(landing),
            "Aim inside the pond. You still have your item.",
        )?;
        ensure(
            (1..=HANDFUL).contains(&count) && (count == 1 || item == "pebble"),
            "Only a handful of window pebbles can be tossed together.",
        )?;
        ensure(
            self.spare(c, item) >= u32::from(count),
            "No spare to throw. Your last keepsake or piece of gear is safe.",
        )?;
        self.cast_batch(
            c,
            &Stacks::from([(item.to_owned(), u32::from(count))]),
            landing,
            ThrowArc::Skip,
            Settlement::Legacy,
        )
    }

    pub(super) fn wish(
        &mut self,
        c: &Data,
        selection: &Stacks,
        landing: [i16; 2],
        arc: ThrowArc,
    ) -> Result {
        ensure(
            self.here() == c.home() && self.built(Project::Home),
            "Meet the reflection by your house.",
        )?;
        ensure(
            PondReturn::in_water(landing),
            "Aim inside the pond. You still have your junk.",
        )?;
        let stock = self.junk(c);
        ensure(
            !selection.is_empty()
                && selection
                    .iter()
                    .all(|(k, &n)| n > 0 && stock.get(k).is_some_and(|&have| have >= n)),
            "Only loose junk can go into this wish. Check your bag.",
        )?;
        self.cast_batch(c, selection, landing, arc, Settlement::Instant)
    }
    fn cast_batch(
        &mut self,
        c: &Data,
        selection: &Stacks,
        landing: [i16; 2],
        arc: ThrowArc,
        mode: Settlement,
    ) -> Result {
        ensure(self.pond.shore.is_none(), "Pick up the last return first.")?;
        let legacy = matches!(mode, Settlement::Legacy);
        let count = selection
            .values()
            .try_fold(0u32, |sum, &n| sum.checked_add(n))
            .ok_or("Choose a smaller wish.")?;
        let mut order = selection.keys().collect::<Vec<_>>();
        order.sort_by_key(|k| k.as_str() != "pebble");
        let mut receipt = PondReturn {
            item: order[0].clone(),
            landing,
            count,
            arc,
            contents: if legacy {
                Stacks::new()
            } else {
                selection.clone()
            },
            brass: 0,
            glint: Glint::Brass,
            gift: None,
            other_gifts: vec![],
        };
        // Exactly the draws used by single throws. The displayed sample of
        // flying models never determines how many items are paid out.
        for key in order {
            for _ in 0..selection[key] {
                let (glint, brass, gift) = self.one_cast(c, key, landing)?;
                receipt.brass = receipt
                    .brass
                    .checked_add(brass)
                    .ok_or("Choose a smaller wish.")?;
                receipt.glint = receipt.glint.max(glint);
                if let Some(k) = gift {
                    if receipt.gift.is_none() {
                        receipt.gift = Some(k);
                    } else {
                        receipt.other_gifts.push(k);
                    }
                }
            }
        }
        if matches!(mode, Settlement::Shore) {
            // one_cast uses the same transient inventory for gift selection
            // within a batch. No other command observes these funds.
            spend(&mut self.store, &receipt.payment())?;
        } else {
            self.record(receipt.description(c));
        }
        self.pond.last = Some(receipt);
        Ok(())
    }
    /// A Gold piece can return a current resident's favorite, never itself.
    /// Recheck each piece because earlier gifts can change the preference.
    pub fn pond_recipient(&self, c: &Data, item: &str) -> Option<Person> {
        c.people
            .iter()
            .filter(|(p, d)| self.present(c, **p) && d.favorite != item)
            .min_by_key(|(p, d)| {
                let r = &self.people[p];
                (
                    r.gift,
                    !r.met,
                    self.amount(&d.favorite) > 0,
                    self.focus != Some(**p),
                )
            })
            .map(|(p, _)| *p)
    }

    fn one_cast(
        &mut self,
        c: &Data,
        item: &str,
        landing: [i16; 2],
    ) -> Result<(Glint, u32, Option<String>)> {
        let rules = &c.rules.pond;
        let index = self.pond.throws.checked_add(1).ok_or("Too many wishes.")?;
        let mut rng = Stream::water(self.seed, index);
        let roll = rng.percent();
        let glint = if self.pond.since_gold >= rules.gold_by - 1 || roll <= rules.gold_percent {
            Glint::Gold
        } else if roll <= rules.gold_percent + rules.silver_percent {
            Glint::Silver
        } else {
            Glint::Brass
        };
        let brass = rules.values[item]
            + u32::from(PondReturn::on_light(landing))
            + match glint {
                Glint::Brass => 0,
                Glint::Silver => 2,
                Glint::Gold => 5,
            };
        let gift = if glint == Glint::Gold {
            self.pond_recipient(c, item)
                .map(|p| c.people[&p].favorite.clone())
        } else {
            None
        };
        ensure(
            self.amount("brass").checked_add(brass).is_some()
                && gift.as_ref().is_none_or(|id| self.amount(id) < u32::MAX),
            "No room in that stack. Nothing spent.",
        )?;
        take_one(&mut self.store, item)?;
        add(&mut self.store, "brass", brass);
        if let Some(k) = &gift {
            add(&mut self.store, k, 1);
        }
        self.pond.throws = index;
        self.pond.since_gold = if glint == Glint::Gold {
            0
        } else {
            self.pond.since_gold + 1
        };
        Ok((glint, brass, gift))
    }

    pub fn can_tip(&self, c: &Data, p: Person) -> bool {
        self.people
            .get(&p)
            .is_some_and(|r| r.met && r.talks > 0 && !r.tipped && r.trust < c.rules.maximum)
            && self.amount("brass") >= c.rules.pond.tip
    }
    pub(super) fn tip(&mut self, c: &Data, p: Person) -> Result {
        ensure(
            self.can_tip(c, p),
            "Talk first. Each person accepts brass once, before full trust.",
        )?;
        let cost = c.rules.pond.tip;
        spend(&mut self.store, &[("brass".into(), cost)].into())?;
        self.people.get_mut(&p).unwrap().tipped = true;
        let line = &c.rules.pond.jokes[&p];
        self.trust(c, p, line, 1);
        self.record(format!("{}  ·  Trust rose  ·  {line}", c.name(p)));
        Ok(())
    }
}
impl PondReturn {
    fn payment(&self) -> Stacks {
        let mut values = self.gift_stacks();
        add(&mut values, "brass", self.brass);
        values
    }
    fn description(&self, c: &Data) -> String {
        let gifts = self
            .gift_stacks()
            .iter()
            .map(|(id, n)| format!("  +  {} ×{n}", c.rules.items[id].name))
            .collect::<String>();
        let what = if self.count == 1 {
            Game::pond_name(c, &self.item).to_owned()
        } else if self.contents.is_empty() {
            format!("{} window pebbles", self.count)
        } else {
            format!("{} pieces of junk", self.count)
        };
        format!("The pond  ·  {what} returned {} brass{gifts}.", self.brass)
    }
}
