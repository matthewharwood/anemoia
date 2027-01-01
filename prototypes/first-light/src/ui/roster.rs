//! Character profiles share the simulation's numbers and attack descriptions.
//! Results keep their historical numbers independently of a profile visit.
use super::*;
use egui::pos2;

mod gear;

pub fn profile(u: &mut Pad, s: &Play, p: Person) {
    let (c, g) = (&s.data, &s.game);
    let f = g.fighter(c, p);
    let x = u.left();
    let end = u.right_edge();
    let w = (end - x) * 0.365;
    let a = x + w + 25.;
    let span = end - a;
    let gear = s.page == 1;
    u.cover();
    u.heading("helm", "Current build   /   Character", c.name(p));
    u.close();
    let tabs = rect(end - 421., 34., 314., 42.);
    u.tabs_hint(tabs.left() - 83., tabs.center().y, "");
    for (index, (name, icon, key, help)) in [
        (
            "Stats",
            "crest",
            "S",
            "Inspect the class weapon, normal attack and special.",
        ),
        (
            "Gear",
            "helm",
            "G",
            "See every equipped item and any creature fitted to the tool.",
        ),
    ]
    .into_iter()
    .enumerate()
    {
        let area = system::cell(tabs, 2, index);
        let hot = u.tab(
            area,
            key,
            Action::BuildTab(index == 1),
            system::Tab {
                icon,
                label: name,
                selected: gear == (index == 1),
                help,
                tone: GOLD,
            },
        );
        if !u.controller {
            u.keycap(key, area.right() - 35., area.center().y, hot);
        }
    }
    u.across(
        rect(a - 12., 112., span + 24., 432.),
        alpha(NIGHT, 247),
        alpha(NAVY, 239),
    );
    u.frame(avatar(p), rect(x, 116., w, 425.));
    let role = if p == Person::Copper {
        "Companion"
    } else {
        c.role_name(f.class)
    };
    let job = &c.rules.classes[&f.class];
    u.seal(
        if p == Person::Copper {
            "moth"
        } else {
            &job.icon
        },
        a + 26.,
        145.,
        52.,
    );
    let title = if p == Person::Sela {
        format!("{role}  ·  Rain drake")
    } else {
        role.into()
    };
    u.title(a + 68., 144., span - 202., &title, 31.);
    let level = g.level(c, p);
    u.right(end, 144., 122., &format!("Level {level}"), MINT);
    let xp = g.members[&p].xp;
    let cost = c.rules.xp_per_level;
    let within = if level == c.rules.level_cap {
        cost
    } else {
        xp % cost
    };
    u.bar(rect(a, 185., span, 6.), ratio(within, cost), MINT);
    let detail = if level == c.rules.level_cap {
        format!("{xp} XP   /   Maximum level")
    } else {
        format!(
            "{xp} XP total     /     {} XP to level {}",
            cost - within,
            level + 1
        )
    };
    u.body(a, 209., span, &detail, 18., WHITE);
    if gear {
        gear::show(u, s, p, a, span);
    } else {
        loadout::profile(u, s, p, a, 243., span);
        u.rule(a, 423., span);
        if let Some(run) = g
            .receipts
            .front()
            .filter(|r| r.party.iter().any(|f| f.actor == p))
        {
            u.label(
                a,
                452.,
                span,
                &format!("Latest expedition {}   /   +{} XP", run.id, run.xp_each()),
                GOLD,
            );
            if let Some((from, to)) = run.levels.get(&p) {
                u.title(a, 489., span, &format!("Level up    {from} to {to}"), 27.);
            }
        }
    }
    loadout::compare_link(u, s, p, a, 587., 215.);
    u.cmd(end - 239., 568., 225., "E", "Back", true, Action::Back);
}

