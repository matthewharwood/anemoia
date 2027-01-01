//! A pack shares a turn clock and pays one encounter reward. Physical attackers,
//! hit points, damage, strike flashes and dissolve clocks belong to individuals.
use crate::{Data, Expedition, FieldEffect, Mark};

impl Expedition {
    pub fn enemy_limit(&self, rank: u8) -> u32 {
        let n = u32::from(self.approach().bodies());
        if u32::from(rank) >= n {
            return 0;
        }
        self.foe_max / n + u32::from(u32::from(rank) < self.foe_max % n)
    }
    pub fn enemy_health(&self, rank: u8) -> u32 {
        if self.opponents.is_empty() {
            if rank == 0 { self.foe_hp } else { 0 }
        } else {
            self.opponents.get(rank as usize).copied().unwrap_or(0)
        }
    }
    pub fn remaining_enemies(&self) -> usize {
        if self.opponents.is_empty() {
            usize::from(self.foe_hp > 0)
        } else {
            self.opponents.iter().filter(|hp| **hp > 0).count()
        }
    }

    /// For a visit written before individual HP, assign spent damage from the
    /// front. The total, rewards, catch window, clock and RNG are untouched.
    pub(super) fn form_opponents(&mut self) {
        self.opponents.clear();
        self.selected_enemy = 0;
        self.enemy_falls = [None; 6];
        self.enemy_turns = [0; 6];
        self.enemy_blow = None;
        let count = self.approach().bodies();
        if count <= 1 {
            return;
        }
        let mut spent = self.foe_max.saturating_sub(self.foe_hp);
        for r in 0..count {
            let life = self.enemy_limit(r);
            let hp = life.saturating_sub(spent);
            spent = spent.saturating_sub(life);
            self.opponents.push(hp);
            if hp == 0 {
                self.enemy_falls[usize::from(r)] =
                    Some(self.fell_at.unwrap_or_else(|| self.tick.saturating_sub(56)));
            }
        }
        self.selected_enemy = self.target_rank();
    }
    pub(super) fn formation_ok(&self) -> bool {
        let count = self.approach().bodies();
        let len = self.opponents.len();
        let shape = if count > 1 {
            len == usize::from(count)
                && self.opponents.iter().enumerate().all(|(r, h)| {
                    *h <= self.enemy_limit(r as u8) && (*h == 0) == self.enemy_falls[r].is_some()
                })
                && self.opponents.iter().copied().map(u64::from).sum::<u64>()
                    == u64::from(self.foe_hp)
        } else {
            len == 0
        };
        shape
            && self.selected_enemy < count
            && self
                .enemy_falls
                .iter()
                .flatten()
                .all(|&when| when <= self.tick)
            && self
                .enemy_blow
                .is_none_or(|(r, when, _, _)| r < count && when <= self.tick)
    }
    pub fn hit_rank(&self, actor: Option<crate::Person>) -> u8 {
        self.cues
            .iter()
            .find(|c| {
                matches!(c.effect,FieldEffect::Strike(p,_) if p==actor)
                    && self.tick.saturating_sub(c.at) < 17
            })
            .map_or_else(|| self.target_rank(), |c| c.foe)
    }
    pub fn last_struck_at(&self, rank: u8) -> Option<u32> {
        self.cues
            .iter()
            .find(|c| c.foe == rank && matches!(c.effect, FieldEffect::Strike(..)))
            .map(|c| c.at)
    }
    pub(super) fn hit_one(&mut self, rank: u8, amount: u32) -> u32 {
        let dealt = amount.min(self.enemy_health(rank));
        if let Some(life) = self.opponents.get_mut(usize::from(rank)) {
            *life -= dealt;
            if *life == 0 {
                self.enemy_falls[usize::from(rank)] = Some(self.tick);
            }
        }
        self.foe_hp -= dealt;
        self.selected_enemy = if self.foe_hp > 0 {
            self.target_rank()
        } else {
            rank
        };
        dealt
    }
    pub fn next_attacker(&self) -> u8 {
        let n = self.approach().bodies();
        let first = (self.turn % u32::from(n)) as u8;
        (0..n)
            .map(|i| (first + i) % n)
            .find(|&r| self.enemy_alive(r))
            .unwrap_or_default()
    }
    /// The authored target sequence and the pack clock stay intact. Each
    /// combatant alternates a driving blow and a guard-piercing return.
    pub fn enemy_move(&self, c: &Data) -> (&'static str, bool) {
        if self.enemy(c).aim(self.turn) == Mark::Sweep {
            return ("Guard sweep", true);
        }
        let rank = self.next_attacker() as usize;
        let beat = if self.opponents.is_empty() {
            self.turn
        } else {
            self.enemy_turns[rank]
        };
        let pair = match self.foe_key(c) {
            "dial" => ("Hour hand", "Midnight cleave"),
            "pipit" => ("Post peck", "Quill dive"),
            "otter" => ("Lock bite", "Key rake"),
            "hare" => ("Heel kick", "Spindle cut"),
            "kettle" => ("Steam jet", "Sugar spike"),
            "frog" => ("Tongue flick", "Thorn lash"),
            "crab" => ("Book snap", "Pincer"),
            "ram" => ("Shoulder", "Salt horn"),
            "rook" => ("Ticket punch", "Talon cut"),
            "kite" => ("Tail cut", "Sun beak"),
            "idol" => ("Gong", "Rivet thrust"),
            "stag" => ("Antler rush", "Glass tine"),
            "wisp" => ("Wick spark", "Needle flame"),
            "scoria" => ("Knell", "Cinder edge"),
            "vesper" => ("Toll", "Vesper blade"),
            "chime" => ("Rain chime", "Silver clapper"),
            "hopper" => ("Vault", "Reed lance"),
            "marrow" => ("Rib hook", "Bone spike"),
            "rime" => ("Rime gust", "Icicle"),
            "thorn" => ("Cinder roll", "Thorn drill"),
            "crown" => ("Crown roll", "Coronet"),
            "skimmer" => ("Wing tap", "Dew needle"),
            "burr" => ("Bramble roll", "Briar prick"),
            "snail" => ("Shell bump", "Fern barb"),
            "louse" => ("Headbutt", "Lamp sting"),
            "tortoise" => ("Shell press", "Beak jab"),
            "moth" => ("Wing beat", "Brass pin"),
            "lantern" => ("Shell swing", "Glass point"),
            "school" => ("Splash", "Fin slash"),
            _ => ("Rush", "Pierce"),
        };
        if beat % 2 == 0 {
            (pair.0, false)
        } else {
            (pair.1, true)
        }
    }
}
