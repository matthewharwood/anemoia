//! A single stage for marching, fighting and comparing what came out of a fight.
//! Normal and special clocks are read from the simulation, including failed
//! conditions, opening delays, depleted mana and the capture hold.
use super::*;
use Action::{Do, Go};
use Panel::*;
use egui::pos2;

/// Resolve the wait through peak start or the next hit within peak on a copy.
/// The real tick order accounts for support, Guard, Flash and committed
/// parries. Never try a throw or inspect the capture roll.
fn catch_preview(s: &Play, t: &Expedition) -> Option<(String, String)> {
    let c = &s.data;
    let span = c.road.catch_time * HZ;
    let until_peak = t.weak_for.saturating_sub(span / 2);
    if !t.can_catch()
        || t.weak_for < span / 4
        || !matches!(t.route, Route::FirstLight | Route::Arcade)
        || t.party.is_empty()
        || t.remaining_enemies() != 1
    {
        return None;
    }
    // A hit on the first gold tick is already in the peak-start balance.
    // A hit on the last gold tick still happens at peak odds.
    let during = t.attack_in > until_peak && t.attack_in <= t.weak_for - span / 4;
    if until_peak == 0 && !during {
        return None;
    }
    let mut wait = s.game.clone();
    wait.paused = false;
    wait.advance(c, until_peak).ok()?;
    let now = t.snare_chance(c);
    let Some(gold) = wait.expedition.as_ref() else {
        return Some((
            format!("Catch now   {now}%"),
            "You’ll fall before peak without help. Catch now or retreat.".into(),
        ));
    };
    if !gold.snare_peak(c) {
        return None;
    }
    let solo = t.party.len() == 1;
    let later = gold.snare_chance(c);
    let odds = if until_peak == 0 {
        format!("Peak now   {now}% per throw")
    } else if solo {
        format!("Catch now   {now}%      /      Wait for peak   {later}%")
    } else {
        format!("Now {now}%   /   Peak {later}% per throw")
    };
    if during {
        let to_hit = t.attack_in - until_peak;
        let guard = gold.party[0].guard;
        let when = if until_peak > 0 && to_hit * 10 < HZ * s.rate {
            "<0.1s into peak"
        } else {
            "during peak"
        };
        wait.advance(c, to_hit).ok()?;
        let name = t.enemy_move(c).0;
        let defense = if t.parried {
            "Parry set"
        } else {
            "Without a parry"
        };
        let Some(hit) = wait.expedition.as_ref() else {
            return Some((
                odds,
                format!("{defense}   ·   {name} {when} defeats the party"),
            ));
        };
        if t.interrupt && !hit.interrupt {
            return Some((odds, format!("Flash stops {name} {when}")));
        }
        let loss = party_risk(c, t, hit, false)?;
        if solo && until_peak > 0 {
            let reason = if t.parried { "Parry set" } else { "No parry" };
            return Some((
                odds,
                format!("{guard} Guard at peak start · {name} {when} · {reason} · {loss}"),
            ));
        }
        return Some((odds, format!("{defense}   ·   {name} {when}   ·   {loss}")));
    }
    let hits = gold.turn - t.turn;
    let impact = match hits {
        0 => {
            let mut line = "Peak ends before the next hit".to_owned();
            if solo {
                line.push_str(&format!(
                    "   ·   {} Guard at peak start",
                    gold.party[0].guard
                ));
            }
            return Some((odds, line));
        }
        1 if t.interrupt && !gold.interrupt => format!("Flash stops {}", t.enemy_move(c).0),
        1 if t.parried => format!("Parry set for {}", t.enemy_move(c).0),
        1 => format!("Without a parry   ·   {}", t.enemy_move(c).0),
        n if t.parried => format!("{n} attacks   ·   First parry set"),
        n => format!("{n} attacks without more help"),
    };
    let cost = if solo {
        let fighter = &gold.party[0];
        let hp = match t.party[0].hp.saturating_sub(fighter.hp) {
            0 => "No HP lost".into(),
            n => format!("Lose {n} HP"),
        };
        format!("{hp}   ·   {} Guard at peak start", fighter.guard)
    } else {
        party_risk(c, t, gold, true)?
    };
    Some((odds, format!("{impact}   ·   {cost}")))
}

/// Use the same balance calculation at both horizons. A support cast can
/// heal before the snapshot, and a sweep can hurt more than one traveller.
/// Use final balances, never attribute a whole-party loss to the lead target.
fn party_risk(c: &Data, t: &Expedition, gold: &Expedition, at_start: bool) -> Option<String> {
    let mut hurt = 0;
    let mut lost = 0;
    let mut down = 0u32;
    let mut target = gold.enemy_blow?.3;
    let mut fallen = None;
    for (before, after) in t.party.iter().zip(&gold.party) {
        if before.hp > after.hp {
            target = before.actor;
            hurt += 1;
            lost += before.hp - after.hp;
            if after.hp == 0 {
                fallen = Some(before.actor);
                down += 1;
            }
        }
    }
    if !at_start {
        return Some(match (down, hurt) {
            (1, _) if fallen == Some(Person::Hero) => "You fall".to_owned(),
            (1, _) => format!("{} down", c.name(fallen?)),
            (2.., _) => format!("{down} down"),
            (0, 0) => "No net HP loss".to_owned(),
            (0, 1) if t.party.len() == 1 => format!("−{lost} HP"),
            (0, 1) => format!("{} −{lost} HP", c.name(target)),
            _ => format!("{lost} HP lost in total"),
        });
    }
    if down > 0 {
        return Some(format!(
            "{down} newly down   ·   {lost} HP lost in total by peak start"
        ));
    }
    if hurt > 1 {
        return Some(format!(
            "{hurt} hurt   ·   {lost} HP lost in total by peak start"
        ));
    }
    let f = gold.party.iter().find(|f| f.actor == target)?;
    let name = c.name(target);
    if lost == 0 {
        Some(format!(
            "No net HP loss   ·   {name} at {} Guard at peak start",
            f.guard
        ))
    } else {
        Some(format!(
            "{name}   −{lost} HP   ·   {} Guard at peak start",
            f.guard
        ))
    }
}

/// A player can spend the one Strike before the first automatic hit.
/// Show the tradeoff at contact and recompute after each hit.
fn strike_advice(g: &Game, c: &Data) -> Option<String> {
    let t = g.expedition.as_ref()?;
    if let Some((now, timed)) = t.strike_remainders() {
        let limit = t.catch_limit(c, t.target_rank());
        if now == 0 {
            return Some("A Strike ends the fight without a catch.".into());
        }
        if timed == 0 && now <= limit {
            return Some(format!(
                "Strike now leaves {now} HP for a catch.\nA timed Strike defeats the foe."
            ));
        }
        if timed == 0 {
            return Some(format!(
                "Strike leaves {now} HP.\nA timed Strike ends the fight."
            ));
        }
        if now <= limit {
            let mut line = format!("Strike opens a catch at {now} HP.");
            if let Some(delay) = t.seam_in()
                && delay > 0
                && !t.flash_stops_next(c)
            {
                let order = if t.attack_in <= delay {
                    "before"
                } else {
                    "after"
                };
                line.push_str(&format!(
                    "\n{} is due {order} Strike turns gold.",
                    t.enemy_move(c).0
                ));
            }
            return Some(line);
        }
        if timed <= limit {
            return Some(format!(
                "Strike leaves {now} HP.\nA timed Strike opens a catch at {timed} HP."
            ));
        }
    }
    Some(match g.strike_outlook(c)? {
        StrikeOutlook::MaySkip => {
            "To try a catch, let Auto attack. A timed Strike could finish this foe first."
                .to_owned()
        }
        StrikeOutlook::Earlier {
            auto,
            after,
            timed_only,
            certain,
        } => {
            let action = if timed_only {
                "A timed Strike"
            } else {
                "A Strike"
            };
            if after == 0 {
                format!("{action} opens a catch before the next Auto hit.")
            } else {
                let effect = if certain { "cuts" } else { "can cut" };
                format!("Auto needs {auto} hits. {action} {effect} that to {after}.")
            }
        }
    })
}