/// Badges belong to the actual recorded party and animate only when
/// settlement assigned XP. Returning from a detail shows the settled value.
pub fn progress(u: &mut Pad, s: &Play, r: &Receipt, x: f32, w: f32) {
    let xp = r.xp_each();
    let phase = ((s.panel_age - 0.38) / 0.83).clamp(0., 1.);
    let celebrate = ((s.panel_age - 1.02) / 1.16).clamp(0., 1.);
    let rise = (celebrate * std::f32::consts::PI).sin().max(0.);
    let label = if r.first_light_xp > 0 {
        format!("First floor  +{} bonus", r.first_light_xp)
    } else {
        "Party experience".to_owned()
    };
    u.mark("ray", x + 11., 356., 21., GOLD);
    u.label(x + 30., 356., w - 161., &label, GOLD);
    let tally = if xp > 0 {
        format!("+{xp} XP each")
    } else {
        "0 XP".into()
    };
    u.text(
        x + w - 7.,
        356.,
        129.,
        &tally,
        HEAVY,
        19. + rise * 3.,
        MINT,
        RIGHT,
    );
    // Keep the awarded number legible even if the report is read in
    // the first frame. The light runs underneath the settled total.
    if xp > 0 && phase < 1. {
        let x0 = x + w - 134.;
        let active = x0 + 121. * phase;
        u.line(x0, 371., active, 371., MINT, 1.3);
        u.gem(active, 371., 3., WHITE);
    }
    let n = r.party.len().max(1);
    let strip = rect(x, 379., w - 4., 89.);
    for (i, f) in r.party.iter().enumerate() {
        let z = system::cell(strip, n, i);
        let p = f.actor;
        let badge = if n == 1 { z.left() + 46. } else { z.center().x };
        let lv = r.levels.get(&p);
        let over = u.hit(
            z,
            if i == 0 { "O" } else { "" },
            Action::Go(Panel::Profile(p)),
        );
        u.tip(
            s.data.name(p),
            "Open the current profile, level and abilities. Experience is shared in full.",
        );
        u.pin(Some(pos2(z.right() - 14., z.top() + 15.)));
        let tone = if lv.is_some() { GOLD } else { MINT };
        u.vertical(
            z,
            alpha(tone, if over { 65 } else { 25 }),
            alpha(NIGHT, 213),
        );
        u.edge(z, alpha(tone, if over { 225 } else { 86 }), 1.);
        let cy = z.top() + if n == 1 { 44. } else { 29. };
        let size = if n == 1 { 61. } else { z.width().min(46.) - 5. };
        u.portrait(avatar(p), badge, cy, size);
        if lv.is_some() {
            u.ring(badge, cy, size * 0.5 + 2., 1.6, GOLD);
            if rise > 0.001 {
                for j in 0..16 {
                    let angle = std::f32::consts::TAU * (j as f32 / 16. + celebrate * 0.06);
                    let d = (size * 0.51 + 4. + (j % 4) as f32 * 5.) * (1. + 0.6 * celebrate);
                    u.gem(
                        badge + d * angle.cos(),
                        cy + d * angle.sin(),
                        (2.5 + (j % 3) as f32) * rise,
                        GOLD,
                    );
                }
            }
        }
        let tag = lv.map_or_else(
            || s.data.name(p).to_string(),
            |(_, level)| format!("{}  Lv {level}", s.data.name(p)),
        );
        if n == 1 {
            u.body(
                z.left() + 94.,
                z.top() + 21.,
                z.width() - 131.,
                &tag,
                19.,
                WHITE,
            );
            let rank = lv.map(|(a, b)| format!("Level up   {a} to {b}"));
            if let Some(msg) = rank.filter(|_| phase >= 0.9) {
                u.text(
                    z.left() + 94.,
                    z.top() + 54.,
                    z.width() - 110.,
                    &msg,
                    HEAVY,
                    23. + rise * 3.,
                    GOLD,
                    LEFT,
                );
            } else {
                u.small(
                    z.left() + 94.,
                    z.top() + 54.,
                    z.width() - 114.,
                    "View profile",
                    PALE,
                );
            }
        } else {
            u.text(
                badge,
                z.top() + 60.,
                z.width() - 4.,
                &tag,
                LABEL,
                15.,
                WHITE,
                MID,
            );
            u.text(
                badge,
                z.top() + 76.,
                z.width() - 3.,
                if lv.is_some() && phase >= 0.9 {
                    "LEVEL UP"
                } else {
                    "Profile"
                },
                LABEL,
                13.5 + rise,
                tone,
                MID,
            );
        }
        if xp > 0 {
            u.bar(rect(z.left(), z.bottom() - 3., z.width(), 3.), phase, tone);
        }
    }
}

pub(super) fn change(a: &str, b: &str, rate: bool) -> (String, Ink) {
    // Compare the same rounded figures people actually see in the table.
    let delta = b.parse::<f64>().expect("stat") - a.parse::<f64>().expect("stat");
    if delta.abs() < 0.005 {
        return ("=".into(), PALE);
    }
    (
        if rate {
            format!("{delta:+.2}")
        } else {
            format!("{delta:+.0}")
        },
        if delta > 0. { MINT } else { ROSE },
    )
}

