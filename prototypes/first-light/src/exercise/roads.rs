//! Native soak for the window roads. Only the few navigation steps before
//! and after the watch inject raw controller messages. During the watch,
//! the installed game chooses every branch and handles falls and returns.
use super::{Beat, Path, Person, Play, controller::Move};
use crate::{
    desktop::{Panel, clock},
    visits,
};
use bevy::prelude::GamepadButton::*;
use first_light::{Command, Data, Game, Phase};
use std::{fs::OpenOptions, io::Write, path::Path as Folder, time::Instant};

/// Zero seconds is a short input exercise, including reading a previous
/// page. Earn its starting position before opening the title. Timed runs
/// always start at the ordinary three-person party and first stair.
pub(crate) fn quick_visit(data: &Data, mut g: Game) -> first_light::Result<Game> {
    for _ in 0..24 {
        g.apply(data, Command::Delve(false))?;
        for _ in 0..90000 {
            if g.expedition.is_none() {
                break;
            }
            if g.memories.len() >= 13 {
                g.apply(data, Command::Retreat)?;
                break;
            }
            g.advance(data, 1)?;
        }
        g.apply(data, Command::Dismiss)?;
        if g.memories.len() >= 13 {
            g.validate(data)?;
            return Ok(g);
        }
    }
    Err("No second road within the check’s budget".into())
}

pub(super) fn route() -> Vec<Beat> {
    use Beat::*;
    use Panel::*;
    let tap = |b| Pad(Move::Tap(b));
    let point = |k| Pad(Move::Point(k));
    vec![
        Photo("00-continue"),
        point("E"),
        tap(South),
        Wait("load party", |s| {
            s.panel == World && s.game.group.len() == 3
        }),
        tap(West),
        Wait("expedition", |s| s.panel == Tower),
        Photo("01-entry"),
        point("B"),
        tap(South),
        Wait("enable repeat", |s| s.repeat),
        Photo("02-repeat"),
        point("E"),
        tap(South),
        Wait("start x1", |s| {
            s.panel == World && s.rate == 1 && s.game.expedition.as_ref().is_some_and(|t| t.repeats)
        }),
        RoadWatch,
        Photo("03-fork"),
        tap(Select),
        Wait("pause in journal", |s| s.panel == Journal),
        Photo("04-journal"),
        point("W"),
        tap(South),
        Wait("focus on next choice", |s| {
            s.panel == WindowRoads
                && s.page > 0
                && s.game
                    .next_memory(&s.data)
                    .is_some_and(|k| s.selected == usize::from(k.step))
        }),
        Photo("05-current"),
        tap(LeftTrigger2),
        Wait("previous street", |s| {
            s.panel == WindowRoads
                && s.game
                    .next_memory(&s.data)
                    .is_some_and(|k| s.page + 2 == s.data.wood.rank(k))
        }),
        Photo("06-previous"),
        point("1"),
        tap(South),
        Wait("read first answer", |s| s.selected == 0),
        Photo("07-history"),
        tap(RightTrigger2),
        Wait("latest street", |s| {
            s.game
                .next_memory(&s.data)
                .is_some_and(|k| s.page + 1 == s.data.wood.rank(k))
        }),
        Photo("08-latest"),
        tap(East),
        Wait("back to journal", |s| s.panel == Journal),
        tap(East),
        Wait("return to fork", |s| {
            s.panel == World
                && s.game
                    .expedition
                    .as_ref()
                    .is_some_and(|t| t.fork_left().is_some())
        }),
        tap(Start),
        Wait("pause on story", |s| {
            s.game.paused
                && s.game
                    .expedition
                    .as_ref()
                    .is_some_and(|t| t.fork_left().is_some())
        }),
        Delay(4.9),
        Photo("08a-reading"),
        tap(DPadRight),
        Wait("turn right", |s| {
            !s.game.paused
                && s.game.expedition.as_ref().is_some_and(|t| {
                    t.trail
                        .last()
                        .is_some_and(|n| n.chosen && n.turn == first_light::Turn::Right)
                })
        }),
        Photo("09-answer"),
        tap(Start),
        Wait("pause", |s| s.game.paused),
        Photo("10-pause"),
        Reopen,
        Wait("resume same crossing", |s| {
            s.game.paused
                && s.game
                    .expedition
                    .as_ref()
                    .is_some_and(|t| t.path().is_some_and(|p| p.benefit.is_some()))
        }),
        Photo("11-reopened"),
        tap(Start),
        Wait("moving again", |s| !s.game.paused),
        tap(North),
        Wait("changed speed", |s| s.rate > 1),
        Photo("12-speed"),
        Wait("arrival", |s| {
            s.game
                .expedition
                .as_ref()
                .is_some_and(|t| matches!(t.phase, Phase::Fight))
        }),
        Photo("13-fight"),
    ]
}

