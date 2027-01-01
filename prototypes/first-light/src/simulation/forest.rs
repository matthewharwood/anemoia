//! The living wood is a sparse, reusable encounter space inside the Grove.
//! Its local addresses never confer authority to cross a campaign exit.
use super::*;
use anemoia::world::Address;

impl Floor {
    fn elevation(n: u32) -> i32 {
        // A full sweep includes the basement but never the city's floor zero.
        match (n - 1) % 508 {
            507 => -1,
            step @ 0..=253 => (step + 1) as i32,
            step => (507 - step) as i32,
        }
    }

    pub fn heading(&self, edge: usize) -> u8 {
        let [a, b] = [self.cells[edge], self.cells[edge + 1]];
        if a.z() > b.z() {
            0
        } else if a.x() < b.x() {
            1
        } else if a.z() < b.z() {
            2
        } else {
            3
        }
    }
    #[cfg(test)]
    fn trace(number: u32, origin: Address, legs: &mut [ForestLeg]) -> Self {
        Self::trace_from(number, origin, legs, 0)
    }
    /// Relative headings keep the chart in the same coordinate system as
    /// the corridor. North at the first stair, then carry the last heading.
    pub(super) fn trace_from(
        number: u32,
        origin: Address,
        legs: &mut [ForestLeg],
        entry_heading: u8,
    ) -> Self {
        let y = Self::elevation(number);
        let mut x = i32::from(origin.x());
        let mut z = i32::from(origin.z());
        let mut cells = vec![Address::at(x, y, z).unwrap()];
        let mut heading = i32::from(entry_heading);
        // Alternate axes. At an edge, turn back into the map rather than
        // wrapping across it. The bent trail and its chart share this turn.
        for (step, leg) in legs.iter_mut().enumerate() {
            if let Some(desired) = leg.turn {
                for turn in [desired, Turn::Straight, Turn::Left, Turn::Right] {
                    let h = (heading + turn.delta()).rem_euclid(4);
                    let (dx, dz) = [(0, -1), (1, 0), (0, 1), (-1, 0)][h as usize];
                    if let Some(address) = Address::at(x + dx, y, z + dz) {
                        x += dx;
                        z += dz;
                        heading = h;
                        leg.turn = Some(turn);
                        leg.left = turn == Turn::Left;
                        cells.push(address);
                        break;
                    }
                }
                continue;
            }
            let axis = if step % 2 == 0 { &mut x } else { &mut z };
            let mut delta = if leg.left { -1 } else { 1 };
            if !(0..255).contains(&(*axis + delta)) {
                delta = -delta;
                leg.left = !leg.left;
            }
            *axis += delta;
            cells.push(Address::at(x, y, z).unwrap());
        }
        Self {
            number,
            entry_heading,
            cells,
        }
    }