pub fn compare(u: &mut Pad, s: &Play, a: Person, b: Person) {
    let (g, c) = (&s.game, &s.data);
    let (x, end) = (u.left(), u.right_edge());
    let half = (end - x - 104.) * 0.5;
    let order = s.candidates();
    // The two columns keep their digit banks as the party grows. Both
    // the printed hints and the actual targets use this same map.
    const KEYS_BY_SIDE: [[&str; Person::ALL.len()]; 2] = [
        ["1", "2", "3", "4", "5", "L"],
        ["6", "7", "8", "9", "0", "R"],
    ];
    let full_keys = !u.controller && order.len() > 5;
    let numbers = [loadout::numbers(s, a), loadout::numbers(s, b)];
    let mut hint = None;
    u.cover();
    u.heading("crest", "Party    /    Current builds", "Compare");
    u.close();
    u.text(512., 255., 92., "Change", LABEL, 15., GOLD, MID);
    for (side, p) in [a, b].into_iter().enumerate() {
        let l = if side == 0 { x } else { end - half };
        let hue = if side == 0 { GOLD } else { MINT };
        let strip = rect(l, 102., half, 37.);
        for (i, &person) in order.iter().enumerate() {
            let r = system::cell(strip, order.len(), i);
            let key = KEYS_BY_SIDE[side][i];
            let act = Action::CompareSide(side == 0, person);
            let on = p == person;
            let hot = u.hit(r, key, act);
            let pad = u.reserve(r);
            let bg = if on {
                alpha(hue, 69)
            } else if hot {
                alpha(hue, 38)
            } else {
                alpha(NAVY, 227)
            };
            u.flat(r, bg);
            u.edge(r, if on { hue } else { alpha(hue, 50) }, 1.);
            let spare = r.width() - pad;
            let name = c.name(person);
            // When the portraits alone fill the row, show the mixed
            // shortcuts beside them. Keep wide labels and controller sockets.
            let show_key = full_keys && spare < 76.;
            let px = if spare < 76. {
                r.left() + (spare - if show_key { 22. } else { 0. }) * 0.5
            } else {
                r.left() + 20.
            };
            u.portrait(avatar(person), px, 120.5, 36.);
            if show_key {
                u.text(
                    r.right() - 13.,
                    120.5,
                    20.,
                    key,
                    u.lib.face(KEYS, LABEL),
                    16.,
                    if on || hot { hue } else { WHITE },
                    MID,
                );
            } else if spare >= 76. {
                u.text(
                    r.left() + 40.,
                    120.,
                    spare - 43.,
                    name,
                    SANS,
                    14.,
                    WHITE,
                    LEFT,
                );
            }
            if hot {
                let status = if person == [b, a][side] {
                    "Swap the two columns"
                } else if on {
                    "Current selection"
                } else {
                    people::status(s, person)
                };
                hint = Some(format!("{name}    /    {status}"));
            }
        }
        let box_a = rect(l, 151., half, 94.);
        u.across(box_a, alpha(NIGHT, 225), alpha(NAVY, 159));
        let f = g.fighter(c, p);
        u.portrait(avatar(p), l + 52., 198., 105.);
        let role = if p == Person::Copper {
            "Companion"
        } else {
            c.role_name(f.class)
        };
        u.title(l + 110., 175., half - 238., c.name(p), 26.);
        u.right(l + half - 7., 175., 112., people::status(s, p), hue);
        u.body(
            l + 110.,
            205.,
            half - 119.,
            &format!("{role}    /    Level {}", g.level(c, p)),
            18.,
            WHITE,
        );
        u.mark(loadout::weapon_icon(s, p), l + 120., 229., 17., hue);
        u.label(l + 138., 229., half - 145., loadout::weapon(s, p), hue);
        u.stats(c, rect(l, 270., half, 233.), 1, &numbers[side]);
        u.label(
            l,
            255.,
            half,
            if side == 0 {
                "Reference"
            } else {
                "Compared with reference"
            },
            hue,
        );
        u.body(
            l,
            526.,
            half,
            &format!("{}    /    {}", f.normal_name(c), f.special_name(c)),
            18.,
            WHITE,
        );
        u.marked_cmd(
            l + 6.,
            556.,
            half - 19.,
            if side == 0 { "W" } else { "K" },
            &format!("{}    /    View profile", c.name(p)),
            false,
            Action::Go(Panel::Profile(p)),
            Some("helm"),
        );
    }
    // Keep both character names and their numbers visible during focus.
    if let Some(text) = hint {
        u.text(
            512.,
            67.,
            (end - x - 500.).max(240.),
            &text,
            SANS,
            17.,
            GOLD,
            MID,
        );
    }
    for (i, (first, second)) in numbers[0].iter().zip(&numbers[1]).enumerate() {
        let (text, tone) = change(first, second, i == 7);
        let r = rect(
            x + half + 6.,
            270. + i as f32 * 233. / 8.,
            92.,
            233. / 8. - 1.,
        );
        u.flat(r, alpha(NIGHT, 207));
        u.text(r.center().x, r.center().y, 82., &text, SANS, 16., tone, MID);
    }
    let hint = if u.controller {
        "LB / RB    Left column       LT / RT    Right column       Select the opposite portrait to swap.".into()
    } else {
        let keys = |side: usize| {
            let bank = KEYS_BY_SIDE[side];
            match order.len() {
                0 => String::new(),
                1 => bank[0].to_owned(),
                2..=5 => format!("{} – {}", bank[0], bank[order.len() - 1]),
                _ => format!("{} – {}, {}", bank[0], bank[4], bank[5]),
            }
        };
        format!(
            "{}    Left column       {}    Right column       Choose the other portrait to swap. Higher numbers alone don’t decide a role.",
            keys(0),
            keys(1)
        )
    };
    u.text(
        x,
        617.,
        end - x,
        &hint,
        SANS,
        if full_keys { 16. } else { 13.5 },
        PALE,
        LEFT,
    );
}
