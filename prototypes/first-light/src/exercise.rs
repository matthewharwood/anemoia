//! An optional native acceptance run. Only messages for this Bevy window are
//! synthesized. The ordinary event bridge, UI, clocks, walker, save and renderer run.
mod controller;
pub(super) mod roads;
use super::desktop::{Line, Panel, Play};
use bevy::input::gamepad::RawGamepadEvent;
use bevy::{
    input::{
        ButtonState,
        keyboard::{Key, KeyboardInput},
    },
    prelude::*,
    render::view::screenshot::{Screenshot, save_to_disk},
};
use first_light::{Game, Person, Project};
use std::{path::PathBuf, time::Instant};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Path {
    Nella,
    Venn,
    Controller,
    Reports,
    Equipment,
    Roads(u32),
    Continue,
}

#[derive(Debug, Clone, Copy)]
enum Beat {
    Wait(&'static str, fn(&Play) -> bool),
    Delay(f32),
    Photo(&'static str),
    Press(KeyCode),
    ReadTo(Line),
    Pad(controller::Move),
    Click(f32, f32),
    Glint,
    Hold(f32, f32),
    HoldTarget(&'static str),
    ReleaseTarget(&'static str),
    Release(f32, f32),
    Recipe(&'static str),
    Reopen,
    RoadWatch,
}

/// Exercise the actual event bridge, including a pointer click in client
/// coordinates. No game command or save edits during the input sequence.
/// Only the equipment check starts with a newly earned test fixture.
fn route(path: Path) -> Vec<Beat> {
    use Beat::*;
    use KeyCode::*;
    use Panel::*;
    use Person::*;
    use first_light::{Phase, Route, Slot};
    if matches!(path, Path::Roads(_)) {
        return roads::route();
    }
    if path == Path::Reports {
        return controller::report();
    }
    if path == Path::Equipment {
        return controller::equipment();
    }
    if path == Path::Controller {
        return controller::route();
    }
    if path == Path::Continue {
        return vec![
            Photo("01-restored"),
            Press(Tab),
            Wait("city", |s| s.panel == Board),
            Photo("02-city"),
            Press(Digit2),
            Wait("party", |s| s.panel == Crew),
            Photo("03-party"),
            Press(Digit2),
            Press(KeyE),
            Wait("personal equipment", |s| matches!(s.panel, Gear(_))),
            Photo("04-equipment"),
            Press(KeyQ),
            Press(KeyT),
            Wait("expeditions", |s| s.panel == Tower),
            Photo("05-depart"),
            Press(KeyV),
            Press(KeyE),
            Wait("old party on the trail", |s| {
                s.game
                    .expedition
                    .as_ref()
                    .is_some_and(|t| matches!(t.phase, Phase::Trail { .. }))
            }),
            Photo("06-first-turn"),
            Wait("first fight", |s| {
                s.game
                    .expedition
                    .as_ref()
                    .is_some_and(|t| t.phase == Phase::Fight)
            }),
            Photo("07-return-to-battle"),
            Wait("loot", |s| {
                s.game
                    .expedition
                    .as_ref()
                    .is_some_and(|t| matches!(t.phase, Phase::Crossing { .. }))
            }),
            Press(Space),
            Wait("report held", |s| s.game.paused),
            Photo("08-review"),
            Press(KeyR),
            Wait("retreat decision", |s| s.panel == Leave),
            Photo("08a-confirm-retreat"),
            Press(KeyE),
            Wait("manual retreat", |s| s.game.reading),
            Photo("09-kept"),
            Press(KeyP),
            Wait("new stats", |s| matches!(s.panel, Results(_, true))),
            Photo("10-report"),
            Press(Escape),
            Press(KeyE),
            Wait("home", |s| !s.game.reading),
            Reopen,
            Photo("11-reopened"),
            Press(KeyJ),
            Press(KeyH),
            Wait("record book", |s| s.panel == Chronicles),
            Press(Digit2),
            Photo("12-earlier-trip"),
            Press(KeyE),
            Wait("prior trace", |s| matches!(s.panel, Trace(_, false))),
            Photo("13-earlier-log"),
            Press(Escape),
            Press(Escape),
            Wait("back at the house", |s| s.panel == World),
            Press(KeyP),
            Wait("water on old visit", |s| {
                s.panel == Pond && s.game.amount("pebble") >= 2
            }),
            Photo("14-old-pond"),
            Press(KeyF),
            Photo("14a-all-selected"),
            Press(KeyH),
            Press(KeyE),
            Photo("15-handful"),
            Wait("splash", |s| s.cast_age.is_some_and(|t| t > 0.87)),
            Photo("16-splashes"),
            Wait("fountain", |s| s.cast_age.is_some_and(|t| t > 1.53)),
            Photo("17-coins"),
            Wait("bank", |s| {
                s.cast_age.is_some_and(|t| t > 2.56)
                    && s.game.pond.last.as_ref().is_some_and(|r| r.count >= 2)
            }),
            Photo("17a-bank"),
            Press(KeyE),
            Wait("coin secured", |s| s.game.pond.shore.is_none()),
            Photo("18-deposit"),
            Reopen,
            Photo("19-back"),
        ];
    }
    let mut steps = vec![
        Photo("01-intro"),
        Wait("window disappears", |s| s.intro >= 7.63),
        Photo("01a-threads"),
        Wait("narration", |s| s.intro >= 8.18),
        Photo("01b-narration"),
        Wait("title dissolves", |p| p.intro > 9.3),
        Photo("02-meadow"),
        if path == Path::Venn {
            Glint
        } else {
            Press(KeyE)
        },
        Wait("auto-walk", |s| {
            !s.walker.path.is_empty() && s.walker.eye.z < 1.9
        }),
        Photo("03-pond"),
        Wait("lanterns", |s| s.game.expedition.is_some()),
        Photo("04-trail"),
        Press(Space),
        Wait("travel held", |s| s.game.paused),
        Photo("05-hold"),
        Press(Space),
        Wait("first encounter", |s| {
            s.game
                .expedition
                .as_ref()
                .is_some_and(|t| t.phase == Phase::Fight)
        }),
        Delay(0.52),
        Photo("06-first-foe"),
        Press(KeyE),
        Wait("first loot", |s| {
            s.game
                .expedition
                .as_ref()
                .is_some_and(|t| matches!(t.phase, Phase::Crossing { .. }))
        }),
        Delay(1.01),
        Photo("07-encounter-loot"),
        HoldTarget("H"),
        Wait("hold report with pointer", |s| s.game.paused),
        Delay(0.56),
        Photo("07-pointer-held"),
        ReleaseTarget("H"),
        Delay(0.18),
        Wait("release keeps it held", |s| s.game.paused),
        Press(Space),
        Wait("running again", |s| !s.game.paused),
        Photo("07a-resumed"),
        Press(Space),
        Wait("report held", |s| s.game.paused),
        Photo("08-held-loot"),
        Press(Space),
        Press(KeyE),
        Wait("second trail", |s| {
            s.game
                .expedition
                .as_ref()
                .is_some_and(|t| t.step == 1 && matches!(t.phase, Phase::Trail { .. }))
        }),
        Delay(1.20),
        Photo("09-second-turn"),
        Wait("second fight", |s| {
            s.game
                .expedition
                .as_ref()
                .is_some_and(|t| t.step == 1 && t.phase == Phase::Fight)
        }),
        Photo("10-second-foe"),
        Press(KeyE),
        Wait("second loot", |s| {
            s.game
                .expedition
                .as_ref()
                .is_some_and(|t| t.step == 1 && matches!(t.phase, Phase::Crossing { .. }))
        }),
        Delay(1.01),
        Photo("11-second-loot"),
        Wait("auto continuation", |s| {
            s.game.expedition.as_ref().is_some_and(|t| t.step == 2)
        }),
        Delay(1.24),
        Photo("12-last-turn"),
        Press(KeyV),
        Wait("third encounter", |s| {
            s.game
                .expedition
                .as_ref()
                .is_some_and(|t| t.step == 2 && t.phase == Phase::Fight)
        }),
        Photo("13-last-foe"),
        Press(KeyE),
        Wait("third loot", |s| {
            s.game.expedition.as_ref().is_some_and(|t| t.wins == 3)
        }),
        Delay(0.53),
        Photo("14-last-loot"),
        Wait("floor two", |s| {
            s.game.expedition.as_ref().is_some_and(|t| t.depth() == 2)
        }),
        Press(KeyJ),
        Wait("guide", |s| s.panel == Journal),
        Photo("14a-guide"),
        Press(KeyM),
        Wait("this floor", |s| s.panel == Chart),
        Photo("14b-map"),
        Press(KeyB),
        Wait("creature clues", |s| s.panel == Bestiary),
        Photo("14c-mastery"),
        Press(Escape),
        Wait("back in the wood", |s| {
            s.panel == World && s.game.expedition.as_ref().is_some_and(|t| t.depth() == 2)
        }),
        Photo("14d-higher"),
        Wait("first return", |s| {
            s.game.reading && s.game.receipts[0].wins >= 3 && s.game.receipts[0].depth >= 2
        }),
        Photo("15-meadow-return"),
        Press(KeyP),
        Wait("breakdown", |s| matches!(s.panel, Results(_, true))),
        Photo("16-totals"),
        Press(KeyL),
        Wait("log", |s| matches!(s.panel, Trace(_, true))),
        Photo("17-timeline"),
        Press(Escape),
        Wait("return to totals", |s| matches!(s.panel, Results(_, true))),
        Press(Escape),
        Wait("back to haul", |s| s.panel == World && s.game.reading),
        Press(KeyE),
        Wait("pond after return", |s| !s.game.reading && s.panel == World),
        Photo("18-foundation"),
        Press(KeyE),
        Wait("house plan", |s| s.panel == ConfirmBuild(Project::Home)),
        Photo("19-build"),
        HoldTarget("E"),
        ReleaseTarget("E"),
        Wait("built", |s| s.game.built(Project::Home) && s.arrivals > 3.7),
        Photo("20-house"),
        Press(KeyE),
        Wait("answer the calls", |s| s.panel == Tower),
        Photo("20a-search"),
        Press(KeyE),
        Wait("trapped", |s| {
            s.game
                .expedition
                .as_ref()
                .is_some_and(|t| t.phase == Phase::Fight)
        }),
        Photo("20b-travellers"),
        Wait("rescue", |s| {
            s.game.expedition.as_ref().is_some_and(|t| t.wins >= 1)
        }),
        Delay(0.55),
        Photo("20c-relief"),
        Press(KeyR),
        Wait("return with them", |s| s.panel == Leave),
        Press(KeyE),
        Wait("travellers safe", |s| {
            s.game.reading && s.curtain.is_none() && s.game.receipts[0].rescued
        }),
        Photo("20d-safe"),
        Press(KeyE),
        Wait("new residents", |s| {
            !s.game.reading
                && s.panel == World
                && s.actor_at(Nella).is_some()
                && s.actor_at(Venn).is_some()
        }),
        Photo("20e-arrival"),
        Press(Tab),
        Wait("first menu", |s| s.panel == Board),
        Photo("21-early-city"),
        Press(Digit3),
        Wait("residents", |s| s.panel == Companions),
        Photo("22-travellers"),
        Press(KeyQ),
        Wait("outside", |s| s.panel == World),
        Press(KeyE),
        Wait("approach", |s| s.walker.eye.z < -2.4),
        Photo("23-threshold"),
        Wait("inside", |s| s.panel == Talk(Nella) && s.inside()),
        Delay(1.75),
        Photo("24-nella"),
        Press(Escape),
        Wait("inside and free", |s| s.panel == World && s.inside()),
        Photo("25-by-the-fire"),
        Press(KeyE),
        Wait("talk by E", |s| s.panel == Talk(Nella)),
        Press(KeyH),
        Wait("compare Venn", |s| s.panel == Talk(Venn) && !s.inside()),
        Delay(2.10),
        Photo("26-venn"),
    ];
    let (first, second) = if path == Path::Nella {
        steps.extend([
            Press(KeyH),
            Wait("return inside", |s| s.panel == Talk(Nella) && s.inside()),
        ]);
        (Nella, Venn)
    } else {
        (Venn, Nella)
    };
    let trust = |p| if p == Nella { Digit2 } else { Digit3 };
    steps.extend([
        ReadTo(Line::AskName),
        Delay(1.),
        Photo("26a-name"),
        ReadTo(Line::Introduced),
        Delay(2.),
        Photo("26b-introduction"),
        ReadTo(Line::Ask),
        Delay(1.),
        Photo("26c-question"),
        ReadTo(Line::Choices),
        Delay(2.),
        Photo("26d-replies"),
        Press(KeyS),
        Wait("open this speaker’s stats", |s| {
            matches!(s.panel, Profile(Nella | Venn))
        }),
        Press(KeyW),
        Wait("weapon explanation", |s| s.topic == 0),
        Photo("26e-weapon"),
        Press(KeyK),
        Wait("attack explanation", |s| s.topic == 1),
        Photo("26f-attack"),
        Press(KeyL),
        Wait("special explanation", |s| s.topic == 2),
        Photo("26g-special"),
        Press(KeyX),
        Wait("compare both builds", |s| {
            matches!(s.panel, Compare(Nella | Venn, Hero))
        }),
        Photo("26h-compare"),
        Press(Escape),
        Wait("same special", |s| {
            matches!(s.panel, Profile(_)) && s.topic == 2
        }),
        Press(Escape),
        Wait("same conversation", |s| {
            matches!(s.panel, Talk(_)) && s.line == Line::Choices
        }),
        Press(Digit1),
        Wait("neutral", |s| matches!(s.panel, Answer(..))),
        Photo("27-neutral"),
        Press(KeyE),
        ReadTo(Line::Choices),
        Press(Digit1),
        Wait("first trust", |s| {
            s.warmth > 0. && matches!(s.panel, Answer(..))
        }),
        Delay(0.45),
        Photo("28-trust"),
        Press(KeyE),
        ReadTo(Line::Choices),
        Delay(1.8),
        Photo("29-reason"),
        Press(trust(first)),
        Wait("recruitable", |s| {
            s.game.can_recruit(&s.data, s.game.focus.unwrap()).is_ok()
        }),
        Photo("30-invitation"),
        Press(KeyD),
        ReadTo(Line::Outing(0)),
        Delay(1.),
        Photo("30a-date"),
        ReadTo(Line::Outing(1)),
        Delay(1.),
        Photo("30b-date"),
        Press(KeyP),
        ReadTo(Line::Outing(2)),
        Delay(2.3),
        Photo("30c-date"),
        Press(KeyP),
        ReadTo(Line::Choices),
        Press(KeyR),
        Wait("pair", |s| s.panel == Crew && s.game.group.len() == 2),
        Photo("31-pair"),
        Press(KeyQ),
        Press(Tab),
        Press(Digit3),
        Press(if second == Venn { Digit2 } else { Digit1 }),
        Press(KeyE),
        Wait("second traveller", |s| {
            s.game.other_traveller().is_some_and(|p| s.panel == Talk(p))
        }),
        Delay(2.),
        Photo("32-left-out"),
        ReadTo(Line::Hear),
        Delay(1.4),
        Photo("32a-listen"),
        ReadTo(Line::Promise),
        Delay(2.),
        Photo("32-promise"),
        ReadTo(Line::Choices),
        Press(trust(second)),
        Press(KeyE),
        ReadTo(Line::Choices),
        Press(Digit1),
        Wait("waiting on proof", |s| {
            s.game.other_traveller().is_some_and(|p| {
                s.game.people[&p].trust >= 2 && s.game.can_recruit(&s.data, p).is_err()
            })
        }),
        Photo("33-deferred"),
        Press(KeyT),
        Wait("select wood", |s| s.panel == Tower),
        Photo("34-expedition"),
        Press(KeyE),
        Wait("two in battle", |s| {
            s.game
                .expedition
                .as_ref()
                .is_some_and(|t| t.party.len() == 2 && t.phase == Phase::Fight)
        }),
        Photo("35-companion"),
        // A pair can survive several floors on Auto. Check the first floor
        // separately so the proof wait still has its own stall limit.
        Wait("paired floor or return", |s| {
            s.game.reading
                || s.game
                    .expedition
                    .as_ref()
                    .is_some_and(|t| t.wins as usize >= t.stages(&s.data))
        }),
        Wait("proof", |s| s.game.reading && s.game.proof_of_path),
        Photo("36-promise-kept"),
        Press(KeyE),
        Press(Tab),
        Photo("37-open-city"),
        Press(KeyE),
        Wait("ready to recruit", |s| {
            s.game
                .other_traveller()
                .is_some_and(|p| s.panel == Talk(p) && s.game.can_recruit(&s.data, p).is_ok())
        }),
        Photo("38-ready"),
        Press(KeyR),
        Wait("formation", |s| s.panel == Crew && s.game.group.len() == 3),
        Delay(0.4),
        Photo("39-three"),
        HoldTarget("3"),
        ReleaseTarget("1"),
        Wait("moved to front", |s| {
            s.game.group.first() == s.game.other_traveller().as_ref()
        }),
        Photo("40-front"),
        Press(Digit3),
        Press(KeyE),
        Wait("hero gear", |s| s.panel == Gear(Hero)),
        Photo("41-hero"),
        HoldTarget("1"),
        ReleaseTarget("C"),
        Wait("hero armor", |s| {
            s.game.members[&Hero]
                .kit
                .get(&Slot::Coat)
                .is_some_and(|v| v == "wrap")
        }),
        Photo("41a-equipped-wrap"),
        Press(Escape),
        Wait("hero in party", |s| s.panel == Crew),
        Press(Escape),
        Wait("street after recruiting", |s| s.panel == World),
        Press(Tab),
        Wait("ward menu", |s| s.panel == Board),
        Press(Digit5),
        Wait("recipes at buildings", |s| s.panel == Craft),
        Photo("41b-recipes"),
        Recipe("blade"),
        Wait("blade plans", |s| {
            s.panel == Craft && s.work_recipes()[s.page * 6 + s.selected] == "blade"
        }),
        Photo("42-locked"),
        Press(KeyE),
        Wait("required workshop", |s| {
            s.panel == Projects && s.sites().get(s.selected) == Some(&Project::Stall)
        }),
        Photo("42a-workshop"),
        Press(Escape),
        Wait("same recipe", |s| {
            s.panel == Craft && s.work_recipes().get(s.selected) == Some(&"blade")
        }),
        Press(KeyQ),
        // Back must revisit the board that opened the workbench.
        Wait("construction city", |s| s.panel == Board),
        Press(Digit4),
        Wait("projects", |s| s.panel == Projects),
        Photo("43-projects"),
        Press(KeyE),
        Wait("review cost", |s| {
            s.panel == ConfirmBuild(Project::Glassworks)
        }),
        Press(KeyE),
        Wait("workshop", |s| s.game.built(Project::Glassworks)),
        Photo("44-glassworks"),
        Press(Escape),
        Press(Digit2),
        Press(if first == Nella { Digit2 } else { Digit1 }),
        Press(KeyE),
        Wait("cleric gear", |s| s.panel == Gear(Nella)),
        Photo("45-compare"),
        Press(KeyE),
        Wait("equipped", |s| {
            s.game.members[&Nella]
                .kit
                .get(&Slot::Tool)
                .is_some_and(|v| v == "lens")
        }),
        Photo("46-equipped"),
        Press(KeyQ),
        Wait("cleric selected", |s| {
            s.panel == Crew && s.roster()[s.selected] == Nella
        }),
        Press(KeyS),
        Wait("study", |s| s.panel == Classes),
        Photo("47-classes"),
        Press(Escape),
        Wait("party after study", |s| s.panel == Crew),
        Press(Escape),
        Wait("board after study", |s| s.panel == Board),
        Press(Digit5),
        Wait("recipes", |s| s.panel == Craft),
        Photo("48-bench"),
        Press(Escape),
        Press(Digit1),
        Press(Digit2),
        Wait("choose high dial", |s| s.panel == Tower && s.selected == 1),
        Photo("49-orrery"),
        Press(KeyE),
        Wait("party battle", |s| {
            s.game
                .expedition
                .as_ref()
                .is_some_and(|t| t.route == Route::Orrery && t.phase == Phase::Fight)
        }),
        Photo("50-weapons"),
        Wait("choose loot", |s| {
            s.game
                .expedition
                .as_ref()
                .is_some_and(|t| matches!(t.phase, Phase::Offer { .. }))
        }),
        Photo("51-choices"),
        Press(Space),
        Wait("reading choices", |s| {
            s.game.paused
                && s.game
                    .expedition
                    .as_ref()
                    .is_some_and(|t| matches!(t.phase, Phase::Offer { .. }))
        }),
        Photo("51a-paused"),
        Delay(0.91),
        Photo("51b-held"),
        Press(Space),
        Wait("offer resumed", |s| !s.game.paused),
        Delay(0.63),
        Photo("51c-advanced"),
        Press(Digit2),
        Wait("took pike", |s| {
            s.game
                .expedition
                .as_ref()
                .is_some_and(|t| t.choice.as_deref() == Some("pike"))
        }),
        Press(KeyR),
        Wait("retreat with find", |s| s.panel == Leave),
        Press(KeyE),
        Wait("returned with find", |s| {
            s.game.reading && s.game.amount("pike") > 0
        }),
        Photo("52-field-report"),
        Press(KeyP),
        Photo("53-party-report"),
        Press(KeyE),
        Press(KeyE),
        Reopen,
        Photo("54-home-again"),
        Press(KeyP),
        Wait("reached water", |s| {
            s.panel == Pond && s.game.amount("pebble") >= 4
        }),
        Photo("55-pond"),
        Press(KeyM),
        Wait("water sounds off", |s| !s.water_sound && s.panel == Pond),
        Press(KeyM),
        Wait("water sounds on", |s| s.water_sound && s.panel == Pond),
        Click(341., 349.),
        Photo("56-throw"),
        Photo("57-skip"),
        Wait("splash", |s| s.cast_age.is_some_and(|a| a > 0.92)),
        Photo("58-splash"),
        Photo("59-fountain"),
        Photo("60-coins"),
        Wait("on the bank", |s| {
            s.cast_age.is_some_and(|a| a > 2.6)
                && s.game.pond.throws == 1
                && s.game
                    .pond
                    .last
                    .as_ref()
                    .is_some_and(|r| first_light::PondReturn::on_light(r.landing))
        }),
        Photo("60a-pick-up"),
        Press(KeyE),
        Wait("first return collected", |s| s.game.pond.shore.is_none()),
        Photo("61-return"),
        Press(KeyE),
        Press(KeyL),
        Wait("one junk item, low throw", |s| {
            s.arc == first_light::ThrowArc::Low && s.wish_items().values().sum::<u32>() == 1
        }),
        Photo("62-low-arc"),
        Hold(322., 441.),
        Release(237., 362.),
        Wait("drag spent junk only", |s| {
            s.cast_age.is_some_and(|a| a > 2.6)
                && s.game.pond.throws == 2
                && s.game.pond.last.as_ref().is_some_and(|r| {
                    r.item == "pebble"
                        && r.arc == first_light::ThrowArc::Low
                        && !first_light::PondReturn::on_light(r.landing)
                })
                && s.game.members[&Hero].kit[&Slot::Coat] == "wrap"
        }),
        Press(KeyE),
        Photo("63-spare-saved"),
        Press(KeyE),
        Press(KeyE),
        Wait("timed offer", |s| {
            s.cast_age.is_some_and(|a| a > 2.6) && s.game.pond.throws == 3
        }),
        Press(KeyE),
        Press(KeyE),
        Press(KeyE),
        Wait("fourth", |s| {
            s.cast_age.is_some_and(|a| a > 2.6) && s.game.pond.throws == 4
        }),
        Press(KeyE),
        Press(KeyE),
        Photo("64-fifth-ready"),
        Press(KeyE),
        Wait("golden fountain", |s| s.cast_age.is_some_and(|a| a > 1.5)),
        Photo("65-sparks"),
        Wait("fifth wish", |s| {
            s.cast_age.is_some_and(|a| a > 2.6) && s.game.pond.throws == 5
        }),
        Press(KeyE),
        Wait("fifth picked up", |s| s.game.pond.shore.is_none()),
        Photo("66-wish"),
        Press(KeyH),
        Wait("approach from water", |s| {
            s.game.other_traveller().is_some_and(|p| s.panel == Talk(p))
        }),
        Press(KeyE),
        Photo("67-gifts"),
        Press(KeyB),
        Wait("coin response", |s| {
            s.game.focus.is_some_and(|p| s.game.people[&p].tipped)
        }),
        Photo("68-tip"),
        Press(KeyG),
        Wait("keepsake", |s| {
            s.game.focus.is_some_and(|p| s.game.people[&p].gift)
        }),
        Photo("68a-keepsake"),
        Press(KeyQ),
        Press(Tab),
        Press(KeyI),
        Wait("inventory", |s| s.panel == Stores),
        Photo("69-stores"),
        Press(KeyP),
        Wait("pond from stores", |s| s.panel == Pond),
        Photo("70-more"),
        Press(KeyE),
        Wait("receipt committed during skip", |s| s.game.pond.throws == 6),
        Reopen,
        Photo("71-reload"),
        Press(Tab),
        Press(Digit5),
        Wait("workshop reopened", |s| s.panel == Craft),
        Recipe("lens"),
        Wait("make a spare glass", |s| {
            s.panel == Craft
                && s.work_recipes().get(s.selected) == Some(&"lens")
                && s.game.amount("lens") == 0
        }),
        Photo("72-make"),
        Press(KeyE),
        Wait("glass put in storage", |s| {
            s.game.amount("lens") == 1 && s.game.members[&Nella].kit[&Slot::Tool] == "lens"
        }),
        Photo("73-made"),
        Reopen,
        Photo("74-home"),
    ]);
    steps
}

#[derive(Resource)]
pub struct Check {
    pub targets: Vec<(bevy_egui::egui::Rect, String, crate::desktop::Action)>,
    hand_samples: usize,
    outcome: Option<(u64, usize)>,
    dir: PathBuf,
    stage: usize,
    pad: Option<controller::Stick>,
    beats: Vec<Beat>,
    start: Game,
    expected_date: Option<Person>,
    frames: u32,
    entered: f32,
    started: Instant,
    roads: Option<roads::Watch>,
    visited: usize,
    walked: usize,
}
impl Check {
    pub fn new(dir: PathBuf, path: Path, g: &Game) -> Self {
        Self {
            dir,
            stage: 0,
            pad: (matches!(
                path,
                Path::Controller | Path::Reports | Path::Equipment | Path::Roads(_)
            ))
            .then(controller::Stick::default),
            beats: {
                let mut actions = Vec::new();
                if !matches!(
                    path,
                    Path::Controller | Path::Reports | Path::Equipment | Path::Roads(_)
                ) {
                    actions.push(Beat::Photo("00-title"));
                    actions.push(Beat::Press(if path == Path::Continue {
                        KeyCode::KeyE
                    } else {
                        KeyCode::KeyN
                    }));
                    actions.push(Beat::Wait("entered journey", |s| {
                        s.panel == Panel::World && s.file.is_some()
                    }));
                    if path == Path::Continue && g.reading {
                        actions.extend([
                            Beat::Photo("00-old-report"),
                            Beat::Delay(1.95),
                            Beat::Photo("00-old-settled"),
                            Beat::Press(KeyCode::KeyE),
                            Beat::Wait("previous report dismissed", |s| !s.game.reading),
                        ]);
                    } else if path != Path::Continue {
                        actions.extend([
                            Beat::Photo("00-water"),
                            Beat::Wait("pond orbit", |s| s.intro >= 2.3),
                            Beat::Photo("00-arc"),
                            Beat::Wait("water lands", |s| s.intro >= 4.55),
                            Beat::Photo("00-landed"),
                            Beat::Wait("frame traces", |s| s.intro >= 4.96),
                            Beat::Photo("00-tracing"),
                            Beat::Wait("ornament", |s| s.intro >= 5.99),
                        ]);
                    }
                }
                actions.extend(route(path));
                actions
            },
            targets: vec![],
            start: g.clone(),
            expected_date: match path {
                Path::Nella => Some(Person::Nella),
                Path::Venn => Some(Person::Venn),
                _ => None,
            },
            frames: 0,
            entered: 0.,
            started: Instant::now(),
            roads: roads::Watch::new(path),
            hand_samples: 0,
            outcome: None,
            visited: 0,
            walked: 0,
        }
    }
    fn event(&mut self, p: &Play, msg: &str) {
        use std::io::Write;
        let path = self.dir.join("events.txt");
        let mut file = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(path)
            .unwrap();
        let at = p.walker.eye;
        let line = format!(
            "{:06.2}s   {:02}   {msg:24}   {:?}   [{:.2}, {:.2}]   events {}   {}",
            p.real_time,
            self.stage,
            p.panel,
            at.x,
            at.z,
            p.game.sequence,
            p.game.last().unwrap_or_default()
        );
        println!("{line}");
        writeln!(file, "{line}").unwrap();
    }
}
pub fn run(
    mut p: ResMut<Play>,
    mut check: ResMut<Check>,
    window: Single<(Entity, &Window)>,
    messages: (
        MessageWriter<KeyboardInput>,
        MessageWriter<RawGamepadEvent>,
        MessageWriter<bevy::window::WindowEvent>,
    ),
    mut cmd: Commands,
    renderer: (
        crate::proof::InFlight,
        Option<Res<crate::presentation::output::Offscreen>>,
    ),
    #[cfg(windows)] blit: Option<Res<crate::compat::Frame>>,
) {
    use KeyCode::*;
    let (mut input, mut pad, mut events) = messages;
    let (saving, target) = renderer;
    let d = &mut *check;
    d.frames += 1;
    if let Some(stick) = &mut d.pad {
        stick.frame(&mut cmd, &mut pad);
    }
    if d.frames < 24 {
        return;
    }
    if !p.walker.path.is_empty() {
        d.walked += 1;
    }
    // The usual 310 ms spacing intentionally samples settled screens.
    // Catch the hand during this 180 ms move as well, using the actual
    // fingertip history rather than recreating the animation for QA.
    if d.pad.is_some()
        && matches!(p.panel, Panel::Gear(Person::Hero))
        && let Some((from, start)) = p.controls.glide
        && let Some((point, _)) = p.controls.trail.back()
        && let Some(goal) = p.controls.cursor
        && let Some(&(age, name)) =
            [(0.042, "17a-hand-start"), (0.112, "17a-hand-end")].get(d.hand_samples)
        && p.real_time - start >= age
        && p.panel_age < 0.19
        && saving.is_empty()
    {
        let capture = match &target {
            Some(target) => Screenshot::image(target.0.clone()),
            None => Screenshot::primary_window(),
        };
        cmd.spawn(capture)
            .observe(save_to_disk(d.dir.join(format!("{name}.png"))));
        d.event(
            &p,
            &format!(
                "{name}  +{:.3}s  {from:?} → {point:?} → {goal:?}",
                p.real_time - start
            ),
        );
        d.visited += 1;
        d.hand_samples += 1;
    }
    // The route log accounts for transitions as separate intervals. The
    // observer sends no input while these states are on screen.
    let watching = matches!(d.beats.get(d.stage), Some(Beat::RoadWatch));
    if let Some(age) = p.curtain
        && !watching
    {
        let r = &p.game.receipts[0];
        let n = d.outcome.filter(|v| v.0 == r.id).map_or(0, |v| v.1);
        let samples: &[f32] = if r.reason == first_light::Reason::Defeat {
            &[0.10, 0.48, 0.78, 1.15, 1.95, 2.48]
        } else {
            &[0.08, 0.75, 1.3]
        };
        if samples.get(n).is_some_and(|at| age >= *at) && saving.is_empty() {
            let tag = format!("ending-{}-{n}", r.id);
            let shot = match &target {
                Some(target) => Screenshot::image(target.0.clone()),
                None => Screenshot::primary_window(),
            };
            cmd.spawn(shot)
                .observe(save_to_disk(d.dir.join(format!("{tag}.png"))));
            d.event(
                &p,
                &format!(
                    "{tag} • {:.3}s / {:?} • A held {}",
                    age, r.reason, p.controls.held
                ),
            );
            d.outcome = Some((r.id, n + 1));
        }
        return;
    }
    let elapsed = p.real_time - d.entered;
    assert!(
        // Include GPU readbacks for all the additional rescue, city and kit
        // stops. Keep the timeout for each individual interaction unchanged.
        d.started.elapsed().as_secs() < 600 + d.roads.as_ref().map_or(0, roads::Watch::allowance)
            && (matches!(d.beats.get(d.stage), Some(Beat::RoadWatch)) || elapsed < 104.),
        "Window check timeout at {} {:?} in {:?} • {} / {} ({} frames)",
        d.stage,
        d.beats.get(d.stage),
        p.panel,
        p.warning,
        p.toast,
        d.frames
    );
    assert!(p.warning.is_empty(), "{}", p.warning);
    if !watching
        && (elapsed < 0.31 || !saving.is_empty() || p.passage.is_some() || p.report_fade > 0.)
    {
        return;
    }
    let mut key = None;
    let mut photo = None;
    let step = d.beats.get(d.stage).copied().map(|b| match b {
        Beat::Glint => {
            let pt = d
                .targets
                .iter()
                .find(|(_, k, a)| k.is_empty() && *a == crate::desktop::Action::WalkStair)
                .expect("a projected clickable light in the meadow")
                .0
                .center();
            Beat::Click(pt.x, pt.y)
        }
        Beat::HoldTarget(key) | Beat::ReleaseTarget(key) => {
            let pt = d
                .targets
                .iter()
                .find(|a| a.1 == key)
                .unwrap_or_else(|| panic!("Missing input target {key} in {:?}", p.panel))
                .0
                .center();
            if matches!(b, Beat::HoldTarget(_)) {
                Beat::Hold(pt.x, pt.y)
            } else {
                Beat::Release(pt.x, pt.y)
            }
        }
        _ => b,
    });
    match step {
        Some(Beat::Glint | Beat::HoldTarget(_) | Beat::ReleaseTarget(_)) => unreachable!(),
        Some(Beat::Pad(movement)) => {
            if !d
                .pad
                .as_mut()
                .unwrap()
                .apply(&mut pad, &p, &d.targets, movement, elapsed)
            {
                return;
            }
            d.event(&p, &format!("Pad {movement:?}"));
        }
        Some(Beat::Wait(name, condition)) => {
            if !condition(&p) {
                return;
            }
            d.event(&p, name);
        }
        Some(Beat::RoadWatch) => {
            let (tag, done) = d.roads.as_mut().unwrap().observe(&p, &d.dir);
            if let Some(name) = tag {
                let image = match &target {
                    Some(target) => Screenshot::image(target.0.clone()),
                    None => Screenshot::primary_window(),
                };
                cmd.spawn(image)
                    .observe(save_to_disk(d.dir.join(format!("{name}.png"))));
                d.visited += 1;
                d.event(&p, &name);
            }
            if !done {
                return;
            }
            d.event(&p, "Repeat watch passed");
        }
        Some(Beat::Delay(secs)) => {
            if elapsed < secs {
                return;
            }
        }
        Some(Beat::ReadTo(line)) => {
            assert!(
                p.panel.conversation().is_some(),
                "Reading {line:?} outside a conversation"
            );
            if p.line != line {
                assert!(
                    d.targets.iter().any(|(_, _, a)| matches!(
                        a,
                        crate::desktop::Action::Read | crate::desktop::Action::AdvanceLine
                    )),
                    "No forward action on {:?}",
                    p.line
                );
                let i = d.stage + 1;
                assert!(
                    d.beats[..i]
                        .iter()
                        .rev()
                        .step_by(2)
                        .take_while(|beat| matches!(beat,Beat::ReadTo(goal) if *goal==line))
                        .count()
                        <= 10,
                    "Dialogue did not reach {line:?} in ten presses. Now {:?} on {:?}.",
                    p.line,
                    p.panel
                );
                let advance = if d.pad.is_some() {
                    Beat::Pad(controller::Move::Tap(GamepadButton::South))
                } else {
                    Beat::Press(Enter)
                };
                d.beats.splice(i..i, [advance, Beat::ReadTo(line)]);
            } else {
                d.event(&p, &format!("Reached {line:?}"));
            }
        }
        Some(Beat::Press(code)) => key = Some(code),
        Some(Beat::Photo(name)) => photo = Some(name),
        Some(Beat::Recipe(id)) => {
            // Ready recipes sort first. Exercise the visible ordinal,
            // including its real hit target, rather than a fixed list index.
            assert_eq!(p.panel, crate::desktop::Panel::Craft);
            let index = p
                .work_recipes()
                .iter()
                .position(|&v| v == id)
                .expect("known design");
            assert_eq!(p.page, index / 6);
            let row = index % 6;
            assert!(
                d.targets.iter().any(|(_, k, a)| k == &(row + 1).to_string()
                    && *a == crate::desktop::Action::Select(row)),
                "Recipe {id} was hidden"
            );
            key = Some([Digit1, Digit2, Digit3, Digit4, Digit5, Digit6][row]);
        }
        Some(kind @ (Beat::Click(x, y) | Beat::Hold(x, y) | Beat::Release(x, y))) => {
            use bevy::window::{CursorMoved, WindowEvent};
            let (win, w) = *window;
            let scale = (w.width() / 1024.).min(w.height() / 640.);
            let point = w.size() * 0.5 + Vec2::new(x - 512., y - 320.) * scale;
            events.write(WindowEvent::CursorMoved(CursorMoved {
                window: win,
                position: point,
                delta: None,
            }));
            for state in [ButtonState::Pressed, ButtonState::Released] {
                if matches!(
                    (kind, state),
                    (Beat::Hold(..), ButtonState::Released)
                        | (Beat::Release(..), ButtonState::Pressed)
                ) {
                    continue;
                }
                events.write(WindowEvent::MouseButtonInput(
                    bevy::input::mouse::MouseButtonInput {
                        window: win,
                        button: MouseButton::Left,
                        state,
                    },
                ));
            }
            d.event(&p, &format!("Pointer ({x},{y})"));
        }
        Some(Beat::Reopen) => {
            p.dirty = true;
            p.save();
            let shelf = crate::visits::Shelf::read(&p.data, &d.dir, "test", None).unwrap();
            let (copy, opened) = shelf.start(&p.data, Some(0)).unwrap();
            assert_eq!(p.file.as_deref(), Some(opened.as_path()));
            assert_eq!(p.game, copy);
            assert!(copy.trips > d.start.trips);
            for old in &d.start.receipts {
                assert!(
                    copy.receipts.iter().any(|r| r == old),
                    "Historic receipt changed"
                );
            }
            for (&who, then) in &d.start.people {
                let now = &copy.people[&who];
                // Only the two fresh keyboard routes deliberately go on
                // a date. Everything else, including existing choices in
                // imported saves, must still agree with the original.
                let expected = if d.expected_date == Some(who) {
                    assert!(then.ending.is_none());
                    assert_eq!(copy.first_companion, Some(who));
                    assert!(now.joined);
                    Some(first_light::Bond::Date)
                } else {
                    then.ending
                };
                assert_eq!(now.ending, expected, "Saved relationship with {who:?}");
                assert!(now.trust >= then.trust, "Lost trust with {who:?}");
                assert!(!then.joined || now.joined, "Lost recruit {who:?}");
            }
            let n = copy.people[&Person::Nella].trust;
            let v = copy.people[&Person::Venn].trust;
            let msg = format!(
                "Saved and reopened • {} → {} trips • trust {n}/{v} • date {:?}",
                d.start.trips, copy.trips, d.expected_date
            );
            p.walker = super::desktop::Walker::new(&p.data, &copy);
            p.game = copy;
            p.go(Panel::World);
            d.event(&p, &msg);
        }
        None => {
            assert!(d.visited > 10 && (d.start.trips > 0 || d.walked > 12));
            let (x, y) = (window.1.physical_width(), window.1.physical_height());
            #[cfg(windows)]
            if let Some(blit) = blit {
                assert!(blit.sent > 10);
                d.event(&p, &format!("{} Windows frame transfers", blit.sent));
            }
            let msg = format!(
                "PASS • {x}×{y} • {} frames, {} walking, {} photos",
                d.frames, d.walked, d.visited
            );
            d.event(&p, &msg);
            println!("{}", d.dir.display());
            p.quit = true;
            return;
        }
    }
    if let Some(name) = photo {
        let path = d.dir.join(format!("{name}.png"));
        let image = match target {
            Some(target) => Screenshot::image(target.0.clone()),
            None => Screenshot::primary_window(),
        };
        cmd.spawn(image).observe(save_to_disk(path));
        d.visited += 1;
        d.event(&p, name);
    }
    if let Some(code) = key {
        let logical_key = match code {
            Space => Key::Space,
            Tab => Key::Tab,
            Escape => Key::Escape,
            Enter => Key::Enter,
            F1 => Key::F1,
            _ => Key::Character(
                format!("{code:?}")
                    .chars()
                    .last()
                    .unwrap()
                    .to_ascii_lowercase()
                    .to_string()
                    .into(),
            ),
        };
        for state in [ButtonState::Pressed, ButtonState::Released] {
            input.write(KeyboardInput {
                key_code: code,
                logical_key: logical_key.clone(),
                state,
                text: None,
                repeat: false,
                window: window.0,
            });
        }
        d.event(&p, &format!("Input {code:?}"));
    }
    d.stage += 1;
    // Leave space for the RT screenshot within the actual 38-tick
    // parry window. Do not slow, pause or rewind the expedition.
    d.entered = p.real_time
        - if matches!(
            step,
            Some(Beat::Wait("brace timing", _) | Beat::Photo("05b-rt-prompt"))
        ) {
            0.19
        } else {
            0.
        };
}

/// Time the live preview, including its chosen display path, without saving
/// screenshots or adding scripted input.
#[derive(Default)]
pub struct Meter {
    last: Option<Instant>,
    elapsed: f64,
    samples: Vec<f64>,
}
pub fn timing(
    mut clock: Local<Meter>,
    mut exit: MessageWriter<AppExit>,
    window: Option<Single<&Window>>,
    #[cfg(windows)] blit: Option<Res<crate::compat::Frame>>,
) {
    let now = Instant::now();
    let Some(prev) = clock.last.replace(now) else {
        return;
    };
    let delta = now.duration_since(prev).as_secs_f64();
    clock.elapsed += delta;
    if clock.elapsed < 2.0 {
        return;
    }
    clock.samples.push(delta * 1000.);
    if clock.elapsed < 7.0 {
        return;
    }
    clock.samples.sort_by(f64::total_cmp);
    let n = clock.samples.len();
    let total = clock.samples.iter().sum::<f64>();
    #[cfg(windows)]
    if let Some(blit) = blit {
        println!("{} Windows frame transfers since launch", blit.sent);
    }
    match window {
        Some(w) => println!(
            "Window • {}x{} • focused {}",
            w.physical_width(),
            w.physical_height(),
            w.focused
        ),
        None => println!("Offscreen GPU image"),
    }
    println!(
        "{} app updates in {:.2} s • {:.1} updates/s • median {:.2} ms • p95 {:.2} ms",
        n,
        total / 1000.,
        1000. * n as f64 / total,
        clock.samples[n / 2],
        clock.samples[n * 95 / 100]
    );
    exit.write(AppExit::Success);
}