    pub(super) fn valid(&self, t: &Expedition) -> bool {
        if self.number == 0
            || self.entry_heading > 3
            || t.route != Route::FirstLight
            || t.forest.len() != 3
            || self.cells.len() != 4
        {
            return false;
        }
        let mut legs = t.forest.clone();
        *self == Self::trace_from(self.number, self.cells[0], &mut legs, self.entry_heading)
            && legs == t.forest
            && u64::from(t.wins)
                == u64::from(self.number - 1) * 3 + t.step as u64 + u64::from(t.foe_hp == 0)
    }
}
impl Expedition {
    /// The Orrery has fixed doors, not survey junctions. Reuse the saved
    /// march clock without enrolling this authored path in tower generation.
    /// A visit already in combat before these walks was saved with no legs.
    pub fn walks_dial(&self) -> bool {
        self.route == Route::Orrery && !self.forest.is_empty()
    }
    pub(super) fn dial_path(c: &Data) -> Vec<ForestLeg> {
        c.road.routes[&Route::Orrery]
            .waves
            .iter()
            .enumerate()
            .map(|(i, w)| ForestLeg {
                turn: None,
                foe: w.foe.clone(),
                left: i == 0,
                seed: 741 + i as u32,
                ticks: if i == 0 { 5 * HZ } else { 6 * HZ },
            })
            .collect()
    }
    pub fn depth(&self) -> u32 {
        self.survey.as_ref().map_or(0, |v| v.number)
    }
    pub fn enemy_level(&self) -> u32 {
        if self.depth() > 0 {
            (self.depth() - 1)
                .saturating_mul(3)
                .saturating_add(self.step as u32 + 1)
        } else {
            1 + self.step as u32
        }
    }
    fn pressure(&self) -> u32 {
        self.depth().saturating_sub(2).min(500)
    }
    pub fn foe_life(&self, c: &Data) -> u32 {
        let p = self.pressure();
        let base = self.enemy(c).hp;
        base.saturating_add(
            (u64::from(base) * (u64::from(p) * 55 + u64::from(p) * u64::from(p) * 6) / 100)
                .min(9_000_000) as u32,
        )
    }
    pub fn foe_attack(&self, c: &Data) -> u32 {
        let p = self.pressure();
        self.enemy(c).attack + 7 * p + p * p
    }
    pub fn foe_interval(&self, c: &Data) -> u32 {
        let base = self.enemy(c).interval;
        base.saturating_sub(self.pressure() * 3).max(base.min(48))
    }
    pub fn at_exit(&self, c: &Data) -> bool {
        self.survey.is_none() && self.step + 1 == self.stages(c)
    }
    /// Open ticks remaining (including this tick) and length of this
    /// uninterrupted opportunity. The ring must finish before a different
    /// action takes the same key, even when another light is possible later.
    pub fn lantern_window(&self) -> Option<(u32, u32)> {
        let Phase::Trail { remaining } = self.phase else {
            return None;
        };
        if self.guided || self.fork_left().is_some() {
            return None;
        }
        let span = self.forest.get(self.step)?.ticks;
        let elapsed = span.checked_sub(remaining)?;
        let stop = span - span / 3;
        let mut start = span - span * 3 / 4;
        let mut end = span - span / 4 + 1;
        if !self.trail.last()?.chosen {
            start = start.max(span / 3);
        }
        if self.has_stop() && elapsed >= stop {
            // The return from gathering starts a fresh countdown.
            start = stop;
        } else {
            if self.has_stop() {
                end = stop;
            }
            if let Some(jump) = self.jump_steps() {
                if elapsed < jump.start {
                    end = jump.start;
                } else if self.jump_start.is_some() {
                    // A completed vault leaves just two ticks before a stop.
                    // Keep the receipt until gathering instead of flashing E.
                    if self.has_stop() {
                        return None;
                    }
                    start = jump.end + Self::JUMP_TICKS;
                } else {
                    // Walking past the branch leaves a genuine second chance.
                    start = jump.end;
                }
            }
        }
        (start..end)
            .contains(&elapsed)
            .then(|| (end - elapsed, end - start))
    }
    /// Strike before the party's next natural hit to add a quarter of the
    /// assist. The last six tenths of a second are visibly marked.
    pub fn seam_in(&self) -> Option<u32> {
        if self.phase != Phase::Fight || self.helped || self.weak_for > 0 || self.foe_hp == 0 {
            return None;
        }
        self.party
            .iter()
            .filter(|a| a.hp > 0)
            .map(|a| a.next.saturating_sub(3 * HZ / 5))
            .min()
    }
    pub fn snare_peak(&self, c: &Data) -> bool {
        let span = c.road.catch_time * HZ;
        self.can_catch() && self.weak_for >= span / 4 && self.weak_for <= span / 2
    }
    pub fn snare_chance(&self, c: &Data) -> u32 {
        (c.road.catch_chance
            + if self.snare_peak(c) { 18 } else { 0 }
            + if self.has_boon(Boon::Snare) { 10 } else { 0 })
        .min(100)
    }
    pub fn parry_window(&self) -> bool {
        self.phase == Phase::Fight
            && !self.parried
            && self.attack_in <= PARRY_WINDOW
            && self.attack_in > 0
    }
    /// Indexing by trip and floor makes generating later terrain independent
    /// of social, combat, capture and reward streams, even after a reload.
    pub(super) fn lay_floor(&mut self, c: &Data, seed: u64, number: u32, origin: Option<Address>) {
        let salt = u64::from(number - 1).wrapping_mul(0xad85_64de_daff_20b9);
        let mut map = Stream::forest(seed ^ salt, self.id);
        let waves = &c.road.routes[&Route::FirstLight].waves;
        let mut path = Vec::with_capacity(waves.len());
        for (i, wave) in waves.iter().enumerate() {
            path.push(ForestLeg {
                turn: None,
                foe: if number > 1 {
                    c.road.deeper[i].clone()
                } else {
                    wave.foe.clone()
                },
                seed: map.below(1 << 30),
                left: map.below(2) == 0,
                ticks: HZ * 4 + map.below(HZ + 1),
            });
        }
        for i in (1..path.len() - 1).rev() {
            let j = map.below(i as u32 + 1) as usize;
            path.swap(i, j);
        }
        if origin.is_some() {
            if number == 1 && c.road.scouts.len() >= 2 {
                // Don't perturb geography or clock lengths. A resumed
                // floor keeps its materialized opponents from the save.
                let mut deck = Stream::forest(seed ^ 0x8aaa_e95f_c752_b48c, self.id);
                let mut pool = c.road.scouts.clone();
                for leg in &mut path[..2] {
                    leg.foe = pool.swap_remove(deck.below(pool.len() as u32) as usize);
                }
                let i = deck.below(path.len() as u32) as usize;
                let last = path.len() - 1;
                let (head, end) = path.split_at_mut(last);
                if i < last {
                    std::mem::swap(&mut head[i].foe, &mut end[0].foe);
                }
            }
            if let Some(schedule) = &c.road.leaders {
                match number % 3 {
                    2 => path[1].foe.clone_from(&schedule.mid),
                    0 => path[2].foe.clone_from(&schedule.finale),
                    _ => {}
                }
            }
            // Variations are dealt once with the room, never on reloading.
            // Keep the first sweep, ambush timing and the bell encounters intact.
            if number > 1 && c.road.species.contains_key("marrow") {
                for leg in &mut path {
                    if leg.foe == "rime"
                        && leg.side(number) != ArrivalSide::Surprise
                        && (leg.seed >> 13).is_multiple_of(2)
                    {
                        "marrow".clone_into(&mut leg.foe);
                    }
                }
            }
            for leg in &mut path {
                leg.turn = Some(Turn::ALL[(leg.seed % 3) as usize]);
                leg.ticks += HZ;
            }
        }
        let bearing = self
            .survey
            .as_ref()
            .map_or(0, |floor| floor.heading(floor.cells.len() - 2));
        self.survey = origin.map(|start| Floor::trace_from(number, start, &mut path, bearing));
        self.forest = path;
        self.step = 0;
    }
    pub(super) fn next_clearing(&mut self, c: &Data, seed: u64) {
        if self.step + 1 == self.stages(c) {
            let floor = self.survey.as_ref().unwrap();
            self.lay_floor(c, seed, floor.number + 1, floor.cells.last().copied());
            // Only on an actual floor transition. Previewing terrain,
            // reopening a report or reloading cannot grant another rest.
            let mut total = 0;
            for f in self.party.iter_mut().filter(|p| p.hp > 0) {
                let amount = (f.max_hp.saturating_mul(c.road.lantern_rest) / 100)
                    .min(f.max_hp.saturating_sub(f.hp));
                f.hp += amount;
                total += amount;
            }
            if total > 0 {
                self.note(format!(
                    "Lantern rest  ·  +{total} HP across the standing party."
                ));
            }
        } else {
            self.step += 1;
        }
    }
}