fn actor_clocks(u: &Pad, s: &Play, t: &Expedition) {
    let c = &s.data;
    let n = t.party.len().max(1);
    let start = u.left();
    let width = (u.right_edge() - start + 12.) / n as f32;
    let each = (width - 12.).min(230.);
    for (i, f) in t.party.iter().enumerate() {
        let job = &c.rules.classes[&f.class];
        let x = start + i as f32 * (each + 12.);
        let dead = f.hp == 0;
        let hp = if dead {
            ROSE
        } else if f.hp * 4 < f.max_hp {
            GOLD
        } else {
            MINT
        };
        let selected = t
            .action
            .is_some_and(|(id, at)| id == f.actor && t.tick.saturating_sub(at) < 15);
        u.grad(
            rect(x - 5., 490., each + 10., 86.),
            [
                alpha(NIGHT, 200),
                alpha(NAVY, 127),
                alpha(NAVY, 157),
                alpha(NIGHT, 189),
            ],
            6.,
        );
        u.portrait(avatar(f.actor), x + 19., 510., 33.);
        if selected {
            u.ring(x + 19., 510., 16.7, 1.5, GOLD);
        }
        let a = x + 43.;
        let w = each - 47.;
        u.text(a, 500., w * 0.53, c.name(f.actor), CAPS, 15., WHITE, LEFT);
        let life = if dead {
            "DOWN".into()
        } else {
            format!("{}/{} HP", f.hp, f.max_hp)
        };
        u.text(a + w, 500., w * 0.46, &life, LABEL, 14., hp, RIGHT);
        u.bar(rect(a, 509., w, 4.), ratio(f.hp, f.max_hp), hp);
        let max_mp = s.game.fighter(c, f.actor).mp.max(f.mp).max(1);
        let mana = if f.mp < f.mp_cost() {
            ROSE
        } else {
            Ink::from_rgb(133, 192, 255)
        };
        u.bar(rect(a, 514.5, w, 3.4), ratio(f.mp, max_mp), mana);
        for (j, (idx, v)) in [
            (1, format!("{}/{} MP", f.mp, max_mp)),
            (5, format!("{} Guard", f.guard)),
        ]
        .into_iter()
        .enumerate()
        {
            let offset = a + w * 0.54 * j as f32;
            u.mark(
                &c.rules.stat_icons[idx],
                offset + 5.,
                524.,
                11.5,
                if j == 0 { mana } else { GOLD },
            );
            u.text(
                offset + 14.,
                524.,
                w * (if j == 0 { 0.54 } else { 0.46 }) - 15.,
                &v,
                LABEL,
                13.3,
                WHITE,
                LEFT,
            );
        }
        if t.guided && matches!(t.phase, Phase::Trail { .. } | Phase::Forage { .. }) {
            let (gain, hue) = if dead {
                ("Down · +0 Guard".into(), PALE)
            } else {
                match f.lantern_gain {
                    Some(0) => ("Guard full · +0".into(), GOLD),
                    Some(n) => (format!("Lantern   +{n} Guard"), MINT),
                    None => (format!("{} Guard total", f.guard), GOLD),
                }
            };
            u.across(rect(x, 535., each, 22.), alpha(hue, 52), CLEAR);
            u.mark("shield", x + 12., 546., 19., hue);
            u.text(x + 27., 546., each - 28., &gain, LABEL, 17., hue, LEFT);
            if !dead {
                u.text(
                    x + 6.,
                    565.,
                    each - 8.,
                    &format!("{} / 60 Guard", f.guard),
                    LABEL,
                    14.,
                    PALE,
                    LEFT,
                );
            }
            continue;
        }
        let first = t.skirmish.party.get(&f.actor).is_none_or(|p| p.hits == 0);
        let active = t.phase == Phase::Fight && !dead;
        let spent =
            f.actor != Person::Copper && f.class == Class::Ranger && f.last_special.is_some();
        for (special, key, name, left, period, tint) in [
            (
                false,
                &job.symbols[1],
                f.normal_name(c),
                f.next,
                if first {
                    42 + 20 * i as u32
                } else {
                    f.interval
                },
                GOLD,
            ),
            (
                true,
                &job.symbols[2],
                f.special_name(c),
                f.special_in,
                if f.last_special.is_none() {
                    f.opening_charge()
                } else {
                    f.special_period()
                },
                MINT,
            ),
        ] {
            let y = if special { 562. } else { 541. };
            let disabled = !active || special && (spent || f.mp < f.mp_cost());
            let hue = if disabled { alpha(PALE, 150) } else { tint };
            let observed = f
                .last_special
                .is_some_and(|at| t.tick.saturating_sub(at) < 23);
            let status = match () {
                _ if dead => "—".to_owned(),
                _ if !active => {
                    if matches!(t.phase, Phase::Trail { .. }) {
                        "Next".into()
                    } else {
                        "Done".into()
                    }
                }
                _ if special && observed && f.mp >= f.mp_cost() => format!("−{} MP", f.mp_cost()),
                _ if special && spent => "Used".into(),
                _ if special && f.mp < f.mp_cost() => "No MP".into(),
                _ if !special && t.weak_for > 0 => "Hold".into(),
                _ if left > 0 => format!("{:.1}s", left as f32 / (HZ * s.rate) as f32),
                _ if special && f.class == Class::Lensmaker => "Ready".into(),
                _ if special && f.class == Class::Rogue && t.foe_hp * 2 >= t.foe_max => {
                    "< ½ HP".into()
                }
                _ if special && !f.support_skill() => "On hit".into(),
                _ => "Ready".into(),
            };
            let lit = special && observed || !special && selected;
            if lit {
                u.across(rect(x, y - 9., each, 19.), alpha(tint, 71), CLEAR);
            }
            u.mark(key, x + 10., y, 15., hue);
            let echo = !special && active && t.weak_for == 0 && t.echo_ready(f);
            let move_name = if echo {
                format!("{name} · Echo")
            } else if special && each > 218. {
                format!("{name}   ·   {} MP", f.mp_cost())
            } else {
                name.to_owned()
            };
            u.text(
                x + 25.,
                y,
                each - 80.,
                &move_name,
                BODY,
                15.1,
                if disabled {
                    PALE
                } else if echo {
                    Ink::from_rgb(244, 213, 255)
                } else {
                    WHITE
                },
                LEFT,
            );
            u.text(x + each - 5., y, 49., &status, LABEL, 14., hue, RIGHT);
            u.bar(
                rect(x + 25., y + 9., each - 29., 2.9),
                if disabled {
                    0.
                } else {
                    1. - ratio(left, period).min(1.)
                },
                hue,
            );
        }
    }
    let x = start + n as f32 * (each + 12.) + 20.;
    let space = u.right_edge() - x;
    if let Some((odds, risk)) = catch_preview(s, t) {
        if n == 1 {
            let w = space.min(550.);
            u.grad(
                rect(x - 12., 481., w + 22., 94.),
                [alpha(NIGHT, 210); 4],
                6.,
            );
            u.text(x, 499., w, &odds, LABEL, 20., GOLD, LEFT);
            u.body(x, 527., w, &risk, 18., WHITE);
            u.body(
                x,
                554.,
                w,
                "Odds per throw. Auto won’t throw the net or parry for you.",
                16.,
                PALE,
            );
        } else {
            // Use the strip between the combat log and the party clocks.
            // Keep the right-hand Flash control free even on narrow screens.
            let w = (u.right_edge() - start - 175.).min(890.);
            u.grad(
                rect(start - 5., 460., w + 10., 26.),
                [alpha(NIGHT, 224); 4],
                5.,
            );
            u.text(start + 5., 473., 254., &odds, LABEL, 15., GOLD, LEFT);
            u.body(start + 271., 473., w - 276., &risk, 16., WHITE);
            if space > 150. {
                u.label(x, 503., space, "Auto", GOLD);
                u.prose(
                    rect(x, 515., space.min(340.), 61.),
                    "Skip the throw and your party resumes attacking.",
                    16.5,
                    WHITE,
                );
            }
        }
        return;
    }
    if space > 235. {
        if let Some(tip) = strike_advice(&s.game, c) {
            let w = space.min(465.);
            u.label(x, 487., w, "Catch range   /   Optional Strike", GOLD);
            u.prose(rect(x, 501., w, 44.), &tip, 17.4, WHITE);
            if !t.parried {
                u.body(
                    x,
                    560.,
                    w,
                    "Parry as the rings meet to halve a blow.",
                    17.,
                    PALE,
                );
            }
            return;
        }
        let message = match t.phase {
            Phase::Trail { .. }
                if t.fork_left().is_some() && !t.has_stop() && t.path().is_none() =>
            {
                "Let Auto lead or steer to change your route on the map. There’s no gathering stop on this stretch."
            }
            Phase::Trail { .. } if t.jump_window().is_some() => {
                "Jump the branch for one extra brass. Your party passes safely if you leave it to Auto."
            }
            Phase::Trail { .. } if t.guided => {
                "Each shield shows what the lantern added. Guard absorbs damage before HP in the next fight."
            }
            Phase::Trail { remaining } if remaining < t.forest[t.step].ticks / 4 => {
                "The lantern has passed. Your party attacks automatically when the fight begins."
            }
            Phase::Trail { .. }
                if jump_display_age(t).is_some() || t.jump_start.is_some_and(|a| a > t.tick) =>
            {
                if t.has_stop() {
                    "Gather next. You can light the lantern after gathering."
                } else {
                    "Light the lantern on gold after landing for up to 8 Guard each."
                }
            }
            Phase::Trail { .. } => {
                "Light the lantern when the ring turns gold. Each living ally can gain up to 8 Guard, to a limit of 60."
            }
            Phase::Fight if t.weak_for > 0 && t.cooldown > 0 => {
                "The snare is resetting. Your party holds fire, but the enemy can still hit you."
            }
            Phase::Fight
                if t.helped
                    && !t.window_seen
                    && s.game.trips == 1
                    && t.route == Route::FirstLight
                    && t.depth() == 1 =>
            {
                if t.parried {
                    "Strike used. If a catch opens, throw early or wait for peak odds."
                } else {
                    "Strike used. Parry to soften the next hit. If a catch opens, throw early or wait for peak odds."
                }
            }
            Phase::Fight if t.weak_for > 0 => {
                "The party holds its attacks. Catch now or let the fight resume. The enemy can still hit you."
            }
            Phase::Fight if t.window_seen && t.parried => {
                "The opening has closed. Your party keeps fighting."
            }
            Phase::Fight if t.window_seen => {
                "The opening has closed. Your party keeps fighting. Parry on the next beat to halve the blow."
            }
            Phase::Fight if t.helped && t.parried => "Your party attacks on Auto.",
            Phase::Fight if t.helped => {
                "Your party attacks on Auto. Parry as the two rings meet to halve a blow."
            }
            Phase::Fight if t.parried => "Your party attacks on Auto. Strike once to help.",
            Phase::Fight => {
                "Your party attacks on Auto. Strike once to help. Parry as the two rings meet to halve a blow."
            }
            _ if t.at_exit(c) => "Auto brings back half. Retreat to bring back every find.",
            _ if t.route == Route::FirstLight => {
                "The wood goes deeper. Retreat before you fall to bring home everything."
            }
            _ => "Your party keeps its wounds and finds for the next fight.",
        };
        u.label(x, 487., space, "Optional actions", GOLD);
        u.prose(rect(x, 501., space.min(465.), 68.), message, 17.4, WHITE);
    }
}

/// All travel and reward views use the same meter and simulation clock.
fn progress(u: &Pad, c: &Data, t: &Expedition) {
    let left = u.left();
    let width = u.right_edge() - left;
    let y = u.viewport.top() + 13.;
    let f = t.floor_fraction(c) as f32;
    let x = left + width * f;
    let r = rect(left, y - 2.2, width, 4.4);
    u.flat(r.expand(2.), alpha(NIGHT, 213));
    u.bar(r, f, MINT);
    // The clearing is before its exit. Leave the boss icon exposed while
    // the party is on it, instead of covering it with the moving diamond.
    for i in 0..t.stages(c) {
        let point = left + width * t.encounter_pip(c, i) as f32;
        let here = t.step == i && t.phase == Phase::Fight;
        let reached = point <= x;
        if let Some(boss) = t.landmark(c, i) {
            let col = if here {
                GOLD
            } else if reached {
                MINT
            } else if boss == Chest::Vesper {
                Ink::from_rgb(232, 173, 255)
            } else {
                ROSE
            };
            u.dot(point, y, 12.8, NIGHT);
            u.ring(point, y, 11.5, if here { 2. } else { 1. }, col);
            u.mark(
                if boss == Chest::Vesper {
                    "vesper"
                } else {
                    "fatal"
                },
                point,
                y,
                17.,
                col,
            );
        } else {
            u.gem(point, y, 7.2, NIGHT);
            u.gem(point, y, 4.5, if reached { GOLD } else { PALE });
        }
        if here {
            u.ring(
                point,
                y,
                if t.landmark(c, i).is_some() { 13. } else { 9. },
                1.4,
                WHITE,
            );
            u.gem(point, y + 16., 3.6, GOLD);
        }
    }
    u.gem(left + width, y, 5., PALE);
    if t.phase != Phase::Fight {
        u.dot(x, y, 7., alpha(GOLD, 71));
        u.gem(x, y, 4.5, WHITE);
    }
}

/// Offer the last foe's range early only when every living target shares it.
/// With one left, compare the current Strike to the exact integer threshold.
fn catch_range(t: &Expedition, c: &Data) -> String {
    let threshold = t.catch_limit(c, t.target_rank());
    if t.remaining_enemies() > 1 {
        let shared = (0..t.approach().bodies())
            .all(|r| !t.enemy_alive(r) || t.catch_limit(c, r) == threshold);
        return if shared && threshold > 1 {
            format!("Last foe · Catch at 1–{threshold} HP")
        } else {
            "Weaken the last one to catch".into()
        };
    }
    match t.strike_remainders() {
        Some((0, _)) => "Strike wins without a catch".into(),
        Some((now, 0)) if now <= threshold => "Early Strike opens a catch".into(),
        Some((_, 0)) => "Timed Strike ends the fight".into(),
        _ if threshold == 0 => "No catch range".into(),
        _ if threshold == 1 => "Catch at 1 HP".into(),
        Some((now, _)) if now <= threshold => {
            // Keep the outcome at full size beside the throw badge.
            if threshold < 100 {
                format!("Catch 1–{threshold} HP · Strike leaves {now}")
            } else {
                format!("Strike opens catch · {now} HP")
            }
        }
        Some((_, timed)) if timed <= threshold => "Timed Strike opens a catch".into(),
        _ => format!("Catch at 1–{threshold} HP"),
    }
}

