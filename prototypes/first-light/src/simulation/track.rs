//! A trail is a record of visits, never a source of spendable rewards.
//! Keep the pilot's decision, the surveyed cell and the settlement in sync.
use super::*;
impl Turn {
    pub const ALL: [Turn; 3] = [Turn::Left, Turn::Straight, Turn::Right];
    pub fn delta(self) -> i32 {
        match self {
            Self::Left => -1,
            Self::Straight => 0,
            Self::Right => 1,
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            Self::Left => "Left",
            Self::Straight => "Straight",
            Self::Right => "Right",
        }
    }
    pub fn harvest(self) -> &'static str {
        match self {
            Self::Left => "Iron ore",
            Self::Straight => "Ore + mint",
            Self::Right => "Lantern mint",
        }
    }
}
impl Track {
    pub fn timed_hits(&self) -> String {
        match self.contacts() {
            1 => "1 timed hit".into(),
            n => format!("{n} timed hits"),
        }
    }

    /// The badge and settlement share the same base quantities and bonus.
    pub fn supplies(&self) -> (u32, u32) {
        if let Some(Verge {
            pieces: pieces @ 1..=5,
            ..
        }) = self.verge
        {
            let n = u32::from(pieces);
            return match self.turn {
                Turn::Left => (n, 0),
                Turn::Straight => (n.div_ceil(2), n / 2),
                Turn::Right => (0, n),
            };
        }
        let ore = (1 - self.turn.delta()) as u32;
        let mint = (1 + self.turn.delta()) as u32;
        // At the spring the extra is iron, so the odds text can be explicit.
        (
            ore + u32::from(self.extra_pick && ore > 0),
            mint + u32::from(self.extra_pick && ore == 0),
        )
    }
}
impl ArrivalSide {
    /// A pack has one attack clock and victory, with separate targets.
    pub const fn bodies(self) -> u8 {
        match self {
            Self::Pincer => 2,
            Self::Circle => 6,
            _ => 1,
        }
    }
    pub fn text(self) -> &'static str {
        match self {
            Self::Left => "From the left",
            Self::Right => "From the right",
            Self::Front => "Straight ahead",
            Self::Pincer => "Pincer · two opponents",
            Self::Circle => "Surrounded · six opponents",
            Self::Surprise => "Left ambush · earlier first hit",
        }
    }
}
impl ForestLeg {
    pub fn branch(&self) -> Turn {
        self.turn
            .unwrap_or(if self.left { Turn::Left } else { Turn::Right })
    }
    pub fn side(&self, floor: u32) -> ArrivalSide {
        match ((self.seed / 17) % 5, floor) {
            (0, 2..) => ArrivalSide::Surprise,
            (1 | 3, _) => ArrivalSide::Left,
            _ => ArrivalSide::Right,
        }
    }
}
impl Expedition {
    /// Start the reveal once the lantern input is out of the way. The
    /// approach uses the same trail ticks as any other enemy.
    pub fn breaking_ground(&self) -> Option<f32> {
        let leg = self.forest.get(self.step)?;
        let Phase::Trail { remaining } = self.phase else {
            return None;
        };
        let span = leg.ticks / 4;
        (leg.foe == "marrow" && remaining < span && span > 0)
            .then(|| 1. - remaining as f32 / span as f32)
    }
    pub fn approach(&self) -> ArrivalSide {
        self.trail.last().map_or(ArrivalSide::Right, |t| t.side)
    }
    fn deployment(&self, leg: &ForestLeg, floor: u32) -> ArrivalSide {
        use ArrivalSide::*;
        let legacy = leg.side(floor);
        // The same first opponent, ambush clock and leaders as before.
        // Guarantee an unmistakable left entrance during the first floor.
        if legacy == Surprise || (floor == 1 && self.step == 0) {
            return legacy;
        }
        if floor == 1 && self.step == 2 && self.trail.iter().take(2).all(|t| t.side != Left) {
            return Left;
        }
        if matches!(leg.foe.as_str(), "scoria" | "vesper" | "marrow") {
            return legacy;
        }
        match (leg.seed / 107) % 6 {
            0 | 1 => Front,
            2 => Pincer,
            3 => Circle,
            _ => legacy,
        }
    }
    pub(super) fn begin_track(&mut self) {
        let Some(f) = &self.survey else { return };
        let leg = &self.forest[self.step];
        self.trail.push(Track {
            verge: (self.step != 1).then(Verge::default),
            log: (f.number >= Floor::TOWER_ENTRANCE
                || self.step == 1
                || ((leg.seed >> 17).is_multiple_of(3) && (self.step != 0 || f.number > 1)))
                .then_some(LogCrossing::Ahead),
            story: None,
            floor: f.number,
            section: self.step,
            from: f.cells[self.step],
            to: f.cells[self.step + 1],
            turn: leg.branch(),
            chosen: false,
            committed: false,
            reached: false,
            foe: leg.foe.clone(),
            side: self.deployment(leg, f.number),
            collected: false,
            timed_pick: false,
            extra_pick: false,
            chest: None,
            harvest: Default::default(),
            cleared: false,
            finds: Default::default(),
        });
    }
    /// Focus only interrupted lantern cues. A plain approach keeps the
    /// selected speed. The player can light immediately to leave focus.
    pub fn lantern_rate(&self, rate: u32, ticks: u32) -> f64 {
        let speed = f64::from(rate);
        if self.jump_contact().is_some() || self.trail.last().is_some_and(|n| n.collected) {
            speed.min(f64::from(ticks) / (1.25 * f64::from(HZ)))
        } else {
            speed
        }
    }

