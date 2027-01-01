//! Optional interventions at physical points on the road. Node rewards never
//! spend a battle, catch or route draw, and never trigger a combat win.
use super::*;

impl Floor {
    /// Progress is a count of stages from the meadow. World addresses also
    /// descend, so the signed height of a cell is never an expedition level.
    pub const TOWER_ENTRANCE: u32 = 10;
    pub const fn terrain(level: u32) -> &'static str {
        match level {
            0..=3 => "Woodland",
            4..Self::TOWER_ENTRANCE => "Foothills",
            _ => "Lantern tower",
        }
    }
}

impl Track {
    pub fn obstacle_reward(&self) -> u32 {
        u32::from(self.log == Some(LogCrossing::Jumped))
    }
    pub fn contacts(&self) -> u32 {
        self.verge
            .map_or(u32::from(self.timed_pick), |v| v.taps.count_ones())
    }
    pub(super) fn settle_contacts(&mut self, seed: u64, id: u64) {
        let salt = u64::from(self.floor).wrapping_mul(0xa211_5fd9_295d_e189) ^ self.section as u64;
        self.extra_pick = self.timed_pick
            && Stream::forest(seed ^ salt ^ 0xdb81_20f9, id).below(100) < Expedition::HARVEST_ODDS;
        let Some(v) = &mut self.verge else { return };
        // Straight promises one of each. The single-resource split averages
        // two, keeping the automatic yield close to two pieces per stop.
        let mut bag = Stream::forest(seed ^ salt ^ 0x7082_0a5c, id);
        let n = bag.below(100);
        let base = match self.turn {
            Turn::Straight => 2,
            _ if n < 20 => 1,
            _ if n >= 80 => 3,
            _ => 2,
        };
        // Each further input opens an independent vein. The first roll
        // still has exactly the established 65% chance, even after reload.
        let follow = (1..v.taps.count_ones())
            .filter(|_| bag.below(100) < Expedition::FOLLOW_ODDS)
            .count() as u8;
        v.pieces = (base + u8::from(self.extra_pick) + follow).min(5);
    }
    pub(super) fn valid_verge(&self) -> bool {
        let Some(v) = self.verge else { return true };
        if v.taps > 7 || (v.taps != 0) != self.timed_pick {
            return false;
        }
        if !self.collected {
            return v.pieces == 0;
        }
        let min = 1 + u8::from(self.turn == Turn::Straight) + u8::from(self.extra_pick);
        let max = if self.turn == Turn::Straight { 2 } else { 3 };
        let extra = (self.contacts() as u8).saturating_sub(1) + u8::from(self.extra_pick);
        (min..=(max + extra).min(5)).contains(&v.pieces)
    }
}

impl Expedition {
    /// With 20/60/20 base shares, two 12% follow-ups and a 65% first bonus,
    /// a perfect single-resource stop gives five less often than even one.
    pub const FOLLOW_ODDS: u32 = 12;
    /// At the tower, trade the first wave's usual pair of wraps for an
    /// equipment offer. Existing stops without a verge keep their old rules.
    pub fn tower_cache(&self) -> bool {
        self.depth() >= Floor::TOWER_ENTRANCE
            && self.step == 0
            && self.trail.last().is_some_and(|t| t.verge.is_some())
    }
    pub fn with_offer(&self, c: &Data) -> bool {
        self.wave(c).offer || self.tower_cache()
    }

    pub fn contact_window(&self) -> Option<(u8, u32, u32)> {
        let Phase::Forage { remaining } = self.phase else {
            return None;
        };
        let node = self.trail.last()?;
        if node.collected {
            return None;
        }
        let Some(v) = node.verge else {
            return (!node.timed_pick && remaining > HZ && remaining <= HZ + 3 * HZ / 5)
                .then(|| (0, remaining - HZ, 3 * HZ / 5));
        };
        let elapsed = 2 * HZ - remaining;
        let index = elapsed / 30;
        let offset = elapsed % 30;
        (index < 3 && offset >= 7 && v.taps & (1 << index) == 0).then_some((
            index as u8,
            30 - offset,
            23,
        ))
    }
    pub(super) fn assist_gather(&mut self) {
        let (index, _, _) = self.contact_window().expect("open contact");
        let node = self.trail.last_mut().unwrap();
        node.timed_pick = true;
        if let Some(v) = &mut node.verge {
            v.taps |= 1 << index;
        }
        self.note(format!("On beat {}  ·  Extra gather roll", index + 1));
    }