fn headline(u: &mut Pad, s: &Play, t: &Expedition) {
    let c = &s.data;
    let x = u.left();
    let route = &c.road.routes[&t.route];
    // The pause panel owns this space until play resumes.
    if !s.game.paused
        && s.game.rescue_due
        && t.step == 0
        && t.depth() == 1
        && (t.path().is_none() || (t.fork_left().is_none() && t.wins == 0))
    {
        let won = t.wins > 0;
        let color = if won { MINT } else { GOLD };
        // The mixed seam uses the left timing ring for both ore and mint.
        // Give it the entire row, including the lead-in and result.
        let y = if won {
            342.
        } else if matches!(t.phase, Phase::Forage { .. }) {
            274.
        } else {
            200.
        };
        let r = rect(x - 6., y, 236., 80.);
        u.grad(r, [alpha(NIGHT, 194); 4], 4.);
        u.mark("heart", x + 11., y + 20., 17., color);
        u.label(
            x + 28.,
            y + 20.,
            192.,
            if won {
                "Two lives saved"
            } else {
                "Two travellers"
            },
            color,
        );
        u.prose(
            rect(x + 5., y + 33., 218., 44.),
            if won {
                "They’re safe. They’ll meet you by the pond."
            } else {
                "Clear the path to get them home safely."
            },
            16.,
            WHITE,
        );
    }
    u.icon("gate", x + 10., 37., 19.);
    let place = if t.survey.is_some() {
        format!(
            "{}    /    Level {}",
            first_light::Floor::terrain(t.depth()),
            t.depth()
        )
    } else {
        route.title.clone()
    };
    u.label(x + 28., 37., 222., &place, GOLD);
    let name = if t.walks_dial() && t.step == 1 && matches!(t.phase, Phase::Trail { .. }) {
        "Bridge to the high dial"
    } else if matches!(t.phase, Phase::Forage { .. }) {
        t.stop_name()
    } else {
        &t.wave(c).name
    };
    u.body(x, 62., 254., name, 22., WHITE);
    let mut jx = x + 7.;
    // Keep the next encounter aligned with its marker on the progress bar.
    for j in 0..t.stages(c) {
        if j > 0 {
            u.line(jx - 24., 88., jx, 88., alpha(PALE, 143), 0.8);
        }
        if let Some(boss) = t.landmark(c, j) {
            u.mark(
                if boss == Chest::Vesper {
                    "vesper"
                } else {
                    "fatal"
                },
                jx,
                88.,
                18.,
                if j < t.step { MINT } else { GOLD },
            );
        } else {
            u.gem(
                jx,
                88.,
                if j == t.step { 5.4 } else { 3.6 },
                if j < t.step {
                    MINT
                } else if j == t.step {
                    GOLD
                } else {
                    alpha(WHITE, 120)
                },
            );
        }
        jx += 24.;
    }
    u.text(
        jx,
        88.,
        125.,
        &match t.landmark(c, t.step) {
            Some(Chest::Dragon) => "Mini-boss".to_owned(),
            Some(Chest::Vesper) => "Boss".to_owned(),
            _ => format!("Section {} / {}", t.step + 1, t.stages(c)),
        },
        LABEL,
        14.,
        PALE,
        LEFT,
    );
    if t.survey.is_some() {
        u.text(
            x,
            111.,
            255.,
            &if t.depth() % 3 == 1 && c.road.leaders.is_some() {
                format!("{} won   /   Mini-boss on floor {}", t.wins, t.depth() + 1)
            } else if t.depth() % 3 == 2 && c.road.leaders.is_some() {
                format!("{} won   /   Boss on floor {}", t.wins, t.depth() + 1)
            } else {
                format!("{} won   /   Next floor {}", t.wins, t.depth() + 1)
            },
            LABEL,
            14.,
            PALE,
            LEFT,
        );
    }
    if t.route == Route::FirstLight
        && !s.game.proof_of_path
        && !s
            .game
            .other_traveller()
            .is_some_and(|p| s.game.needs_to_listen(p))
        && let Some(first) = s.game.first_companion
        && t.party.iter().any(|a| a.actor == first)
    {
        let (object, receiver) = if first == Person::Venn {
            ("Blue flame", "Nella")
        } else {
            ("Missing turn", "Venn")
        };
        let earned = t.wins >= t.stages(c) as u32;
        let n = if earned {
            format!("{object} for {receiver}  ·  Found")
        } else {
            format!("{object} for {receiver}  ·  {}/{}", t.wins, t.stages(c))
        };
        let tint = if earned { MINT } else { GOLD };
        u.across(rect(x - 9., 125., 256., 26.), alpha(NIGHT, 219), CLEAR);
        u.mark("heart", x + 7., 138., 14., tint);
        u.label(x + 21., 138., 215., &n, tint);
    }
    if matches!(t.phase, Phase::Crossing { .. }) {
        return;
    }
    let rx = u.right_edge();
    let x = rx - 207.;
    // The progress diamond can sit under the clock on a late boss.
    u.label(
        x,
        45.,
        88.,
        if s.game.paused { "Paused" } else { "Auto" },
        MINT,
    );
    u.text(
        rx,
        45.,
        115.,
        &format!("{}     ×{}", seconds(t.tick), s.rate),
        BODY,
        20.,
        WHITE,
        RIGHT,
    );
    let risk = if matches!(t.phase, Phase::Wax { .. }) {
        "Loose wax stays behind"
    } else {
        "Keep all or risk finds and catches"
    };
    u.text(rx, 67., 211., risk, SANS, 14.5, PALE, RIGHT);
    if t.phase != Phase::Fight {
        return;
    }
    let e = t.enemy(c);
    let count = t.approach().bodies();
    let title = if count > 1 {
        format!("{}   ·   {} left", e.name, t.remaining_enemies())
    } else {
        e.name.clone()
    };
    let n = u.text(513., 36., 342., &title, CAPS, 25., WHITE, MID);
    u.seal(&e.avatar, 490. - n * 0.5, 36., 34.);
    u.text(
        520. + n * 0.5,
        36.,
        54.,
        &format!("Lv {}", t.enemy_level()),
        LABEL,
        15.,
        GOLD,
        LEFT,
    );
    let rank = t.target_rank();
    let health = t.enemy_health(rank);
    let limit = t.enemy_limit(rank);
    if count > 1 {
        draw_hostiles(u, t);
    } else {
        let bar = rect(304., 59., 416., 8.);
        u.flat(bar.expand(2.), alpha(NIGHT, 200));
        u.bar(
            bar,
            ratio(t.foe_hp, t.foe_max),
            if t.snare_peak(c) {
                GOLD
            } else if t.can_catch() {
                MINT
            } else {
                RED
            },
        );
        for k in 1..4 {
            let x = bar.left() + k as f32 * bar.width() * 0.25;
            u.line(x, 59., x - 3., 67., NIGHT, 1.);
        }
        for x in [bar.left(), bar.right()] {
            u.gem(x, 63., 6., GOLD);
            u.gem(x, 63., 4., NIGHT);
            u.gem(x, 63., 2., GOLD);
        }
        let limit = c.road.catch_below;
        let threshold = bar.left() + bar.width() * limit as f32 / 100.;
        if !t.window_seen || t.weak_for > 0 {
            u.line(threshold, 56., threshold, 70., MINT, 1.8);
            u.flat(rect(bar.left(), 66., threshold - bar.left(), 2.3), MINT);
        }
    }
    // An actionable last tick still has time left on the clock.
    let seconds_left = |ticks: u32| (ticks * 10).div_ceil(s.rate * HZ) as f32 / 10.;
    let lethal = t.too_frail_to_catch(c);
    let (text, tone) = if t.weak_for > 0 {
        if t.cooldown > 0 {
            ("Snare resetting".to_owned(), PALE)
        } else if t.snare_peak(c) {
            (
                format!("Peak catch   ·   {}% chance", t.snare_chance(c)),
                GOLD,
            )
        } else if t.weak_for > c.road.catch_time * HZ / 2 {
            (
                format!(
                    "Catch open   ·   Peak in {:.1}s",
                    seconds_left(t.weak_for - c.road.catch_time * HZ / 2)
                ),
                MINT,
            )
        } else {
            (
                format!("Last chance   ·   {:.1}s", seconds_left(t.weak_for)),
                MINT,
            )
        }
    } else if lethal {
        ("No catch   ·   Every hit is lethal".to_owned(), PALE)
    } else if t.window_seen {
        ("Catch closed".to_owned(), PALE)
    } else {
        (catch_range(t, c), PALE)
    };
    // A parked hand can obscure the attack countdown and the second
    // catch readout at once. Keep one quiet rim around the live strip.
    u.timing_ink.push(rect(280., 54., 464., 71.));
    u.flat(rect(380., 97., 264., 26.), alpha(NIGHT, 193));
    u.mark("net", 397., 110., 18., tone);
    if s.game.paused || !t.can_catch() {
        // A forecast about Strike is not an invitation to press Catch.
        u.text(520., 110., 229., &text, LABEL, 14.2, tone, MID);
    } else {
        if u.controller {
            super::pointer::badge(u, pos2(625., 110.), "X", true);
        } else {
            u.keycap("C", 612., 110., t.snare_peak(c));
        }
        u.text(508., 110., 201., &text, LABEL, 14.2, tone, MID);
    }
    let mark = e.aim(t.turn);
    let surge = mark == first_light::Mark::Sweep;
    let (name, pierces) = t.enemy_move(c);
    // The selected target and the next attacker may be different. Neither
    // the attacker's number nor a primed defense replaces the attack.
    let mut action = if count > 1 {
        format!("{} › {name}", t.next_attacker() + 1)
    } else {
        name.to_owned()
    };
    if pierces && !surge {
        action.push_str(" · Pierce");
    } else if count == 1 && !e.beats.is_empty() && !surge {
        action.push_str(" · ");
        action.push_str(mark.label());
    }
    if t.flash_stops_next(c) {
        action.push_str(" · Flash stops it");
    } else {
        if t.parried {
            action.push_str(" · Parry set");
        }
        if t.interrupt {
            action.push_str(" · Flash waits");
        }
    }
    let target = if count > 1 {
        format!("{}  ·  ", rank + 1)
    } else {
        String::new()
    };
    // The same row can cross sunlit grass and deep shade during an attack.
    // Keep the entire line on one surface, including the number and clock.
    let shade = alpha(NIGHT, if surge { 245 } else { 232 });
    u.flat(rect(299., 74., 426., 23.), shade);
    u.across(rect(283., 74., 16., 23.), Ink::TRANSPARENT, shade);
    u.across(rect(725., 74., 16., 23.), shade, Ink::TRANSPARENT);
    u.text(
        512.,
        85.,
        420.,
        &format!(
            "{target}{health} / {limit} HP   ·   {action}   {:.1} s",
            seconds_left(t.attack_in)
        ),
        LABEL,
        15.,
        if surge { ROSE } else { WHITE },
        MID,
    );
}
/// Constant slots link the order of the pack to its on-field marks.
/// A fallen enemy leaves an empty slot, never a renumbered survivor.
fn draw_hostiles(u: &Pad, t: &Expedition) {
    let n = t.approach().bodies();
    let w = 426. / f32::from(n);
    for i in 0..n {
        let left = 301. + w * f32::from(i);
        let hp = t.enemy_health(i);
        let active = i == t.target_rank();
        let ink = if hp == 0 {
            alpha(PALE, 130)
        } else if active {
            GOLD
        } else {
            WHITE
        };
        let bg = rect(left, 50., w - 4., 24.);
        u.grad(bg, [alpha(NIGHT, 225); 4], 3.);
        u.text(
            left + 10.,
            59.,
            16.,
            &format!("{}", i + 1),
            LABEL,
            13.,
            ink,
            MID,
        );
        let value = if hp == 0 {
            "–".to_owned()
        } else {
            hp.to_string()
        };
        u.text(left + w - 9., 59., w - 27., &value, LABEL, 13.6, ink, RIGHT);
        u.bar(
            rect(left + 3., 68., w - 10., 3.5),
            ratio(hp, t.enemy_limit(i)),
            if active { GOLD } else { RED },
        );
        if let Some(pos) = u.enemies.get(&i)
            && hp > 0
            && pos.x > u.left()
            && pos.x < u.right_edge()
            && (146.0..430.0).contains(&pos.y)
        {
            u.gem(pos.x, pos.y - 15., 12., alpha(NIGHT, 221));
            u.text(
                pos.x,
                pos.y - 15.,
                17.,
                &format!("{}", i + 1),
                LABEL,
                13.8,
                ink,
                MID,
            );
            u.bar(
                rect(pos.x - 18., pos.y - 4., 36., 3.),
                ratio(hp, t.enemy_limit(i)),
                if active { GOLD } else { RED },
            );
        }
    }
}
fn footer(u: &mut Pad, s: &Play, t: &Expedition) {
    let a = u.left();
    u.rule(a, 585., u.right_edge() - a);
    u.link(a, 607., 131., "J", "Field guide", Go(Journal));
    u.link(
        a + 140.,
        607.,
        124.,
        "V",
        &format!("Speed  ×{}", s.rate),
        Action::Faster,
    );
    u.link(
        a + 273.,
        607.,
        166.,
        "Space",
        if s.game.paused && t.fork_left().is_some() {
            "Resume timer"
        } else if s.game.paused {
            "Resume"
        } else if t.phase == Phase::Fight && t.has_boon(Boon::Pursuit) {
            "Pause / Details"
        } else if t.fork_left().is_some() && t.path().is_none() {
            "Pause to read"
        } else if matches!(t.phase, Phase::Crossing { .. }) {
            "Hold report"
        } else {
            "Pause"
        },
        Do(Cmd::Pause),
    );
    u.link(
        a + 451.,
        607.,
        148.,
        "B",
        &format!("Repeat  {}", tick(t.repeats)),
        Do(Cmd::Repeat(!t.repeats)),
    );
    let (x, y) = if matches!(t.phase, Phase::Crossing { .. }) {
        // The first companion's task moves Bag down by one row.
        // Leave the same seven-unit gap before the report's retreat action.
        (a, super::exchange::field_bag_y(&s.game, t) + 21.)
    } else {
        (u.right_edge() - 207., 84.)
    };
    retreat(u, x, y);
}

/// Count actual units on the trail, excluding both home stock and any
/// pending offer. Brass gets its own column and catches live outside Stacks.
fn pack_totals(t: &Expedition) -> [u64; 3] {
    let brass = u64::from(t.pack.get("brass").copied().unwrap_or(0));
    let units: u64 = t.pack.values().map(|&n| u64::from(n)).sum();
    [units - brass, brass, t.catches.len() as u64]
}

fn pack_strip(u: &Pad, t: &Expedition, x: f32, y: f32) {
    // A full name per stack shrinks to a few pixels on long climbs. The
    // existing Bag control opens the itemized view and returns to this panel.
    u.label(
        x,
        y,
        438.,
        "This climb    /    Open Bag for item details",
        GOLD,
    );
    let row = rect(x, y + 12., 438., 39.);
    u.flat(row, alpha(NAVY, 193));
    for (i, (name, amount)) in ["Items", "Brass", "Catches"]
        .into_iter()
        .zip(pack_totals(t))
        .enumerate()
    {
        let r = super::system::cell(row, 3, i);
        if i > 0 {
            u.line(
                r.left() - 3.,
                r.top() + 6.,
                r.left() - 3.,
                r.bottom() - 6.,
                alpha(PALE, 64),
                1.,
            );
        }
        let (cx, cy) = (r.left() + 19., r.center().y);
        match i {
            0 => u.mark("bag", cx, cy, 21., PALE),
            1 => u.icon("coin", cx, cy, 21.),
            _ => u.mark("net", cx, cy, 21., MINT),
        }
        u.label(cx + 17., cy - 8., r.width() - 40., name, PALE);
        u.text(
            cx + 17.,
            cy + 8.,
            r.width() - 40.,
            &amount.to_string(),
            LABEL,
            17.,
            WHITE,
            LEFT,
        );
    }
}

