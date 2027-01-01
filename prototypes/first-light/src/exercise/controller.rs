//! Exercise the production pad path from Bevy's raw gamepad messages. This is
//! a device local to this app. No cursor setters or simulated desktop input.
use super::{Beat, Line, Panel, Play};
use crate::desktop::Action;
use bevy::{
    input::gamepad::{RawGamepadAxisChangedEvent, RawGamepadButtonChangedEvent, RawGamepadEvent},
    prelude::*,
};
use bevy_egui::egui::{Rect, pos2};
use first_light::{Person, Phase, Project, Slot};

#[derive(Clone, Copy, Debug)]
pub(super) enum Move {
    Tap(GamepadButton),
    Hold,
    Release,
    Walk(f32, f32),
    Look(f32, f32),
    Point(&'static str),
    Stock(&'static str),
}
#[derive(Default)]
pub(super) struct Stick {
    entity: Option<Entity>,
    pending: Option<GamepadButton>,
}

impl Stick {
    pub(super) fn frame(
        &mut self,
        cmd: &mut Commands,
        messages: &mut MessageWriter<RawGamepadEvent>,
    ) {
        self.entity.get_or_insert_with(|| {
            cmd.spawn((Gamepad::default(), Name::new("First Light test controller")))
                .id()
        });
        if let Some(button) = self.pending.take() {
            self.button(messages, button, 0.);
        }
    }
    fn button(&self, messages: &mut MessageWriter<RawGamepadEvent>, k: GamepadButton, v: f32) {
        messages.write(RawGamepadEvent::Button(RawGamepadButtonChangedEvent::new(
            self.entity.unwrap(),
            k,
            v,
        )));
    }
    fn axes(&self, messages: &mut MessageWriter<RawGamepadEvent>, right: bool, x: f32, y: f32) {
        use GamepadAxis::*;
        let pair = if right {
            [RightStickX, RightStickY]
        } else {
            [LeftStickX, LeftStickY]
        };
        for (key, value) in pair.into_iter().zip([x, y]) {
            messages.write(RawGamepadEvent::Axis(RawGamepadAxisChangedEvent::new(
                self.entity.unwrap(),
                key,
                value,
            )));
        }
    }
    pub(super) fn apply(
        &mut self,
        messages: &mut MessageWriter<RawGamepadEvent>,
        s: &Play,
        targets: &[(Rect, String, Action)],
        movement: Move,
        elapsed: f32,
    ) -> bool {
        match movement {
            Move::Tap(k) => {
                self.button(messages, k, 1.);
                self.pending = Some(k);
            }
            Move::Hold => self.button(messages, GamepadButton::South, 1.),
            Move::Release => self.button(messages, GamepadButton::South, 0.),
            Move::Walk(x, y) => self.axes(messages, false, x, y),
            Move::Look(x, y) => self.axes(messages, true, x, y),
            Move::Point(key) | Move::Stock(key) => {
                // A bag tile may move when the owner changes. Locate its
                // current visible target, then steer exactly as for a key.
                let index = if let Move::Stock(id) = movement {
                    let Panel::Gear(p) = s.panel else {
                        panic!("No wardrobe on {:?}", s.panel)
                    };
                    Some(
                        s.gear_rows(p)
                            .iter()
                            .position(|(k, _)| k.as_str() == id)
                            .expect("earned item"),
                    )
                } else {
                    None
                };
                let target = targets
                    .iter()
                    .find(|a| index.map_or(a.1 == key, |i| a.2 == Action::Select(i)))
                    .unwrap_or_else(|| {
                        panic!(
                            "No {key} on {:?} - {:?}",
                            s.panel,
                            targets.iter().map(|r| &r.1).collect::<Vec<_>>()
                        )
                    })
                    .0;
                let here = s.controls.cursor.unwrap_or(pos2(512., 320.));
                let delta = target.center() - here;
                assert!(
                    elapsed < 9.0,
                    "No pointer arrival at {key} {:?} from {here:?} on {:?}",
                    target,
                    s.panel
                );
                // The left stick always drives the hand. In a long list the
                // right stick turns pages, even as the target moves.
                if !target.shrink(3.).contains(here) || delta.length() > 8. {
                    let stick = delta.normalized() * (0.29 + (delta.length() / 230.).min(0.68));
                    self.axes(messages, false, stick.x, -stick.y);
                    return false;
                }
                self.axes(messages, false, 0., 0.);
            }
        }
        true
    }
}

/// Hold A from combat, move to the log and release. Then try a fresh A,
/// B from the log, B from the very same focus on the report, and cancel.
pub(super) fn report() -> Vec<Beat> {
    use Beat::*;
    use GamepadButton::*;
    use Panel::*;
    let tap = |key| Pad(Move::Tap(key));
    let point = |k| Pad(Move::Point(k));
    vec![
        Photo("00-menu"),
        point("N"),
        tap(South),
        Wait("new profile", |s| s.panel == World && s.file.is_some()),
        Wait("walk available", |s| s.intro > 8.7),
        tap(South),
        Wait("open fork", |s| {
            s.game
                .expedition
                .as_ref()
                .is_some_and(|t| t.fork_left().is_some())
        }),
        Photo("01-fork"),
        tap(Start),
        Wait("Menu holds the route choices", |s| s.game.paused),
        Delay(5.),
        Photo("01a-paused-fork"),
        tap(DPadLeft),
        Wait("left recorded", |s| {
            !s.game.paused
                && s.game.expedition.as_ref().is_some_and(|t| {
                    t.trail[0].chosen && t.trail[0].turn == first_light::Turn::Left
                })
        }),
        Photo("02-left"),
        tap(Start),
        Wait("Menu pauses", |s| s.game.paused),
        Photo("03-paused"),
        tap(Start),
        tap(East),
        Wait("B reviews retreat", |s| !s.game.paused && s.panel == Leave),
        Photo("04-back"),
        tap(East),
        Wait("B cancels", |s| !s.game.paused && s.panel == World),
        Wait("battle", |s| {
            s.game
                .expedition
                .as_ref()
                .is_some_and(|t| t.phase == Phase::Fight)
        }),
        Photo("05-fight"),
        tap(North),
        point("V"),
        Pad(Move::Hold),
        Wait("a live defeat with A held", |s| {
            s.game.reading
                && s.controls.held
                && s.game.receipts[0].reason == first_light::Reason::Defeat
        }),
        Delay(2.4),
        Photo("06-held"),
        point("L"),
        Photo("07-log-held"),
        Pad(Move::Release),
        Delay(0.5),
        Wait("carryover release never opened the log", |s| {
            s.panel == World && s.game.reading && !s.controls.held
        }),
        point("L"),
        Photo("08-log-focused"),
        tap(South),
        Wait("fresh A opens log", |s| matches!(s.panel, Trace(_, true))),
        Photo("09-fresh-a"),
        tap(East),
        Wait("B returns to report", |s| {
            s.panel == World && s.game.reading
        }),
        Photo("10-back"),
        point("L"),
        tap(East),
        Wait("B reviews return", |s| s.panel == Leave && s.game.reading),
        Photo("11-b-at-log"),
        tap(East),
        Wait("cancel returns to report", |s| {
            s.panel == World && s.game.reading
        }),
        Photo("12-cancel"),
        tap(RightTrigger2),
        Wait("lost only", |s| s.lost),
        Photo("12a-lost"),
        tap(LeftTrigger2),
        Wait("kept only", |s| !s.lost),
        point("O"),
        tap(South),
        Wait("hero profile", |s| matches!(s.panel, Profile(_))),
        Photo("12b-profile"),
        tap(East),
        point("P"),
        tap(South),
        Wait("performance from report", |s| {
            matches!(s.panel, Results(..))
        }),
        point("T"),
        Delay(0.8),
        Photo("12c-help"),
        tap(East),
        point("E"),
        tap(South),
        Wait("explicit return", |s| s.panel == World && !s.in_field()),
        Photo("13-home"),
        Reopen,
        Photo("14-reopened"),
        tap(DPadUp),
        point("H"),
        Photo("15-history"),
        tap(South),
        Wait("same trace at home", |s| {
            matches!(s.panel, Trace(id, false) if id == s.game.receipts[0].id) && !s.game.reading
        }),
        Photo("16-log-again"),
        tap(East),
        Wait("leave history without a second settlement", |s| {
            s.panel == World && !s.in_field() && s.game.receipts.len() == 1
        }),
        Photo("17-home"),
    ]
}

pub(super) fn route() -> Vec<Beat> {
    use Beat::*;
    use GamepadButton::*;
    use Move::*;
    use Panel::*;
    use Person::*;
    let tap = |k| Pad(Tap(k));
    let point = |k| Pad(Point(k));
    vec![
        Photo("00-title-pad"),
        point("N"),
        tap(South),
        Wait("opened new journey", |s| {
            s.panel == World && s.file.is_some()
        }),
        Wait("meadow arc", |s| s.intro > 5.58),
        Photo("01-pad-open"),
        Wait("meadow ready", |p| p.intro > 9.3),
        Pad(Walk(0., 0.74)),
        Pad(Walk(0., 0.)),
        Wait("walked", |s| s.controls.pad && s.walker.eye.z < 6.5),
        Pad(Look(0.36, 0.)),
        Pad(Look(0., 0.)),
        tap(RightThumb),
        Wait("world cursor", |s| {
            s.controls.point_world && s.controls.cursor.is_some()
        }),
        Photo("02-world-hand"),
        tap(East),
        tap(Start),
        Wait("pad legend", |s| s.panel == Help),
        Photo("03-help"),
        tap(East),
        tap(South),
        Wait("walking to the gate", |s| !s.walker.path.is_empty()),
        Photo("04-pad-walk"),
        Wait("follow timing", |s| {
            s.game
                .expedition
                .as_ref()
                .is_some_and(|t| t.lantern_window().is_some())
        }),
        tap(LeftTrigger2),
        Wait("lit", |s| {
            s.game.expedition.as_ref().is_some_and(|t| t.guided)
        }),
        Photo("05-lit"),
        Wait("brace timing", |s| {
            s.game.expedition.as_ref().is_some_and(|t| t.parry_window())
        }),
        Photo("05b-rt-prompt"),
        tap(RightTrigger2),
        Wait("parry", |s| {
            s.game
                .expedition
                .as_ref()
                .is_some_and(|t| t.parried || t.log.iter().any(|l| l.contains("On the beat")))
        }),
        tap(RightTrigger),
        Wait("assist", |s| {
            s.game.expedition.as_ref().is_some_and(|t| t.helped)
        }),
        Photo("06-assisted"),
        Wait("snare timing", |s| {
            s.game.expedition.as_ref().is_some_and(|t| t.can_catch())
        }),
        Photo("06b-catch-prompt"),
        tap(West),
        Wait("catch attempt", |s| {
            s.game
                .expedition
                .as_ref()
                .is_some_and(|t| !t.catches.is_empty() || t.misses > 0)
        }),
        Wait("loot", |s| {
            s.game
                .expedition
                .as_ref()
                .is_some_and(|t| matches!(t.phase, Phase::Crossing { .. }))
        }),
        Delay(0.92),
        tap(Start),
        Wait("pause", |s| s.game.paused),
        Photo("07-held"),
        point("H"),
        tap(South),
        Wait("resumed with A", |s| !s.game.paused),
        Pad(Move::Hold),
        Wait("A held the report", |s| s.game.paused),
        Photo("07-a-report"),
        Pad(Move::Release),
        Delay(0.2),
        Wait("release leaves the report", |s| s.game.paused),
        tap(Start),
        tap(RightTrigger),
        Wait("next trail", |s| {
            s.game
                .expedition
                .as_ref()
                .is_some_and(|t| t.step == 1 && matches!(t.phase, Phase::Trail { .. }))
        }),
        tap(Select),
        Wait("notebook", |s| s.panel == Journal),
        tap(DPadDown),
        point("M"),
        tap(South),
        Wait("chart", |s| s.panel == Chart),
        Photo("08-chart"),
        tap(LeftTrigger2),
        Wait("LT overview", |s| s.panel == Journal),
        tap(RightTrigger2),
        Wait("RT route", |s| s.panel == Chart),
        point("B"),
        tap(South),
        Wait("creature", |s| s.panel == Bestiary),
        Photo("09-bestiary"),
        tap(East),
        tap(North),
        Wait("faster", |s| s.rate > 1),
        Wait("cleared", |s| {
            s.game.expedition.as_ref().is_some_and(|t| t.depth() >= 2)
        }),
        tap(Start),
        Wait("hold for retreat", |s| s.game.paused),
        point("R"),
        Photo("10-retreat"),
        tap(South),
        Wait("retreat review", |s| s.panel == Leave),
        point("E"),
        Photo("10a-confirm-retreat"),
        point("I"),
        tap(South),
        Wait("read trail stock from retreat", |s| {
            s.panel == Stores && s.game.paused
        }),
        Photo("10b-trail-stock"),
        tap(East),
        Wait("return to the same paused decision", |s| {
            s.panel == Leave && s.game.paused
        }),
        Photo("10c-back-to-retreat"),
        point("E"),
        tap(South),
        Wait("retired", |s| s.game.reading),
        Photo("11-bank"),
        point("1"),
        Delay(0.4),
        Photo("11a-window-pebble"),
        point("8"),
        Photo("11b-bottom-item"),
        tap(RightTrigger),
        Wait("catch page", |s| s.page == 1),
        point("1"),
        Photo("11b-catch"),
        tap(LeftTrigger),
        Wait("return to first eight", |s| s.page == 0),
        point("P"),
        Photo("11c-performance-hover"),
        tap(South),
        Wait("performance", |s| matches!(s.panel, Results(_, true))),
        Photo("11d-close"),
        point("1"),
        Delay(0.58),
        Photo("11d-profile-help"),
        point("T"),
        Delay(0.58),
        Photo("11d-metric-help"),
        point("L"),
        tap(South),
        Wait("log", |s| matches!(s.panel, Trace(_, true))),
        tap(East),
        Wait("back to my report", |s| matches!(s.panel, Results(_, true))),
        Photo("11e-log-return"),
        tap(East),
        Wait("back to my loot", |s| s.panel == World && s.game.reading),
        Photo("11f-back-to-performance"),
        point("M"),
        tap(South),
        Wait("receipt map", |s| matches!(s.panel, Survey(..))),
        Photo("11g-receipt-map"),
        tap(LeftTrigger2),
        tap(RightTrigger2),
        Wait("earlier floor", |s| s.page == 1),
        Photo("11h-clearings"),
        tap(East),
        point("E"),
        tap(South),
        Wait("go to the light", |s| !s.game.reading && s.panel == World),
        point("E"),
        tap(South),
        Wait("home plans", |s| s.panel == ConfirmBuild(Project::Home)),
        point("E"),
        Photo("11ha-building-cost"),
        tap(South),
        Wait("house payment", |s| {
            s.game.built(Project::Home) && s.arrivals >= 0.32
        }),
        Photo("11ha-paid"),
        Wait("house with no residents yet", |s| {
            s.game.built(Project::Home)
                && s.arrivals > 3.7
                && s.game.rescue_due
                && s.actor_at(Nella).is_none()
                && s.actor_at(Venn).is_none()
                && !s.controls.point_world
        }),
        Photo("11ha-empty-house"),
        // In walk mode A uses the nearby interaction. Sending right-stick
        // pointer motion here would only pan the camera.
        tap(South),
        Wait("search for the travellers", |s| s.panel == Tower),
        point("E"),
        tap(South),
        Wait("trapped", |s| {
            s.game
                .expedition
                .as_ref()
                .is_some_and(|t| t.phase == Phase::Fight)
        }),
        Photo("11i-trapped"),
        Wait("the way is clear", |s| {
            s.game.expedition.as_ref().is_some_and(|t| t.wins >= 1)
        }),
        tap(East),
        Wait("return to safety", |s| s.panel == Leave),
        point("E"),
        tap(South),
        Wait("safe", |s| {
            s.game.reading && s.curtain.is_none() && s.game.receipts[0].rescued
        }),
        Photo("11j-rescue"),
        point("E"),
        tap(South),
        Wait("residents", |s| {
            !s.game.reading && s.panel == World && s.actor_at(Venn).is_some()
        }),
        tap(DPadUp),
        point("Tab"),
        tap(South),
        Wait("consolidated shortcuts", |s| s.panel == Board),
        Photo("11j-menu"),
        point("L"),
        tap(South),
        Wait("survey", |s| s.panel == Plots && s.selected == 1),
        Photo("11k-here"),
        tap(LeftTrigger2),
        Wait("prism grove", |s| s.panel == Plots && s.selected == 0),
        Photo("11l-grove"),
        point("E"),
        tap(South),
        Wait("heading west", |s| {
            s.walker.plot == Some(0) && !s.walker.path.is_empty()
        }),
        Delay(2.18),
        Photo("11m-west"),
        Wait("at the glassworks site", |s| {
            s.walker.plot.is_none()
                && s.walker.eye.x < -29.
                && s.panel == Projects
                && s.sites()[s.selected] == Project::Glassworks
                && s.nearby()
                    .is_some_and(|(_, v)| v == Action::Go(ConfirmBuild(Project::Glassworks)))
        }),
        Photo("11n-site"),
        point("E"),
        tap(South),
        Wait("review only", |s| {
            s.panel == ConfirmBuild(Project::Glassworks)
        }),
        Photo("11o-plan"),
        tap(East),
        Wait("back to that plan", |s| {
            s.panel == Projects && s.sites()[s.selected] == Project::Glassworks
        }),
        tap(East),
        Wait("no payment", |s| {
            if s.panel != World {
                return false;
            }
            assert!(!s.game.built(Project::Glassworks));
            let r = &s.game.receipts[0];
            for key in ["brass", "wax"] {
                let before = r
                    .before
                    .as_ref()
                    .unwrap()
                    .get(key)
                    .copied()
                    .unwrap_or_default();
                let gain = r.kept.get(key).copied().unwrap_or_default();
                assert_eq!(s.game.amount(key), before + gain, "review spent {key}");
            }
            true
        }),
        tap(North),
        Wait("walk from the district menu", |s| s.panel == Board),
        point("V"),
        Photo("12-meet"),
        tap(South),
        Wait("Venn", |s| s.panel == Talk(Venn)),
        Photo("12a-reveal"),
        tap(South),
        Wait("A revealed greeting", |s| {
            s.line == Line::Welcome && s.panel_age >= 8.
        }),
        Photo("12b-full"),
        tap(South),
        Wait("A advances", |s| s.line == Line::AskName),
        Photo("12c-ask-name"),
        ReadTo(Line::Choices),
        point("S"),
        tap(South),
        Wait("Venn’s stats", |s| s.panel == Profile(Venn)),
        point("L"),
        Delay(0.47),
        Photo("12d-profile"),
        point("X"),
        tap(South),
        Wait("Venn and hero", |s| s.panel == Compare(Venn, Hero)),
        Photo("12e-columns"),
        tap(RightTrigger2),
        Wait("right compares Nella", |s| s.panel == Compare(Venn, Nella)),
        Photo("12f-both"),
        tap(East),
        Wait("same stats", |s| s.panel == Profile(Venn)),
        tap(East),
        Wait("same replies", |s| {
            s.panel == Talk(Venn) && s.line == Line::Choices
        }),
        point("1"),
        Photo("13-first-question"),
        tap(DPadDown),
        tap(DPadDown),
        tap(South),
        Wait("D-pad trust", |s| {
            matches!(s.panel, Answer(..)) && s.warmth > 0.
        }),
        Photo("14-trust"),
        point("E"),
        tap(South),
        Wait("second question", |s| s.panel == Talk(Venn)),
        ReadTo(Line::Choices),
        point("1"),
        tap(South),
        Wait("ready", |s| s.game.can_recruit(&s.data, Venn).is_ok()),
        tap(West),
        Wait("recruited", |s| s.panel == Crew && s.game.group.len() == 2),
        Photo("15-joined"),
        point("2"),
        Pad(Move::Hold),
        point("1"),
        Photo("16-moving"),
        Pad(Move::Release),
        Wait("swapped", |s| {
            s.game.position(Venn) == Some(0) && s.game.position(Hero) == Some(1)
        }),
        Photo("17-swapped"),
        point("2"),
        tap(South),
        point("E"),
        tap(South),
        Wait("equipment", |s| s.panel == Gear(Hero)),
        Photo("17b-gear-landing"),
        point("1"),
        Photo("17c-stock"),
        Pad(Move::Hold),
        point("C"),
        Photo("18-wearing"),
        Pad(Move::Release),
        Wait("coat", |s| {
            s.game.members[&Hero]
                .kit
                .get(&Slot::Coat)
                .is_some_and(|v| v == "wrap")
        }),
        Delay(1.15),
        Photo("19-coat"),
        tap(RightTrigger2),
        Wait("bag category", |s| s.filter.is_some()),
        Photo("19a-gear-tab"),
        tap(LeftTrigger2),
        Wait("back to gear", |s| s.filter.is_none()),
        tap(LeftTrigger),
        Wait("shoulder selects Venn", |s| s.panel == Gear(Venn)),
        Photo("19b-venn"),
        tap(RightTrigger),
        Wait("shoulder returns to hero", |s| s.panel == Gear(Hero)),
        tap(North),
        Wait("city", |s| s.panel == Board),
        Photo("19c-city"),
        point("6"),
        tap(South),
        Wait("single catch", |s| {
            s.panel == Case && s.game.captures.len() == 1 && !s.game.refined
        }),
        Photo("19d-single-catch"),
        tap(East),
        Wait("city to workshop", |s| s.panel == Board),
        point("5"),
        tap(South),
        Wait("tracing before the workshops", |s| {
            s.panel == Craft
                && s.work_recipes().len() == 6
                && s.work_recipes()[s.selected] == "tracing"
                && s.ready("tracing")
        }),
        Photo("19e-street"),
        tap(East),
        Wait("contact list next", |s| s.panel == Board),
        point("3"),
        tap(South),
        Wait("open contacts", |s| s.panel == Companions),
        Photo("19f-nella"),
        tap(RightTrigger2),
        Wait("change contact", |s| s.selected == 1),
        Photo("19g-venn"),
        tap(East),
        Wait("contacts return", |s| s.panel == Board),
        Photo("19h-list-return"),
        point("I"),
        tap(South),
        Wait("bag", |s| s.panel == Stores),
        Photo("20-bag"),
        point("P"),
        tap(South),
        Wait("water", |s| s.panel == Pond),
        point("E"),
        tap(South),
        Wait("wish", |s| s.cast_age.is_some_and(|age| age > 1.52)),
        Photo("21-pond"),
        Wait("landed", |s| {
            s.cast_age.is_some_and(|age| age > 2.6) && s.game.pond.throws == 1
        }),
        Photo("21a-pick-up"),
        point("E"),
        tap(South),
        Wait("banked", |s| s.game.pond.shore.is_none()),
        Reopen,
        Photo("22-pad-reopen"),
    ]
}

/// Start on an isolated, earned party inventory. Navigate and change body
/// slots with raw pad events. The extra trip lets us check the saved items
/// alongside old receipts, then exercise the mixed basket after reopening.
pub(super) fn equipment() -> Vec<Beat> {
    use Beat::*;
    use GamepadButton::*;
    use Panel::*;
    use Person::*;
    let tap = |key| Pad(Move::Tap(key));
    let point = |key| Pad(Move::Point(key));
    let tile = |key| Pad(Move::Stock(key));
    vec![
        Photo("00-continue"),
        point("E"),
        tap(South),
        Wait("load stocked party", |s| {
            s.panel == World && s.game.group.len() == 3
        }),
        tap(North),
        Wait("city", |s| s.panel == Board),
        point("2"),
        tap(South),
        Wait("formation starts on hero", |s| {
            s.panel == Crew && s.roster()[s.selected] == Hero
        }),
        Photo("01-party"),
        point("E"),
        tap(South),
        Wait("equipment", |s| s.panel == Gear(Hero)),
        Delay(0.6),
        Photo("02-hero"),
        tile("bellcap"),
        Pad(Move::Hold),
        point("H"),
        Photo("03-new-hat"),
        Pad(Move::Release),
        Wait("swap helmet", |s| {
            s.game.members[&Hero].kit[&Slot::Head] == "bellcap" && s.game.amount("hood") > 0
        }),
        tile("greaves"),
        tap(South),
        point("E"),
        Photo("04-boots"),
        tap(South),
        Wait("confirm boots", |s| {
            s.game.members[&Hero].kit[&Slot::Boots] == "greaves" && s.game.amount("stride") > 0
        }),
        tile("brook"),
        tap(South),
        Wait("brook selected", |s| {
            s.socket.is_none() && s.gear_rows(Hero)[s.selected].0 == "brook"
        }),
        Photo("04a-selected"),
        point("G"),
        tap(South),
        Wait("selected right ring", |s| s.ring_hand == Some(Slot::Band)),
        Photo("05-right"),
        point("E"),
        tap(South),
        Wait("left unchanged", |s| {
            let kit = &s.game.members[&Hero].kit;
            kit[&Slot::Ring] == "basalt" && kit[&Slot::Band] == "brook"
        }),
        tile("brook"),
        Pad(Move::Hold),
        point("L"),
        Photo("06-left"),
        Pad(Move::Release),
        Wait("two separate rings", |s| {
            let kit = &s.game.members[&Hero].kit;
            kit[&Slot::Ring] == "brook" && kit[&Slot::Band] == "brook"
        }),
        Delay(0.65),
        Photo("07-worn"),
        point("R"),
        tap(South),
        point("E"),
        tap(South),
        Wait("only right ring off", |s| {
            let kit = &s.game.members[&Hero].kit;
            kit[&Slot::Ring] == "brook"
                && !kit.contains_key(&Slot::Band)
                && s.game.amount("brook") > 0
        }),
        Photo("08-one"),
        tap(RightTrigger),
        Wait("next wearer is Copper", |s| s.panel == Gear(Copper)),
        Photo("09-other"),
        tap(RightTrigger),
        Wait("wrap to Venn", |s| {
            s.panel == Gear(Venn) && s.game.members[&Venn].kit[&Slot::Boots] == "greaves"
        }),
        Photo("09a-venn"),
        tap(RightTrigger),
        Wait("Nella wears her own circlet", |s| {
            s.panel == Gear(Nella) && s.game.members[&Nella].kit[&Slot::Head] == "bellcap"
        }),
        Photo("09b-nella"),
        tap(LeftTrigger),
        Wait("previous Venn", |s| s.panel == Gear(Venn)),
        tap(LeftTrigger),
        Wait("previous Copper", |s| s.panel == Gear(Copper)),
        tap(LeftTrigger),
        Wait("hero still equipped", |s| {
            s.panel == Gear(Hero) && s.game.members[&Hero].kit[&Slot::Boots] == "greaves"
        }),
        tap(RightTrigger2),
        Wait("category", |s| s.filter.is_some()),
        Photo("10-category"),
        tap(LeftTrigger2),
        Wait("equipment again", |s| s.filter.is_none()),
        tap(East),
        Wait("back to roster", |s| s.panel == Crew),
        tap(East),
        Wait("back to city", |s| s.panel == Board),
        tap(East),
        Wait("back to ward", |s| s.panel == World),
        tap(West),
        Wait("expedition", |s| s.panel == Tower),
        Photo("11-expedition"),
        point("E"),
        tap(South),
        Wait("junction", |s| {
            s.game
                .expedition
                .as_ref()
                .is_some_and(|t| t.fork_left().is_some())
        }),
        tap(DPadRight),
        Wait("right recorded", |s| {
            s.game
                .expedition
                .as_ref()
                .is_some_and(|t| t.trail[0].chosen && t.trail[0].turn == first_light::Turn::Right)
        }),
        Photo("12-right-turn"),
        Wait("harvest cue", |s| {
            s.game
                .expedition
                .as_ref()
                .is_some_and(|t| t.harvest_window())
        }),
        tap(LeftTrigger2),
        Wait("LT armed one roll", |s| {
            s.game
                .expedition
                .as_ref()
                .is_some_and(|t| t.trail[0].timed_pick)
        }),
        Photo("13-harvest"),
        Wait("mint gathered before combat", |s| {
            s.game.expedition.as_ref().is_some_and(|t| {
                t.trail[0].collected && t.wins == 0 && t.pack.get("herb").copied().unwrap_or(0) >= 2
            })
        }),
        Photo("14-timed"),
        Wait("fight", |s| {
            s.game
                .expedition
                .as_ref()
                .is_some_and(|t| t.phase == Phase::Fight)
        }),
        Photo("15-after"),
        Wait("victory", |s| {
            s.game.expedition.as_ref().is_some_and(|t| t.wins >= 1)
        }),
        tap(East),
        Wait("confirm exit", |s| s.panel == Leave),
        point("E"),
        tap(South),
        Wait("retreated", |s| {
            s.game.reading
                && s.curtain.is_none()
                && s.game.receipts[0].reason == first_light::Reason::Retreat
        }),
        Photo("16-report"),
        Delay(2.08),
        Photo("16a-settled"),
        point("E"),
        tap(South),
        Wait("home", |s| s.panel == World && !s.game.reading),
        Reopen,
        Wait("gear preserved", |s| {
            let kit = &s.game.members[&Hero].kit;
            kit[&Slot::Head] == "bellcap"
                && kit[&Slot::Boots] == "greaves"
                && kit[&Slot::Ring] == "brook"
                && !kit.contains_key(&Slot::Band)
        }),
        Photo("17-preserved"),
        tap(DPadUp),
        point("I"),
        tap(South),
        Wait("shared bag", |s| s.panel == Stores),
        Photo("18-purse"),
        tap(LeftTrigger2),
        tap(LeftTrigger2),
        Wait("materials, mint first", |s| {
            s.filter == Some(first_light::content::LootKind::Material) && s.selected == 0
        }),
        Photo("18a-mint"),
        point("E"),
        tap(South),
        Wait("view recipe before spending", |s| {
            s.panel == Craft
                && s.work_recipes()[s.page * 6 + s.selected] == "polish"
                && s.ready("polish")
        }),
        Photo("18b-polish"),
        point("E"),
        tap(South),
        Wait("press mint", |s| {
            s.payments
                .last()
                .is_some_and(|p| p.debits.iter().any(|d| d.key == "herb" && d.amount == 4))
        }),
        Photo("18c-pressed"),
        tap(East),
        Wait("bag restored", |s| {
            s.panel == Stores && s.filter == Some(first_light::content::LootKind::Material)
        }),
        point("P"),
        tap(South),
        Wait("pond", |s| s.panel == Pond),
        point("F"),
        tap(South),
        Wait("all stacks selected", |s| {
            s.wish_items() == s.game.junk(&s.data) && s.wish_items().len() >= 2
        }),
        point("S"),
        tap(South),
        Photo("19-skip"),
        point("E"),
        tap(South),
        Wait("toss", |s| s.cast_age.is_some_and(|age| age > 0.35)),
        Photo("20-spray"),
        Wait("batch returned", |s| {
            s.cast_age.is_some_and(|age| age > 2.57)
                && s.game.pond.last.as_ref().is_some_and(|v| v.count >= 2)
        }),
        point("E"),
        tap(South),
        Wait("all collected", |s| s.game.pond.shore.is_none()),
        Photo("21-banked"),
        Reopen,
        Photo("22-reopened"),
    ]
}