pub(super) struct Watch {
    seconds: u32,
    start: Option<Instant>,
    last_minute: u64,
    current: Option<(u64, u32)>,
    phase: &'static str,
    seen: std::collections::BTreeSet<String>,
    updates: u32,
    clears: usize,
    visits: usize,
    scenes: usize,
    current_street: usize,
    next: bool,
    answer_due: bool,
}

impl Watch {
    pub fn new(path: Path) -> Option<Self> {
        let Path::Roads(seconds) = path else {
            return None;
        };
        Some(Self {
            seconds,
            start: None,
            last_minute: 0,
            current: None,
            phase: "",
            seen: Default::default(),
            updates: 0,
            clears: 0,
            visits: 0,
            scenes: 0,
            current_street: 0,
            next: false,
            answer_due: false,
        })
    }
    pub fn allowance(&self) -> u64 {
        u64::from(self.seconds)
    }
    pub fn observe(&mut self, p: &Play, dir: &Folder) -> (Option<String>, bool) {
        assert_eq!(p.rate, 1);
        assert!(p.proof_clock.is_none() && !p.proof);
        let elapsed = self
            .start
            .get_or_insert_with(Instant::now)
            .elapsed()
            .as_secs_f64();
        let now = clock();
        let g = &p.game;
        let leg = g.expedition.as_ref().map(|t| (t.id, t.leg_number()));
        let changed = leg != self.current;
        let minute = now / 60 != self.last_minute;
        let due = elapsed >= f64::from(self.seconds);
        let mut tag = None;
        let n = g.memories.len();
        self.updates += 1;
        let cleared = n != self.clears;
        let mut done = false;
        let transition = if p.curtain.is_some() {
            Some("curtain")
        } else if p.passage.is_some() {
            Some("portal")
        } else if p.report_fade > 0. {
            Some("fade")
        } else {
            None
        };
        let mut phase = "return";
        let mut street = String::new();
        let (mut floor, mut section, mut step) = (0, 0, 0);
        let mut foe = "";
        let mut prior_wins = 0;
        let mut mask = String::new();
        let mut route = ",,,,,,,".to_owned();
        let mut shown = ",,".to_owned();
        let mut casters = String::new();
        if let Some(t) = g.expedition.as_ref() {
            assert!(t.repeats && !g.paused);
            floor = t.depth();
            section = t.step + 1;
            foe = t.foe_key(&p.data);
            prior_wins = g.seen.get(foe).copied().unwrap_or(0);
            let fork = t.fork_left();
            phase = match t.phase {
                Phase::Trail { .. } if fork.is_some() => "fork",
                Phase::Trail { .. } => "walk",
                Phase::Fight if t.weak_for > 0 => "catch",
                Phase::Fight => "fight",
                Phase::Forage { .. } => "harvest",
                Phase::Crossing { .. } => "report",
                Phase::Offer { .. } => "offer",
                Phase::Wax { .. } => "wax",
            };
            if let Some(overlay) = transition {
                phase = overlay;
            }
            if phase == "fight" && self.seen.insert(foe.into()) {
                tag = Some(format!("foe-{:02}-{foe}", self.seen.len()));
            }
            if let Some(path) = t.path() {
                step = path.stop.step + 1;
                if let Some([l, m, r]) = path.offers {
                    shown = format!("{l:?},{m:?},{r:?}");
                    if phase == "fork" {
                        casters = t
                            .party
                            .iter()
                            .filter(|f| f.hp > 0 && f.mp >= f.mp_cost())
                            .count()
                            .to_string();
                    }
                }
                street = path.stop.street.key().to_string();
                let index = p.data.wood.rank(path.stop);
                if let Some(entry) = t.trail.last() {
                    let open = if entry.committed {
                        format!("{:?}", entry.turn)
                    } else {
                        String::new()
                    };
                    let effect = path.benefit.map(|b| format!("{b:?}")).unwrap_or_default();
                    route = format!(
                        "{open},{},{effect},{:?},{:?},{},{:?},{}",
                        entry.chosen, path.call, path.reward, path.lit, entry.side, entry.cleared
                    );
                }
                if phase == "fork" && (changed || self.phase != phase) {
                    for way in first_light::Turn::ALL {
                        mask.push(if t.possible(way) { '1' } else { '0' });
                    }
                }
                // Wait for the paper and its loot count to settle before
                // taking the first and last answer of each street.
                if phase != self.phase {
                    self.answer_due = phase == "report" && (step == 1 || step == 12);
                }
                if self.answer_due
                    && matches!(t.phase,Phase::Crossing{remaining} if remaining < 2*first_light::HZ)
                {
                    self.answer_due = false;
                    tag = Some(format!("answer-{index:02}-{street}-{step:02}"));
                }
                if phase == "fork" && self.current_street != index {
                    self.current_street = index;
                    tag = Some(format!("road-{index:02}-{street}"));
                    self.next = true;
                } else if self.next
                    && phase == "walk"
                    && matches!(t.phase,Phase::Trail{remaining} if remaining<=t.forest[t.step].ticks/2)
                {
                    self.next = false;
                    tag = Some(format!("view-{index:02}-{street}"));
                }
                done = due
                    && n >= 12
                    && fork.is_some_and(|(left, span)| left * 4 > span * 3)
                    && t.possible(first_light::Turn::Right);
            }
        } else {
            assert!(
                g.reading && g.again.is_some(),
                "Auto stopped without a repeat"
            );
        }
        if let Some(overlay) = transition {
            phase = overlay;
            done = false;
        }
        if minute {
            self.last_minute = now / 60;
            tag.get_or_insert_with(|| format!("minute-{now}"));
        }
        if changed || cleared || minute || tag.is_some() || done || self.phase != phase {
            self.clears = n;
            self.phase = phase;
            self.current = leg;
            if changed || done {
                g.validate(&p.data).unwrap();
            }
            if tag.is_some() {
                self.scenes += 1;
            }
            let mut f = OpenOptions::new()
                .append(true)
                .create(true)
                .open(dir.join("roads.csv"))
                .unwrap();
            if self.visits == 0 {
                writeln!(f,"epoch_s,elapsed_s,trip,floor,section,phase,street,step,clears,level,foe,update,screenshot,prior_wins,available_lsr,turn,chosen,benefit,signal,bonus,lit,side,won,offered_left,offered_straight,offered_right,ready_casters").unwrap();
            }
            self.visits += 1;
            writeln!(f,"{now},{elapsed:.3},{},{floor},{section},{phase},{street},{step},{n},{},{foe},{},{},{prior_wins},{mask},{route},{shown},{casters}",g.trips,g.level(&p.data,Person::Hero),self.updates,tag.as_deref().unwrap_or("")).unwrap();
            if done {
                // Read only the sandbox's own last autosave. Its history is
                // allowed to lag the current frame by one periodic write.
                let shelf = visits::Shelf::read(&p.data, dir, "test", None).unwrap();
                let copy = Game::load(&p.data, &shelf.entries[0].source).unwrap();
                assert!(n.saturating_sub(copy.memories.len()) <= 1);
                assert!(g.memories.starts_with(&copy.memories));
                println!(
                    "Auto watch {elapsed:.3} s x1, {n} answers, level {}, {} observations, {} captures, last autosave {} answers",
                    g.level(&p.data, Person::Hero),
                    self.visits,
                    self.scenes,
                    copy.memories.len()
                );
            }
        }
        (tag, done)
    }
}