fn half_share(pack: &Stacks) -> [u64; 2] {
    let mut kept = [0; 2];
    for (item, n) in pack {
        kept[usize::from(item == "brass")] += u64::from(n / 2);
    }
    kept
}

fn retreat_note(phase: &Phase, offer_count: u32) -> String {
    match phase {
        Phase::Offer { .. } => return format!(
            "Auto picks one random offer (×{offer_count}) to add to this pack. Keep all finds and catches."
        ),
        Phase::Wax { .. } => "Leave the loose wax behind. Keep all the items and creatures already in your pack.",
        Phase::Fight => "End the fight and take every find and catch home.",
        Phase::Crossing { .. } => "This encounter is over. Take its rewards home with the rest of your haul.",
        Phase::Trail { .. } | Phase::Forage { .. } => "End the climb and bring home every item and creature collected so far.",
    }.to_owned()
}

/// A modal holds only the view clock. Back restores the exact pause state.
/// Returning from the receipt cannot accidentally cash out a live trip.
pub(super) fn leave(u: &mut Pad, s: &Play) {
    let t = s.game.expedition.as_ref();
    let report = s.game.reading;
    let home = if s.game.built(Project::Home) {
        "Lantern Ward"
    } else {
        "the meadow"
    };
    u.shade(133);
    let lift = if t.is_some() { 92. } else { 0. };
    let r = rect(258., 143. - lift, 508., 353. + lift);
    u.vertical(r, alpha(NAVY, 248), alpha(NIGHT, 249));
    u.edge(r, alpha(GOLD, 172), 1.);
    u.seal("gate", 310., 192. - lift, 52.);
    u.label(
        355.,
        177. - lift,
        340.,
        if report {
            "Expedition report"
        } else if t.is_some_and(|t| t.repeats) {
            "Retreat stops repeat climbs"
        } else {
            "Expedition on hold"
        },
        GOLD,
    );
    u.title(
        354.,
        205. - lift,
        375.,
        &if report {
            format!("Return to {home}?")
        } else {
            "Retreat now?".into()
        },
        31.,
    );
    u.rule(289., 237. - lift, 446.);
    if let Some(t) = t {
        u.prose(
            rect(291., 248. - lift, 439., 47.),
            &retreat_note(&t.phase, s.data.road.offer_count),
            18.,
            WHITE,
        );
        pack_strip(u, t, 291., 300. - lift);
        // Compare this pack only. A pending offer, future city income and
        // unrolled catches cannot be included in a guaranteed total.
        let [items, brass] = half_share(&t.pack);
        let unit = if items == 1 { "item" } else { "items" };
        let (when, rule) = if t.at_exit(&s.data)
            && matches!(
                t.phase,
                Phase::Crossing { .. } | Phase::Wax { .. } | Phase::Offer { .. }
            ) {
            (
                "At the exit",
                "Finish the route with half of each stack, rounded down. Keep every catch.",
            )
        } else {
            (
                "After a fall",
                "Keep half of each stack, rounded down. Each catch has a 50% chance to escape.",
            )
        };
        u.text(
            291.,
            280.,
            438.,
            &format!("{when}    /    {items} {unit} and {brass} brass from this pack"),
            SANS,
            17.,
            GOLD,
            LEFT,
        );
        u.prose(rect(291., 296., 439., 52.), rule, 18., WHITE);
    } else {
        u.prose(
            rect(291., 256., 439., 65.),
            "Your haul is settled. Returning stops any repeat. Choose Last battle log at home to read this fight again.",
            19.,
            WHITE,
        );
    }
    u.cmd(
        294.,
        363.,
        426.,
        "E",
        if report {
            "Return home"
        } else {
            "Retreat · Keep all"
        },
        true,
        Do(if report { Cmd::Dismiss } else { Cmd::Retreat }),
    );
    u.cmd(
        294.,
        420.,
        426.,
        "Esc",
        if report {
            "Keep reading"
        } else if s.game.paused {
            "Stay paused"
        } else {
            "Keep climbing"
        },
        false,
        Action::Back,
    );
}

pub(super) fn retreat(u: &mut Pad, x: f32, y: f32) {
    let area = rect(x, y, 207., 33.);
    let hot = u.hit(area, "R", Go(Leave));
    u.across(area, alpha(NIGHT, 234), alpha(NAVY, 237));
    u.edge(area, if hot { MINT } else { alpha(GOLD, 177) }, 1.);
    if u.controller {
        super::pointer::badge(u, pos2(x + 18., y + 16.5), "B", false);
    } else {
        u.keycap("R", x + 5., y + 16.5, hot);
    }
    let reserve = u.reserve(area);
    u.mark("gate", x + 44., y + 16.5, 17., GOLD);
    u.text(
        x + 59.,
        y + 16.5,
        141. - reserve,
        "Review retreat",
        LABEL,
        15.7,
        if hot { GOLD } else { WHITE },
        LEFT,
    );
    u.tip("Retreat", "Review your pack. Go back or keep every find.");
}

/// Keep the ring and its caption clear of the catch threshold above them.
/// The same projected positions reserve space for floating combat results.
#[derive(Clone, Copy)]
struct Rings {
    parry: egui::Pos2,
    strike: egui::Pos2,
}
impl Rings {
    fn at(left: f32, right: f32, ally: egui::Pos2, foe: egui::Pos2, boss: bool) -> Self {
        let strike = if boss {
            pos2((foe.x - 162.).clamp(527., right - 84.), 272.)
        } else {
            pos2(
                foe.x.clamp(604., right - 84.),
                (foe.y - 65.).clamp(183., 278.),
            )
        };
        // At the top of the screen the net sits at 380..644 and the
        // wallet runs 180 units from the left inset. Stay between them.
        let y = (ally.y - 47.).clamp(145., 265.);
        let x = if y < 183. {
            ally.x.clamp(left + 265., 317.)
        } else {
            ally.x.clamp(left + 86., 419.0_f32.min(strike.x - 166.))
        };
        Self {
            parry: pos2(x, y),
            strike,
        }
    }
    fn projected(u: &Pad, c: &Data, t: &Expedition) -> Self {
        let foe = u.anchors.get(&None).copied().unwrap_or(pos2(677., 237.));
        let ally = t
            .next_target(c)
            .and_then(|id| u.anchors.get(&Some(id)).copied())
            .unwrap_or(pos2(343., 232.));
        // Mirror the controls with the threat. The registered action,
        // floating numbers and glyph follow the same projected anchor.
        use first_light::ArrivalSide::*;
        if t.foe_key(c) == "marrow" {
            let left = t.approach() == Left;
            return Self {
                strike: pos2(if left { 178. } else { 846. }, 189.),
                parry: pos2(if left { 753. } else { 271. }, 154.),
            };
        }
        if (t.party.iter().any(|f| f.hp > 0 && f.talent.is_some())
            || !t.enemy(c).beats.is_empty()
            || matches!(t.foe_key(c), "skimmer" | "rime" | "dial"))
            && matches!(t.approach(), Left | Right | Surprise)
        {
            // Wings, tall ears, antlers and the Hoursmith's plumed helm
            // occupy the usual prompt band.
            let l = (u.left() + 95.).max(12.);
            let r = (u.right_edge() - 95.).min(1012.);
            let (strike, parry) = if t.approach() == Right {
                (r, l)
            } else {
                (l, r)
            };
            return Self {
                strike: pos2(strike, 223.),
                parry: pos2(parry, 223.),
            };
        }
        match t.approach() {
            Left | Surprise => {
                let strike_x = if t.landmark(c, t.step).is_some() {
                    foe.x + 162.
                } else {
                    foe.x
                };
                // Mirror the high parry lane. A full pulse reaches 56 units
                // each way. Keep it between the catch band and Retreat.
                let y = (ally.y - 76.).clamp(150., 222.);
                let x = if y < 183. {
                    ally.x.clamp(707., u.right_edge() - 265.)
                } else {
                    ally.x.clamp(613., u.right_edge() - 86.)
                };
                return Self {
                    strike: pos2(
                        strike_x.clamp(u.left() + 87., 440.),
                        (foe.y - 67.).clamp(187., 259.),
                    ),
                    parry: pos2(x, y),
                };
            }
            Front => {
                return Self {
                    strike: pos2(313., 179.),
                    parry: pos2(717., 179.),
                };
            }
            Circle | Pincer => {
                return Self {
                    // Keep both wings of a surrounding group clear and stay
                    // beneath the bag. Cap the reach on very wide monitors.
                    strike: pos2((u.right_edge() - 95.).min(1012.), 223.),
                    parry: pos2((u.left() + 95.).max(12.), 223.),
                };
            }
            Right => {}
        }
        Self::at(
            u.left(),
            u.right_edge(),
            ally,
            foe,
            t.landmark(c, t.step).is_some(),
        )
    }
    fn reserve(self, blocked: &mut Vec<egui::Rect>) {
        for p in [self.parry, self.strike] {
            blocked.push(rect(p.x - 79., p.y - 56., 158., 111.));
        }
    }
}

/// Try the near flank first. Extra lines stack away from newer events.
/// Keep the entire label in the field and clear of other feedback.
fn feedback_slot(
    field: egui::Rect,
    busy: &[egui::Rect],
    at: egui::Pos2,
    foe: bool,
    width: f32,
) -> Option<egui::Rect> {
    let side = if foe { 1. } else { -1. };
    let half = width * 0.5;
    for distance in [83.0_f32, 158., -83., -158., 0.] {
        let x = (at.x + side * (distance + half * distance.signum()))
            .clamp(field.left() + half, field.right() - half);
        for dy in [
            0., 27., -27., 54., -54., 81., -81., 108., -108., 135., -135., 162., -162., 189., -189.,
        ] {
            let y = (at.y + dy).clamp(field.top() + 11., field.bottom() - 11.);
            let candidate = rect(x - half, y - 11., width, 22.);
            let safe = candidate.expand(2.);
            if !busy.iter().any(|other| other.intersects(safe)) {
                return Some(candidate);
            }
        }
    }
    None
}

fn impact(u: &Pad, s: &Play, t: &Expedition) {
    let c = &s.data;
    // No camera shake. A hit that was fully absorbed has its own gold label.
    if let Some(h) = t
        .cues
        .iter()
        .find(|h| matches!(h.effect, FieldEffect::Harm(1..)))
    {
        let age = t.tick.saturating_sub(h.at);
        if age < 28 {
            let v = u.viewport;
            let tint = alpha(RED, (112. * (1. - age as f32 / 28.).powi(2)) as u8);
            u.across(
                rect(v.left(), v.top(), v.width() * 0.18, v.height()),
                tint,
                CLEAR,
            );
            u.across(
                rect(
                    v.right() - v.width() * 0.18,
                    v.top(),
                    v.width() * 0.18,
                    v.height(),
                ),
                CLEAR,
                tint,
            );
            u.vertical(rect(v.left(), v.top(), v.width(), 84.), tint, CLEAR);
            u.vertical(
                rect(v.left(), v.bottom() - 90., v.width(), 90.),
                CLEAR,
                tint,
            );
        }
    }
    if t.cues.is_empty() {
        return;
    }
    let mut rows = std::collections::BTreeMap::<_, u32>::new();
    let field = rect(u.left(), 130., u.right_edge() - u.left(), 297.);
    let mut blocked = Vec::with_capacity(24);
    if t.phase == Phase::Fight {
        Rings::projected(u, c, t).reserve(&mut blocked);
        if t.has_boon(Boon::Pursuit) {
            blocked.push(rect(u.right_edge() - 349., 350., 349., 87.));
        }
        blocked.push(rect(u.left() - 2., 121., 251., 69.));
        if s.game.rescue_due && t.step == 0 && t.depth() == 1 {
            blocked.push(rect(u.left() - 6., 200., 236., 80.));
        }
        for pos in u.anchors.values() {
            blocked.push(rect(pos.x - 46., pos.y - 9., 92., 116.));
        }
    }
    for cue in &t.cues {
        let projected = if cue.target.is_none() {
            u.enemies.get(&cue.foe)
        } else {
            u.anchors.get(&cue.target)
        };
        let Some(pos) = projected else {
            continue;
        };
        let age = t.tick.saturating_sub(cue.at);
        let row = rows.entry((cue.target, cue.foe)).or_default();
        if age >= 60 || *row >= 3 {
            continue;
        }
        let (line, col) = match cue.effect {
            FieldEffect::Strike(a, n) => (
                format!("{}  ›  {n}", a.map(|p| c.name(p)).unwrap_or("Strike")),
                WHITE,
            ),
            FieldEffect::SnareFocus => ("Net centered!".into(), GOLD),
            FieldEffect::Echo(n) => (format!("Echo cut  +{n}"), MINT),
            FieldEffect::Seam(n) => (format!("Perfect  +{n}"), GOLD),
            FieldEffect::Harm(0) => ("Guarded".to_owned(), GOLD),
            FieldEffect::Harm(n) => (format!("−{n}"), ROSE),
            FieldEffect::Mend(n) => (format!("+{n}"), MINT),
            FieldEffect::Repel => ("Flash stopped it".into(), MINT),
            FieldEffect::Parry => ("Parry  ·  ½ hit".into(), GOLD),
            FieldEffect::Capture => ("Caught".into(), GOLD),
            FieldEffect::Slip => ("Slipped free".into(), ROSE),
        };
        let f = age as f32 / 60.;
        if matches!(
            cue.effect,
            FieldEffect::Seam(_)
                | FieldEffect::Echo(_)
                | FieldEffect::Parry
                | FieldEffect::Capture
                | FieldEffect::SnareFocus
                | FieldEffect::Strike(None, _)
        ) {
            let y = pos.y + 50.;
            u.ring(
                pos.x,
                y,
                33. + 60. * f.sqrt(),
                3. * (1. - f),
                alpha(GOLD, (210. * (1. - f)) as u8),
            );
            for i in 0..12 {
                let (a, b) = (i as f32 * std::f32::consts::TAU / 12. + f * 0.45).sin_cos();
                let r = 42. + 95. * f.sqrt();
                u.gem(
                    pos.x + r * a,
                    y + r * b,
                    (1. - f) * 5.,
                    if i % 2 == 0 { GOLD } else { MINT },
                );
            }
        }
        let at = pos2(pos.x, pos.y + 17. - 18. * f - *row as f32 * 27.);
        *row += 1;
        let line = match cue.target {
            Some(id) if t.party.len() > 1 => format!("{}  {line}", c.name(id)),
            _ => line,
        };
        let w = (line.chars().count() as f32 * 8. + 22.).clamp(53., 202.);
        let Some(region) = feedback_slot(field, &blocked, at, cue.target.is_none(), w) else {
            continue;
        };
        blocked.push(region);
        let egui::Pos2 { x, y } = region.center();
        let a = (255. * ((1. - f) * 4.).min(1.)) as u8;
        u.grad(region, [alpha(NIGHT, a.saturating_sub(39)); 4], 8.);
        u.text(x, y, w - 14., &line, LABEL, 16.5, alpha(col, a), MID);
    }
}

