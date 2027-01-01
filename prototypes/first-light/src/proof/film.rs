//! Optional native motion checks. Replay fixed steps into the same camera,
//! projection and egui surface as the game. Isolated and silent, no desk capture.
//! The readback pipe can lag the model by several frames, so keep pre-roll
//! and post-roll and inspect the rendered pixels as well as the tick log.
use super::*;
use bevy::render::gpu_readback::{Readback, ReadbackComplete};
use first_light::Result as Check;
use std::{
    fs::File,
    io::{BufWriter, Write},
    path::Path,
};

const WARM: usize = 48;
const FPS: usize = 30;

/// A saved legal checkpoint and the number of seconds to sample from it.
/// "Live" films release the desktop's normal fixed-interval input and
/// presentation systems after warmup. No visit is attached in either mode.
pub(crate) fn scene(name: &str) -> Check<(&str, usize)> {
    if name.starts_with("stance-") && super::loadout_sample(name).is_some() {
        return Ok((name, 5));
    }
    Ok(match name {
        "conversation" => ("meet-nella", 9),
        "sela" => ("find-sela", 17),
        "orrery" => ("orrery-entry", 24),
        "paired-circle" | "paired-east" | "paired-pincer" => (name, 6),
        "windows" => ("road-start", 25),
        "marrow" => ("enter-marrow", 7),
        "far-marrow" => ("enter-far-marrow", 7),
        "pip" => ("pip", 15),
        "pip-mini" => ("pip-mini", 23),
        "pip-boss" => ("pip-boss", 30),
        "west" => ("enter-west", 6),
        "east" => ("enter-east", 6),
        "ahead" => ("enter-ahead", 6),
        "ambush" => ("enter-ambush", 6),
        "circle" => ("enter-circle", 6),
        "pincer" => ("enter-pincer", 6),
        "payment" => ("trust", 6),
        "date" => ("date", 9),
        "opening" => ("meadow", 10),
        "haul" => ("fall", 3),
        "offer" => ("loot", 12),
        "formation" => ("party", 4),
        "report" => ("report", 6),
        "fork" => ("meadow", 9),
        "climb" => ("meadow", 12),
        "title" => ("title", 5),
        "mining" | "minting" | "spring" => ("meadow", 5),
        "work-pair" => ("party", 5),
        "vault" | "vault-auto" => ("vault-prompt", 4),
        "tree" | "tree-auto" => ("vault-tree-prompt", 4),
        "tree-7" => ("vault-tree-7_prompt", 4),
        "tree-1" => ("vault-tree-1_prompt", 4),
        "tree-4" => ("vault-tree-4_prompt", 4),
        "turn" => ("meadow", 16),
        "fatal" => ("deeper", 8),
        "rescue" => ("search", 6),
        "dragon" => ("mini-boss", 7),
        "wish" | "wish-drop" | "wish-bounce" => ("junk-all", 5),
        "wish-miss" => ("pond", 5),
        "clouds" => ("high-stair", 7),
        "markers" => ("ward-far", 5),
        _ => return Err(format!("Unknown motion check {name}.")),
    })
}

fn live(name: &str) -> bool {
    name == "windows"
        || name == "orrery"
        || name.starts_with("stance-")
        || name.starts_with("pip")
        || super::approach_sample(name).is_some()
        || matches!(
            name,
            "mining"
                | "minting"
                | "spring"
                | "work-pair"
                | "vault"
                | "vault-auto"
                | "tree"
                | "tree-auto"
                | "tree-7"
                | "tree-1"
                | "tree-4"
                | "turn"
                | "fatal"
                | "rescue"
                | "dragon"
                | "wish"
                | "wish-drop"
                | "wish-bounce"
                | "wish-miss"
                | "clouds"
                | "markers"
        )
}