    /// A jump is queued in the camera approach, then launched on a known
    /// footfall. This keeps a generous window without sliding the log to suit
    /// an input. Both end ranks clear it before the gathering cut.
    pub fn jump_contact(&self) -> Option<u32> {
        self.trail.last()?.log?;
        let ticks = self.forest.get(self.step)?.ticks;
        Some(ticks - ticks / 3 - 34)
    }
    pub(super) fn jump_steps(&self) -> Option<std::ops::Range<u32>> {
        let start = self.forest.get(self.step)?.ticks / 3;
        let launch = self.jump_contact()?.checked_sub(22)?;
        Some(start..launch)
    }
    pub fn jump_window(&self) -> Option<(u32, u32)> {
        let Phase::Trail { remaining } = self.phase else {
            return None;
        };
        let jump = self.jump_steps()?;
        let elapsed = self.forest[self.step].ticks - remaining;
        (self.jump_start.is_none() && jump.contains(&elapsed))
            .then(|| (jump.end - elapsed, jump.end - jump.start))
    }
    pub(super) fn queue_jump(&mut self) {
        let (until, _) = self.jump_window().expect("open jump");
        self.jump_start = Some(self.tick + until);
        self.note("Jump ready  ·  Vault the fallen branch.");
    }
    pub(super) fn cross_obstacle(&mut self, left: u32, span: u32) {
        if self.jump_contact() != Some(span - left) {
            return;
        }
        let vaulted = self.jump_age() == Some(22);
        let Some(node) = self.trail.last_mut() else {
            return;
        };
        if node.log != Some(LogCrossing::Ahead) {
            return;
        }
        node.log = Some(if vaulted {
            LogCrossing::Jumped
        } else {
            LogCrossing::Passed
        });
        if vaulted {
            add(&mut self.pack, "brass", 1);
            self.note("Clean jump  ·  Caught 1 brass from the branch.");
        } else {
            self.note("Skirted the branch  ·  The party passes safely.");
        }
    }
}
#[test]
fn harvest_distribution_includes_rare_five_and_preserves_first_roll() {
    let c = Data::bundled().unwrap();
    let mut g = Game::new(&c, 0, 1);
    g.apply(&c, Command::Delve(false)).unwrap();
    let t = g.expedition.unwrap();
    let mut stop = t.trail[0].clone();
    let mut first = 0;
    let mut hist = [[0u32; 6]; 4];
    const N: u64 = 32768;
    for n in 0..N {
        let seed = n.wrapping_mul(0x5319_abed_e47c_5d81);
        let id = n % 53 + 1;
        stop.turn = if n % 2 == 0 { Turn::Right } else { Turn::Left };
        stop.section = (n as usize / 2 % 2) * 2;
        stop.floor = (n / 53 % 302 + 1) as u32;
        stop.collected = true;
        let salt = u64::from(stop.floor).wrapping_mul(0xa211_5fd9_295d_e189) ^ stop.section as u64;
        let hit = Stream::forest(seed ^ salt ^ 0xdb81_20f9, id).below(100) < 65;
        first += u64::from(hit);
        let mut prior = 0;
        for (taps, row) in hist.iter_mut().enumerate() {
            stop.timed_pick = taps > 0;
            stop.verge = Some(Verge {
                taps: (1 << taps) - 1,
                pieces: 0,
            });
            stop.settle_contacts(seed, id);
            let m = stop.verge.unwrap().pieces;
            assert_eq!(stop.extra_pick, taps > 0 && hit);
            assert!(stop.valid_verge());
            assert!((1..=5).contains(&m) && m >= prior);
            if taps == 1 {
                assert_eq!(m, prior + u8::from(hit));
            }
            prior = m;
            row[m as usize] += 1;
        }
    }
    assert!((0.63..0.67).contains(&(first as f64 / N as f64)));
    assert!(hist[3][5] > 0 && hist[3][1..5].iter().all(|&v| v > hist[3][5]));
    eprintln!(
        "{N} paired stops. First hit paid {first}. Counts by 0…3 assists, columns 0…5 pieces: {hist:?}"
    );
}