/// Pad and mouse use the same moving projected target. The ring closes on
/// the gold edge. Its hot key is also available without following the cursor.
struct Beat<'a> {
    key: &'a str,
    pad: &'a str,
    label: &'a str,
    phase: f32,
    ready: bool,
    action: Cmd,
    positive: bool,
    tint: Ink,
}
fn beat(u: &mut Pad, x: f32, y: f32, b: Beat) {
    let r = rect(x - 78., y - 28., 156., 81.);
    // Gold marks timing. The controller's blue X still means a throw is available.
    let lit =
        b.ready && (!matches!(b.action, Cmd::Assist | Cmd::Snare | Cmd::Parry) || b.tint == GOLD);
    let hot = b.ready && u.hit(r, b.key, Do(b.action));
    if b.ready {
        u.pin(None);
        // The beat already displays its binding. Keep the moving tip small over its caption.
        u.prompt(system::Prompt::Caption);
    }
    let tone = if b.positive {
        MINT
    } else if b.ready {
        b.tint
    } else {
        PALE
    };
    let phase = b.phase.clamp(0., 1.);
    let radius = 23. + phase * 29.;
    if b.ready {
        u.ring(x, y, 24.5, 5., alpha(tone, 86));
    }
    u.dot(x, y, 23., alpha(NIGHT, 208));
    u.ring(x, y, 23., if hot { 2.4 } else { 1.25 }, alpha(tone, 218));
    u.ring(
        x,
        y,
        radius,
        if b.ready { 2. } else { 1.1 },
        alpha(tone, 207),
    );
    for j in 0..4 {
        let (a, d) = (j as f32 * std::f32::consts::FRAC_PI_2 + phase * 0.6).sin_cos();
        u.gem(
            x + a * radius,
            y + d * radius,
            if b.ready { 3.25 } else { 2.15 },
            tone,
        );
    }
    if b.positive {
        u.mark("shield", x, y, 24., MINT);
    } else if u.controller {
        super::pointer::badge(u, pos2(x, y), b.pad, lit || b.pad == "X" && b.ready);
    } else {
        u.keycap(b.key, x - 12.5, y, lit);
    }
    let caption = rect(x - 77., y + 31., 154., 22.);
    // Reserve only the printed badge and label, never an extra hit area.
    u.timing_ink.push(rect(x - 20., y - 20., 40., 40.));
    u.timing_ink.push(caption.expand(1.5));
    u.grad(caption, [alpha(NIGHT, if hot { 251 } else { 223 }); 4], 7.);
    u.text(x, y + 41.5, 136., b.label, LABEL, 15.5, tone, MID);
}
fn junction(u: &mut Pad, s: &Play, t: &Expedition, left: u32, span: u32) {
    if super::window_roads::junction(u, s, t, left, span) {
        return;
    }
    let origin = u.waylight.unwrap_or(pos2(512., 204.));
    let y = origin.y.clamp(191., 274.);
    let auto = t.forest[t.step].branch();
    let x = origin.x.clamp(u.left() + 286., u.right_edge() - 286.);
    u.across(rect(x - 201., y - 61., 416., 33.), CLEAR, alpha(NIGHT, 211));
    u.across(rect(x - 201., y - 61., 416., 33.), alpha(NIGHT, 211), CLEAR);
    let gathering = t.has_stop();
    let exits = Turn::ALL.map(|way| t.fork_heading(way));
    let time = super::window_roads::turn_clock(s, left);
    let turn = auto.label().to_lowercase();
    let timer = if s.game.paused && !gathering {
        format!("Paused  ·  Same fight  ·  Auto {turn} in {time}")
    } else {
        let cue = if s.game.paused {
            "Paused"
        } else if gathering {
            "Choose a path"
        } else {
            "Same fight"
        };
        format!("{cue}    /    Auto turns {turn} in {time}")
    };
    u.text(x, y - 45., 386., &timer, LABEL, 18., WHITE, MID);
    u.bar(rect(x - 168., y - 29., 336., 2.), ratio(left, span), GOLD);
    // The party's local orientation. Show reachable exits and the default
    // route here, without asking for another floor in advance.
    let stem = y + 132.;
    u.dot(x, stem, 14., NIGHT);
    u.mark("gate", x, stem, 22., GOLD);
    for (way, exit) in Turn::ALL.into_iter().zip(exits) {
        let dx = way.delta() as f32;
        if exit.is_some() {
            let tone = if auto == way { GOLD } else { PALE };
            let junction = pos2(x, stem - 30.);
            let end = pos2(x + dx * 180., y + 55. + dx.abs() * 15.);
            for j in 0..12 {
                let pt = junction.lerp(end, j as f32 / 12.);
                u.dot(pt.x, pt.y, 3., alpha(NIGHT, 190));
                u.dot(pt.x, pt.y, if auto == way { 2. } else { 1.4 }, tone);
            }
            if gathering {
                u.mark(
                    if way == Turn::Right { "mint" } else { "ore" },
                    end.x,
                    end.y,
                    17.,
                    tone,
                );
            }
        }
    }
    u.line(x, stem - 30., x, stem - 14., GOLD, 2.);
    u.gem(x, stem - 30., 4., MINT);
    for (i, way) in Turn::ALL.into_iter().enumerate() {
        let dx = way.delta() as f32;
        let cx = x + dx * 180.;
        let cy = y + dx.abs() * 16. + 17.;
        let r = rect(cx - 85., cy - 34., 170., 68.);
        let open = exits[i].is_some();
        let hot = u.turn_hit(r, i, open);
        let lit = hot || way == auto;
        let ink = if hot {
            MINT
        } else if lit {
            GOLD
        } else {
            PALE
        };
        u.grad(r, [alpha(if hot { NAVY } else { NIGHT }, 231); 4], 5.);
        u.edge(
            r.shrink(2.),
            alpha(ink, if lit { 236 } else { 93 }),
            if lit { 1.35 } else { 0.7 },
        );
        u.turn_key(cx - 60., cy - 10., i, open, hot);
        if u.controller && open {
            u.reserve(r);
        }
        u.text(cx - 9., cy - 10., 67., way.label(), BODY, 22., WHITE, MID);
        let (ax, ay) = (cx + 34., cy - 10.);
        u.line(ax, ay + 7., ax, ay - 1., ink, 2.);
        let v = if dx == 0. {
            egui::vec2(0., -1.)
        } else {
            egui::vec2(dx, 0.)
        };
        let end = pos2(ax, ay - 1.) + v * 10.;
        u.line(ax, ay - 1., end.x, end.y, ink, 2.);
        for d in [-1., 1.] {
            let wing = end - v * 5. + v.rot90() * d * 5.;
            u.line(end.x, end.y, wing.x, wing.y, ink, 2.);
        }
        let automatic;
        let label = match exits[i] {
            None => "Cliff",
            Some(_) if gathering => way.harvest(),
            Some(heading) => {
                let bearing = ["North", "East", "South", "West"][usize::from(heading)];
                if way == auto {
                    automatic = format!("Auto  ·  {bearing}");
                    &automatic
                } else {
                    bearing
                }
            }
        };
        if open && gathering {
            u.harvest_icons(way, cx - 60., cy + 16.);
        }
        let (center, width) = if gathering {
            (cx + 6., 91.)
        } else {
            (cx, 150.)
        };
        u.text(center, cy + 16., width, label, LABEL, 15., ink, MID);
    }
    if s.game.paused {
        u.grad(rect(x - 190., 418., 380., 38.), [alpha(NIGHT, 224); 4], 6.);
        u.link(x - 178., 437., 185., "M", "Expedition map", Go(Chart));
        u.link(x + 14., 437., 164., "F1", "How to play", Go(Help));
    }
}
struct ForageFeedback {
    title: &'static str,
    iron: Option<String>,
    mint: Option<String>,
}
fn forage_feedback(t: &Expedition) -> ForageFeedback {
    let node = t.trail.last().unwrap();
    let (iron, mint) = node.supplies();
    let finished = node.collected;
    let title = if node.collected && iron + mint == 5 {
        "Rare haul    /    Five pieces!"
    } else if node.collected && node.extra_pick {
        "Gathered    /    Timed bonus"
    } else if node.collected {
        "Gathered    /    In the pack"
    } else if node.timed_pick {
        "On beat    /    Keep the rhythm"
    } else {
        "Gathering automatically"
    };
    let amount = |n: u32, ready: bool| {
        (n > 0).then(|| {
            if ready {
                format!("+{n}")
            } else {
                "…".to_owned()
            }
        })
    };
    ForageFeedback {
        title,
        iron: amount(iron, node.collected),
        mint: amount(mint, finished),
    }
}
fn forage(u: &mut Pad, t: &Expedition, left: u32) {
    let node = t.trail.last().unwrap();
    let feedback = forage_feedback(t);
    let ore = feedback.iron.is_some();
    let pair = ore && feedback.mint.is_some();
    let ink = if node.collected || node.timed_pick {
        MINT
    } else {
        GOLD
    };
    let x = u.viewport.center().x;
    let y = 115.;
    let r = rect(x - 202., y - 44., 404., 92.);
    u.grad(
        r,
        [
            alpha(NIGHT, 231),
            alpha(NAVY, 222),
            alpha(NIGHT, 235),
            alpha(NIGHT, 229),
        ],
        9.,
    );
    let elapsed = 2 * HZ - left;
    let beats = if node.verge.is_some() { 3 } else { 1 };
    let count = if node.verge.is_some() {
        (elapsed / 30).min(3)
    } else {
        u32::from(node.collected)
    };
    let touched = |i: u32| {
        node.verge
            .map_or(node.timed_pick, |v| v.taps & (1 << i) != 0)
    };
    let available = t.contact_window();
    // The number leads the tool stroke. Only the prior strokes have
    // settled, and an automatic impact is not a timed input.
    let heading;
    let title = if node.verge.is_some() && !node.collected {
        let cue = if touched(count) {
            "Timed"
        } else if available.is_some() {
            "Now"
        } else {
            "Get ready"
        };
        heading = format!("Swing {} of {beats}    /    {cue}", count + 1);
        &heading
    } else {
        feedback.title
    };
    u.text(
        x,
        y - 24.,
        355.,
        title,
        LABEL,
        18.,
        if available.is_some() { GOLD } else { ink },
        MID,
    );
    for (amount, symbol, name, color, direction) in [
        (
            feedback.iron,
            "ore",
            "Iron ore",
            Ink::from_rgb(174, 216, 255),
            -1.,
        ),
        (feedback.mint, "mint", "Lantern mint", MINT, 1.),
    ] {
        let Some(amount) = amount else { continue };
        let cx = if pair { x + direction * 96. } else { x };
        let r = rect(cx - 92., y - 7., 184., 37.);
        u.grad(
            r,
            [
                alpha(color, 39),
                alpha(color, 18),
                alpha(color, 25),
                alpha(color, 42),
            ],
            5.,
        );
        u.edge(r, alpha(color, 142), 1.);
        u.mark(symbol, cx - 70., y + 11., 28., color);
        u.text(cx - 50., y + 11., 105., name, BODY, 19., WHITE, LEFT);
        u.text(cx + 80., y + 11., 32., &amount, LABEL, 20., color, RIGHT);
    }
    u.bar(
        rect(x - 171., y + 37., 342., 3.),
        1. - ratio(left, HZ * 2),
        ink,
    );
    let bx = x + if ore { -235. } else { 235. };
    let by = 198.;
    if !node.collected {
        let ready = available.is_some();
        let tapped = touched(count);
        let phase = available.map_or(1. - ratio(elapsed % 30, 30), |(_, r, n)| ratio(r, n));
        let action = if pair && count == 0 || ore && !pair {
            "Mine now!"
        } else {
            "Cut mint now!"
        };
        beat(
            u,
            bx,
            by,
            Beat {
                key: "E",
                pad: "LT",
                label: if ready {
                    action
                } else if tapped {
                    "On beat!"
                } else {
                    "Get ready"
                },
                phase,
                ready,
                action: Cmd::Gather,
                positive: false,
                tint: if tapped { MINT } else { GOLD },
            },
        );
    }
    for i in 0..beats {
        let q = x + (i as f32 - (beats - 1) as f32 * 0.5) * 104.;
        let (word, tone) = if touched(i) {
            ("Timed", MINT)
        } else if i < count {
            ("Auto", PALE)
        } else if i > count {
            ("Next", PALE)
        } else if available.is_some() {
            ("Now", GOLD)
        } else {
            ("Wait", GOLD)
        };
        let slot = rect(q - 50., y + 49., 100., 23.);
        u.grad(slot, [alpha(NIGHT, 227); 4], 4.);
        if i == count {
            u.edge(slot.shrink(1.), tone, 1.);
        }
        u.text(
            q,
            y + 60.,
            87.,
            &format!("{}   {word}", i + 1),
            LABEL,
            15.,
            tone,
            MID,
        );
    }
    if count > 0 {
        let fade = ratio(
            elapsed.saturating_sub(if beats == 1 { HZ } else { count * 30 }),
            29,
        )
        .clamp(0., 1.);
        let tone = if touched(count - 1) { MINT } else { PALE };
        if fade < 1. {
            for j in 0..15 {
                let (a, b) = (j as f32 * 2.4).sin_cos();
                u.gem(
                    bx + a * (31. + fade * 56.),
                    by + b * (31. + fade * 46.) - fade * 38.,
                    (4. + fade * 2.) * (1. - fade),
                    tone,
                );
            }
        }
    }
    let label = if node.collected {
        let pieces = node.harvest.values().sum::<u32>();
        format!(
            "{}   ·   {pieces} {} packed   /   {}",
            node.timed_hits(),
            if pieces == 1 { "piece" } else { "pieces" },
            if t.guided {
                "The walk resumes automatically"
            } else {
                "Auto walks on   ·   Lantern next"
            }
        )
    } else if node.verge.is_some() {
        format!(
            "{} / 3 on beat    ·    First hit {}% chance of +1    ·    Each follow-up {}%    /    Up to 5 pieces",
            node.contacts(),
            Expedition::HARVEST_ODDS,
            Expedition::FOLLOW_ODDS
        )
    } else {
        "First hit    ·    65% chance of +1".into()
    };
    u.grad(
        rect(
            u.left() - 5.,
            434.,
            if node.collected { 568. } else { 735. },
            26.,
        ),
        [alpha(NIGHT, 211); 4],
        5.,
    );
    u.label(
        u.left() + 6.,
        447.,
        if node.collected { 546. } else { 713. },
        &label,
        MINT,
    );
}
/// A short, labelled iris during the actual input windows, drawn beneath
/// controls so the focus cue never dims the things the player needs to read.
fn focus_light(u: &Pad, s: &Play, t: &Expedition) {
    if s.game.paused || s.field_rate() >= f64::from(s.rate) {
        return;
    }
    let pace = if let Some((left, length)) = s.lantern_window(t) {
        ratio(left, length)
    } else if let Some((left, length)) = t.jump_window() {
        ratio(left, length)
    } else if let Some((left, length)) = t.fork_left() {
        ratio(left, length)
    } else if let Phase::Forage { remaining } = t.phase {
        ratio(remaining, HZ * 2)
    } else if let Some(q) = t.breaking_ground() {
        1. - q
    } else {
        return;
    };
    let f = (pace.min(1. - pace) * 10.).clamp(0., 1.);
    let vignette = alpha(Ink::from_rgb(25, 18, 35), (f * 202.) as u8);
    let v = u.viewport;
    let span = (v.width() * 0.19).min(236.);
    u.across(rect(v.left(), v.top(), span, v.height()), vignette, CLEAR);
    u.across(
        rect(v.right() - span, v.top(), span, v.height()),
        CLEAR,
        vignette,
    );
    u.vertical(rect(v.left(), v.top(), v.width(), 104.), vignette, CLEAR);
    u.vertical(
        rect(v.left(), v.bottom() - 158., v.width(), 158.),
        CLEAR,
        vignette,
    );
    let mid = v.center().y;
    for d in [-1., 1.] {
        let x = if d < 0. { v.left() } else { v.right() };
        for j in 0..23 {
            let step = (j as f32 * 0.535 + (1. - pace) * 2.).fract();
            let y = mid + (j as f32 - 11.) * 28.;
            let end = x - d * (9. + step * 66.);
            let light = alpha(GOLD, (120. * f * (1. - step)) as u8);
            u.line(x, y, end, y + (mid - y) * step * 0.17, light, 1.1);
        }
    }
    let x = v.center().x;
    u.grad(rect(x - 80., 26., 160., 27.), [alpha(NIGHT, 211); 4], 10.);
    for d in [-1., 1.] {
        u.gem(x + 69. * d, 39.5, 3.4, GOLD);
    }
    u.text(x, 39.5, 132., "Focus  ·  Slow time", LABEL, 14.8, GOLD, MID);
}
fn jump_display_age(t: &Expedition) -> Option<u32> {
    // Carry the receipt through the two landing ticks before the first
    // gather swing. Leave the character's actual landing frame alone.
    t.jump_age().or_else(|| {
        let Phase::Trail { remaining } = t.phase else {
            return None;
        };
        (t.jump_start.is_some_and(|at| at <= t.tick)
            && t.has_stop()
            && remaining > t.forest[t.step].ticks / 3)
            .then_some(Expedition::JUMP_TICKS - 1)
    })
}

