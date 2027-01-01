use super::*;
use Action::{Do, Go};
use Panel::*;

fn kit(g: &Game, c: &Data, p: Person, slot: Slot) -> String {
    g.members[&p]
        .kit
        .get(&slot)
        .map(|k| c.rules.items[k].name.clone())
        .unwrap_or_else(|| match slot {
            Slot::Tool => "No tool fitted".into(),
            other => format!("No {} fitted", other.label().to_lowercase()),
        })
}
pub(super) fn talent(a: Talent, controller: bool) -> String {
    match a {
        Talent::Flash => {
            let key = if controller { "LB" } else { "F" };
            return format!(
                "Fit to a tool. Start with its bearer alive in the party. Press {key} once per fight to stop the next sweep or the next hit on foes without sweeps."
            );
        }
        Talent::Reach => "Reach adds 7 physical attack to the bearer.",
        Talent::Guard => "Guard shields the bearer for 21 damage at the start of each fight.",
        Talent::Mend => "Mend heals a wounded ally for 6 each time the bearer strikes.",
    }.to_owned()
}
pub(super) fn weapon_icon(s: &Play, p: Person) -> &str {
    if p == Person::Copper {
        return "moth";
    }
    &s.data.rules.classes[&s.game.role(&s.data, p)].symbols[0]
}
pub(super) fn weapon(s: &Play, p: Person) -> &str {
    if p == Person::Copper {
        return "Copper wings";
    }
    &s.data.rules.classes[&s.game.role(&s.data, p)].weapon
}
/// Keep recruitment and formation on the same battle numbers, including
/// equipment, creature bonuses, speed and the interval floor.
pub(super) fn numbers(s: &Play, p: Person) -> [String; 8] {
    let g = &s.game;
    let c = &s.data;
    let f = g.fighter(c, p);
    let speed = g.stats(c, p)[2]
        + g.members[&p]
            .kit
            .values()
            .map(|k| c.rules.items[k].speed)
            .sum::<u32>();
    numbers_for(&f, speed)
}
pub(super) fn numbers_for(f: &Fighter, speed: u32) -> [String; 8] {
    [
        f.hp.to_string(),
        f.mp.to_string(),
        f.attack.to_string(),
        f.magic.to_string(),
        f.armor.to_string(),
        f.guard.to_string(),
        speed.to_string(),
        format!("{:.2}", HZ as f32 / f.interval as f32),
    ]
}

fn ability(s: &Play, f: &Fighter, topic: usize) -> (String, String) {
    let c = &s.data;
    let attack = f.normal_name(c);
    match topic {
        0 => {
            let source = s.game.members[&f.actor].kit.get(&Slot::Tool);
            let effect = match source {
                Some(id) => format!("{} adds a bonus in the hand slot.", c.rules.items[id].name),
                None => "The hand slot is open for a bonus.".into(),
            };
            (format!("{attack} uses {}.", weapon(s, f.actor)), effect)
        }
        1 => {
            // Combat truncates the magic contribution before applying
            // mastery, special attacks, route bonuses and hit variance.
            let half = f.magic / 2;
            let base = f.attack + half;
            let seconds = f.interval as f32 / HZ as f32;
            (
                format!("{attack} deals {base} base damage every {seconds:.2} s."),
                format!(
                    "{} attack + {half} from {} magic (half, rounded down).",
                    f.attack, f.magic
                ),
            )
        }
        _ => {
            let seconds = f.special_period() as f32 / HZ as f32;
            let effect = if f.actor == Person::Copper {
                "A charged wing cut deals 5 extra damage.".into()
            } else if f.class == Class::Lensmaker {
                format!(
                    "{} MP heals up to {} HP on the most wounded ally.",
                    f.mp_cost(),
                    4 + f.magic / 2
                )
            } else {
                c.rules.classes[&f.class].style.clone()
            };
            (
                format!("{} recharges in {seconds:.2} s.", f.special_name(c)),
                effect,
            )
        }
    }
}

pub(super) fn compare_link(u: &mut Pad, s: &Play, p: Person, x: f32, y: f32, w: f32) {
    if let Some(other) = s.candidates().into_iter().find(|&q| q != p) {
        u.link(x, y, w, "X", "Compare builds", Go(Compare(p, other)));
        u.tip(
            "Compare builds",
            "Choose either side. See both sets of stats with their current gear.",
        );
    }
}