fn lead_in(p: &mut Play, name: &str) -> Check {
    // Locate the next particular outcome by playing a copy to it. Keep
    // the last two seconds of actual combat. No hand-set HP or forced win.
    let mut future = p.game.clone();
    let mut ticks = 0;
    let reached = |g: &Game| match name {
        "fatal" => g.reading && g.receipts[0].reason == first_light::Reason::Defeat,
        _ => g
            .expedition
            .as_ref()
            .is_some_and(|t| t.wins == if name == "rescue" { 1 } else { 5 }),
    };
    while ticks < 12000 && future.expedition.is_some() && !reached(&future) {
        future.advance(&p.data, 1)?;
        ticks += 1;
    }
    if !reached(&future) || ticks < 2 * first_light::HZ {
        return Err(format!("Could not reach {name} from this rehearsal"));
    }
    p.game.advance(&p.data, ticks - 2 * first_light::HZ)?;
    p.game.validate(&p.data)
}

#[derive(Resource)]
struct Film {
    name: String,
    count: usize,
    updates: usize,
    reads: usize,
    width: usize,
    height: usize,
    raw: BufWriter<File>,
    log: BufWriter<File>,
}
pub(crate) fn install(
    app: &mut App,
    p: &mut Play,
    name: &str,
    root: &Path,
    size: (u32, u32),
) -> Check {
    let (_, seconds) = scene(name)?;
    assert!(p.file.is_none());
    let dir = root.join(format!("{name}-{}-{}", crate::clock(), std::process::id()));
    std::fs::create_dir(&dir).map_err(|e| e.to_string())?;
    let mut log =
        BufWriter::new(File::create_new(dir.join("clock.csv")).map_err(|e| e.to_string())?);
    writeln!(log,"step,seconds,cam_x,cam_y,cam_z,qx,qy,qz,qw,intro_age,panel_age,advance,depth,wins,phase,paused,curtain,wish_age,reading,brass,action,tick").map_err(|e|e.to_string())?;
    let raw = BufWriter::new(File::create_new(dir.join("frames.rgba")).map_err(|e| e.to_string())?);
    p.proof = true;
    p.rehearsal_start = Some(p.game.time);
    if matches!(name, "fatal" | "rescue" | "dragon") {
        lead_in(p, name)?;
    }
    p.panel_age = 0.;
    p.real_time = 0.;
    if name == "opening" {
        p.intro = 0.;
    }
    if name == "sela" {
        p.perform(crate::desktop::Action::Do(first_light::Command::Focus(
            Person::Sela,
        )))?;
        assert_eq!(p.game.focus, Some(Person::Sela));
        assert!(matches!(p.line, crate::desktop::Line::Welcome));
    }
    if name == "payment" {
        // The early trust stop has brass but not yet the market keepsake.
        // Supply exactly one copy in the isolated motion fixture only.
        p.game.store.insert("tin".into(), 1);
        p.warmth = 0.;
        p.gained = 0;
    }
    if name == "date" {
        p.visit_at = 0.;
    }
    if matches!(name, "fork" | "climb" | "turn") {
        p.game.apply(&p.data, first_light::Command::Delve(false))?;
    }
    if matches!(name, "mining" | "minting" | "spring" | "work-pair") {
        use first_light::{Command::*, HZ, Phase, Turn::*};
        // The party checkpoint opens Crew. Close the overlay as a player
        // would before departure, otherwise its reading hold stops time.
        p.go(Panel::World);
        p.game.apply(&p.data, Delve(false))?;
        let turn = match name {
            "mining" => Left,
            "minting" => Right,
            _ => Straight,
        };
        p.game.apply(&p.data, Steer(turn))?;
        let mut future = p.game.clone();
        for ticks in 0..12 * HZ {
            if matches!(
                future.expedition.as_ref().unwrap().phase,
                Phase::Forage { .. }
            ) {
                p.game.advance(&p.data, ticks - HZ)?;
                break;
            }
            future.advance(&p.data, 1)?;
        }
    }
    if name == "climb" {
        // Keep the hero at normal strength. Locate the last two seconds
        // of the third fight on a copy. No forced clear, skip or retreat.
        let mut future = p.game.clone();
        let mut total = 0;
        while total < 12000 && future.expedition.as_ref().is_some_and(|t| t.wins < 3) {
            future.advance(&p.data, 1)?;
            total += 1;
        }
        if !future.expedition.as_ref().is_some_and(|t| t.wins == 3) || total < 120 {
            return Err("Expected the test climb to reach three fights.".into());
        }
        p.game.advance(&p.data, total - 120)?;
        assert!(
            p.game
                .expedition
                .as_ref()
                .is_some_and(|t| t.wins == 2 && t.phase == first_light::Phase::Fight)
        );
    }
    app.insert_resource(Film {
        name: name.into(),
        count: seconds * FPS,
        updates: 0,
        reads: 0,
        width: size.0 as usize,
        height: size.1 as usize,
        raw,
        log,
    })
    .insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
        std::time::Duration::from_secs_f64(1. / FPS as f64),
    ))
    .insert_resource(bevy::audio::GlobalVolume::new(bevy::audio::Volume::SILENT))
    .add_systems(Startup, stream)
    .add_systems(
        Update,
        step.after(crate::desktop::advance)
            .before(crate::desktop::walk),
    )
    .add_systems(PostUpdate, sample);
    println!(
        "Motion {name} · {} steps/s · {}x{} · {}",
        FPS,
        size.0,
        size.1,
        dir.display()
    );
    Ok(())
}
fn stream(mut cmd: Commands, target: Res<Offscreen>) {
    cmd.spawn(Readback::texture(target.0.clone())).observe(read);
}
fn read(ready: On<ReadbackComplete>, mut film: ResMut<Film>) {
    film.reads += 1;
    if film.reads <= WARM || film.reads > WARM + film.count {
        return;
    }
    let span = film.width * 4;
    let stride = span.next_multiple_of(256);
    let data = &ready.event().data;
    assert_eq!(data.len(), stride * film.height);
    if span == stride {
        film.raw.write_all(data).unwrap()
    } else {
        for row in data.chunks_exact(stride) {
            film.raw.write_all(&row[..span]).unwrap()
        }
    }
}
fn step(mut film: ResMut<Film>, mut p: ResMut<Play>, mut exit: MessageWriter<AppExit>) {
    film.updates += 1;
    assert!(
        film.updates < film.count + WARM + 100,
        "GPU readback stalled"
    );
    if film.reads >= film.count + WARM {
        film.raw.flush().unwrap();
        film.log.flush().unwrap();
        if film.name == "report" {
            assert!(
                p.game
                    .expedition
                    .as_ref()
                    .is_some_and(|e| e.step == 1 && e.wins == 1)
            );
            assert!(!p.game.paused);
        }
        if film.name == "climb" {
            assert!(
                p.game
                    .expedition
                    .as_ref()
                    .is_some_and(|t| t.depth() == 2 && t.wins == 3)
            );
        }
        if live(&film.name) {
            assert!(p.warning.is_empty(), "{}", p.warning);
            match film.name.as_str() {
                name if name.starts_with("stance-") => {
                    let role = super::loadout_sample(name).unwrap();
                    let t = p.game.expedition.as_ref().unwrap();
                    if name.ends_with("_party") {
                        for who in [Person::Venn, Person::Nella] {
                            assert!(t.party.iter().any(|a| a.actor == who));
                        }
                    } else {
                        assert_eq!(t.party.len(), 1);
                    }
                    let actor = t.party.iter().find(|a| a.actor == Person::Hero).unwrap();
                    assert_eq!(actor.class, role);
                    let tally = &t.skirmish.party[&actor.actor];
                    assert!(tally.hits > 0, "{role:?} must attack in the film");
                    println!(
                        "Role {} / {} / {} registered hits",
                        role.key(),
                        p.data.rules.classes[&role].weapon,
                        tally.hits
                    );
                }
                "mining" | "minting" | "spring" | "work-pair" => {
                    let t = p.game.expedition.as_ref().unwrap();
                    let stop = &t.trail[0];
                    assert!(stop.collected);
                    assert_eq!(
                        stop.timed_pick,
                        matches!(&*film.name, "minting" | "work-pair")
                    );
                    assert!(!matches!(t.phase, first_light::Phase::Forage { .. }));
                }
                "vault" | "vault-auto" | "tree" | "tree-auto" | "tree-7" | "tree-1" | "tree-4" => {
                    use first_light::LogCrossing::{Jumped, Passed};
                    let t = p.game.expedition.as_ref().unwrap();
                    let wanted = if film.name.ends_with("-auto") {
                        Passed
                    } else {
                        Jumped
                    };
                    let stop = t.trail.iter().find(|s| s.log == Some(wanted)).unwrap();
                    assert_eq!(stop.obstacle_reward(), u32::from(wanted == Jumped));
                    assert!(t.jump_age().is_none());
                    println!(
                        "Branch {wanted:?}, {} brass, recovery complete",
                        stop.obstacle_reward()
                    );
                }
                "turn" => {
                    let first = &p.game.expedition.as_ref().unwrap().trail[0];
                    assert!(
                        first.timed_pick
                            && first.collected
                            && first.chosen
                            && first.turn == first_light::Turn::Right
                    );
                }
                "fatal" => assert!(
                    p.game.reading
                        && p.curtain.is_none()
                        && p.game.receipts[0].reason == first_light::Reason::Defeat
                ),
                "rescue" => assert!(p.game.expedition.as_ref().unwrap().wins >= 1),
                "dragon" => assert_eq!(
                    p.game.expedition.as_ref().unwrap().trail[4].chest,
                    Some(first_light::Chest::Dragon)
                ),
                "wish-miss" => assert!(p.game.pond.shore.is_none() && p.cast_age.is_none()),
                "wish" | "wish-drop" | "wish-bounce" => {
                    assert!(p.game.pond.shore.is_none());
                    assert!(p.game.pond.last.is_some() && p.cast_age.is_some_and(|t| t >= 3.))
                }
                _ => {}
            }
            p.game.validate(&p.data).unwrap();
        }
        println!("Saved {} consecutive native frames", film.count);
        exit.write(AppExit::Success);
        return;
    }
    if live(&film.name) {
        if film.updates > WARM && film.updates <= film.count + WARM {
            act(&mut p, &film.name, film.updates - WARM - 1);
        }
        return;
    }
    let i = film.updates.saturating_sub(WARM + 1);
    let t = i as f32 / FPS as f32;
    p.real_time = t;
    p.panel_age = t;
    if film.name == "opening" {
        p.intro = t;
    }
    // A reproducible timing pass. The independent input exercises
    // click/hold the actual report and send keyboard + gamepad events.
    if film.name == "report" && (i == 6 || i == 66) {
        p.perform(crate::desktop::Action::Do(first_light::Command::Pause))
            .unwrap();
        assert_eq!(p.game.paused, i == 6);
    }
    if film.name == "payment" {
        if i == 15 {
            p.perform(crate::desktop::Action::Tip(Person::Nella))
                .unwrap();
        }
        if i == 96 {
            p.perform(crate::desktop::Action::Give(Person::Nella))
                .unwrap();
        }
        let last = if i >= 96 { 96 } else { 15 };
        p.panel_age = if i < 15 {
            8.
        } else {
            (i - last) as f32 / FPS as f32
        };
        if i >= 15 {
            p.warmth = (1.8 - p.panel_age).max(0.);
        }
    }
    if film.name == "formation" {
        use crate::desktop::Action;
        use first_light::Command;
        if i == 30 {
            p.perform(Action::Do(Command::Place(Person::Hero, 3)))
                .unwrap();
        }
        if i == 70 {
            let n = p.game.position(Person::Nella).unwrap();
            p.perform(Action::Do(Command::Place(Person::Hero, n as u8)))
                .unwrap();
        }
    }
    if film.name == "sela" {
        use crate::desktop::{Action, Line};
        let who = Person::Sela;
        let n = [87, 150, 241, 313, 413];
        if n[..4].contains(&i) {
            p.perform(Action::AdvanceLine).unwrap();
        }
        if i == n[4] {
            assert!(matches!(p.line, Line::Choices));
            let answer = p.data.people[&who].scenes[p.game.scene(&p.data, who)].trust;
            let before = p.game.people[&who].trust;
            p.perform(Action::Reply(who, answer)).unwrap();
            assert!(
                p.game.people[&who].trust > before
                    && matches!(p.panel, Panel::Answer(Person::Sela, _))
            );
        }
        let elapsed = i - n.into_iter().rev().find(|&frame| frame <= i).unwrap_or(0);
        p.panel_age = elapsed as f32 / FPS as f32;
        if i >= n[4] {
            p.warmth = (1.8 - p.panel_age).max(0.);
        }
    }
    if film.name == "conversation" {
        if i == 108 || i == 196 {
            p.perform(crate::desktop::Action::AdvanceLine).unwrap();
        }
        p.panel_age = (i - if i >= 196 {
            196
        } else if i >= 108 {
            108
        } else {
            0
        }) as f32
            / FPS as f32;
    }
    if film.name == "date" {
        if i == 78 || i == 156 {
            p.perform(crate::desktop::Action::AdvanceLine).unwrap();
        }
        p.panel_age = (i - if i >= 156 {
            156
        } else if i >= 78 {
            78
        } else {
            0
        }) as f32
            / FPS as f32;
    }
    if matches!(film.name.as_str(), "fork" | "offer" | "report" | "climb") && i > 0 {
        let play = &mut *p;
        play.game
            .advance(&play.data, first_light::HZ / FPS as u32)
            .unwrap();
    }
}
fn act(p: &mut Play, name: &str, frame: usize) {
    use crate::desktop::Action::Do;
    use first_light::Command::*;
    if frame == 0 {
        assert!(p.file.is_none());
        p.proof = false;
        p.real_time = 0.;
        p.panel_age = 0.;
    }
    if name == "windows"
        && let Some(t) = &p.game.expedition
    {
        let intervention = if frame == 85 && t.possible(first_light::Turn::Straight) {
            Some(Steer(first_light::Turn::Straight))
        } else if t.lantern_window().is_some() {
            Some(Follow)
        } else if t.harvest_window() {
            Some(Gather)
        } else if t.seam_in() == Some(0) {
            Some(Assist)
        } else {
            None
        };
        if let Some(cmd) = intervention {
            println!("frame {frame} {cmd:?}");
            p.perform(Do(cmd)).unwrap();
        }
    } else if name == "pip-mini"
        && p.game
            .expedition
            .as_ref()
            .is_some_and(|t| t.wins == 4 && t.seam_in() == Some(0))
    {
        println!("frame {frame} Assist");
        p.perform(Do(Assist)).unwrap();
    } else if matches!(name, "vault" | "tree" | "tree-7" | "tree-1" | "tree-4") && frame == FPS / 2
    {
        // Leave the prompt visible first. Use the actual desktop action,
        // then let simulation ticks carry the entire jump and recovery.
        println!("frame {frame} Jump");
        p.perform(Do(Jump)).unwrap();
    } else if name == "turn" {
        let t = p.game.expedition.as_ref().unwrap();
        let input = if frame == 48 {
            Some(Steer(first_light::Turn::Right))
        } else if t.harvest_window()
            && matches!(t.phase,first_light::Phase::Forage{remaining} if remaining <= 79)
        {
            Some(Gather)
        } else if t.wins == 0 && t.parry_window() && t.attack_in <= 17 {
            Some(Parry)
        } else if t.wins == 0 && t.seam_in() == Some(0) {
            Some(Assist)
        } else if t.wins == 0 && t.snare_peak(&p.data) {
            Some(Snare)
        } else {
            None
        };
        if let Some(cmd) = input {
            println!("frame {frame} {cmd:?}");
            p.perform(Do(cmd)).unwrap();
        }
    } else if matches!(name, "minting" | "work-pair")
        && p.game.expedition.as_ref().unwrap().harvest_window()
    {
        println!("frame {frame} Gather");
        p.perform(Do(Gather)).unwrap();
    } else if name.starts_with("wish") {
        if frame == FPS {
            let aim = match name {
                "wish-miss" => [179, 299],
                "wish-bounce" => [0, 272],
                _ => [0, 0],
            };
            let before = p.game.amount("brass");
            p.perform(Do(Launch(first_light::ShoreCast {
                items: p.wish_items(),
                aim,
                arc: p.arc,
                drop: name == "wish-drop",
            })))
            .unwrap();
            assert_eq!(p.game.amount("brass"), before);
            p.game.validate(&p.data).unwrap();
            println!("frame {frame}: launched, wallet {before}");
        } else if frame == FPS * 4 {
            let before = p.game.amount("brass");
            let batch = p.game.pond.shore.clone().unwrap();
            assert_eq!(batch.accepted(), name != "wish-miss");
            p.perform(Do(CollectShore)).unwrap();
            let after = p.game.amount("brass");
            if batch.accepted() {
                assert_eq!(after - before, p.game.pond.last.as_ref().unwrap().brass)
            } else {
                assert_eq!(after, before);
                assert_eq!(p.wish_items(), batch.items)
            }
            println!("frame {frame}: fresh pickup, wallet {before} -> {after}");
        }
    }
}