impl Fighter {
    pub fn normal_name<'a>(&self, c: &'a Data) -> &'a str {
        if self.actor == Person::Copper {
            "Wing cut"
        } else {
            &c.rules.classes[&self.class].attack
        }
    }
    pub fn special_name<'a>(&self, c: &'a Data) -> &'a str {
        if self.actor == Person::Copper {
            "Slipstream"
        } else {
            &c.rules.classes[&self.class].special
        }
    }
    pub fn mp_cost(&self) -> u32 {
        match self.class {
            Class::Mage => 4,
            Class::Lensmaker | Class::Bellweaver => 3,
            Class::Warden | Class::Guard | Class::Chimeguard => 2,
            _ => 1,
        }
    }
    pub fn support_skill(&self) -> bool {
        self.actor != Person::Copper
            && matches!(
                self.class,
                Class::Warden | Class::Guard | Class::Chimeguard | Class::Lensmaker
            )
    }
    pub fn special_period(&self) -> u32 {
        if self.actor == Person::Copper || self.class == Class::Warden {
            self.interval * 2
        } else if self.support_skill() {
            self.interval + 12
        } else {
            self.interval.saturating_sub(12).max(12)
        }
    }
    pub fn opening_charge(&self) -> u32 {
        match self.class {
            Class::Warden => self.special_period(),
            Class::Lensmaker => 90,
            Class::Guard | Class::Chimeguard => 54,
            _ => 32,
        }
    }
    pub(super) fn cast(&mut self, tick: u32) {
        self.mp -= self.mp_cost();
        self.last_special = Some(tick);
        self.special_in = self.special_period();
    }
}