    /// Simulation seconds per display second. Content pacing checks and the
    /// renderer must count the same windows without adding time to a climb.
    pub fn field_rate(&self, rate: u32) -> f64 {
        if let Some((_, span)) = self.fork_left() {
            return (f64::from(span) / (4.5 * f64::from(HZ))).max(0.01);
        }
        if let Some((_, span)) = self.lantern_window() {
            return self.lantern_rate(rate, span);
        }
        if let Some((_, span)) = self.jump_window() {
            return (f64::from(span) / (1.94 * f64::from(HZ))).min(1.);
        }
        if self
            .jump_start
            .is_some_and(|at| self.tick < at.saturating_add(Self::JUMP_TICKS))
        {
            return 1.;
        }
        if matches!(self.phase, Phase::Forage { .. }) {
            return 0.75;
        }
        if self.breaking_ground().is_some() {
            // The three beats of the entrance take 2.6s at x1, independent
            // of road length. They add no ticks to the expedition.
            return f64::from(rate) * f64::from(self.forest[self.step].ticks / 4)
                / (2.6 * f64::from(HZ));
        }
        f64::from(rate)
    }
    pub fn fork_left(&self) -> Option<(u32, u32)> {
        let Phase::Trail { remaining } = self.phase else {
            return None;
        };
        if self.trail.last()?.chosen {
            return None;
        }
        let span = self.forest.get(self.step)?.ticks;
        let window = span / 3;
        let left = window.saturating_sub(span.saturating_sub(remaining));
        (left > 0).then_some((left, window))
    }
    fn reroute(&self, way: Turn) -> Option<(Floor, Vec<ForestLeg>)> {
        let f = self.survey.as_ref()?;
        let mut legs = self.forest.clone();
        legs[self.step].turn = Some(way);
        let next = Floor::trace_from(f.number, f.cells[0], &mut legs, f.entry_heading);
        (legs[self.step].turn == Some(way)).then_some((next, legs))
    }
    /// Preview the same surveyed edge that steering would commit, including
    /// the incoming bearing and map boundaries. A cliff has no heading.
    pub fn fork_heading(&self, way: Turn) -> Option<u8> {
        self.fork_left()?;
        self.reroute(way).map(|(floor, _)| floor.heading(self.step))
    }
    pub fn possible(&self, way: Turn) -> bool {
        self.fork_heading(way).is_some()
    }
    pub(super) fn steer(&mut self, way: Turn) -> Result {
        ensure(self.fork_left().is_some(), "This junction is behind you.")?;
        let (f, legs) = self
            .reroute(way)
            .ok_or("The boundary of the wood blocks this path.")?;
        let current = self.trail.last_mut().unwrap();
        current.chosen = true;
        current.committed = true;
        current.turn = way;
        current.to = f.cells[self.step + 1];
        self.survey = Some(f);
        self.forest = legs;
        self.note(format!(
            "You chose {}  ·  {}",
            way.label(),
            if self.has_stop() {
                way.harvest()
            } else {
                "Direct trail"
            }
        ));
        Ok(())
    }
    /// Distance to the encounter in a section. A route without a walk
    /// starts at its encounter. Leave space for offers and the crossing.
    fn approach_span(&self, section: usize) -> f64 {
        if self.forest.get(section).is_some() {
            0.80
        } else {
            0.
        }
    }

    /// The HUD and the simulation use one coordinate for each encounter.
    pub fn encounter_pip(&self, c: &Data, section: usize) -> f64 {
        (section as f64 + self.approach_span(section)) / self.stages(c) as f64
    }