fn sample(
    mut film: ResMut<Film>,
    p: Res<Play>,
    eye: Single<&Transform, With<crate::presentation::Eye>>,
) {
    if film.updates <= WARM || film.updates > WARM + film.count {
        return;
    }
    let i = film.updates - WARM - 1;
    let [x, y, z] = eye.translation.to_array();
    let [a, b, c, d] = eye.rotation.to_array();
    let (f, floor, wins, phase) = p.game.expedition.as_ref().map_or_else(
        || (0., 0, 0, "none".to_owned()),
        |t| {
            (
                t.floor_fraction(&p.data),
                t.depth(),
                t.wins,
                format!("{:?}", t.phase)
                    .split_whitespace()
                    .next()
                    .unwrap()
                    .to_owned(),
            )
        },
    );
    let action = p.game.expedition.as_ref().map_or_else(
        || "-".to_owned(),
        |t| {
            if let Some(age) = t.jump_age() {
                return format!("jump-{age}");
            }
            if t.jump_window().is_some() {
                "jump"
            } else if t.jump_start.is_some_and(|at| at > t.tick) {
                "queued"
            } else if t.harvest_window() {
                "harvest"
            } else if t.parry_window() {
                "parry"
            } else if t.seam_in() == Some(0) {
                "seam"
            } else if t.can_catch() {
                "catch"
            } else {
                "-"
            }
            .to_owned()
        },
    );
    writeln!(
        film.log,
        "{i},{:.5},{x},{y},{z},{a},{b},{c},{d},{},{},{f:.7},{floor},{wins},{phase},{},{},{},{},{},{},{}",
        i as f32 / FPS as f32,
        p.intro,
        p.panel_age,
        p.game.paused,
        p.curtain.unwrap_or(-1.),
        p.cast_age.unwrap_or(-1.),
        p.game.reading,
        p.game.amount("brass"),
        action,
        p.game.expedition.as_ref().map_or(0, |t| t.tick)
    )
    .unwrap();
}