fn hurdle(u: &mut Pad, t: &Expedition) -> bool {
    let open = t.jump_window();
    let queued = t.jump_start.is_some_and(|at| t.tick < at);
    let show_age = jump_display_age(t);
    if open.is_none() && !queued && show_age.is_none() {
        return false;
    }
    let anchor = u.branch.unwrap_or(pos2(512., 334.));
    let x = (anchor.x + 167.).clamp(u.left() + 95., u.right_edge() - 95.);
    let y = (anchor.y - 107.).clamp(150., 300.);
    if open.is_some() || queued {
        u.line(x - 20., y + 11., anchor.x, anchor.y, alpha(GOLD, 178), 1.4);
        u.gem(anchor.x, anchor.y, 6., GOLD);
        beat(
            u,
            x,
            y,
            Beat {
                key: "E",
                pad: "A",
                label: if queued {
                    "Jump ready"
                } else {
                    "Jump  ·  +1 brass"
                },
                phase: open.map_or(0., |(left, span)| ratio(left, span)),
                ready: open.is_some(),
                action: Cmd::Jump,
                positive: false,
                tint: GOLD,
            },
        );
        u.label(
            u.left(),
            447.,
            670.,
            "Jump for the coin    /    Auto passes safely",
            GOLD,
        );
    } else if let Some(age) = show_age
        && age >= 22
    {
        let rise = (age - 22) as f32 / 32.;
        // The takeoff can span three lanes. Float the bonus clear of
        // the airborne character, including a right-hand sword swing.
        let x = (x + 103.).min(u.right_edge() - 55.);
        let y = 236. - rise * 58.;
        u.flat(rect(x - 51., y - 17., 102., 34.), alpha(NIGHT, 203));
        u.icon("brass", x - 29., y, 23.);
        u.text(x + 9., y, 64., "+1", CAPS, 25., GOLD, MID);
    }
    true
}
fn threat_banner(side: ArrivalSide, top: f32, right: f32) -> egui::Rect {
    if side == ArrivalSide::Front {
        // Leave the flight path open. The clock starts 155 units from
        // the right edge and the progress icons end 26 below the top.
        rect(right - 314., top + 41., 148., 34.)
    } else {
        rect(358., 41., 308., 34.)
    }
}
fn time_actions(u: &mut Pad, s: &Play, t: &Expedition) {
    let c = &s.data;
    let rings = Rings::projected(u, c, t);
    let egui::Pos2 { x: fx, y: fy } = rings.strike;
    match t.phase {
        Phase::Forage { remaining } => forage(u, t, remaining),
        Phase::Trail { remaining } => {
            if let Some((left, span)) = t.fork_left() {
                return junction(u, s, t, left, span);
            }
            if hurdle(u, t) {
                return;
            }
            let leg = &t.forest[t.step];
            let side = t.approach();
            let ambush = side == ArrivalSide::Surprise;
            if remaining < leg.ticks / if ambush { 7 } else { 4 } {
                let hue = if ambush { ROSE } else { GOLD };
                let r = threat_banner(side, u.viewport.top(), u.right_edge());
                u.grad(r, [alpha(NIGHT, 210); 4], 5.);
                let threat = if leg.foe == "marrow" {
                    if leg.side(t.depth()) == ArrivalSide::Left {
                        "Breaking ground · left"
                    } else {
                        "Breaking ground · right"
                    }
                } else {
                    side.text()
                };
                u.text(
                    r.center().x,
                    r.center().y,
                    r.width() - 18.,
                    threat,
                    LABEL,
                    18.,
                    hue,
                    MID,
                );
            }
            let ahead = u.waylight.unwrap_or(pos2(512., 194.));
            let mut x = ahead.x.clamp(u.left() + 103., u.right_edge() - 103.);
            // Offset the sign from the marching file. Keep its leader attached
            // to the projected light even when the camera banks into a turn.
            let sign = if leg.branch() == Turn::Left { -1. } else { 1. };
            let avoid = u
                .anchors
                .get(&t.party.first().map(|v| v.actor))
                .map_or(512., |p| p.x);
            let lateral = ((x - avoid) * sign).max(121.);
            x = (avoid + sign * lateral).clamp(u.left() + 103., u.right_edge() - 103.);
            let y = ahead.y.clamp(157., 324.);
            let window = s.lantern_window(t);
            let fraction = window.map_or_else(
                || if remaining > leg.ticks / 2 { 1. } else { 0. },
                // Keep the ring moving even when a late route choice leaves
                // a single trail tick in this part of the walk.
                |(n, span)| ((f64::from(n) - s.fractional) / f64::from(span)) as f32,
            );
            let ready = window.is_some();
            let color = if t.guided {
                MINT
            } else if ready {
                GOLD
            } else {
                PALE
            };
            if remaining >= leg.ticks / 4 || t.guided {
                let a = u.painter.opacity();
                let elapsed = leg.ticks.saturating_sub(remaining);
                let fade = ratio(elapsed.min(remaining), 24).min(1.);
                u.painter.set_opacity(a * fade);
                if (x - ahead.x).abs() > 40. && u.viewport.contains(ahead) {
                    u.line(x - sign * 29., y, ahead.x, ahead.y, alpha(color, 145), 0.92);
                    u.gem(ahead.x, ahead.y, 4.3, color);
                }
                let tail = sign;
                for i in 0..8 {
                    let f = ((t.tick + i * 15) % 120) as f32 / 120.;
                    u.gem(
                        x + tail * (29. + 36. * f),
                        y - (22. * f) + (i as f32 * 1.2).cos() * 10.,
                        2.9 * (1. - f),
                        alpha(color, 207),
                    );
                }
                let label = if t.guided {
                    "Lantern lit"
                } else if ready {
                    "Light lantern now!"
                } else {
                    "Wait for gold"
                };
                beat(
                    u,
                    x,
                    y,
                    Beat {
                        key: "E",
                        pad: "LT",
                        label,
                        phase: fraction,
                        ready,
                        action: Cmd::Follow,
                        positive: t.guided,
                        tint: GOLD,
                    },
                );
                u.painter.set_opacity(a);
            }
            let turn = leg.branch().label();
            if t.guided || ready || remaining > leg.ticks * 3 / 4 {
                let line = if t.guided
                    && t.party.iter().any(|p| p.hp > 0 && p.lantern_gain.is_none())
                {
                    "Lantern lit    /    Guard takes damage before HP. Current totals below."
                } else if t.guided {
                    "Lantern lit    /    Guard takes damage before HP. See each traveller’s gain below."
                } else if t.jump_contact().is_some() && remaining > leg.ticks - leg.ticks / 3 {
                    "Light on gold    /    Up to +8 Guard each    ·    Jump next"
                } else {
                    "Light on gold    /    Up to +8 Guard for each living traveller    ·    60 max"
                };
                let w = 575_f32.min(u.right_edge() - u.left());
                u.across(
                    rect(u.left() - 6., 401., w + 10., 29.),
                    alpha(NIGHT, 233),
                    alpha(NIGHT, 139),
                );
                u.mark("shield", u.left() + 10., 415., 19., color);
                u.text(
                    u.left() + 26.,
                    415.,
                    w - 28.,
                    line,
                    LABEL,
                    17.,
                    if t.guided { MINT } else { WHITE },
                    LEFT,
                );
            }
            u.label(
                u.left(),
                448.,
                442.,
                &format!(
                    "{turn}   /   {}   /   {}",
                    t.wave(c).name,
                    if t.guided {
                        "Lantern lit"
                    } else {
                        "Following the lanterns"
                    }
                ),
                if t.guided { MINT } else { GOLD },
            );
            u.bar(
                rect(u.left(), 459., 270., 2.4),
                1. - ratio(remaining, leg.ticks),
                color,
            );
        }
        Phase::Fight => {
            let egui::Pos2 { x, y } = rings.parry;
            let danger = t.parry_window();
            let ready = t.parried;
            let stopped = t.flash_stops_next(c);
            let normal = t.foe_interval(c);
            let clock = if danger {
                0.30 * ratio(t.attack_in, PARRY_WINDOW)
            } else {
                0.3 + 0.7
                    * ratio(
                        t.attack_in.saturating_sub(PARRY_WINDOW),
                        normal.saturating_sub(PARRY_WINDOW).max(1),
                    )
            };
            beat(
                u,
                x,
                y,
                Beat {
                    key: "D",
                    pad: "RT",
                    label: if stopped {
                        "Flash covers this hit"
                    } else if ready {
                        "Parry set"
                    } else if danger {
                        "Parry now  ·  ½ hit"
                    } else {
                        "Wait for gold"
                    },
                    phase: if ready { 0. } else { clock },
                    ready: danger,
                    action: Cmd::Parry,
                    positive: ready,
                    tint: if stopped { MINT } else { GOLD },
                },
            );
            let snare = t.weak_for > 0;
            if snare {
                let label = if t.can_catch() {
                    format!(
                        "{}   ·   {}%",
                        if t.snare_peak(c) {
                            "Peak catch"
                        } else {
                            "Catch ready"
                        },
                        t.snare_chance(c)
                    )
                } else {
                    "Resetting snare".into()
                };
                beat(
                    u,
                    fx,
                    fy,
                    Beat {
                        key: "C",
                        pad: "X",
                        label: &label,
                        phase: ratio(
                            t.weak_for.saturating_sub(c.road.catch_time * HZ / 2),
                            c.road.catch_time * HZ / 2,
                        ),
                        ready: t.can_catch(),
                        action: Cmd::Snare,
                        positive: false,
                        tint: if t.snare_peak(c) { GOLD } else { MINT },
                    },
                );
            } else if !t.helped {
                let gold = t.seam_in() == Some(0);
                let label = match (gold, t.seam_bonus()) {
                    (_, 0) => "Strike · lethal".into(),
                    (true, n) => format!("Strike now +{n}"),
                    (false, n) => format!("Strike ready · Gold +{n}"),
                };
                beat(
                    u,
                    fx,
                    fy,
                    Beat {
                        key: "E",
                        pad: "RB",
                        label: &label,
                        phase: ratio(t.seam_in().unwrap_or_default(), HZ),
                        ready: true,
                        action: Cmd::Assist,
                        positive: false,
                        tint: if gold { GOLD } else { MINT },
                    },
                );
            }
            let tag = if snare {
                "Weak point   /   Party holding fire"
            } else if t.window_seen {
                "Opening closed"
            } else if t.interrupt {
                "Flash primed"
            } else if t.helped {
                "Assisted   /   Auto"
            } else {
                "In the field"
            };
            let latest = t.log.front().map(|v| exchange(v).1).unwrap_or_default();
            let x = u.left();
            u.label(x, 447., 205., tag, GOLD);
            u.body(
                x + 216.,
                447.,
                u.right_edge() - x - 403.,
                latest,
                17.,
                WHITE,
            );
            if t.flash {
                u.link(
                    u.right_edge() - 161.,
                    461.,
                    161.,
                    "F",
                    if t.enemy(c).trick == Trick::Surge {
                        "Flash · sweep"
                    } else {
                        "Flash · next hit"
                    },
                    Do(Cmd::Flash),
                );
            }
        }
        Phase::Wax { remaining } => {
            beat(
                u,
                fx,
                fy,
                Beat {
                    key: "E",
                    pad: "LT",
                    label: "Lift wax   +2",
                    phase: ratio(remaining, c.road.gather_time * HZ),
                    ready: true,
                    action: Cmd::Gather,
                    positive: false,
                    tint: GOLD,
                },
            );
            u.link(u.left(), 443., 225., "Q", "Leave the wax", Do(Cmd::LetAuto));
        }
        _ => {}
    }
}