// Only the renderer needs look-ahead. It uses the same deterministic floor
// generator and never draws from or advances the running encounter.
impl Expedition {
    pub fn leg_number(&self) -> u32 {
        self.depth().saturating_sub(1) * 3 + self.step as u32
    }
    pub fn scenery(&self, c: &Data, seed: u64, ordinal: u32) -> ForestLeg {
        if self.walks_dial() {
            return self.forest[(ordinal as usize).min(self.forest.len() - 1)].clone();
        }
        let floor = ordinal / 3 + 1;
        let i = (ordinal % 3) as usize;
        if floor == self.depth().max(1) {
            return self.forest[i].clone();
        }
        let mut preview = self.clone();
        // Beyond the three visible tiles of the short walk, only the landscape
        // exists. No chart or encounter is committed by a preview.
        let start = self.survey.as_ref().and_then(|v| v.cells.last().copied());
        preview.lay_floor(c, seed, floor, start);
        preview.forest.swap_remove(i)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn auto_chooses_a_real_exit_at_every_corner_and_height_reversal() {
        // Exercise every triple of preferences with modern steering. Older
        // visits reaching the alternating-axis path are covered separately.
        for (x, z) in [(0, 0), (254, 0), (0, 254), (254, 254)] {
            for floor in [1, 253, 254, 255, 507, 508, 509] {
                for code in 0..27usize {
                    let start = Address::at(x, 1, z).unwrap();
                    let mut legs: [ForestLeg; 3] = std::array::from_fn(|i| ForestLeg {
                        foe: "thorn".into(),
                        turn: Some(Turn::ALL[(code / 3usize.pow(i as u32)) % 3]),
                        left: false,
                        seed: 1,
                        ticks: 255,
                    });
                    let f = Floor::trace(floor, start, &mut legs);
                    assert_eq!(f.cells.len(), 4);
                    assert_eq!(Floor::trace(floor, start, &mut legs.clone()), f);
                    let mut heading = 0i32;
                    for (step, pair) in f.cells.windows(2).enumerate() {
                        heading = (heading + legs[step].turn.unwrap().delta()).rem_euclid(4);
                        let (dx, dz) = [(0, -1), (1, 0), (0, 1), (-1, 0)][heading as usize];
                        assert_eq!(
                            Some(pair[1]),
                            Address::at(
                                i32::from(pair[0].x()) + dx,
                                Floor::elevation(floor),
                                i32::from(pair[0].z()) + dz
                            )
                        );
                        assert!(!pair[1].is_city());
                    }
                }
            }
        }
        println!("756 modern corner cases, with three valid moves each");
    }

    #[test]
    fn the_local_stack_turns_back_at_all_edges_and_never_enters_the_city() {
        for corner in [(0, 0), (254, 0), (0, 254), (254, 254)] {
            let mut entry = Address::at(corner.0, 1, corner.1).unwrap();
            for number in 1..=1016u32 {
                let mut legs: [ForestLeg; 3] = std::array::from_fn(|i| ForestLeg {
                    foe: String::from("thorn"),
                    turn: None,
                    left: if i == 1 { corner.1 == 0 } else { corner.0 == 0 },
                    seed: number,
                    ticks: 215,
                });
                let f = Floor::trace(number, entry, &mut legs);
                assert!(
                    f.cells
                        .iter()
                        .all(|a| !a.is_city() && i32::from(a.y()) == Floor::elevation(number))
                );
                assert_eq!((entry.x(), entry.z()), (f.cells[0].x(), f.cells[0].z()));
                assert_eq!(f.cells.len(), 4);
                for pair in f.cells.windows(2) {
                    assert_eq!(
                        pair[0].x().abs_diff(pair[1].x()) + pair[0].z().abs_diff(pair[1].z()),
                        1
                    );
                }
                entry = f.cells[3];
            }
        }
        assert_eq!(
            [1, 254, 255, 507, 508, 509].map(Floor::elevation),
            [1, 254, 253, 1, -1, 1]
        );
    }
}
