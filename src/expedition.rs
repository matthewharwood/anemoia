//! Fixed-step expedition rules, shared by Bevy and the browser's small WASM module.
//! Time advances only in active play. Reading the journal is independent of holding the wheel.
pub const CAMP: u32 = 0;
pub const RUN: u32 = 1;
pub const HOLD: u32 = 2;
pub const CLAIM: u32 = 3;
pub const CAPACITY: u32 = 9;
pub const HEALTH: [u32; 3] = [126, 92, 74];
// One history row per hit, even when it depletes two resources. The low byte
// holds actual HP lost, the next byte holds guard consumed or swept away.
// Existing single-amount records and the 68-word save format stay readable.
pub const ABSORBED: u32 = 14;
pub const SWEPT: u32 = 15;

#[repr(C)]
#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
#[cfg_attr(
    not(target_arch = "wasm32"),
    derive(serde::Serialize, serde::Deserialize)
)]
pub struct Book {
    pub opened: u32,
    pub brass: u32,
    pub rank: u32,
    pub clears: [u32; 8],
    pub seen: [u32; 8],
    pub gifts: u32,
}

impl Book {
    pub fn valid(&self) -> bool {
        self.opened < 8 && self.rank <= 8 && self.gifts <= 255
    }
}

/// A claimed return belongs to the route it came from, even after the next one opens.
#[repr(C)]
#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
#[cfg_attr(
    not(target_arch = "wasm32"),
    derive(serde::Serialize, serde::Deserialize)
)]
pub struct Receipt {
    pub stage: u32,
    pub reason: u32,
    pub wins: u32,
    pub bag: u32,
    pub brass: u32,
    pub kept: u32,
}

// Each completed fight produces one find. The only partial runs are a scout
// alone (2) or a scout and sentry (6), followed by a full guardian run (15).
fn proceeds(stage: u32, bag: u32) -> u32 {
    (stage + 1) * (15 * (bag / 3) + [0, 2, 6][(bag % 3) as usize])
}

impl Receipt {
    fn valid(self, opened: u32) -> bool {
        if self.reason == 0 {
            return self == Self::default();
        }
        self.stage <= opened
            && self.bag <= CAPACITY
            && self.wins == self.bag / 3
            && self.kept <= 2
            && self.brass == proceeds(self.stage, self.bag)
            && match self.reason {
                1 => matches!(self.bag, 3 | 9),
                2 => self.bag == CAPACITY,
                3 | 4 => self.bag < CAPACITY,
                _ => false,
            }
    }
}

#[repr(C)]
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(
    not(target_arch = "wasm32"),
    derive(serde::Serialize, serde::Deserialize)
)]
pub struct Trip {
    pub book: Book,
    pub phase: u32,
    pub stage: u32,
    pub lead: u32,
    pub limit: u32,
    pub wave: u32,
    pub wins: u32,
    pub pending: u32,
    pub bag: u32,
    pub hp: [u32; 3],
    pub shield: u32,
    pub foe: u32,
    pub elapsed: u32,
    pub beat: u32,
    pub hits: [u32; 3],
    pub ripples: u32,
    pub wheel: u32,
    pub reason: u32,
    pub pulse: u32,
    pub burst: u32,
    pub damage: u32,
    pub life: u32,
    pub target: u32,
    pub last: u32,
    pub kept: u32,
    #[cfg_attr(not(target_arch = "wasm32"), serde(default))]
    pub receipt: Receipt,
    /// Auto, Spring, or Lantern. The fork never blocks an unattended trip.
    #[cfg_attr(not(target_arch = "wasm32"), serde(default))]
    pub path: u32,
    #[cfg_attr(not(target_arch = "wasm32"), serde(default))]
    pub events: u32,
    /// Newest first. Each entry holds kind, subject, amount, and local sequence number.
    #[cfg_attr(not(target_arch = "wasm32"), serde(default))]
    pub trail: [[u32; 4]; 3],
}