/// Hinge, flare and crest share the victory clock. Paused reports show
/// the chest open with its exact consequence and no active hit target.
fn treasure(u: &Pad, chest: &Chest, seconds: f32, compact: bool) {
    let (x, y) = if compact {
        (u.left() + 77., 251.)
    } else {
        (u.left() + 112., 295.)
    };
    let (shade, band, line, note) = match chest {
        Chest::Dragon => (
            Ink::from_rgb(101, 57, 135),
            Ink::from_rgb(231, 170, 255),
            "Drake edge   ·   This trip",
            "Echo every 3rd hit · Up to +8",
        ),
        Chest::Vesper => (
            Ink::from_rgb(77, 55, 124),
            GOLD,
            "Rare  /  Vesper mantle",
            "15 armor    ·    5 magic",
        ),
        Chest::Wayside => (
            Ink::from_rgb(101, 63, 54),
            MINT,
            "Fern polish",
            "Material    ·    Rain blade",
        ),
    };
    let f = (seconds * 1.6).clamp(0., 1.);
    let t = f * f * (3. - 2. * f);
    // Keep the hinge animation and the prize together above a road response
    // or rescue. The chest must never cover the decision or its outcome.
    let base = if compact {
        rect(u.left() - 9., 201., 443., 91.)
    } else {
        rect(x - 112., y - 80., 224., 181.)
    };
    u.grad(base, [alpha(NIGHT, 213); 4], 7.);
    u.edge(base.shrink(3.), alpha(band, 113), 1.);
    if compact {
        u.label(x + 91., y - 31., 255., chest.title(), band);
        u.body(x + 91., y - 4., 255., line, 21., WHITE);
        u.body(x + 91., y + 21., 255., note, 16., PALE);
    } else {
        u.text(x, y - 61., 193., chest.title(), LABEL, 17., band, MID);
        u.text(x, y + 55., 202., line, BODY, 21., WHITE, MID);
        u.text(x, y + 79., 195., note, SANS, 15., PALE, MID);
    }
    let yy = y - 9. * (f * std::f32::consts::PI).sin();
    u.flat(rect(x - 40., yy, 80., 33.), shade);
    u.edge(rect(x - 40., yy, 80., 33.), GOLD, 2.);
    let lift = yy - t * 19.;
    u.grad(
        rect(x - 42., lift - 16., 84., 17.),
        [shade, shade, band, band],
        4.,
    );
    u.line(x - 41., lift, x + 42., lift, GOLD, 2.);
    for side in [-1., 1.] {
        u.line(x + side * 31., yy, x + side * 31., yy + 32., GOLD, 3.);
        if chest != &Chest::Wayside {
            u.line(x + side * 10., yy + 13., x + side * 22., yy + 4., GOLD, 4.);
            u.line(x + side * 10., yy + 9., x + side * 16., yy + 16., band, 5.);
            u.line(x + side * 17., yy + 15., x + side * 26., yy + 10., band, 3.);
            u.line(x + side * 15., yy + 7., x + side * 19., yy - 4., GOLD, 2.);
        }
    }
    u.gem(x, yy + 16., 14., NIGHT);
    u.gem(x, yy + 16., 11., GOLD);
    if chest != &Chest::Wayside {
        for side in [-1., 1.] {
            u.line(x + side * 2., yy + 15., x + side * 8., yy + 12., NIGHT, 2.);
            u.gem(x + side * 2., yy + 21., 1.5, NIGHT);
        }
    }
    u.flat(rect(x - 36., lift + 1., 72., t * 15.), alpha(GOLD, 140));
    for n in 0..18 {
        let (a, b) = (n as f32 * 2.4).sin_cos();
        let f = ((seconds - 0.24) * 0.82).clamp(0., 1.);
        u.gem(
            x + a * (24. + 56. * f),
            yy - 7. - b * 17. * f - f * 24.,
            3.8 * (std::f32::consts::PI * f).sin().max(0.),
            if n % 2 == 0 { band } else { WHITE },
        );
    }
}
fn crossing(u: &mut Pad, s: &Play, t: &Expedition, remaining: u32) {
    let (c, g) = (&s.data, &s.game);
    let base = u.painter.opacity();
    let age = (HZ * 4).saturating_sub(remaining);
    let delay = if t
        .fell_at
        .is_some_and(|n| t.tick.saturating_sub(n) <= age + 1)
    {
        42
    } else {
        0
    };
    let exit = if s.report_fade > 0. {
        s.report_fade / 0.23
    } else {
        1.
    };
    let read = g.paused || s.read_report == Some((t.id, t.wins));
    let f = if g.paused {
        1.
    } else {
        (if read {
            1.
        } else {
            ratio(age.saturating_sub(delay), 20)
        })
        .min(ratio(remaining, 17))
        .min(exit)
    };
    if f <= 0.02 {
        return;
    }
    let ease = f * f * (3. - 2. * f);
    // The content settles in from the edge. The action targets stay fixed.
    let a = u.right_edge() - 416.;
    let x = a + 26. * (1. - ease);
    let enemy = t.enemy(c);
    let end = t.at_exit(c);
    let next_floor = !end && t.step + 1 == t.stages(c);
    let findings = if t.finds.is_empty() {
        &t.wave(c).loot
    } else {
        &t.finds
    };
    let report = &t.skirmish;
    let title = if t.caught_here { "Captured" } else { "Victory" };
    u.painter.set_opacity(base * ease);
    let reading = rect(a, 26., 412., 359.);
    super::window_roads::outcome(u, s, t);
    let hot = u.hit(reading, "H", Do(Cmd::Pause));
    u.pin(Some(pos2(a + 304., 366.)));
    u.across(
        rect(x - 124., 16., u.viewport.right() - x + 124., 448.),
        CLEAR,
        alpha(NIGHT, 243),
    );
    u.grad(
        rect(x - 17., 19., 458., 438.),
        [
            alpha(NIGHT, 202),
            alpha(NAVY, 180),
            alpha(NIGHT, 194),
            alpha(NIGHT, 226),
        ],
        15.,
    );
    u.seal(&enemy.avatar, x + 22., 61., 49.);
    u.label(
        x + 61.,
        41.,
        335.,
        &format!("{title}    /    Lv {}    /    +1 XP each", t.enemy_level()),
        GOLD,
    );
    u.title(x + 59., 72., 350., &enemy.name, 31.);
    u.rule(x, 99., 408.);
    let healed = report.party.values().map(|p| p.healed).sum::<u32>();
    let stopped = report.party.values().map(|p| p.stopped).sum::<u32>();
    for (i, (ic, tag, num)) in [
        ("sword", "Damage", report.damage()),
        ("cleave", "Best hit", report.best),
        ("shield", "Blocked", stopped),
        ("heart", "Healing", healed),
    ]
    .iter()
    .enumerate()
    {
        let px = x + 104. * i as f32;
        u.mark(ic, px + 8., 117., 15., GOLD);
        u.label(px + 19., 117., 78., tag, PALE);
        u.body(px, 142., 97., &num.to_string(), 22., WHITE);
    }
    if hot {
        u.edge(reading, alpha(GOLD, 193), 1.35);
    }
    let seconds = if read {
        2.
    } else {
        age.saturating_sub(delay) as f32 / HZ as f32
    };
    if let Some(chest) = t.trail.last().and_then(|v| v.chest.as_ref()) {
        treasure(
            u,
            chest,
            seconds,
            t.path().is_some() || (g.rescue_due && t.wins == 1),
        );
    }
    u.label(x, 171., 151., "Battle loot", GOLD);
    u.text(
        x + 408.,
        171.,
        251.,
        if seconds < 1.90 {
            "Counting finds…"
        } else {
            "Added to your expedition pack"
        },
        LABEL,
        14.,
        MINT,
        RIGHT,
    );
    for (i, (k, &n)) in findings.iter().take(6).enumerate() {
        let r = rect(
            x + (i % 3) as f32 * 139.,
            187. + (i / 3) as f32 * 85.,
            130.,
            78.,
        );
        super::returns::gain_card(u, c, k, n, r, super::returns::Deal::new(seconds, i), false);
    }
    let lead = if g.paused {
        "Report held".into()
    } else if end {
        "Auto returns with half".into()
    } else if next_floor {
        format!(
            "Floor {}   /   Rest +{}% HP if standing",
            t.depth() + 1,
            c.road.lantern_rest
        )
    } else {
        format!(
            "Next   /   {}",
            c.road.routes[&t.route].waves[t.step + 1].name
        )
    };
    u.label(x, 367., 320., &lead, GOLD);
    u.right(
        x + 408.,
        367.,
        85.,
        if g.paused {
            "Resume"
        } else if u.controller {
            "A to hold"
        } else {
            "Click to hold"
        },
        MINT,
    );
    u.bar(rect(x, 383., 408., 3.), ratio(remaining, HZ * 4), MINT);
    if !g.paused && (f > 0.30 || s.report_fade > 0.) {
        let label = if end {
            "End the route   /   Keep half"
        } else if next_floor {
            "Continue to the next floor"
        } else {
            "Continue walking"
        };
        u.cmd(a + 6., 404., 390., "E", label, !end, Do(Cmd::Continue));
    } else if g.paused {
        u.body(
            a + 4.,
            422.,
            402.,
            if u.controller {
                "A on report or Menu to resume"
            } else {
                "Click the report or press Space to resume"
            },
            18.,
            WHITE,
        );
    }
    u.painter.set_opacity(base);
}