    /// Only the trail, the forage stop and reward phases have distance.
    /// An entire fight occupies one point, regardless of hits or duration.
    pub fn floor_fraction(&self, c: &Data) -> f64 {
        let f = |elapsed: u32, duration: u32| f64::from(elapsed) / f64::from(duration.max(1));
        let stop = if self.has_stop() { 2 * HZ } else { 0 };
        let walk = self.forest.get(self.step).map_or(0, |l| l.ticks);
        let trail = walk + stop;
        let wave = self.wave(c);
        let mut total = 4 * HZ;
        if wave.gather {
            total += c.road.gather_time * HZ
        }
        if self.with_offer(c) {
            total += c.road.offer_time * HZ
        }
        let arrival = self.approach_span(self.step);
        let tail = |left| arrival + (1. - arrival) * f(total.saturating_sub(left), total);
        let fraction = match self.phase {
            Phase::Trail { remaining } => {
                let left = remaining + if remaining > walk / 3 { stop } else { 0 };
                arrival * f(trail.saturating_sub(left), trail)
            }
            Phase::Forage { remaining } => {
                arrival * f(trail.saturating_sub(walk / 3 + remaining), trail)
            }
            Phase::Fight => return self.encounter_pip(c, self.step),
            Phase::Offer { remaining } => tail(remaining + total - c.road.offer_time * HZ),
            Phase::Wax { remaining } => tail(remaining + 4 * HZ),
            Phase::Crossing { remaining } => tail(remaining),
        };
        (self.step as f64 + fraction.clamp(0., 1.)) / self.stages(c) as f64
    }
    pub fn has_stop(&self) -> bool {
        self.trail.last().is_some_and(|n| n.section != 1)
    }
    pub fn stop_name(&self) -> &'static str {
        match self.trail.last().map(|l| l.turn) {
            Some(Turn::Left) => "An iron seam",
            Some(Turn::Right) => "A patch of lantern mint",
            _ => "The spring by the quarry",
        }
    }
    pub const HARVEST_ODDS: u32 = 65;
    pub fn harvest_window(&self) -> bool {
        self.contact_window().is_some()
    }
    pub(super) fn gather_verge(&mut self, seed: u64) {
        let Some(last) = self.trail.last_mut() else {
            return;
        };
        if last.collected {
            return;
        }
        last.collected = true;
        last.settle_contacts(seed, self.id);
        let way = last.turn;
        let who = if last.chosen { "You" } else { "Auto" };
        let (ore, herbs) = last.supplies();
        let result = if last.verge.is_some() {
            format!("{ore} iron · {herbs} mint · {}", last.timed_hits())
        } else {
            format!(
                "{}{}",
                way.harvest(),
                if last.extra_pick { " +1 bonus" } else { "" }
            )
        };
        for (name, n) in [("ore", ore), ("herb", herbs)] {
            add(&mut last.harvest, name, n);
            add(&mut self.pack, name, n);
        }
        self.note(format!("{who}  ·  {}  ·  Gathered {result}", way.label()));
    }
    pub(super) fn track_matches_leg(&self) -> bool {
        let Some(leg) = self.forest.get(self.step) else {
            return self.trail.is_empty();
        };
        let Some(turn) = leg.turn else {
            return self.trail.is_empty();
        };
        let (Some(t), Some(f)) = (self.trail.last(), self.survey.as_ref()) else {
            return false;
        };
        t.section == self.step
            && t.foe == leg.foe
            && t.from == f.cells[self.step]
            && t.to == f.cells[self.step + 1]
            && t.turn == turn
            && (!t.timed_pick
                || t.collected
                || matches!(self.phase,Phase::Forage{remaining} if remaining <= if t.verge.is_some(){2*HZ-7}else{HZ+3*HZ/5}))
            // Keep a previously rolled encounter, including an in-flight
            // journey saved before front, pincer and circle existed.
            && (t.side == self.deployment(leg, f.number) || t.side == leg.side(f.number))
            && t.cleared == (self.foe_hp == 0)
            && t.committed == self.fork_left().is_none()
            && t.reached == !matches!(self.phase, Phase::Trail { .. } | Phase::Forage { .. })
            && t.collected
                == (self.has_stop()
                    && match self.phase {
                        Phase::Forage { remaining } => remaining <= if t.verge.is_some(){30}else{HZ},
                        Phase::Trail { remaining } => remaining <= leg.ticks / 3,
                        _ => true,
                    })
    }
}
pub(super) fn consistent(
    nodes: &[Track],
    data: &Data,
    depth: u32,
    wins: u32,
    goods: &Stacks,
) -> bool {
    let Some(tail) = nodes.last() else {
        return true;
    }; // Legacy receipts have no reliable survey.
    if tail.floor != depth || depth == 0 {
        return false;
    }
    let mut sum = Stacks::new();
    for (i, t) in nodes.iter().enumerate() {
        if !t.valid_verge()
            || (t.chosen || t.collected || t.reached) && !t.committed
            || (t.reached && t.log == Some(LogCrossing::Ahead))
            || (t.obstacle_reward() > 0 && !t.committed)
            || t.cleared && !t.reached
            || !t.cleared && (!t.finds.is_empty() || t.chest.is_some())
            || t.chest
                .as_ref()
                .is_some_and(|chest| !t.finds.contains_key(chest.prize()))
            || t.floor == 0
            || t.section >= 3
            || !data.road.species.contains_key(&t.foe)
            || !t.story_valid(data)
            || t.from.is_city()
            || t.from.y() != t.to.y()
            || t.from.x().abs_diff(t.to.x()) as u32 + t.from.z().abs_diff(t.to.z()) as u32 != 1
            || (i + 1 < nodes.len() && !t.cleared)
            || (t.cleared && !t.collected && t.section != 1)
        {
            return false;
        }
        if i != 0 {
            let prev = &nodes[i - 1];
            if (t.from.x(), t.from.z()) != (prev.to.x(), prev.to.z())
                || t.section != (prev.section + 1) % 3
                || u64::from(t.floor) != u64::from(prev.floor) + u64::from(t.section == 0)
            {
                return false;
            }
        }
        if t.extra_pick && (!t.timed_pick || !t.collected)
            || t.timed_pick && (t.section == 1 || !t.committed)
        {
            return false;
        }
        if t.collected {
            let (ore, mint) = t.supplies();
            if t.section == 1
                || t.harvest.get("ore").copied().unwrap_or(0) != ore
                || t.harvest.get("herb").copied().unwrap_or(0) != mint
                || t.harvest.len() > 2
            {
                return false;
            }
        } else if !t.harvest.is_empty() {
            return false;
        }
        add(&mut sum, "brass", t.obstacle_reward());
        for (key, n) in t.finds.iter().chain(&t.harvest) {
            if *n == 0 || !data.rules.items.contains_key(key) {
                return false;
            }
            add(&mut sum, key, *n);
        }
    }
    sum.iter()
        .all(|(k, n)| goods.get(k).is_some_and(|v| v >= n))
        && u64::from(wins)
            == u64::from(depth - 1) * 3 + tail.section as u64 + u64::from(tail.cleared)
}