impl Default for Trip {
    fn default() -> Self {
        Self {
            book: Book::default(),
            phase: CAMP,
            stage: 0,
            lead: 0,
            limit: 1,
            wave: 0,
            wins: 0,
            pending: 0,
            bag: 0,
            hp: HEALTH,
            shield: 0,
            foe: 0,
            elapsed: 0,
            beat: 0,
            hits: [0; 3],
            ripples: 0,
            wheel: 0,
            reason: 0,
            pulse: 0,
            burst: 0,
            damage: 0,
            life: 0,
            target: 0,
            last: 0,
            kept: 0,
            receipt: Receipt::default(),
            path: 0,
            events: 0,
            trail: [[0; 4]; 3],
        }
    }
}

impl Trip {
    fn settlement(&self) -> Receipt {
        Receipt {
            stage: self.stage,
            reason: self.reason,
            wins: self.wins,
            bag: self.bag,
            brass: self.pending,
            kept: self.kept,
        }
    }

    fn valid_proceeds(&self) -> bool {
        match self.phase {
            CAMP => self.pending == 0 && self.bag == 0,
            RUN | HOLD => {
                self.reason == 0
                    && self.pending == proceeds(self.stage, self.bag)
                    && (self.limit == 0 || self.wins < self.limit)
            }
            CLAIM => {
                self.settlement().valid(self.book.opened)
                    && match self.reason {
                        1 => self.wins == self.limit,
                        2 => self.limit == 0,
                        3 => self.hp != [0; 3],
                        4 => self.hp == [0; 3],
                        _ => false,
                    }
            }
            _ => false,
        }
    }