/// The survey knows the next encounter before the party reaches it.
/// A pause should explain the current activity, even after a fork closes.
fn pause_guidance<'a>(c: &'a Data, t: &Expedition) -> &'a str {
    match t.phase {
        Phase::Fight => &t.enemy(c).hint,
        Phase::Forage { .. } => "Gathering resumes with the party. No action is needed.",
        Phase::Trail { .. } => {
            if let Some(benefit) = t.path().and_then(|p| p.benefit) {
                benefit.detail()
            } else if t.jump_window().is_some() {
                "Jump the branch for one extra brass, or let Auto take you past it safely."
            } else if t.lantern_window().is_some() {
                "The lantern is ready. Light it to give each traveller up to 8 Guard, or let Auto keep walking."
            } else {
                "Your party will keep walking when you resume. Open the map to see the path so far."
            }
        }
        Phase::Wax { .. } => {
            "Lift two wax when you resume, or leave it behind and keep your other finds."
        }
        Phase::Offer { .. } | Phase::Crossing { .. } => "Your party has cleared this stretch.",
    }
}

pub fn fight(u: &mut Pad, s: &Play, t: &Expedition) {
    if let Phase::Offer { remaining } = t.phase {
        // Let the fall play through before a reward becomes selectable.
        // Until then keep Pause/Retreat, never an invisible card target.
        let age = t.fell_at.map_or(HZ, |at| t.tick.saturating_sub(at));
        let base = u.painter.opacity();
        let f = ratio(age.saturating_sub(HZ / 6), HZ / 2);
        let fade = if s.game.paused {
            1.
        } else {
            f * f * (3. - 2. * f)
        };
        if fade < 0.5 {
            u.painter.set_opacity(base * (1. - fade));
            u.shade(0);
            headline(u, s, t);
            actor_clocks(u, s, t);
            impact(u, s, t);
            footer(u, s, t);
        }
        if fade > 0. {
            // Draw the incoming layer passively until it owns the input.
            if fade < 0.5 {
                let mut draw = Pad::new(s, u.ctx, u.lib);
                draw.pointer = None;
                draw.painter.set_opacity(base * fade);
                super::ascent::offer(&mut draw, s, remaining);
            } else {
                u.painter.set_opacity(base * fade);
                super::ascent::offer(u, s, remaining);
            }
        }
        u.painter.set_opacity(base);
        progress(u, &s.data, t);
        return;
    }
    let v = u.viewport;
    u.shade(0);
    focus_light(u, s, t);
    u.vertical(
        rect(v.left(), 370., v.width(), v.bottom() - 370.),
        CLEAR,
        alpha(NIGHT, 246),
    );
    headline(u, s, t);
    progress(u, &s.data, t);
    if !matches!(t.phase, Phase::Forage { .. }) {
        actor_clocks(u, s, t);
    } else {
        let x = u.left();
        u.rule(x, 467., u.right_edge() - x);
        u.seal("bag", x + 25., 515., 39.);
        u.label(
            x + 57.,
            499.,
            365.,
            "Trail supplies   /   Collected outside battle",
            GOLD,
        );
        u.body(
            x + 57.,
            528.,
            460.,
            "Ore for the forge. Mint for the glassworks.",
            20.,
            WHITE,
        );
        u.body(
            u.right_edge() - 322.,
            517.,
            322.,
            "This stop does not count as a clear.",
            17.,
            PALE,
        );
    }
    footer(u, s, t);
    // Pausing freezes the cues. Resume the same hit with the fight,
    // without projecting its label through the translucent haul.
    if !s.game.paused {
        impact(u, s, t);
    }
    if let Phase::Crossing { remaining } = t.phase {
        return crossing(u, s, t, remaining);
    }
    if s.game.paused
        && let Some((left, span)) = t.fork_left()
    {
        return junction(u, s, t, left, span);
    }
    if s.game.paused {
        u.flat(rect(v.left(), 126., v.width(), 309.), alpha(NIGHT, 195));
        let x = u.left();
        let heading = (super::exchange::field_bag_y(&s.game, t) + 40.).max(182.);
        u.title(x, heading, 445., "Expedition paused", 35.);
        u.prose(
            rect(x, heading + 30., 430., 325. - (heading + 30.)),
            pause_guidance(&s.data, t),
            19.,
            WHITE,
        );
        pack_strip(u, t, x, 348.);
        u.cmd(
            u.right_edge() - 355.,
            199.,
            345.,
            "M",
            "Expedition map",
            false,
            Go(Chart),
        );
        u.cmd(
            u.right_edge() - 355.,
            252.,
            345.,
            "F1",
            "How to play",
            false,
            Go(Help),
        );
        if t.phase == Phase::Fight && t.has_boon(Boon::Pursuit) {
            super::window_roads::pursuit_details(u, t);
        }
    } else {
        time_actions(u, s, t);
        super::window_roads::status(u, s, t);
    }
}

#[test]
fn retreat_totals_keep_money_items_and_new_catches_separate() {
    let data = Data::bundled().unwrap();
    let mut walk = first_light::scenario::Walk::start(&data, 7);
    walk.full().unwrap();
    let mut g = walk.stops["catch"].clone();
    g.apply(&data, Cmd::Snare).unwrap();
    let t = g.expedition.as_mut().unwrap();
    assert!(!t.catches.is_empty());
    let catches = t.catches.len() as u64;
    let inventory = t.pack.clone();
    let amounts = pack_totals(t);
    assert!(amounts[0] > 0 && amounts[1] > 0);
    assert_eq!(amounts[2], catches);
    t.pack.clear();
    assert_eq!(pack_totals(t), [0, 0, catches]);
    t.pack.extend([
        ("brass".to_owned(), 16),
        ("wax".to_owned(), 4),
        ("ore".to_owned(), 5),
        ("wood".to_owned(), 6),
    ]);
    assert_eq!(pack_totals(t), [15, 16, catches]);
    assert_eq!(half_share(&t.pack), [7, 8]);
    // Two different singletons do not combine to make one retained item.
    t.pack.extend([
        ("pebble".into(), 1),
        ("oldkey".into(), 1),
        ("brass".into(), 17),
    ]);
    assert_eq!(half_share(&t.pack), [7, 8]);
    t.pack = inventory.clone();
    assert!(matches!(t.phase, Phase::Offer { .. }));
    let count = data.road.offer_count;
    assert!(retreat_note(&t.phase, count).contains(&format!("×{count}")));
    // Compare a retreat with the offer still open to resolving Auto first.
    // Reading the confirmation must neither roll nor include the reward early.
    let mut chosen = g.clone();
    chosen.apply(&data, Cmd::LetAuto).unwrap();
    let after = chosen.expedition.as_ref().unwrap();
    assert!(matches!(after.phase, Phase::Wax { .. }));
    let key = after.choice.clone().unwrap();
    assert!(data.road.offers.contains(&key));
    let mut expected = inventory;
    *expected.entry(key.clone()).or_default() += count;
    assert_eq!(after.pack, expected);
    let delivered = pack_totals(after);
    assert_eq!(
        delivered,
        [amounts[0] + u64::from(count), amounts[1], catches]
    );
    for game in [&mut g, &mut chosen] {
        game.apply(&data, Cmd::Retreat).unwrap();
        let r = &game.receipts[0];
        assert!(r.automatic && r.choice.as_ref() == Some(&key));
        assert_eq!(r.kept, expected);
        assert_eq!(r.catches.len() as u64, catches);
        assert!(r.catches.iter().all(|c| !c.lost));
    }
    assert_eq!(g.rng, chosen.rng);
    eprintln!("Before offer {amounts:?}, exactly {count} {key} added, delivered {delivered:?}");
}

#[test]
fn mixed_stop_only_confirms_materials_after_the_last_contact() {
    let data = Data::bundled().unwrap();
    for workers in 1..=2 {
        let mut game = if workers == 2 {
            let mut test = first_light::scenario::Walk::start(&data, 7);
            test.opening().unwrap();
            test.stops["party"].clone()
        } else {
            Game::new(&data, 7, 1)
        };
        game.apply(&data, Cmd::Delve(false)).unwrap();
        game.apply(&data, Cmd::Steer(Turn::Straight)).unwrap();
        let walk = game.expedition.as_ref().unwrap().forest[0].ticks;
        game.advance(&data, walk - walk / 3).unwrap();
        for elapsed in 0..120 {
            let t = game.expedition.as_ref().unwrap();
            let first = forage_feedback(t);
            if elapsed < 90 {
                assert!(!t.trail[0].collected);
                assert_eq!(first.iron.as_deref(), Some("…"));
                assert_eq!(first.mint.as_deref(), Some("…"));
            } else {
                assert!(t.trail[0].collected);
                let (a, b) = t.trail[0].supplies();
                assert!(a >= 1 && b >= 1);
                assert_eq!(first.iron, Some(format!("+{a}")));
                assert_eq!(first.mint, Some(format!("+{b}")));
                assert_eq!(t.pack, t.trail[0].harvest);
            }
            if workers == 2 && t.harvest_window() {
                game.apply(&data, Cmd::Gather).unwrap();
            }
            game.advance(&data, 1).unwrap();
        }
    }
}

#[test]
fn front_warning_clears_the_central_flight_and_header_controls() {
    for (top, right) in [(-64., 984.), (0., 984.), (0., 1041.), (0., 1236.44)] {
        let banner = threat_banner(ArrivalSide::Front, top, right);
        // The head and wings cross the original central banner at frames
        // 28–42. Reserve the entire central lane through the approach.
        assert!(banner.left() > 666.);
        assert!(banner.top() > top + 26.);
        assert!(banner.right() < right - 155.);
        assert!(banner.bottom() < 84.);
        assert_eq!(
            threat_banner(ArrivalSide::Left, top, right),
            rect(358., 41., 308., 34.)
        );
    }
}

#[test]
fn timed_controls_do_not_hide_the_previous_blow() {
    // The solo 10.6s and Red Knell 0.47s motion samples both put
    // a floating hit at the next parry caption in the original layout.
    let catch = rect(380., 97., 264., 26.);
    for left in [40., -36., -249., -352.] {
        let right = 1024. - left;
        let field = rect(left, 130., right - left, 297.);
        for (ally, foe, boss) in [
            (pos2(420., 196.), pos2(724., 229.), false),
            (pos2(310., 196.), pos2(647., 195.), true),
            (pos2(410., 244.), pos2(680., 248.), true),
            (pos2(183., 208.), pos2(606., 141.), false),
        ] {
            let mut busy = vec![];
            Rings::at(left, right, ally, foe, boss).reserve(&mut busy);
            assert!(!busy[0].intersects(busy[1]));
            for r in &busy {
                // The upper half is a circle with outer radius 55.
                let ring = r.center();
                assert!(ring.y - 56. > catch.bottom() || ring.x + 56. < catch.left());
                assert!(r.left() >= left && r.right() <= right);
            }
            busy.push(rect(left - 2., 121., 251., 69.));
            for a in [ally, foe] {
                busy.push(rect(a.x - 46., a.y - 9., 92., 116.));
            }
            for i in 0..6 {
                let hit = i < 3;
                let at = if hit { ally } else { foe };
                let label =
                    feedback_slot(field, &busy, at, !hit, [166., 132., 87.][i % 3]).unwrap();
                assert!(field.contains_rect(label));
                assert!(!busy.iter().any(|other| other.intersects(label)));
                busy.push(label);
            }
        }
    }
}