/// The three selectors share a fixed detail area. A roll-over is a
/// preview, a click pins the same explanation after the pointer moves.
pub(super) fn profile(u: &mut Pad, s: &Play, p: Person, x: f32, y: f32, w: f32) {
    let g = &s.game;
    let c = &s.data;
    let f = g.fighter(c, p);
    let job = &c.rules.classes[&f.class];
    let cols = [
        (weapon_icon(s, p), "Weapon", weapon(s, p)),
        (&*job.symbols[1], "Attack", f.normal_name(c)),
        (&*job.symbols[2], "Special", f.special_name(c)),
    ];
    let span = w / 3.;
    let mut show = s.topic.min(2);
    let zones = std::array::from_fn::<_, 3, _>(|i| rect(x + span * i as f32, y, span - 4., 48.));
    for (i, &r) in zones.iter().enumerate() {
        if u.hit(r, ["W", "K", "L"][i], Action::Inspect(i)) {
            show = i;
        }
        u.reserve(r);
    }
    let accents = [GOLD, ROSE, MINT];
    for (i, ((mark, label, name), r)) in cols.iter().zip(zones).enumerate() {
        let tone = accents[i];
        let active = i == show;
        u.vertical(r, if active { alpha(tone, 58) } else { NAVY }, NIGHT);
        u.edge(
            r,
            alpha(tone, if active { 214 } else { 82 }),
            if active { 1.3 } else { 0.7 },
        );
        let px = r.left();
        u.mark(mark, px + 14., y + 14., 17., tone);
        u.label(
            px + 28.,
            y + 14.,
            span - if u.controller { 66. } else { 52. },
            label,
            tone,
        );
        if !u.controller {
            u.right(r.right() - 20., y + 14., 14., ["W", "K", "L"][i], PALE);
        }
        u.body(
            px + 7.,
            y + 34.,
            span - if u.controller { 48. } else { 18. },
            name,
            18.,
            WHITE,
        );
        if active {
            u.line(px + 2., y + 48., r.right() - 2., y + 48., tone, 2.);
        }
    }
    let (title, explanation) = ability(s, &f, show);
    u.rule_text(
        rect(x, y + 52., w - 4., 45.),
        &title,
        &explanation,
        accents[show],
    );
    u.rule(x, y + 101., w);
    u.stat_row(c, x, y + 117., w, &numbers(s, p));
    if !matches!(s.panel, Profile(_)) {
        let half = (w - 8.) * 0.5;
        compare_link(u, s, p, x, y + 176., half);
        u.link(
            x + half + 8.,
            y + 176.,
            half,
            "O",
            "View build",
            Go(Profile(p)),
        );
    }
}

fn formation_card(
    u: &mut Pad,
    s: &Play,
    p: Person,
    i: usize,
    chosen: bool,
    base: egui::Rect,
    n: usize,
) {
    let (g, c) = (&s.game, &s.data);
    let f = g.fighter(c, p);
    let job = &c.rules.classes[&f.class];
    let over = if let Some(from) = s.moving {
        u.hit(base, digit(n), Do(Cmd::Place(from, n as u8)))
    } else {
        u.hit(base, digit(i), Action::Ally(p))
    };
    if u.controller {
        u.pin(Some(egui::pos2(base.left() + 21., base.top() + 44.)));
    }
    let age = (s.panel_age - i as f32 * 0.067).max(0.);
    let intro = (1. - age / 0.38).max(0.);
    let bounce = (1. - s.selected_for / 0.36).max(0.);
    let impulse = (bounce * std::f32::consts::PI).sin();
    let lift = if chosen {
        4. + impulse * 5.
    } else if over {
        3.
    } else {
        0.
    };
    // The portrait, name and input belong to the new slot immediately.
    // Only a gold rim moves in from the old direction during a swap.
    let r = base.translate(egui::vec2(0., intro.powi(3) * 7. - lift));
    let (x, y, cx, w, h) = (r.left(), r.top(), r.center().x, r.width(), r.height());
    let trim = if chosen {
        GOLD
    } else if over {
        WHITE
    } else {
        Ink::from_rgb(171, 150, 111)
    };
    let shade = if chosen {
        Ink::from_rgb(112, 29, 39)
    } else {
        NAVY
    };
    u.flat(r.translate(egui::vec2(4., 6.)), alpha(NIGHT, 197));
    u.flat(r, NIGHT);
    if let Some(shift) = s.shift {
        let d = shift.offset(p, n, s.real_time);
        if d != bevy::prelude::Vec2::ZERO {
            let amount = d.length().min(1.);
            let rim = r
                .expand(2.)
                .translate(egui::vec2(d.x, d.y).normalized() * (amount * 5.));
            u.edge(rim, alpha(GOLD, (amount * 201.) as u8), 1.8);
        }
    }
    if chosen {
        u.edge(
            r.expand(2. + impulse * 4.),
            alpha(GOLD, (91. + bounce * 135.) as u8),
            1.8,
        );
    }
    u.edge(r, trim, 1.35);
    u.flat(r.shrink(3.), shade);
    let picture = rect(x + 6., y + 27., w - 12., h - 79.);
    u.art(avatar(p), picture);
    u.vertical(
        rect(picture.left(), picture.bottom() - 40., picture.width(), 40.),
        CLEAR,
        alpha(NIGHT, 210),
    );
    u.edge(picture, alpha(trim, 187), 0.8);
    u.edge(r.shrink(4.5), alpha(trim, 187), 0.7);
    for px in [x + 4.5, r.right() - 4.5] {
        for py in [y + 4.5, r.bottom() - 4.5] {
            u.gem(px, py, 2.7, trim);
        }
    }
    u.text(
        x + 11.,
        y + 16.,
        w - 55.,
        c.name(p),
        CAPS,
        15.9,
        WHITE,
        LEFT,
    );
    u.text(
        r.right() - 10.,
        y + 16.,
        40.,
        &format!("Lv {}", g.level(c, p)),
        LABEL,
        13.5,
        GOLD,
        RIGHT,
    );
    let tag = if s.moving.is_some() {
        digit(n)
    } else {
        digit(i)
    };
    if !u.controller {
        u.keycap(tag, x + 9., y + 44., chosen);
    }
    if g.group.first() == Some(&p) {
        u.grad(
            rect(cx - 34., picture.bottom() - 19., 68., 17.),
            [alpha(NIGHT, 220); 4],
            5.,
        );
        u.text(
            cx,
            picture.bottom() - 11.,
            59.,
            "FIRST HIT",
            LABEL,
            12.6,
            GOLD,
            MID,
        );
    }
    let icon = if p == Person::Copper {
        "moth"
    } else {
        &job.icon
    };
    u.mark(icon, x + 20., r.bottom() - 39., 18., GOLD);
    u.body(
        x + 35.,
        r.bottom() - 39.,
        w - 40.,
        if p == Person::Copper {
            "Companion"
        } else {
            &job.title
        },
        17.7,
        WHITE,
    );
    u.mark("heart", x + 19., r.bottom() - 18., 14., ROSE);
    u.text(
        x + 30.,
        r.bottom() - 18.,
        w / 2. - 29.,
        &f.hp.to_string(),
        SANS,
        13.4,
        WHITE,
        LEFT,
    );
    u.mark("drop", cx + 7., r.bottom() - 18., 14., MINT);
    u.text(
        cx + 18.,
        r.bottom() - 18.,
        w / 2. - 20.,
        &f.mp.to_string(),
        SANS,
        13.4,
        WHITE,
        LEFT,
    );
}