    pub fn valid(&self) -> bool {
        self.book.valid()
            && self.phase <= CLAIM
            && self.stage <= self.book.opened
            && self.shield <= 84
            && self.pending <= 360
            && self.hits.iter().all(|&v| v <= 500)
            && (!matches!(self.phase, RUN | HOLD) || (self.hp != [0; 3] && self.bag < CAPACITY))
            && self.lead < 3
            && self.target < 3
            && self.wave < 3
            && (self.phase == CAMP || self.foe <= self.max_foe())
            && self.ripples <= 3
            && self.bag <= CAPACITY
            && self.reason <= 4
            && self.wins <= 3
            && self.kept <= 2
            && (self.kept != 2 || (self.ripples == 3 && matches!(self.phase, CLAIM | CAMP)))
            && matches!(self.limit, 0 | 1 | 3)
            && self.beat < 1000
            && self.elapsed < 240
            && (self.wheel == 0 || (self.kept == 0 && self.wheel < self.delay()))
            && self.pulse <= 30
            && self.burst <= 38
            && self.damage <= 40
            && self.life <= 126
            && (self.phase != CLAIM || self.reason != 0)
            && (self.phase == CAMP || self.bag / 3 == self.wins)
            && self.last <= 4
            && self.valid_proceeds()
            && self.receipt.valid(self.book.opened)
            && self.path <= 2
            && self.events <= 3
            && self
                .trail
                .iter()
                .enumerate()
                .all(|(i, &[kind, subject, amount, _])| {
                    if i >= self.events as usize {
                        return kind == 0;
                    }
                    if matches!(kind, ABSORBED | SWEPT) {
                        return subject < 3
                            && (1..=84).contains(&(amount >> 8))
                            && (amount & 255) <= HEALTH[subject as usize];
                    }
                    matches!(kind, 1..=13)
                        && subject <= if kind == 8 { 4 } else { 2 }
                        && amount <= 360
                })
            && self.hp.iter().zip(HEALTH).all(|(&v, max)| v <= max)
    }
    pub fn max_foe(&self) -> u32 {
        [45, 69, 157][self.wave as usize] + self.stage * [8, 10, 26][self.wave as usize]
    }
    pub fn price(&self) -> u32 {
        12 + 5 * self.book.rank
    }
    pub fn delay(&self) -> u32 {
        [300, 240, 210, 0][self.ripples as usize]
    }
    fn record(&mut self, kind: u32, subject: u32, amount: u32) {
        let id = self.trail[0][3].saturating_add(1);
        self.trail.rotate_right(1);
        self.trail[0] = [kind, subject, amount, id];
        self.events = (self.events + 1).min(3);
    }
    fn mend(&mut self, amount: u32) -> (usize, u32) {
        let i = (0..3)
            .filter(|&i| self.hp[i] > 0)
            .max_by_key(|&i| HEALTH[i] - self.hp[i])
            .expect("A living party member");
        let gain = amount.min(HEALTH[i] - self.hp[i]);
        self.hp[i] += gain;
        (i, gain)
    }
    fn next(&mut self) {
        self.foe = self.max_foe();
        self.elapsed = 0;
        self.beat = 0;
        self.shield = 0;
        self.last = 0;
        self.pulse = 0;
        self.burst = 0;
    }
    fn stop(&mut self, reason: u32) {
        self.phase = CLAIM;
        self.reason = reason;
        self.record(8, reason, self.pending);
    }
    /// Actions 1–9 and 14 are shared. Cameras, sound, speed and notes are local.
    pub fn act(&mut self, action: u32) {
        match (self.phase, action) {
            (CAMP, 1) => {
                *self = Self {
                    phase: RUN,
                    book: self.book,
                    stage: self.stage,
                    lead: self.lead,
                    limit: self.limit,
                    receipt: self.receipt,
                    events: self.events,
                    trail: self.trail,
                    ..Self::default()
                };
                self.next();
                self.record(11, 0, 0);
            }
            (RUN, 1) => {
                self.phase = HOLD;
                self.wheel = 0;
            }
            (HOLD, 1) => self.phase = RUN,
            (CLAIM, 1) if self.valid() => {
                self.receipt = self.settlement();
                self.book.brass = self.book.brass.saturating_add(self.pending);
                self.record(9, 0, self.pending);
                self.pending = 0;
                self.path = 0;
                self.phase = CAMP;
                self.bag = 0;
                if self.wins > 0 {
                    self.stage = (self.stage + 1).min(self.book.opened);
                }
                self.wave = 0;
                self.hp = HEALTH;
                self.next();
                self.foe = 0;
            }
            (CAMP, 2) => self.lead = (self.lead + 1) % 3,
            (CAMP, 3) => {
                self.limit = match self.limit {
                    1 => 3,
                    3 => 0,
                    _ => 1,
                }
            }
            (CAMP, 4) => self.stage = (self.stage + 1) % (self.book.opened + 1),
            (CAMP, 5) if self.book.rank < 8 && self.book.brass >= self.price() => {
                self.book.brass -= self.price();
                self.book.rank += 1;
            }
            (RUN | HOLD, 6) => self.stop(3),
            // An early lift spends only completed ripples. Waiting until the third seals the cup.
            (RUN | HOLD, 7)
                if self.foe > 0 && self.ripples > 0 && self.kept == 0 && self.shield < 84 =>
            {
                let guard = (12 * self.ripples).min(84 - self.shield);
                self.shield += guard;
                self.record(5, 0, guard);
                self.kept = 1;
                self.wheel = 0;
            }
            (CLAIM, 8)
                if self.ripples == 3
                    && self.kept == 0
                    && self.book.gifts & (1 << self.stage) == 0 =>
            {
                self.book.gifts |= 1 << self.stage;
                self.kept = 2;
                self.record(10, 0, 0);
            }
            (CAMP, 9) => self.stage = (self.stage + self.book.opened) % (self.book.opened + 1),
            (RUN | HOLD, 14) if self.wave < 2 => {
                self.path = (self.path + 1) % 3;
                self.record(12, self.path, 0);
            }
            _ => {}
        }
    }
    pub fn tick(&mut self) {
        if self.phase != RUN {
            return;
        }
        self.pulse = self.pulse.saturating_sub(1);
        self.burst = self.burst.saturating_sub(1);
        if self.ripples < 3 && self.kept == 0 {
            self.wheel += 1;
            if self.wheel >= self.delay() {
                self.ripples += 1;
                self.wheel = 0;
                self.record(4, 0, self.ripples);
            }
        }
        self.elapsed += 1;
        // Crossing the clearing gives a visible break between the three encounters.
        if self.foe == 0 {
            if self.elapsed < 96 {
                return;
            }
            if self.wave == 2 {
                self.wave = 0;
                self.hp = HEALTH;
                self.path = 0;
            } else {
                self.wave += 1;
            }
            self.next();
            self.record(11, self.wave, 0);
            if self.wave == 2 {
                match self.path {
                    1 => {
                        let (i, gain) = self.mend(18);
                        self.record(6, i as u32, gain);
                    }
                    2 => {
                        self.shield = 20;
                        self.record(7, 0, 20);
                    }
                    _ => {}
                }
            }
            return;
        }
        let fast = self.lead == 2 && self.hp[2] > 0;
        let cadence = if fast { 41 } else { 49 };
        if self.elapsed < cadence {
            return;
        }
        self.elapsed = 0;
        self.beat += 1;
        if !self.beat.is_multiple_of(4) {
            let who = ((self.lead + (self.beat % 4) - 1) % 3) as usize;
            if self.hp[who] == 0 {
                return;
            }
            let mut strike = [9, 8, 16][who] + self.book.rank * 2;
            if self.book.seen[self.stage as usize] >= 6 {
                strike += 2;
            }
            match who {
                0 => self.shield = (self.shield + if self.lead == 0 { 7 } else { 4 }).min(84),
                1 => {
                    self.mend(if self.lead == 1 { 12 } else { 7 });
                }
                _ if self.beat % 8 > 4 => strike += 6,
                _ => {}
            }
            // The frost stag's coat blunts the first volley. Copper can pierce it.
            if self.stage == 6 && self.wave == 2 && self.beat < 4 && who != 2 {
                strike /= 2;
            }
            self.last = who as u32 + 1;
            self.pulse = 30;
            self.damage = strike.min(self.foe);
            self.foe -= self.damage;
            self.record(1, who as u32, self.damage);
            if self.foe == 0 {
                self.victory();
            }
            return;
        }
        let round = self.beat / 4;
        let mut slot = if round.is_multiple_of(3) { 1 } else { 0 };
        let mut force = 12 + self.stage * 3 + self.wave * 4;
        let guard_before = self.shield;
        if self.wave == 2 {
            match self.stage {
                0 if round.is_multiple_of(2) => force += 8,      // quills
                1 if round.is_multiple_of(2) => self.shield = 0, // surge
                2 => slot = round % 3,                           // roll call
                3 => force += round * 2,                         // rising road
                4 => slot = 2,                                   // last passenger
                5 if round.is_multiple_of(2) => self.foe = (self.foe + 13).min(self.max_foe()),
                6 => force += 4,
                7 if self.foe * 2 < self.max_foe() => force += 15,
                _ => {}
            }
        } else if self.wave == 1 {
            slot = (round + self.stage) % 3;
        }
        let i = (0..3)
            .map(|k| ((self.lead + slot + k) % 3) as usize)
            .find(|&i| self.hp[i] > 0)
            .unwrap_or(0);
        let blocked = self.shield.min(force);
        self.shield -= blocked;
        self.life = (force - blocked).min(self.hp[i]);
        self.hp[i] -= self.life;
        self.target = i as u32;
        self.hits[i] += 1;
        self.burst = 38;
        self.last = 4;
        let spent = guard_before - self.shield;
        if spent == 0 {
            self.record(2, i as u32, self.life);
        } else {
            let kind = if blocked == 0 { SWEPT } else { ABSORBED };
            self.record(kind, i as u32, (spent << 8) | self.life);
        }
        if self.hp == [0; 3] {
            self.stop(4);
        }
    }
    fn victory(&mut self) {
        let stage = self.stage as usize;
        let brass = (self.stage + 1) * [2, 4, 9][self.wave as usize];
        self.pending += brass;
        self.bag += 1;
        self.book.seen[stage] = self.book.seen[stage].saturating_add(1);
        if matches!(self.book.seen[stage], 1 | 3 | 6) {
            self.record(13, 0, self.book.seen[stage]);
        }
        self.record(3, self.wave, brass);
        if self.wave == 2 {
            self.book.clears[stage] = self.book.clears[stage].saturating_add(1);
            self.book.opened = self.book.opened.max((self.stage + 1).min(7));
            self.wins += 1;
        }
        if self.limit != 0 && self.wins == self.limit {
            self.stop(1);
        } else if self.bag == CAPACITY {
            self.stop(2);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn finish(t: &mut Trip) {
        for _ in 0..60 * 420 {
            t.tick();
            assert!(t.valid());
            if t.phase == CLAIM {
                return;
            }
        }
        panic!("A trip did not terminate");
    }
    #[test]
    fn one_blow_explains_guard_and_actual_health_changes() {
        // First scout hit for 12. Second tortoise surge for 23 strips all guard first.
        for (stage, wave, beat, guard, kind, spent, loss) in [
            (0, 0, 3, 0, 2, 0, 12),
            (0, 0, 3, 7, ABSORBED, 7, 5),
            (0, 0, 3, 20, ABSORBED, 12, 0),
            (1, 2, 7, 20, SWEPT, 20, 23),
        ] {
            let mut t = Trip::default();
            t.book.opened = stage;
            t.stage = stage;
            t.act(1);
            t.wave = wave;
            t.beat = beat;
            t.elapsed = 48;
            t.shield = guard;
            t.tick();
            assert_eq!(&t.trail[0][..3], &[kind, 0, (spent << 8) | loss]);
            assert_eq!((t.shield, t.hp[0]), (guard - spent, HEALTH[0] - loss));
            assert!(t.valid());
            let saved = ron::to_string(&t).unwrap();
            assert_eq!(ron::from_str::<Trip>(&saved).unwrap(), t);
            t.trail[0] = [ABSORBED, 0, 85 << 8, 9];
            assert!(!t.valid());
            t.trail[0] = [SWEPT, 1, (1 << 8) | 93, 9];
            assert!(!t.valid());
        }
    }

    #[test]
    fn optional_fork_never_blocks_and_resolves_only_once() {
        for path in 0..=2 {
            let mut t = Trip::default();
            t.act(1);
            for _ in 0..path {
                t.act(14);
            }
            assert_eq!(t.path, path);
            for _ in 0..4000 {
                if t.wave == 2 {
                    break;
                }
                t.tick();
                assert!(t.valid());
            }
            assert_eq!(t.wave, 2);
            assert_eq!(t.trail[0][0], [11, 6, 7][path as usize]);
            if path == 1 {
                assert!(t.trail[0][2] > 0 && t.trail[0][2] <= 18);
            }
            if path == 2 {
                assert_eq!(t.shield, 20);
            }
            let before = t.clone();
            t.act(14);
            assert_eq!(t, before);
            finish(&mut t);
            assert_eq!((t.wins, t.bag, t.pending), (1, 3, 15));
        }
    }

    #[test]
    fn escape_preserves_earned_finds_and_unclaimed_brass_even_on_hold() {
        for hold in [false, true] {
            let mut t = Trip::default();
            t.act(1);
            for _ in 0..300 {
                t.tick()
            }
            if hold {
                t.act(1);
            }
            let prior = t.book;
            t.act(6);
            assert_eq!((t.reason, t.wins, t.bag, t.pending), (3, 0, 1, 2));
            assert_eq!(t.book, prior);
            assert_eq!(&t.trail[0][0..3], &[8, 3, 2]);
            t.act(1);
            assert_eq!((t.book.brass, t.book.seen[0], t.book.clears[0]), (2, 1, 0));
            assert_eq!(
                (t.receipt.reason, t.receipt.bag, t.receipt.brass),
                (3, 1, 2)
            );
            assert_eq!(
                ron::from_str::<Trip>(&ron::to_string(&t).unwrap()).unwrap(),
                t
            );
        }
    }

    #[test]
    fn family_bonus_counts_wins_and_does_not_cross_routes() {
        let mut t = Trip::default();
        for i in 0..6 {
            t.act(1);
            for _ in 0..49 {
                t.tick()
            }
            assert_eq!(t.damage, 9);
            for _ in 49..294 {
                t.tick()
            }
            assert_eq!(t.book.seen[0], i + 1);
            if matches!(i, 0 | 2 | 5) {
                assert_eq!(&t.trail[1][0..3], &[13, 0, i + 1]);
            }
            t.act(6);
            t.act(1);
        }
        t.act(1);
        for _ in 0..49 {
            t.tick()
        }
        assert_eq!(t.damage, 11);
        t.act(6);
        t.act(1);
        t.book.opened = 1;
        t.act(4);
        t.act(1);
        for _ in 0..49 {
            t.tick()
        }
        assert_eq!(t.damage, 9);
        assert_eq!(t.events, 3);
        t.trail[2][1] = 25;
        assert!(!t.valid());
    }

    #[test]
    fn eight_return_visits_and_no_duplicate_claims() {
        let mut t = Trip::default();
        for i in 0..8 {
            assert_eq!(t.stage, i);
            t.act(1);
            finish(&mut t);
            assert_eq!((t.wins, t.bag, t.reason), (1, 3, 1));
            assert_eq!(t.book.seen[i as usize], 3);
            assert_eq!(t.book.clears[i as usize], 1);
            let before = t.book.brass;
            let due = 15 * (i + 1);
            assert_eq!(t.pending, due);
            let text = ron::to_string(&t).unwrap();
            assert_eq!(ron::from_str::<Trip>(&text).unwrap(), t);
            t.act(8);
            t.act(8);
            assert_eq!(t.kept, 2);
            assert_eq!(t.book.gifts, (1 << (i + 1)) - 1);
            t.act(1);
            assert_eq!(t.book.brass, before + due);
            assert_eq!(t.pending, 0);
            t.act(5);
            assert_eq!(t.book.rank, i + 1);
        }
    }

    #[test]
    fn repeated_trip_stops_are_independent_of_speed_and_lead() {
        for lead in 0..3 {
            for (limit, reason) in [(1, 1), (3, 1), (0, 2)] {
                let mut t = Trip {
                    lead,
                    limit,
                    ..Trip::default()
                };
                t.act(1);
                t.act(2);
                finish(&mut t);
                assert_eq!(t.reason, reason);
                assert_eq!(t.lead, lead);
                assert_eq!(t.bag, if limit == 1 { 3 } else { 9 });
                assert!(t.hits[lead as usize] > 0);
                let snapshot = t.clone();
                t.tick();
                assert_eq!(snapshot, t);
            }
        }
    }

    #[test]
    fn wheel_keeps_completed_teeth_and_lift_cannot_also_gift() {
        let mut t = Trip::default();
        t.act(1);
        for _ in 0..474 {
            t.tick()
        }
        assert_eq!((t.ripples, t.wheel), (1, 174));
        t.act(1);
        let hold = t.clone();
        for _ in 0..600 {
            t.tick()
        }
        assert_eq!(t, hold);
        assert_eq!(t.wheel, 0);
        t.act(1);
        for _ in 0..240 {
            t.tick()
        }
        assert_eq!(t.ripples, 2);
        let before = t.shield;
        t.act(7);
        t.act(7);
        assert_eq!(t.shield, before + 24);
        t.act(6);
        t.act(8);
        assert_eq!((t.reason, t.book.gifts), (3, 0));
    }

    #[test]
    fn receipt_survives_departure_until_the_next_manual_claim() {
        let mut t = Trip::default();
        t.act(1);
        finish(&mut t);
        t.act(8);
        assert_eq!(t.receipt, Receipt::default());
        t.act(1);
        let first = Receipt {
            stage: 0,
            reason: 1,
            wins: 1,
            bag: 3,
            brass: 15,
            kept: 2,
        };
        assert_eq!(t.receipt, first);
        assert_eq!(t.stage, 1);
        t.act(9);
        assert!(t.valid());
        assert_eq!(t.stage, 0);
        t.act(4);
        assert!(t.valid());
        t.act(1);
        t.act(6);
        assert_eq!(t.receipt, first);
        t.act(1);
        assert_eq!(
            t.receipt,
            Receipt {
                stage: 1,
                reason: 3,
                ..Receipt::default()
            }
        );
        assert_eq!(t.book.brass, 15);
    }
    #[test]
    fn crossing_keeps_the_first_ripple_for_the_next_fight() {
        let mut t = Trip::default();
        t.act(1);
        for _ in 0..294 {
            t.tick()
        }
        assert_eq!((t.foe, t.bag), (0, 1));
        for _ in 294..300 {
            t.tick()
        }
        assert_eq!(t.ripples, 1);
        let before = t.clone();
        t.act(7);
        assert_eq!(t, before);
        t.act(1);
        t.act(7);
        assert_eq!(t.kept, 0);
        t.act(1);
        for _ in 300..390 {
            t.tick()
        }
        assert_eq!((t.wave, t.foe), (1, 69));
        t.act(7);
        assert_eq!((t.shield, t.kept), (12, 1));
    }
    #[test]
    fn impossible_returns_never_credit_the_wallet() {
        let mut t = Trip {
            phase: CLAIM,
            reason: 1,
            pending: 360,
            ..Trip::default()
        };
        assert!(!t.valid());
        t.act(1);
        assert_eq!(t.book.brass, 0);
        t.pending = 0;
        assert!(!t.valid());
        t.reason = 3;
        assert!(t.valid());
        t.act(1);
        t.receipt.brass = 1;
        assert!(!t.valid());
        t.receipt = Receipt::default();
        t.act(1);
        t.pending = 360;
        assert!(!t.valid());
        t.act(1);
        assert!(!t.valid());
        t.pending = 0;
        assert!(t.valid());
    }

    #[test]
    fn malformed_held_journals_cannot_resume() {
        let mut t = Trip::default();
        t.act(1);
        t.act(1);
        assert!(t.valid());
        for invalid in [
            Trip {
                hp: [0; 3],
                ..t.clone()
            },
            Trip {
                bag: CAPACITY,
                ..t.clone()
            },
            Trip {
                wave: 9,
                ..t.clone()
            },
            Trip {
                ripples: 4,
                ..t.clone()
            },
            Trip {
                wheel: 300,
                ..t.clone()
            },
            Trip {
                pulse: u32::MAX,
                ..t.clone()
            },
        ] {
            assert!(!invalid.valid());
        }
    }
    #[test]
    fn defeat_is_recoverable_and_older_routes_remain_reachable() {
        let mut t = Trip::default();
        t.book.opened = 7;
        t.act(9);
        assert_eq!(t.stage, 7);
        t.act(1);
        finish(&mut t);
        assert_eq!(t.reason, 4);
        assert_eq!(t.hp, [0; 3]);
        t.act(1);
        assert_eq!(t.hp, HEALTH);
        t.act(4);
        assert_eq!(t.stage, 0);
        t.act(1);
        finish(&mut t);
        assert_eq!(t.wins, 1);
        t.lead = 4;
        assert!(!t.valid());
    }
}