/// The three routes change the material, not the odds or the draw. Use paired
/// counterfactuals and count a seed at this stop only once, even on reload.
#[test]
fn harvest_samples_share_one_roll_per_stop_and_cover_both_cutoffs() {
    let data = Data::bundled().unwrap();
    let mut game = Game::new(&data, 0, 100);
    game.apply(&data, Command::Delve(false)).unwrap();
    let base = game.expedition.unwrap();
    const N: u64 = 32_768;
    let mut histogram = [0u32; 100];
    let mut paid = 0;
    for i in 0..N {
        // Odd multiplication spaces distinct deterministic seeds across u64.
        let seed = i.wrapping_mul(0xae9d_c51b_47a3_0d5d);
        let trip = base.id + i % 17;
        let floor = 1 + ((i / 17) % 300) as u32;
        let section = if i % 2 == 0 { 0 } else { 2 };
        let salt = u64::from(floor).wrapping_mul(0xa211_5fd9_295d_e189) ^ section as u64;
        let draw = Stream::forest(seed ^ salt ^ 0xdb81_20f9, trip).below(100);
        histogram[draw as usize] += 1;
        let mut paired = [false; 3];
        for (k, turn) in Turn::ALL.into_iter().enumerate() {
            // Exercise the production payout in isolation, after a timely input.
            let mut t = base.clone();
            t.id = trip;
            let n = t.trail.last_mut().unwrap();
            n.turn = turn;
            n.floor = floor;
            n.section = section;
            // The unversioned stop must still settle its original contract.
            n.verge = None;
            n.timed_pick = true;
            t.gather_verge(seed);
            let n = t.trail.last().unwrap();
            paired[k] = n.extra_pick;
            assert_eq!(
                n.extra_pick,
                draw < 65,
                "roll {draw}, seed {seed}, {turn:?}"
            );
            assert_eq!(n.harvest.values().sum::<u32>(), 2 + u32::from(n.extra_pick));
            assert_eq!(n.harvest, t.pack);
            let settled = t.clone();
            t.gather_verge(!seed);
            assert_eq!(t, settled);
        }
        assert_eq!(paired, [paired[0]; 3]);
        paid += u64::from(paired[0]);
    }
    assert!(histogram.iter().all(|&n| n > 0));
    eprintln!(
        "Harvest audit: {paid}/{N} paired stops paid once ({:.3}%), {} directional evaluations, 100 buckets covered. Rolls 0/64 paid {}/{}, 65/99 missed {}/{}.",
        100. * paid as f64 / N as f64,
        3 * N,
        histogram[0],
        histogram[64],
        histogram[65],
        histogram[99]
    );
}