pub fn crew(u: &mut Pad, s: &Play) {
    let (g, c) = (&s.game, &s.data);
    let list = s.roster();
    let p = list[(s.page * 3 + s.selected).min(list.len() - 1)];
    let left = u.left();
    let end = u.right_edge();
    let extra = u.extra();
    let broad = extra >= 121.;
    let poster = if broad {
        164. + (extra - 121.) * 0.56
    } else {
        0.
    };
    let x = left + 11. + poster;
    let profile_width = 382. + extra * 0.38;
    let grid = x + profile_width + 29.;
    let field = end - grid;
    let pitch = (field - 66.) / 3.;
    let w = (pitch - 17.).min(176.);
    let slot = |n: usize| {
        rect(
            grid + 66. + pitch * (n % 3) as f32 + (pitch - w) * 0.5,
            124. + (n / 3) as f32 * 211.,
            w,
            192.,
        )
    };
    let active = g.group.contains(&p);
    let f = g.fighter(c, p);
    let job = &c.rules.classes[&f.class];
    u.cover();
    let celebration = s.joined_at.filter(|(_, start)| s.real_time - *start < 2.6);
    let count = format!("Formation    /    {} of {}", g.group.len(), c.rules.seats);
    if celebration.is_none() {
        u.heading("crest", &count, "Party");
    } else {
        u.label(left, 36., 167., &count, GOLD);
        u.title(left, 64., 121., "Party", 31.);
        u.rule(left, 96., end - left);
    }
    u.close();
    let home = g.here() == c.home();
    u.seal(if home { "gate" } else { "map" }, end - 314., 47., 39.);
    if home {
        u.link(end - 284., 47., 177., "T", "Expedition", Go(Tower));
    } else {
        u.link(end - 284., 47., 177., "M", "Route to the city", Go(Chart));
    }
    // A stable portrait stays out of the sockets. Only the selected
    // fighter changes when choosing a card or a reserve member.
    let portrait = if broad {
        rect(left, 115., poster - 7., 409.)
    } else {
        rect(x - 5., 110., 158., 122.)
    };
    u.vertical(
        rect(x - 7., 110., profile_width + 14., 367.),
        alpha(NIGHT, 115),
        alpha(NIGHT, 178),
    );
    u.frame(avatar(p), portrait);
    let (px, sw) = if broad {
        (x, profile_width)
    } else {
        (x + 164., profile_width - 164.)
    };
    let job_icon = if p == Person::Copper {
        "moth"
    } else {
        &job.icon
    };
    let level = g.level(c, p);
    let earned = g.members[&p].xp % c.rules.xp_per_level;
    let cap = c.rules.level_cap;
    let xp = if level < cap {
        format!("Lv {level}    /    {earned} of {} XP", c.rules.xp_per_level)
    } else {
        format!("Lv {level}    /    MAX")
    };
    u.seal(job_icon, px + 22., 135., 43.);
    u.label(
        px + 53.,
        134.,
        sw - 58.,
        if p == Person::Copper {
            "Companion"
        } else {
            &job.title
        },
        GOLD,
    );
    u.title(px, 171., sw, c.name(p), 35.);
    u.text(px, 206., sw - 5., &xp, SANS, 15., PALE, LEFT);
    u.bar(
        rect(px + 1., 222., sw - 5., 4.),
        if level == cap {
            1.
        } else {
            ratio(earned, c.rules.xp_per_level)
        },
        GOLD,
    );
    profile(u, s, p, x, 247., profile_width);
    u.rule(x, 440., profile_width);
    if active && g.group[0] != p {
        u.link(
            x,
            461.,
            profile_width * 0.55,
            "F",
            "Swap with leader",
            Do(Cmd::Lead(p)),
        );
    } else {
        u.label(
            x,
            461.,
            profile_width * 0.52,
            if active {
                "Leading the line"
            } else {
                "In reserve"
            },
            GOLD,
        );
    }
    u.link(
        x + profile_width * 0.58,
        461.,
        profile_width * 0.42,
        "G",
        if s.moving.is_some() {
            "Cancel"
        } else {
            "Move card"
        },
        Action::Arrange(p),
    );
    u.cmd(
        x,
        489.,
        profile_width,
        "E",
        &format!("Equipment   /   {}", c.name(p)),
        true,
        Go(Gear(p)),
    );
    if p != Person::Hero {
        u.cmd(
            x,
            539.,
            profile_width,
            "B",
            if active {
                "Wait in reserve"
            } else {
                "Join the party"
            },
            false,
            Do(Cmd::Seat(p)),
        );
    } else {
        u.prose(
            rect(x, 541., profile_width, 42.),
            if g.first_companion.is_some() && !g.proof_of_path {
                g.path_story(false)
            } else {
                "Select a card to see their stats. Equipment opens that person’s bag."
            },
            17.,
            PALE,
        );
    }

    for (row, (name, symbol, tone)) in [("Front", "shield", GOLD), ("Back", "feather", MINT)]
        .into_iter()
        .enumerate()
    {
        let cy = slot(row * 3).center().y;
        u.vertical(
            rect(grid, cy - 106., field, 211.),
            alpha(tone, 21),
            alpha(NIGHT, 82),
        );
        u.icon(symbol, grid + 32., cy - 14., 27.);
        u.text(grid + 32., cy + 15., 57., name, LABEL, 16., tone, MID);
    }
    let ranks = g.ranks();
    let mut cards = Vec::new();
    for (n, who) in ranks.into_iter().enumerate().take(c.rules.seats) {
        let r = slot(n);
        let key = if s.moving.is_some() { digit(n) } else { "" };
        let over = who.is_none() && u.hit(r, key, Do(Cmd::Place(s.moving.unwrap_or(p), n as u8)));
        let tone = if over || s.moving.is_some() {
            GOLD
        } else {
            alpha(PALE, 140)
        };
        u.flat(r, alpha(NIGHT, if over { 205 } else { 137 }));
        u.edge(r, alpha(tone, 98), 0.8);
        for pt in [
            r.left_top(),
            r.left_bottom(),
            r.right_top(),
            r.right_bottom(),
        ] {
            u.gem(pt.x, pt.y, 2.6, tone);
        }
        let mid = r.center();
        u.ring(mid.x, mid.y - 8., 15., 1., tone);
        u.line(mid.x - 6., mid.y - 8., mid.x + 6., mid.y - 8., tone, 1.4);
        u.line(mid.x, mid.y - 14., mid.x, mid.y - 2., tone, 1.4);
        u.text(
            mid.x,
            mid.y + 23.,
            w - 9.,
            &if over || s.moving.is_some() {
                format!("Place {}", c.name(s.moving.unwrap_or(p)))
            } else {
                format!("Space {}", n + 1)
            },
            LABEL,
            14.,
            tone,
            MID,
        );
        if let Some(person) = who {
            let i = list.iter().position(|q| *q == person).unwrap();
            cards.push((person, i, n));
        } else if !key.is_empty() {
            u.keycap(key, r.left() + 9., r.top() + 21., false);
        }
    }
    // Register occupied cards in rank order, after the empty slots.
    for (member, i, n) in cards {
        formation_card(u, s, member, i, p == member, slot(n), n);
    }
    let mut px = grid;
    let reserve = list.len() - g.group.len();
    let reserve_w = if reserve > 0 {
        ((field - 75.) / reserve as f32).min(128.)
    } else {
        0.
    };
    for (i, &other) in list
        .iter()
        .enumerate()
        .filter(|(_, v)| !g.group.contains(v))
    {
        if px == grid {
            u.label(px, 559., 65., "Reserve", GOLD);
            px += 71.;
        }
        let r = rect(px, 538., reserve_w - 4., 41.);
        let over = u.hit(
            r,
            if s.moving.is_some() { "" } else { digit(i) },
            Action::Ally(other),
        );
        if over || p == other {
            u.flat(r, alpha(GOLD, 45));
        }
        if u.controller {
            u.pin(Some(egui::pos2(px + 15., 559.)));
        }
        u.portrait(avatar(other), px + 24., 559., 41.);
        u.small(px + 47., 559., reserve_w - 52., c.name(other), WHITE);
        px += reserve_w;
    }
    if reserve == 0 {
        let lead = if g.group[0] == Person::Hero {
            "You take the first hit".into()
        } else {
            format!("{} takes the first hit", c.name(g.group[0]))
        };
        let text = if s.moving.is_some() {
            "Choose a space to move or swap."
        } else if u.controller {
            "Hold A and move to swap."
        } else {
            "Drag to move or swap."
        };
        u.small(
            grid + 5.,
            555.,
            field - 14.,
            &format!("{lead}. Front row first, left to right."),
            GOLD,
        );
        u.small(grid + 5., 577., field - 14., text, PALE);
    }
    let mut px = left;
    for (enabled, hotkey, label, destination, width) in [
        (true, "H", "People", Companions, 126.),
        (s.can_study(), "S", "Classes", Classes, 110.),
        (s.field_case_open(), "C", "Creatures", Case, 120.),
        (true, "Q", "City", World, 92.),
    ] {
        if enabled {
            u.link(px, 607., width, hotkey, label, Go(destination));
            px += width;
        }
    }
    if let Some((who, start)) = celebration {
        let age = s.real_time - start;
        let t = ((2.6 - age) * 2.8).min(1.);
        let cx = left + 359. + u.extra() * 0.54;
        let yy = 53. + 28. * (1. - age * 4.).max(0.).powi(2);
        u.grad(
            rect(cx - 190., yy - 30., 380., 60.),
            [alpha(NIGHT, (252. * t) as u8); 4],
            16.,
        );
        u.rule(cx - 156., yy + 25., 312.);
        u.icon("crest", cx - 147., yy, 36.);
        u.text(
            cx + 16.,
            yy,
            288.,
            &format!("{} joined the party", c.name(who)),
            TITLE,
            28.,
            alpha(GOLD, (255. * t) as u8),
            MID,
        );
        for j in 0..45 {
            let a = j as f32 * 2.39996;
            let rad = (0.18 + age.min(1.)) * ((j % 4) as f32 * 31. + 86.);
            let py = yy + a.sin() * rad * 0.62 + age * 58.;
            if (py - yy).abs() < 17. && (rad * a.cos()).abs() < 168. {
                continue;
            }
            u.gem(
                cx + rad * a.cos(),
                py,
                (1. + j as f32 % 3.) * t,
                alpha(if j % 3 == 0 { MINT } else { GOLD }, (210. * t) as u8),
            );
        }
    }
}

