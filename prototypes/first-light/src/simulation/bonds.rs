use super::{ensure, take_one};
use crate::*;

impl Game {
    pub fn present(&self, c: &Data, p: Person) -> bool {
        !(self.rescue_due && matches!(p, Person::Nella | Person::Venn)
            || self.sela_due && p == Person::Sela)
            && c.people.get(&p).is_some_and(|r| self.built(r.project))
    }
    pub(super) fn focus_on(&mut self, c: &Data, p: Person) -> Result {
        ensure(self.present(c, p), "This resident has not arrived.")?;
        self.focus = Some(p);
        self.auto_talk = false;
        let relation = self.people.get_mut(&p).unwrap();
        if !relation.met {
            relation.met = true;
            let greeting = if self.needs_to_listen(p) {
                self.invitation_line(p).unwrap_or(&c.people[&p].greeting)
            } else {
                &c.people[&p].greeting
            };
            self.record(greeting.to_owned());
        }
        Ok(())
    }
    pub(super) fn trust(&mut self, c: &Data, p: Person, memory: &str, amount: u32) -> bool {
        let Some(r) = self.people.get_mut(&p) else {
            return false;
        };
        let prev = r.trust;
        r.trust = (r.trust + amount).min(c.rules.maximum);
        if r.trust != prev {
            r.memory = memory.into();
            true
        } else {
            false
        }
    }
    pub fn scene(&self, c: &Data, p: Person) -> usize {
        let len = c.people[&p].scenes.len();
        let r = &self.people[&p];
        let n = r.scene as usize;
        if matches!(p, Person::Nella | Person::Venn) && len > 2 && (r.joined || n >= 2) {
            2 + n.saturating_sub(2) % (len - 2)
        } else {
            n % len
        }
    }
    pub(super) fn reply(&mut self, c: &Data, n: usize, auto: bool) -> Result {
        let p = self.focus.ok_or("Nobody is listening.")?;
        let info = &c.people[&p];
        let prompt = &info.scenes[self.scene(c, p)];
        ensure(n < prompt.replies.len(), "Unknown reply")?;
        let win = n == prompt.trust;
        let gained = win && self.trust(c, p, &prompt.answer, 1);
        let r = self.people.get_mut(&p).unwrap();
        r.talks = r.talks.saturating_add(1);
        // A neutral answer still moves the conversation along. Neither
        // listening nor asking a question spends reputation or an RNG draw.
        r.knows_name = true;
        r.scene = r.scene.wrapping_add(1);
        self.auto_talk = auto && r.trust < c.rules.maximum;
        self.talk_in = c.rules.conversation * HZ;
        let result = if gained {
            "Trust rose"
        } else if win {
            "Remembered"
        } else {
            "No change"
        };
        self.record(format!(
            "{}{}  ·  {}  ·  {}",
            if auto { "Auto  /  " } else { "" },
            info.name,
            result,
            if win { &prompt.answer } else { &prompt.neutral }
        ));
        Ok(())
    }
    pub fn other_traveller(&self) -> Option<Person> {
        match self.first_companion {
            Some(Person::Nella) => Some(Person::Venn),
            Some(Person::Venn) => Some(Person::Nella),
            _ => None,
        }
    }
    pub fn needs_to_listen(&self, p: Person) -> bool {
        self.other_traveller() == Some(p) && !self.joined(p) && !self.people[&p].heard_promise
    }
    pub fn path_story(&self, ready: bool) -> &'static str {
        if let Some(p) = self.other_traveller().filter(|&v| self.needs_to_listen(v)) {
            return match (p, ready) {
                (Person::Venn, false) => {
                    "Venn watched you choose Nella. Give her a chance to speak."
                }
                (Person::Venn, true) => {
                    "You came home with Nella. Venn is still waiting to speak to you."
                }
                (_, false) => "Nella stayed behind when you chose Venn. Hear her out by the fire.",
                (_, true) => "You came home with Venn. Find out what Nella wanted to say.",
            };
        }
        match (self.first_companion, ready) {
            (Some(Person::Nella), false) => {
                "Venn stayed behind. Clear floor one with Nella to find the missing turn on Venn’s map."
            }
            (Some(Person::Nella), true) => {
                "Nella traced a road in the dew. Take the missing turn to Venn outside the house."
            }
            (_, false) => {
                "Nella stayed behind. Clear floor one with Venn to find the last lantern’s blue flame."
            }
            (_, true) => {
                "Venn carried a blue flame back in her shield. Show it to Nella by the fire."
            }
        }
    }
    pub fn invitation_line(&self, p: Person) -> Option<&'static str> {
        if self.other_traveller() != Some(p) || self.joined(p) {
            return None;
        }
        if self.needs_to_listen(p) {
            return Some(if p == Person::Venn {
                "You chose Nella. I stood at that stair with my spear in hand. You could have told me I wasn’t going."
            } else {
                "I packed enough bandages for two. Then you chose Venn. I wish I’d heard it from you."
            });
        }
        match (p, self.proof_of_path) {
            (Person::Venn, false) => Some(
                "My sister took a turn beyond the last lantern. It’s gone from my map. Trace it with Nella, and I’ll climb with you.",
            ),
            (Person::Venn, true) => {
                Some("The turn! I thought you’d leave me waiting. Let me take the front this time.")
            }
            (_, false) => Some(
                "The last lantern burns blue. Bring a flame back with Venn. I need to know you’ll come home.",
            ),
            (_, true) => {
                Some("You saved a flame for me. I kept a light here for you, too. I’m ready.")
            }
        }
    }
    pub fn can_recruit(&self, c: &Data, p: Person) -> Result {
        let r = self.people.get(&p).ok_or("Choose a resident.")?;
        ensure(
            r.met && !r.joined && r.talks > 0 && r.trust >= c.rules.threshold,
            "Talk and earn their trust first.",
        )?;
        ensure(
            self.other_traveller() != Some(p) || self.proof_of_path,
            self.path_story(false),
        )?;
        if p == Person::Sela && !self.proof_of_path {
            return Err(
                "Clear the first floor with your first companion before recruiting Sela.".into(),
            );
        }
        Ok(())
    }
    pub(super) fn recruit(&mut self, c: &Data, p: Person) -> Result {
        self.can_recruit(c, p)?;
        let first = self.first_companion.is_none() && matches!(p, Person::Nella | Person::Venn);
        if first {
            self.first_companion = Some(p);
        }
        let companion = self.people.get_mut(&p).unwrap();
        companion.joined = true;
        if matches!(p, Person::Nella | Person::Venn) {
            companion.scene = companion.scene.max(2);
        }
        self.auto_talk = false;
        self.proficiency.entry(c.people[&p].class).or_insert(0);
        if self.group.len() < c.rules.seats {
            self.add_traveller(c, p)?;
        }
        self.record(c.people[&p].departure.clone());
        if first {
            self.record(self.path_story(false));
        }
        Ok(())
    }
    pub(super) fn gift(&mut self, c: &Data, p: Person) -> Result {
        let r = self.people.get(&p).ok_or("No such resident.")?;
        ensure(r.met && !r.gift, "Meet first. Each keepsake is given once.")?;
        let d = &c.people[&p];
        take_one(&mut self.store, &d.favorite)?;
        self.people.get_mut(&p).unwrap().gift = true;
        let original = self.people[&p].trust;
        self.trust(c, p, &d.thanks, 2);
        let change = self.people[&p].trust - original;
        self.record(format!(
            "{}  ·  {}  ·  {}",
            d.name,
            match change {
                0 => "Gift kept",
                1 => "+1 Trust",
                _ => "+2 Trust",
            },
            d.thanks
        ));
        Ok(())
    }
    pub(super) fn visit(&mut self, c: &Data, p: Person, b: Bond) -> Result {
        let r = self.people.get_mut(&p).ok_or("No such companion.")?;
        ensure(
            r.met && r.trust >= c.rules.threshold,
            "Spend a little more time together first.",
        )?;
        let d = &c.people[&p];
        let first = r.ending.is_none();
        let line = if b == Bond::Date { &d.date } else { &d.friend };
        r.ending = Some(b);
        if first {
            self.trust(c, p, line, 1);
        }
        self.record(line.clone());
        Ok(())
    }
    pub fn invitation(&self, c: &Data, p: Person) -> Result {
        ensure(
            self.present(c, p) && c.people[&p].adult_woman,
            "Only eligible adult residents can be invited by the hero.",
        )?;
        let r = &self.people[&p];
        ensure(r.met, "Introduce yourself first.")?;
        ensure(r.joined, "Recruit this person first.")?;
        ensure(r.trust >= c.rules.maximum, "Earn maximum trust together.")?;
        ensure(self.built(Project::Bedroom), "Build the bedroom upstairs.")?;
        ensure(
            r.expecting.is_none()
                && !self
                    .children
                    .iter()
                    .any(|ch| ch.parent == p && !ch.received),
            "One arrival at a time for this companion.",
        )?;
        Ok(())
    }
    pub(super) fn invite(&mut self, c: &Data, p: Person) -> Result {
        self.invitation(c, p)?;
        let id = self.identity();
        let partner = c.people[&p].class;
        self.people.get_mut(&p).unwrap().expecting = Some(Waiting {
            id,
            hero: self.hero,
            partner,
            due: self.time.saturating_add(WAIT),
        });
        self.auto_talk = false;
        self.record(format!(
            "{}  ·  {} and {}  ·  Ten minutes, even away. She can still travel.",
            c.name(p),
            c.role_name(self.hero),
            c.role_name(partner)
        ));
        Ok(())
    }
    pub fn sync_clock(&mut self, c: &Data, now: u64) {
        // Absolute family deadlines are the only offline mechanism. Resolve due
        // births in a canonical order even when several elapsed between visits.
        self.time = self.time.max(now);
        self.finish_construction(c);
        let mut arrivals = self
            .people
            .iter()
            .filter_map(|(&p, r)| {
                r.expecting
                    .as_ref()
                    .filter(|w| self.time >= w.due)
                    .map(|w| (w.due, w.id, p))
            })
            .collect::<Vec<_>>();
        arrivals.sort();
        for (_, _, p) in arrivals {
            let w = self.people.get_mut(&p).unwrap().expecting.take().unwrap();
            let outcomes = &c.classes[&pair(w.hero, w.partner)];
            let class = outcomes[self.rng.pairing.below(outcomes.len() as u32) as usize];
            let rolls = std::array::from_fn(|_| self.rng.growth.percent());
            let first = match (p, w.hero, class) {
                (Person::Nella, Class::Warden, Class::Bellweaver) => "Iris",
                (Person::Venn, Class::Bellweaver, Class::Chimeguard) => "Rowan",
                _ => ["Linn", "Aster", "Robin", "Kit", "Fern", "Piper"][w.id as usize % 6],
            };
            let name = if self.children.iter().any(|v| v.name == first) {
                format!("{first} · {}", w.id)
            } else {
                first.into()
            };
            self.proficiency.entry(class).or_insert(0);
            self.record(format!(
                "{name} has arrived  ·  {}  ·  Level 0. Open the family book.",
                c.role_name(class)
            ));
            self.children.push(Child {
                id: w.id,
                name,
                parent: p,
                hero: w.hero,
                partner: w.partner,
                class,
                level: 0,
                rolls,
                received: false,
            });
        }
    }
    pub(super) fn welcome(&mut self, c: &Data, id: u64) -> Result {
        let v = self
            .children
            .iter_mut()
            .find(|v| v.id == id)
            .ok_or("No arrival ready.")?;
        ensure(!v.received, "Already welcomed.")?;
        v.received = true;
        let text = format!(
            "{} adds {} to the family book. A new hook by the window.",
            c.name(v.parent),
            v.name
        );
        self.record(text);
        Ok(())
    }
    pub(super) fn study(&mut self, c: &Data, cl: Class) -> Result {
        ensure(
            self.proficiency
                .get(&cl)
                .is_some_and(|n| *n < c.rules.study_beats),
            "Choose an unlocked, unmastered class.",
        )?;
        self.auto_talk = false;
        self.practice = Some(Practice {
            class: cl,
            next: c.rules.beat_seconds * HZ,
            counters: 0,
        });
        self.record(format!(
            "Practice  ·  {}. {}",
            c.role_name(cl),
            c.rules.classes[&cl].lesson
        ));
        Ok(())
    }
    pub(super) fn practice_beat(&mut self, c: &Data, manual: bool) -> Result {
        let p = self.practice.as_mut().ok_or("Start a lesson first.")?;
        let cl = p.class;
        if manual {
            ensure(p.next <= HZ * 2, "Wait for the ring to close.")?;
            p.counters += 1;
        }
        p.next = c.rules.beat_seconds * HZ;
        let v = self.proficiency.get_mut(&cl).unwrap();
        *v = (*v + if manual { 2 } else { 1 }).min(c.rules.study_beats);
        if *v == c.rules.study_beats {
            self.practice = None;
            self.record(format!(
                "{} mastered. You’re still a {}. Switch in the class book.",
                c.role_name(cl),
                c.role_name(self.hero)
            ));
        } else {
            let n = *v;
            self.record(format!(
                "{}  ·  {}  ·  {n} / {}",
                if manual { "Counter hit" } else { "Auto" },
                c.role_name(cl),
                c.rules.study_beats
            ));
        }
        Ok(())
    }
    pub(super) fn switch(&mut self, c: &Data, cl: Class) -> Result {
        ensure(
            self.proficiency
                .get(&cl)
                .is_some_and(|n| *n >= c.rules.study_beats),
            "Finish this class’s practice first.",
        )?;
        self.hero = cl;
        self.record(format!(
            "{} equipped. {}",
            c.role_name(cl),
            c.rules.classes[&cl].style
        ));
        Ok(())
    }
}
impl Child {
    /// Values in hundredths so even Common growth is visible from the first level.
    pub fn growth(&self, c: &Data) -> Stats {
        std::array::from_fn(|i| {
            c.rules.classes[&self.class].per_level[i] * 100
                + c.rules.growth_bonus[Tier::of(self.rolls[i]) as usize]
        })
    }
    pub fn stats_at(&self, c: &Data, level: u32) -> Stats {
        let rate = self.growth(c);
        std::array::from_fn(|i| {
            c.rules.classes[&self.class].base[i]
                .saturating_mul(100)
                .saturating_add(rate[i].saturating_mul(level))
        })
    }
}