/// The registry remains useful before sockets are unlocked. It is a
/// record of individual catches, independent of the species bestiary.
fn field(u: &mut Pad, s: &Play) {
    let (g, c) = (&s.game, &s.data);
    let left = u.left();
    let end = u.right_edge();
    let x = left + 317. + u.extra() * 0.43;
    let right = end - 289. - u.extra() * 0.45;
    let w = end - right;
    u.cover();
    u.heading(
        "net",
        "Inventory    /    Living finds",
        "Captured creatures",
    );
    u.close();
    if !g.book.is_empty() {
        u.link(end - 300., 47., 194., "B", "Discovery book", Go(Book));
    }
    if g.captures.is_empty() {
        u.frame("louse", rect(left, 135., x - left + 75., 357.));
        u.title(x + 122., 225., end - x - 145., "No catches here yet", 34.);
        let bind = if u.controller { "X" } else { "C" };
        u.prose(rect(x+122.,280.,end-x-137.,138.),&format!("At {}% health or less, your party holds fire for {} seconds. Use {bind} to attempt a catch. Retreat to bring all your finds home.",c.road.catch_below,c.road.catch_time),20.,WHITE);
        if g.here() == c.home() {
            u.cmd(
                x + 125.,
                477.,
                end - x - 140.,
                "E",
                "Choose an expedition",
                true,
                Go(Tower),
            );
        } else {
            u.cmd(
                x + 125.,
                477.,
                end - x - 140.,
                "E",
                "Find the stair",
                true,
                Go(Chart),
            );
        }
        return;
    }
    let pages = g.captures.len().div_ceil(6);
    let page = s.page.min(pages - 1);
    let list: Vec<_> = g.captures.values().skip(page * 6).take(6).collect();
    let selected = s.selected.min(list.len() - 1);
    u.label(
        left,
        127.,
        x - left - 12.,
        &format!("Specimens   /   {}", g.captures.len()),
        GOLD,
    );
    if list.len() > 1 {
        u.tabs_hint(x - 165., 125., "Catch");
    }
    for (i, &a) in list.iter().enumerate() {
        let foe = &c.road.species[&a.species];
        let pos = rect(left, 149. + i as f32 * 65., x - left - 21., 59.);
        let hot = u.hit(pos, digit(i), Action::Select(i));
        let status = a.fitted.map_or_else(
            || "In storage".to_owned(),
            |p| format!("Fitted   /   {}", c.name(p)),
        );
        u.entry(
            pos,
            &format!("@{}", foe.avatar),
            &foe.name,
            &format!("{}   ·   {status}", a.talent.key()),
            &format!("№{}", a.id),
            i == selected,
            hot,
        );
    }
    // A short case should explain the next living find, even before the
    // workshop opens. Do not show an actionable socket before refinement.
    if list.len() <= 3 {
        let bind = if u.controller { "X" } else { "C" };
        u.rule(left, 379., x - left - 25.);
        u.seal("net", left + 15., 408., 30.);
        u.label(left + 39., 408., x - left - 67., "Bring another home", GOLD);
        u.prose(rect(left+3.,430.,x-left-34.,112.),
           &format!("At {}% health or less, the party holds fire for {} seconds. Use {bind} to try a catch. Retreat to protect your finds.",c.road.catch_below,c.road.catch_time),17.6,PALE);
    }
    u.page_keys(page, pages, left, 577.);
    let a = list[selected];
    let foe = &c.road.species[&a.species];
    let photo = rect(x, 123., right - x - 25., 285.);
    u.frame(&foe.avatar, photo);
    u.vertical(
        rect(x + 1., 272., photo.width() - 2., 135.),
        CLEAR,
        alpha(NIGHT, 246),
    );
    let origin = if let Some((one, two)) = a.parents {
        format!("Pairing   /   №{one} + №{two}")
    } else {
        format!("Expedition {}", a.trip)
    };
    u.label(x + 14., 354., photo.width() - 26., &origin, GOLD);
    u.title(x + 14., 382., photo.width() - 26., &foe.name, 27.);
    u.seal("moth", x + 18., 444., 37.);
    u.title(x + 49., 444., photo.width() - 53., a.talent.key(), 24.);
    u.prose(
        rect(x, 477., photo.width(), 101.),
        &talent(a.talent, u.controller),
        19.,
        WHITE,
    );
    let targets = s.roster();
    let at = targets.iter().position(|p| *p == s.target).unwrap_or(0);
    let bearer = targets[at];
    u.label(
        right,
        127.,
        w,
        if g.refined {
            "Choose a bearer"
        } else {
            "Tool sockets   /   ???"
        },
        GOLD,
    );
    let (label, action) = if !g.refined {
        u.frame("lens", rect(right, 150., w, 161.));
        if s.introduced("rim") {
            u.title(right, 345., w, "The glassworks", 25.);
            u.prose(rect(right,375.,w,111.),"Cut a second rim at the glassworks to fit a creature to a tool. You can still inspect every catch here.",18.,PALE);
            let i = s
                .work_recipes()
                .iter()
                .position(|k| *k == "rim")
                .unwrap_or(0);
            ("View the rim recipe".into(), Action::OpenAt(Craft, i))
        } else {
            u.title(right, 345., w, "Undiscovered", 25.);
            u.prose(
                rect(right, 375., w, 111.),
                "Your finds are safe here. Develop the ward to learn how to use their talents.",
                18.,
                PALE,
            );
            ("View the ward".into(), Go(Board))
        }
    } else {
        let cols = targets.len().min(4);
        let cell = w / cols as f32;
        for (i, p) in targets.iter().copied().enumerate() {
            let r = rect(
                right + cell * (i % cols) as f32,
                149. + (i / cols) as f32 * 78.,
                cell - 4.,
                73.,
            );
            let hot = u.hit(r, "", Action::Target(p));
            let color = if bearer == p {
                GOLD
            } else if hot {
                MINT
            } else {
                alpha(PALE, 70)
            };
            u.flat(r, alpha(NAVY, 171));
            u.edge(r, color, 1.);
            u.portrait(avatar(p), r.center().x, r.top() + 27., 52.);
            u.text(
                r.center().x,
                r.top() + 60.,
                r.width() - 4.,
                c.name(p),
                SANS,
                14.,
                if bearer == p || hot { color } else { WHITE },
                MID,
            );
            if u.controller {
                u.pin(Some(egui::pos2(r.left() + 12., r.top() + 13.)));
            }
        }
        u.link(
            right,
            323.,
            w,
            "T",
            "Next bearer",
            Action::Target(targets[(at + 1) % targets.len()]),
        );
        u.rule(right, 347., w);
        let tool = kit(g, c, bearer, Slot::Tool);
        u.label(
            right,
            369.,
            w,
            &format!("{}   /   {}", c.name(bearer), tool),
            GOLD,
        );
        let prev = g.captures.values().find(|v| v.fitted == Some(bearer));
        let has = g.members[&bearer].kit.contains_key(&Slot::Tool);
        let note = if let Some(p) = a.fitted {
            format!(
                "№{} is fitted to {}. Remove it before moving it to another bearer.",
                a.id,
                c.name(p)
            )
        } else if !has {
            "Equip a tool first. A class weapon alone has no socket.".into()
        } else if let Some(v) = prev {
            format!(
                "This returns №{} to storage. Only one creature fits each tool.",
                v.id
            )
        } else {
            "One free socket. Fitting this creature grants its talent while the tool is equipped."
                .into()
        };
        u.prose(rect(right, 393., w, 102.), &note, 18., WHITE);
        if a.fitted.is_some() {
            ("Remove from tool".into(), Do(Cmd::Fit(a.id, None)))
        } else if !has {
            ("Equip a tool".into(), Go(Gear(bearer)))
        } else {
            (format!("Fit to {tool}"), Do(Cmd::Fit(a.id, Some(bearer))))
        }
    };
    u.cmd(right + 5., 508., w - 12., "E", &label, true, action);
    if g.built(Project::Keeper) {
        u.cmd(
            right + 5.,
            562.,
            w - 12.,
            "Q",
            "Visit the keeper",
            false,
            Go(Keeper),
        );
    } else if s.display_site(Project::Keeper)
        && let Some(i) = s.sites().iter().position(|p| *p == Project::Keeper)
    {
        u.link(
            right,
            581.,
            w,
            "Q",
            "View keeper’s house",
            Action::OpenAt(Projects, i),
        );
    } else {
        u.label(right, 581., w, "???   /   Undiscovered", PALE);
    }
}

pub fn case(u: &mut Pad, s: &Play) {
    if s.panel == Case {
        return field(u, s);
    }
    let (g, c) = (&s.game, &s.data);
    u.cover();
    u.head("moth", "Keeper   /   Compatible pairs", "Choose a pair");
    u.back();
    if !g.book.is_empty() {
        u.link(648., 48., 193., "B", "Discovery book", Go(Book));
    }
    if !g.built(Project::Keeper) {
        u.frame("keeper", rect(46., 146., 428., 309.));
        u.title(514., 202., 450., "A desk for the keeper", 30.);
        u.prose(
            rect(516., 247., 417., 157.),
            "The keeper needs a workroom before you can pair two creatures. Remove them from any tools first.",
            20.,
            WHITE,
        );
        u.primary(553., "E", "View construction", Go(Projects));
        return;
    }
    let list = g.captures.values().collect::<Vec<_>>();
    if list.is_empty() {
        u.frame("louse", rect(47., 146., 431., 309.));
        u.title(517., 188., 437., "No creatures here yet", 31.);
        let bind = if u.controller { "X" } else { "C" };
        u.prose(
            rect(518., 239., 411., 180.),
            &format!("At {}% health or less, the party holds fire for {} seconds. Press {bind} to catch a creature. Retreat to bring every catch home.", c.road.catch_below, c.road.catch_time),
            20.,
            WHITE,
        );
        u.primary(553., "E", "Choose an expedition", Go(Tower));
        return;
    }
    let page = s.page.min((list.len() - 1) / 6);
    let visible = list.chunks(6).nth(page).unwrap();
    let choice = s.selected.min(visible.len() - 1);
    for (i, &spec) in visible.iter().enumerate() {
        let info = &c.road.species[&spec.species];
        let tag = if s.marks.contains(&spec.id) {
            "MARKED"
        } else if let Some(p) = spec.fitted {
            c.name(p)
        } else {
            "FREE"
        };
        let origin = if spec.parents.is_some() {
            "Keeper".into()
        } else {
            format!("Expedition {}", spec.trip)
        };
        u.row(
            rect_row(i),
            &format!("@{}", info.avatar),
            &format!("{}    №{}", info.name, spec.id),
            &format!("{}    /    {origin}", spec.talent.key()),
            tag,
            i,
            i == choice,
        );
    }
    let a = visible[choice];
    let foe = &c.road.species[&a.species];
    u.aside(
        &foe.avatar,
        &format!("{}    /    №{}", a.talent.key(), a.id),
        &foe.name,
        &talent(a.talent, u.controller),
    );
    u.page_keys(page, list.len().div_ceil(6), 47., 603.);
    let parents = s
        .marks
        .iter()
        .filter_map(|id| g.captures.get(id))
        .map(|v| format!("{} №{}", c.road.species[&v.species].name, v.id))
        .collect::<Vec<_>>()
        .join("  +  ");
    let mut note="Only the keeper’s known combinations can be paired. You can review the cost before committing.".to_owned();
    if let [left, right] = s.marks.as_slice() {
        match g.compatible(c, *left, *right) {
            Ok(_) => {
                note = "The keeper recognises this pairing. Its result remains a surprise.".into();
                u.primary(
                    505.,
                    "E",
                    "Review this pairing",
                    Go(ConfirmBreed(*left, *right)),
                );
            }
            Err(e) => note = e,
        }
    }
    if a.fitted.is_none() {
        u.alt(
            555.,
            "Q",
            &format!(
                "{} №{}",
                if s.marks.contains(&a.id) {
                    "Unmark"
                } else {
                    "Mark"
                },
                a.id
            ),
            Action::Mark(a.id),
        );
    } else {
        u.alt(
            555.,
            "Q",
            "Back to captured creatures",
            s.back_or_open(Case),
        );
    }
    u.hint(
        498.,
        "net",
        if parents.is_empty() {
            "Mark one creature at a time"
        } else {
            &parents
        },
        &note,
    );
}

pub fn pair(u: &mut Pad, s: &Play, a: u64, b: u64) {
    let g = &s.game;
    let c = &s.data;
    u.cover();
    u.head("net", "Keeper    /    Confirm", "One new entry");
    u.back();
    if let Err(e) = g.compatible(c, a, b) {
        u.hint(194., "net", "The pairing cannot go ahead", &e);
        return;
    }
    for (i, id) in [a, b].into_iter().enumerate() {
        let v = &g.captures[&id];
        let f = &c.road.species[&v.species];
        let x = 46. + i as f32 * 287.;
        u.frame(&f.avatar, rect(x, 152., 268., 225.));
        u.title(x, 403., 272., &format!("{}    №{}", f.name, v.id), 25.);
        u.label(x, 435., 260., v.talent.key(), GOLD);
    }
    u.seal("moth", 791., 225., 86.);
    u.text(791., 310., 322., "Unknown result", TITLE, 32., WHITE, MID);
    u.prose(rect(645.,349.,307.,105.),"The result could be weaker or stronger. Its talent is a new draw. It can be paired again if compatible.",18.,PALE);
    u.hint(
        500.,
        "cross",
        "Permanent    /    Both parents will be consumed",
        "You lose both creatures permanently. The discovery book keeps a record of them.",
    );
    u.primary(506., "E", "Use both and pair", Do(Cmd::Breed(a, b)));
    u.alt(555., "Q", "Keep both", Action::Back);
}
pub fn book(u: &mut Pad, s: &Play) {
    let g = &s.game;
    let c = &s.data;
    u.cover();
    u.head(
        "book",
        "Field guide    /    Discoveries",
        "The keeper’s book",
    );
    u.back();
    if g.book.is_empty() {
        u.frame("keeper", rect(47., 153., 404., 312.));
        u.prose(rect(506.,207.,428.,171.),"The keeper writes down the parents and the result of every pairing. The first two pages are still stuck together.",22.,WHITE);
        u.primary(553., "E", "Visit the keeper", Go(Keeper));
        return;
    }
    let page = s.page.min((g.book.len() - 1) / 6);
    let items = g
        .book
        .iter()
        .rev()
        .skip(page * 6)
        .take(6)
        .collect::<Vec<_>>();
    let pick = s.selected.min(items.len() - 1);
    for (i, &d) in items.iter().enumerate() {
        let first = &c.road.species[&d.first.species].name;
        let other = &c.road.species[&d.second.species].name;
        let f = &c.road.species[&d.species];
        u.row(
            rect_row(i),
            &format!("@{}", f.avatar),
            &f.name,
            &format!("{first} + {other}"),
            &format!("№{}", d.offspring),
            i,
            i == pick,
        );
    }
    let d = items[pick];
    let f = &c.road.species[&d.species];
    let k = |v: &Specimen| {
        format!(
            "{} №{}   /   {}",
            c.road.species[&v.species].name,
            v.id,
            v.talent.key()
        )
    };
    u.aside(
        &f.avatar,
        &format!("Discovery    /    №{}", d.offspring),
        &f.name,
        &format!("{}\n{}", k(&d.first), k(&d.second)),
    );
    // The two names above belong to the parents. Keep the discovered
    // talent with its own effect, including when it differs from both.
    let (outcome, state) = if let Some(v) = g.captures.get(&d.offspring) {
        (
            format!("Result   /   {}", v.talent.key()),
            talent(v.talent, u.controller),
        )
    } else {
        (
            "Observed result".into(),
            "This individual went on to become a parent.".into(),
        )
    };
    u.hint(
        505.,
        "feather",
        &format!("{outcome}    /    Other outcomes possible"),
        &state,
    );
    u.page_keys(page, g.book.len().div_ceil(6), 47., 600.);
    u.primary(506., "E", "View captured creatures", Go(Case));
    u.alt(555., "Q", "Visit the keeper", Go(Keeper));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normal_attack_explains_truncated_magic_and_uses_the_real_interval() {
        let data = Data::bundled().unwrap();
        let game = Game::new(&data, 7, 100);
        let s = Play::new(data, game, "content".into(), None);
        let mut fighter = s.game.fighter(&s.data, Person::Hero);
        fighter.attack = 10;
        fighter.magic = 5;
        fighter.interval = HZ * 2 + HZ / 6;
        let (title, body) = ability(&s, &fighter, 1);
        assert!(title.contains("12 base damage every 2.17 s"));
        assert_eq!(body, "10 attack + 2 from 5 magic (half, rounded down).");
        fighter.magic = 6;
        fighter.interval = HZ;
        assert!(
            ability(&s, &fighter, 1)
                .0
                .contains("13 base damage every 1.00 s")
        );
    }
}
