use super::*;
use crate::desktop::FamilyRow as Page;
use Action::{Do, Go, Then};
use Panel::*;

fn companion(c: &Data, g: &Game, p: Person) -> String {
    let v = &g.people[&p];
    if let Some(reason) = g.invitation_line(p) {
        return reason.into();
    }
    if !v.met {
        return c.people[&p].greeting.clone();
    }
    if let Some(w) = &v.expecting {
        return format!(
            "Expecting   /   {}",
            count(w.due.saturating_sub(g.time) as u32)
        );
    }
    if let Some(e) = v.ending {
        return c.people[&p].echo[usize::from(e == Bond::Date)].clone();
    }
    if v.joined {
        return format!("Gift idea   /   {}", c.people[&p].clue);
    }
    if g.can_recruit(c, p).is_ok() {
        return format!("Talk to {} to invite her along.", c.name(p));
    }
    if p == Person::Sela && !g.proof_of_path {
        return if v.trust >= c.rules.threshold {
            "Clear the first floor with your first companion to invite Sela.".into()
        } else {
            format!(
                "Sela can join at {} trust once you clear the first floor with your first companion.",
                c.rules.threshold
            )
        };
    }
    if v.trust < c.rules.threshold {
        format!(
            "At {} trust, you can invite {} to join you.",
            c.rules.threshold,
            c.name(p)
        )
    } else {
        format!("Talk to {} about joining you.", c.name(p))
    }
}

/// Recruitment and position describe different things. Walking over
/// never recruits anyone, even when their invitation is ready.
pub(super) fn status(s: &Play, p: Person) -> &'static str {
    let g = &s.game;
    if g.group.contains(&p) {
        "In party"
    } else if g.joined(p) {
        "In reserve"
    } else if g.needs_to_listen(p) {
        "Not recruited · Talk"
    } else if g.can_recruit(&s.data, p).is_ok() {
        "Ready to recruit"
    } else {
        "Not recruited"
    }
}

pub fn residents(u: &mut Pad, s: &Play) {
    let (g, c) = (&s.game, &s.data);
    let left = u.left();
    let end = u.right_edge();
    let spine = left + 235. + u.extra() * 0.19;
    let x = end - 417. - u.extra() * 0.62;
    let w = end - x;
    let plate = rect(spine + 18., 115., x - spine - 42., 380.);
    u.cover();
    u.heading("heart", "Lantern Ward    /    Contacts", "People");
    u.tabs_hint(end - 301., 47., "Person");
    u.close();
    let list = c
        .people
        .keys()
        .copied()
        .filter(|&p| g.present(c, p))
        .collect::<Vec<_>>();
    if list.is_empty() {
        u.hint(
            221.,
            "gate",
            "No visitors yet",
            "The first house has room for two travellers.",
        );
        return;
    }
    let pick = s.selected.min(list.len() - 1);
    u.line(spine, 115., spine, 577., alpha(GOLD, 124), 1.);
    u.gem(spine, 119., 3., GOLD);
    u.gem(spine, 577., 3., GOLD);
    for (i, &p) in list.iter().enumerate() {
        let who = &c.people[&p];
        let band = rect(left, 116. + i as f32 * 78., spine - left - 15., 68.);
        let hot = u.hit(band, digit(i), Action::Select(i));
        u.entry(
            band,
            &format!("@{}", who.avatar),
            &who.name,
            status(s, p),
            "",
            i == pick,
            hot,
        );
        if !u.controller {
            u.right(band.right() - 10., band.top() + 20., 19., digit(i), GOLD);
        }
    }
    if !list.contains(&Person::Sela)
        && s.display_site(Project::Stall)
        && let Some(site) = s.sites().iter().position(|&p| p == Project::Stall)
    {
        let (hint, caption, destination) = if g.sela_due {
            (
                "The house is empty. Win one fight in Lantern Wood to bring Sela back.",
                "Plan an expedition",
                Go(Tower),
            )
        } else {
            (
                super::town::stall_step(s).1,
                "Tinker’s house",
                Action::OpenAt(Projects, site),
            )
        };
        u.rule(left, 322., spine - left - 16.);
        u.label(left, 348., spine - left - 16., "Copper field", GOLD);
        u.prose(rect(left, 366., spine - left - 24., 89.), hint, 17., PALE);
        u.link(left, 477., spine - left - 20., "P", caption, destination);
    }
    if g.auto_talk
        && let Some(person) = g.focus
    {
        u.link(
            left,
            555.,
            spine - left - 20.,
            "A",
            &format!("Stop Auto with {}", c.name(person)),
            Do(Cmd::AutoTalk(false)),
        );
    }
    let p = list[pick];
    let r = &c.people[&p];
    let v = &g.people[&p];
    let class = &c.rules.classes[&g.role(c, p)];
    u.frame(&r.avatar, plate);
    u.vertical(
        rect(plate.left() + 1., 358., plate.width() - 2., 136.),
        CLEAR,
        alpha(NIGHT, 248),
    );
    u.title(plate.left() + 15., 443., plate.width() - 31., &r.name, 35.);
    let place = match p {
        Person::Kiva => "Lantern Ward / Road watch",
        Person::Nella => "Inside   /   By the fire",
        Person::Venn => "Outside   /   By the road",
        Person::Sela => "East Street   /   Tinker’s stall",
        _ => "Lantern Ward",
    };
    u.label(plate.left() + 15., 476., plate.width() - 27., place, GOLD);
    u.seal(&class.icon, x + 19., 135., 38.);
    u.title(
        x + 46.,
        134.,
        w * 0.5,
        &format!("{}    ·    Lv {}", class.title, g.level(c, p)),
        23.,
    );
    u.right(
        end,
        135.,
        w * 0.39,
        status(s, p),
        if v.joined { MINT } else { GOLD },
    );
    loadout::profile(u, s, p, x, 170., w);
    u.rule(x, 369., w);
    if v.met {
        trust_meter(u, s, p, x, 393., w);
    } else {
        u.label(x, 393., w, "You haven’t spoken yet", GOLD);
    }
    let detail = if g.needs_to_listen(p) {
        g.path_story(g.proof_of_path).to_string()
    } else if !v.met && matches!(p, Person::Nella | Person::Venn) && g.first_companion.is_none() {
        "You can hear both travellers out. Choose one companion for your first climb.".to_owned()
    } else if !v.met {
        r.greeting.clone()
    } else if v.gift && v.joined && v.ending.is_none() && v.expecting.is_none() {
        r.thanks.clone()
    } else {
        companion(c, g, p)
    };
    u.prose(rect(x, 429., w, 77.), &detail, 18., WHITE);
    let (label, act) = if s.actor_at(p).is_some() {
        (format!("Walk to {}", r.name), Action::Approach(p))
    } else if p == Person::Sela && s.at_pond() {
        (
            "Visit Sela on East Street".into(),
            Action::WalkExit("street".into()),
        )
    } else if p == Person::Sela {
        ("Find the tinker’s stall on the map".into(), Go(Chart))
    } else if p == Person::Kiva {
        ("Find Kiva in Lantern Ward".into(), Go(Chart))
    } else {
        ("Find Lantern Ward".into(), Go(Chart))
    };
    u.cmd(x + 4., 516., w - 9., "E", &label, true, act);
    if v.joined && s.family_open() {
        u.link(
            x + 4.,
            585.,
            w - 14.,
            "Q",
            "Open the family book",
            Go(Family),
        );
    } else {
        u.link(x + 4., 585., w - 14., "Q", "Walk freely", Go(World));
    }
}

/// Lay out the complete paragraph once. Fading neighbouring words in place
/// avoids the line jumps caused by re-wrapping a growing substring.
fn speak(u: &Pad, r: egui::Rect, msg: &str, mut size: f32, age: f32, ink: Ink) -> f32 {
    let mut placed = Vec::new();
    loop {
        placed.clear();
        let (mut x, mut y) = (0., 0.);
        let face = egui::FontId::new(
            size * u.scale,
            egui::FontFamily::Name(u.lib.face(VOICE, BODY).into()),
        );
        let gap = size * if u.lib.studio_faces { 0.27 } else { 0.21 };
        let height = size * if u.lib.studio_faces { 1.18 } else { 1.12 };
        for word in msg.split_whitespace() {
            let run = u.painter.layout_no_wrap(word.into(), face.clone(), ink);
            let width = run.size().x / u.scale;
            if x + width > r.width() && x > 0. {
                x = 0.;
                y += height;
            }
            placed.push((word, run, x, y));
            x += width + gap;
        }
        // A long compound can run past the right edge even if its height fits.
        let fits = y + height <= r.height()
            && placed
                .iter()
                .all(|(_, run, x, _)| x + run.mesh_bounds.right() / u.scale <= r.width());
        if fits || size <= 13. {
            // Balance short last lines in the installed reader. Use the
            // complete spoken text before revealing the first word.
            if u.lib.studio_faces && y > 0. && x < r.width() * 0.48 {
                let mut width = r.width();
                for fraction in [0.94, 0.88, 0.82, 0.76, 0.70] {
                    let trial = r.width() * fraction;
                    let mut lines = 0.;
                    let mut used = 0.;
                    for (_, gal, _, _) in &placed {
                        let w = gal.size().x / u.scale;
                        if used > 0. && used + w > trial {
                            lines += height;
                            used = 0.;
                        }
                        used += w + gap;
                    }
                    if lines > y {
                        break;
                    }
                    width = trial;
                    if used >= 0.65 * trial {
                        break;
                    }
                }
                x = 0.;
                y = 0.;
                for (_, gal, tx, ty) in &mut placed {
                    let w = gal.size().x / u.scale;
                    if x > 0. && x + w > width {
                        y += height;
                        x = 0.;
                    }
                    *tx = x;
                    *ty = y;
                    x += w + gap;
                }
            }
            {
                // Rounding a glyph to the atlas can put its last descender
                // a fraction of a pixel below the line box. Lift the complete
                // paragraph together, including words that are still hidden.
                let bottom = placed
                    .iter()
                    .map(|(_, run, _, y)| y + run.mesh_bounds.bottom() / u.scale)
                    .fold(0.0_f32, f32::max);
                if bottom > r.height() {
                    let lift = ((bottom - r.height()) * u.scale).ceil() / u.scale;
                    for (_, _, _, y) in &mut placed {
                        *y -= lift;
                    }
                }
            }
            break;
        }
        size -= 0.5;
    }
    let speed = 0.064;
    for (i, (word, gal, x, y)) in placed.iter().enumerate() {
        let local = age - i as f32 * speed;
        if local <= 0. {
            break;
        }
        let t = (local / 0.19).min(1.);
        let accent = word.ends_with('?')
            || ["flame", "trust", "light", "map", "lantern", "together"]
                .contains(&word.trim_matches(|c: char| !c.is_alphabetic()));
        let wave = if accent {
            (local * 11.).sin() * (1. - local * 1.1).max(0.) * 2.8
        } else {
            0.
        };
        let motion = wave + 4. * (1. - t).powi(2);
        let anchor = {
            let bounds = gal.mesh_bounds;
            let top = -bounds.top() / u.scale;
            let bottom = r.height() - bounds.bottom() / u.scale;
            u.p(
                r.left() + x,
                r.top() + (y + motion).clamp(top, bottom.max(top)),
            )
        };
        let col = alpha(
            if accent && ink == PALE { GOLD } else { ink },
            (t * 255.) as u8,
        );
        u.painter
            .galley_with_override_text_color(anchor, gal.clone(), col);
    }
    placed.len() as f32 * speed + 0.14
}

fn trust_meter(u: &Pad, s: &Play, p: Person, x: f32, y: f32, width: f32) {
    let r = &s.game.people[&p];
    let ready = !s.game.needs_to_listen(p) && s.game.can_recruit(&s.data, p).is_ok();
    let heat = s.trust_heat(p);
    let inline = s.panel == Companions && heat > 0.;
    // Recruitment is a milestone. Keep one scale even when a gift
    // carries the relationship past it in a single step.
    let goal = s.data.rules.maximum;
    let chat = matches!(s.panel, Talk(_) | Answer(..));
    let amount = format!("{} / {}", r.trust, goal);
    if chat {
        let milestone = if ready {
            "CAN JOIN".to_owned()
        } else if r.joined {
            String::new()
        } else if s.game.needs_to_listen(p) {
            "LISTEN".to_owned()
        } else if (s.game.other_traveller() == Some(p) || p == Person::Sela)
            && !s.game.proof_of_path
        {
            "CLEAR FLOOR 1".to_owned()
        } else if r.trust < s.data.rules.threshold {
            format!("INVITE AT {}", s.data.rules.threshold)
        } else {
            "TALK FIRST".to_owned()
        };
        u.icon("heart", x + 9., y, 16. + heat * 6.);
        let label = u.text(x + 25., y, 51., "TRUST", LABEL, 16., GOLD, LEFT);
        let start = x + 25. + label + 9.;
        let digits = u.text(
            start,
            y,
            60.,
            &amount,
            u.lib.face(VALUE, LABEL),
            17.,
            WHITE,
            LEFT,
        );
        u.text(
            x + width - 2.,
            y,
            (x + width - start - digits - 12.).min(122.),
            &milestone,
            LABEL,
            16.,
            if ready { MINT } else { GOLD },
            RIGHT,
        );
    } else {
        u.icon("heart", x + 13., y, 21. + heat * 11.);
        u.label(x + 35., y, 93., "Trust", GOLD);
        u.text(
            x + width - 2.,
            y,
            89.,
            &amount,
            u.lib.face(VALUE, LABEL),
            15.,
            WHITE,
            RIGHT,
        );
    }
    if inline {
        // The People list keeps the left column for Copper and Auto.
        u.right(
            x + width - 79.,
            y,
            119.,
            &format!("{}  +{} Trust", s.data.name(p), s.gained),
            MINT,
        );
    }
    // Credit the full amount immediately. Only the new segments gleam.
    for i in 0..goal {
        let span = width / goal as f32;
        let start = x + span * i as f32;
        let filled = i < r.trust;
        let added = filled && i >= r.trust.saturating_sub(s.gained);
        let color = if added && heat > 0. {
            let blend = |a: u8, b: u8| (a as f32 + (b as f32 - a as f32) * heat) as u8;
            Ink::from_rgb(
                blend(MINT.r(), WHITE.r()),
                blend(MINT.g(), WHITE.g()),
                blend(MINT.b(), WHITE.b()),
            )
        } else {
            MINT
        };
        if chat {
            u.flat(
                rect(start, y + 14., span - 4., 3.),
                if filled { color } else { alpha(PALE, 93) },
            );
        } else {
            u.bar(
                rect(start, y + 14., span - 3., 7.),
                if filled { 1. } else { 0. },
                color,
            );
        }
    }
    // The result line already announces gains in Answer. During Auto
    // Talk the class caption briefly gives its place to the same feedback.
    if heat > 0. && matches!(s.panel, Talk(_)) {
        let cx = u.left() + 114. + u.extra() * 0.28;
        u.mark("heart", cx - 64., 527., 17., MINT);
        u.text(
            cx - 48.,
            527.,
            156.,
            &format!("+{} TRUST", s.gained),
            LABEL,
            19. + heat * 3.,
            MINT,
            LEFT,
        );
    }
}

fn response(a: &str) -> (&str, &str) {
    match a
        .split_once("  ·  ")
        .and_then(|(_, s)| s.split_once("  ·  "))
    {
        Some(("Trust rose", body)) => ("+1 Trust", body),
        Some(("No change", body)) => ("Trust unchanged", body),
        Some(pair) => pair,
        None => ("A moment together", a),
    }
}

fn advance(u: &mut Pad, x: f32, y: f32, w: f32, revealing: bool, label: &str) {
    let (title, act) = if revealing {
        ("Show full line", Action::Read)
    } else {
        (label, Action::AdvanceLine)
    };
    u.cmd(x, y, w, "Enter", title, true, act);
}

/// Keep the vista visible. Neither skipping a line nor hiding the portrait
/// changes the relationship a second time.
fn outing(u: &mut Pad, s: &Play, p: Person, b: Bond) {
    use crate::desktop::Line;
    let info = &s.data.people[&p];
    let (lines, last, kind) = match b {
        Bond::Date => (&info.outing, &info.date, "Date"),
        Bond::Friends => (&info.together, &info.friend, "Time as friends"),
    };
    let n = if let Line::Outing(n) = s.line { n } else { 2 };
    let (actor, body) = match n {
        0 => (info.name.as_str(), lines[0].as_str()),
        1 => ("You", lines[1].as_str()),
        _ => (kind, last.as_str()),
    };
    let (a, z) = (u.left() + 5., u.right_edge() - 5.);
    let v = u.viewport;
    let t = s.panel_age;
    let age = (s.real_time - s.visit_at).max(0.);
    // Keep the horizon clear. The first fade ends below the controls,
    // and the second builds behind the spoken line without a panel edge.
    let stops = [
        (v.top(), NIGHT),
        (56., alpha(NIGHT, 212)),
        (114., CLEAR),
        (343., CLEAR),
        (405., alpha(NIGHT, 82)),
        (453., alpha(NIGHT, 192)),
        (492., alpha(NIGHT, 218)),
        (v.bottom(), alpha(NIGHT, 244)),
    ];
    for pair in stops.windows(2) {
        let [(y, color), (end, next)] = [pair[0], pair[1]];
        if color != CLEAR || next != CLEAR {
            u.vertical(rect(v.left(), y, v.width(), end - y), color, next);
        }
    }
    u.label(
        a,
        42.,
        250.,
        &format!("{kind}   /   {}   /   {} of 3", info.name, n + 1),
        GOLD,
    );
    u.link(
        z - 307.,
        42.,
        177.,
        "P",
        if s.show_portrait {
            "Hide portrait"
        } else {
            "Show portrait"
        },
        Action::TogglePortrait,
    );
    u.link(z - 94., 42., 101., "Esc", "Back", Action::Back);
    let dx = if s.show_portrait { 165. } else { 27. };
    let hero = n == 1;
    if s.show_portrait {
        let x = a + 83.;
        let y = 503. + (age * 2.).sin() * 2.;
        u.ring(x, y, 65. + (age * 2.2).sin() * 1.5, 1., GOLD);
        u.portrait(&info.avatar, x, y, 149.);
        u.ring(
            z - 83.,
            y,
            65.,
            if hero { 2. } else { 1. },
            if hero { GOLD } else { PALE },
        );
        u.portrait("hero", z - 83., y, 149.);
    }
    let x = a + dx;
    let w = z - a - 2. * dx;
    let face = if n < 2 { SIGNATURE } else { SECTION };
    let tone = match n {
        0 => GOLD,
        1 => MINT,
        _ => WHITE,
    };
    u.text(x, 459., w, actor, u.lib.face(face, TITLE), 31., tone, LEFT);
    let duration = speak(u, rect(x, 489., w, 62.), body, 23., t, WHITE);
    for i in 0..3 {
        u.gem(
            x + 6. + 21. * i as f32,
            578.,
            if i == n { 6. } else { 4. },
            if i <= n { GOLD } else { alpha(PALE, 97) },
        );
    }
    advance(
        u,
        x + w - 259.,
        562.,
        259.,
        t < duration,
        if n == 2 {
            "Return to conversation"
        } else {
            "Continue"
        },
    );
}

pub fn talk(u: &mut Pad, s: &Play, p: Person) {
    use crate::desktop::Line;
    if let Visit(_, b) = s.panel {
        return outing(u, s, p, b);
    }
    let g = &s.game;
    let c = &s.data;
    let who = &c.people[&p];
    let r = &g.people[&p];
    let scene = &who.scenes[g.scene(c, p)];
    let answering = matches!(s.panel, Answer(..));
    let auto = g.auto_talk && g.focus == Some(p);
    let ready = !g.needs_to_listen(p) && g.can_recruit(c, p).is_ok();
    let waiting = g.invitation_line(p);
    let errand = g
        .first_companion
        .filter(|_| {
            waiting.is_some()
                && !g.needs_to_listen(p)
                && !g.proof_of_path
                && r.trust >= c.rules.threshold
        })
        .map(|first| {
            if g.here() != c.home() {
                ("Find the way back to Lantern Ward", Chart)
            } else if !g.group.contains(&first) {
                ("Bring your first companion out of reserve", Crew)
            } else if first == Person::Venn {
                ("Find the blue flame with Venn  ·  Floor 1", Tower)
            } else {
                ("Find the missing turn with Nella  ·  Floor 1", Tower)
            }
        });
    let recruit = match p {
        Person::Nella if waiting.is_some() => "Show the flame  ·  Recruit Nella".into(),
        Person::Venn if waiting.is_some() => "Show the turn  ·  Recruit Venn".into(),
        _ => format!("Recruit {}  ·  {}", who.name, c.role_name(who.class)),
    };
    let (left, end) = (u.left(), u.right_edge());
    let room = u.extra();
    // Follow the painted silhouettes. The speakers keep their size and
    // the space between them opens up as the window grows.
    let shoulder = match p {
        Person::Kiva => 400. - room * 0.66,
        Person::Sela => 385. - room * 0.61,
        Person::Venn => 336. - room * 0.49,
        _ => 384. - room * 0.44,
    };
    let player = end - 84. - room * 0.28;
    let inner = player - 191. - room * 0.06;
    let width = (inner - shoulder).min(600.);
    let x = (shoulder + inner - width) * 0.5;
    let v = u.viewport;
    let top = s.panel_age;
    let clock = s.real_time;
    let heat = s.trust_heat(p);
    let hero = s.line.hero() && !answering;
    let intro = s.line != Line::Choices;
    let unknown = matches!(s.line, Line::Welcome | Line::AskName);
    let speaker = if unknown {
        match p {
            Person::Nella => "The cleric",
            Person::Venn => "The knight",
            Person::Kiva => "The warrior",
            _ => "The visitor",
        }
    } else {
        who.name.as_str()
    };
    let accent = if hero { MINT } else { GOLD };
    let role = &c.rules.classes[&who.class].icon;
    // Keep the 3D conversation visible above the reply shelf. Reserve
    // extra rows only for unlocked actions and keep the footer anchored.
    let extra = ready || errand.is_some();
    let options = 1
        + usize::from(extra)
        + usize::from(!r.gift && g.amount(&who.favorite) > 0)
        + usize::from(g.can_tip(c, p))
        + 2 * usize::from(r.trust >= c.rules.threshold)
        + usize::from(g.invitation(c, p).is_ok() || r.joined && s.family_open());
    let first_row = if answering {
        369. - options.saturating_sub(4) as f32 * 43.
    } else if intro {
        476.
    } else if extra {
        337.
    } else {
        380.
    };
    // The introduction sits lower to leave room for the Ward. Once the
    // conversation starts, keep the name in place even at six choices.
    let shelf = if intro && !answering {
        first_row - 214.
    } else {
        85.
    };

    // Leave the Ward visible in the distance, but keep the two portraits
    // in front of the soft falloff behind the type.
    u.shade(66);
    u.vertical(
        rect(v.left(), v.top(), v.width(), 117. - v.top()),
        NIGHT,
        CLEAR,
    );
    // A filled rectangle rounds to pixels. Joining it to a gradient
    // at a half pixel left a bright seam. Share the edge in one mesh.
    let veil = |u: &Pad, start: f32, stop: f32, ink: Ink| {
        let mut mesh = egui::epaint::Mesh::default();
        for (y, color) in [(start, CLEAR), (stop, ink), (v.bottom(), ink)] {
            mesh.colored_vertex(u.p(v.left(), y), color);
            mesh.colored_vertex(u.p(v.right(), y), color);
        }
        mesh.indices
            .extend_from_slice(&[0, 1, 3, 0, 3, 2, 2, 3, 5, 2, 5, 4]);
        u.painter.add(egui::Shape::mesh(mesh));
    };
    veil(u, shelf - 231., shelf - 18., alpha(NIGHT, 224));
    let enter = if matches!(s.line, Line::Welcome | Line::Hurt) {
        (1. - top * 3.7).max(0.).powi(3)
    } else {
        0.
    };
    u.speaker(&who.avatar, heat, enter, clock);
    u.cutout(player, Person::Hero, hero || !intro, clock, 0.);
    u.label(
        left,
        37.,
        300.,
        match p {
            Person::Kiva => "Lantern Ward    /    Road watch",
            Person::Nella => "Lantern Ward    /    Hearth",
            Person::Venn => "Lantern Ward    /    Gate",
            _ => "East street",
        },
        WHITE,
    );
    u.link(end - 104., 37., 104., "Esc", "Back", Action::Back);
    // Only the hem fades under navigation. Keep the role with its
    // portrait, and name the person speaking just once.
    veil(u, 423., 548., alpha(NIGHT, 248));
    let visitor = left + 114. + room * 0.28;
    let role_tag = |xx: f32, icon: &str, title: &str, tone| {
        u.mark(icon, xx - 64., 527., 17., tone);
        u.text(
            xx - 48.,
            527.,
            156.,
            title,
            u.lib.face(COMMAND, SANS),
            17.,
            WHITE,
            LEFT,
        );
    };
    if heat <= 0. || answering {
        let caption = if hero && !unknown {
            format!("{}  ·  {}", speaker, c.role_name(who.class))
        } else {
            c.role_name(who.class).to_owned()
        };
        role_tag(visitor, role, &caption, GOLD);
    }
    let hero_tag = if hero {
        c.role_name(g.hero).to_owned()
    } else {
        format!("You  ·  {}", c.role_name(g.hero))
    };
    role_tag(
        player - 12.,
        &c.rules.classes[&g.hero].icon,
        &hero_tag,
        MINT,
    );
    let name_width = u.text(
        x,
        shelf + 24.,
        if unknown || hero { width } else { width * 0.34 },
        if hero { "You" } else { speaker },
        u.lib.face(SIGNATURE, CAPS),
        31.,
        accent,
        LEFT,
    );
    if !hero && !unknown {
        let w = (width - name_width - 24.).min(260.);
        trust_meter(u, s, p, x + width - w, shelf + 19., w);
    }
    let reply_tag = |u: &mut Pad, revealing: bool, caption: &str| {
        let y = first_row - 20.;
        if revealing {
            // Use the reply heading’s space for the transient skip action.
            // No control should float over a portrait, even for a single word.
            // Leave the emphasis to the player's actual selection once they focus a control.
            if !u.controller && u.pointer.is_none() && s.hotkey.is_none() {
                letterpress::sheet(u, rect(x, y - 14., 192., 28.), alpha(RED, 64));
            }
            u.link(x, y, 192., "Enter", "Show full line", Action::Read);
            return;
        }
        let label = u.text(x + width, y, width - 48., caption, LABEL, 17., MINT, RIGHT);
        let stop = x + width - label - 16.;
        u.across(rect(x, y, stop - x, 1.), CLEAR, alpha(MINT, 150));
        u.gem(stop, y, 2.7, MINT);
    };
    if answering {
        let Answer(_, a) = &s.panel else {
            unreachable!()
        };
        let (lead, body) = response(a);
        u.label(
            x,
            shelf + 54.,
            width,
            lead,
            if lead.contains("Trust") && !lead.contains("unchanged") {
                MINT
            } else {
                GOLD
            },
        );
        let end_at = speak(u, rect(x, shelf + 67., width, 90.), body, 21., top, WHITE);
        let mut choices = vec![("E", scene.ask.clone(), Action::Ask)];
        if ready {
            choices.insert(0, ("R", recruit, Do(Cmd::Recruit(p))));
        } else if let Some((title, menu)) = &errand {
            choices.insert(0, ("T", title.to_string(), Go(menu.clone())));
        }
        if !r.gift && g.amount(&who.favorite) > 0 {
            let item = c.rules.items[&who.favorite].name.to_lowercase();
            let effect = match c.rules.maximum.saturating_sub(r.trust) {
                0 => "Trust full",
                1 => "+1 trust",
                _ => "+2 trust",
            };
            choices.push((
                "G",
                format!("Give 1 {item} · {effect} · Once"),
                Action::Give(p),
            ));
        }
        if g.can_tip(c, p) {
            let cost = c.rules.pond.tip;
            let offer = match p {
                Person::Nella => format!("Firewood for {cost} brass"),
                Person::Venn => format!("Lunch for {cost} brass"),
                _ => format!("Tip {cost} brass"),
            };
            choices.push(("B", format!("{offer} · +1 trust · Once"), Action::Tip(p)));
        }
        if r.trust >= c.rules.threshold {
            choices.push((
                "D",
                "Ask her on a date".into(),
                Then(Cmd::Visit(p, Bond::Date), Visit(p, Bond::Date)),
            ));
            choices.push((
                "F",
                "Spend time as friends".into(),
                Then(Cmd::Visit(p, Bond::Friends), Visit(p, Bond::Friends)),
            ));
        }
        if g.invitation(c, p).is_ok() {
            choices.push((
                "U",
                "Discuss starting a family".into(),
                Go(ConfirmInvite(p)),
            ));
        } else if r.joined && s.family_open() {
            choices.push(("U", "Look in the family book".into(), Go(Family)));
        }
        let prompt = if ready {
            "Invite or keep talking"
        } else if errand.is_some() {
            "A promise to keep"
        } else if r.joined {
            "Spend time together"
        } else {
            "Your choice"
        };
        // Keep the offer available while Show full line owns the main cue.
        let revealing = top < end_at;
        reply_tag(u, revealing, prompt);
        let n = choices.len();
        debug_assert_eq!(n, options);
        for (i, (k, label, act)) in choices.into_iter().enumerate() {
            let y = first_row + i as f32 * 43.;
            let icon = match k {
                "R" => Some(role.as_str()),
                "B" => Some("coin"),
                "G" => Some("heart"),
                "T" => Some("gate"),
                _ => None,
            };
            u.marked_cmd(x, y, width, k, &label, i == 0 && !revealing, act, icon);
        }
        if n <= 3 {
            let hint = if let Some(text) = waiting {
                text
            } else if r.joined {
                &who.clue
            } else if ready
                && matches!(p, Person::Nella | Person::Venn)
                && g.first_companion.is_none()
            {
                "Choose one traveller for your first climb together. The other will wait at home."
            } else {
                ""
            };
            u.prose(rect(x, 502., width, 39.), hint, 17.5, PALE);
        }
    } else if intro {
        let (words, next) = match s.line {
            Line::Welcome => (who.greeting.as_str(), "What is your name?"),
            Line::Introduced => (who.introduction.as_str(), scene.ask.as_str()),
            Line::Hurt => (waiting.unwrap_or(&who.greeting), "Hear her out"),
            Line::Promise => (
                waiting.unwrap_or(&who.introduction),
                if ready {
                    "Continue"
                } else {
                    scene.ask.as_str()
                },
            ),
            Line::AskName => ("What is your name?", "Listen"),
            Line::Hear => (
                if g.proof_of_path {
                    "I’m sorry. I should have spoken to you first. Will you tell me what you needed?"
                } else {
                    "I’m sorry. I should have spoken to you first. How can I make this right?"
                },
                "Listen",
            ),
            _ => (scene.ask.as_str(), "Listen"),
        };
        let end_at = speak(u, rect(x, shelf + 52., width, 131.), words, 25., top, WHITE);
        reply_tag(u, false, if hero { "Their answer" } else { "Your reply" });
        advance(u, x, first_row, width, top < end_at, next);
        let step = match s.line {
            Line::Welcome | Line::Hurt => 0,
            Line::AskName | Line::Hear => 1,
            Line::Introduced | Line::Promise => 2,
            _ => 3,
        };
        for i in 0..4 {
            u.gem(
                x + width * 0.5 + (i as f32 - 1.5) * 16.,
                532.,
                if step == i { 5. } else { 3. },
                if i <= step { GOLD } else { PALE },
            );
        }
    } else {
        let stage = speak(
            u,
            rect(x, shelf + 50., width, 70.),
            &scene.stage,
            19.5,
            top,
            PALE,
        );
        let end_at = stage
            + speak(
                u,
                rect(x, shelf + 126., width, 56.),
                &scene.line,
                23.5,
                top - stage,
                WHITE,
            );
        let revealing = top < end_at;
        reply_tag(
            u,
            revealing,
            if ready {
                "Invite or reply"
            } else if errand.is_some() {
                "A promise to keep"
            } else if r.joined {
                "Your reply"
            } else {
                "Reply to build trust"
            },
        );
        for (i, a) in scene.replies.iter().enumerate() {
            u.cmd(
                x,
                first_row + i as f32 * 43.,
                width,
                digit(i),
                a,
                false,
                Action::Reply(p, i),
            );
        }
        if ready {
            u.marked_cmd(
                x,
                first_row + 129.,
                width,
                "R",
                &recruit,
                !revealing,
                Do(Cmd::Recruit(p)),
                Some(role),
            );
        } else if let Some((title, menu)) = &errand {
            u.marked_cmd(
                x,
                first_row + 129.,
                width,
                "T",
                title,
                !revealing,
                Go(menu.clone()),
                Some("gate"),
            );
        }
        if r.talks > 0 {
            let recall = if r.memory.is_empty() {
                who.clue.clone()
            } else if r.memory == "A climb together" {
                who.homecoming.clone()
            } else {
                r.memory.clone()
            };
            u.link(
                x,
                523.,
                width * 0.52,
                "E",
                if r.joined {
                    "Time together"
                } else {
                    "Gifts and time"
                },
                Go(Answer(p, recall)),
            );
        }
        if r.trust < c.rules.maximum || auto {
            let label = if auto {
                format!("Stop Auto   /   {}", seconds(g.talk_in))
            } else {
                "Auto replies".into()
            };
            u.link(
                x + width * 0.53,
                523.,
                width * 0.47,
                "A",
                &label,
                Do(Cmd::AutoTalk(!auto)),
            );
        }
        if !extra && r.talks == 0 && !auto {
            let hint = if waiting.is_some() && !g.proof_of_path {
                g.path_story(false)
            } else if p == Person::Sela {
                "Listen to Sela at the stall. Earn her trust to invite her along."
            } else if p == Person::Kiva && g.rescue_due && !r.joined {
                "Kiva can join before the rescue."
            } else if !r.joined
                && matches!(p, Person::Nella | Person::Venn)
                && g.first_companion.is_none()
            {
                "You can talk to both first."
            } else {
                ""
            };
            u.prose(rect(x, 509., width * 0.52, 36.), hint, 17., PALE);
        }
    }
    let alt = (!r.joined
        && !auto
        && g.first_companion.is_none()
        && matches!(p, Person::Nella | Person::Venn))
    .then_some(if p == Person::Nella {
        Person::Venn
    } else {
        Person::Nella
    });
    let strip = rect(left + 5., 572., end - left - 10., 37.);
    let mut links = Vec::new();
    if let Some(other) = alt {
        links.push((
            "H",
            format!("Walk to {}", c.name(other)),
            Action::Approach(other),
            "feather",
        ));
    }
    links.push((
        "S",
        if unknown {
            "View stats".into()
        } else {
            format!("{}’s stats", who.name)
        },
        Go(Profile(p)),
        role.as_str(),
    ));
    links.push(("J", "Field guide".into(), Go(Journal), "book"));
    links.push(("Q", "Back to city".into(), Go(World), "home"));
    let n = links.len();
    for (i, (key, title, act, icon)) in links.into_iter().enumerate() {
        let r = system::cell(strip, n, i);
        u.marked_cmd(
            r.left() + 8.,
            r.top(),
            r.width() - 21.,
            key,
            &title,
            false,
            act,
            Some(icon),
        );
    }
}

pub fn invite(u: &mut Pad, s: &Play, p: Person) {
    let g = &s.game;
    let c = &s.data;
    let d = &c.people[&p];
    u.cover();
    u.head(
        "heart",
        "A room upstairs    /    Your invitation",
        &format!("A family with {}", d.name),
    );
    u.back();
    u.frame(&d.avatar, rect(48., 145., 371., 317.));
    u.label(473., 160., 457., "The two classes you’ll bring", GOLD);
    u.title(
        472.,
        201.,
        478.,
        &format!("{}  +  {}", c.role_name(g.hero), c.role_name(d.class)),
        34.,
    );
    u.rule(473., 235., 447.);
    u.prose(
        rect(472., 252., 462., 110.),
        &format!("You decide together. {} can still climb with you. Your child arrives in ten minutes. The clock keeps running while you’re away.", d.name),
        21.,
        WHITE,
    );
    u.prose(
        rect(472., 366., 464., 94.),
        "Your child starts at level 0. Each stat gets its own growth bonus. New classes open for study. Known classes keep their progress.",
        18.,
        PALE,
    );
    let valid = g.invitation(c, p);
    u.hint(
        508.,
        "time",
        "One arrival at a time for each companion",
        valid
            .as_ref()
            .err()
            .map(String::as_str)
            .unwrap_or("Changing your class later won’t change this pair."),
    );
    if valid.is_ok() {
        u.primary(504., "E", "Invite her upstairs", Do(Cmd::Invite(p)));
    }
    u.alt(555., "Q", "Another time", Action::Back);
}

/// A class is shared across the family. A later child may arrive after
/// the hero has already started, mastered or equipped it.
fn class_next(s: &Play, kid: &Child) -> String {
    let c = &s.data;
    let g = &s.game;
    let name = c.role_name(kid.class);
    let trained = g.proficiency[&kid.class];
    let total = c.rules.study_beats;
    if kid.class == g.hero {
        format!(
            "{name} is your active class. Open the party from the class book to review your hero."
        )
    } else if trained >= total {
        format!("You’ve mastered {name}. In the class book, choose “Switch to {name}”.")
    } else if trained > 0 {
        format!(
            "{name} training   ·   {trained} / {total}. Choose “Start auto training” in the class book to continue."
        )
    } else {
        let shared = g
            .children
            .iter()
            .take_while(|a| a.id != kid.id)
            .any(|a| a.class == kid.class);
        let state = if shared {
            "Already unlocked"
        } else {
            "Ready to learn"
        };
        format!("{state}   ·   {name}. Choose “Start auto training” in the class book.")
    }
}

pub fn family(u: &mut Pad, s: &Play) {
    let g = &s.game;
    let c = &s.data;
    u.cover();
    u.head("heart", "Upstairs   /   Family", "A place by the window");
    u.back();
    u.link(652., 48., 181., "S", "Class book", Go(Classes));
    let rows = s.family_rows();
    if rows.is_empty() {
        u.hint(
            182.,
            "gate",
            "Before the first house",
            "The window is waiting for a wall.",
        );
        return;
    }
    let page = s.page.min((rows.len() - 1) / 6);
    let visible = rows.chunks(6).nth(page).unwrap();
    let selected = visible[s.selected.min(visible.len() - 1)];
    for (i, &row) in visible.iter().enumerate() {
        let r = rect_row(i);
        match row {
            Page::Parent(p) => {
                let b = &g.people[&p];
                let status = if let Some(w) = &b.expecting {
                    count(w.due.saturating_sub(g.time) as u32)
                } else if g.invitation(c, p).is_ok() {
                    "READY".into()
                } else {
                    format!("{} / {}", b.trust, c.rules.maximum)
                };
                let flag = if b.expecting.is_some() {
                    "Expecting"
                } else if b.joined {
                    "Recruited"
                } else {
                    "Resident"
                };
                u.row(
                    r,
                    &format!("@{}", avatar(p)),
                    c.name(p),
                    &format!("{}   /   {flag}", c.role_name(c.people[&p].class)),
                    &status,
                    i,
                    row == selected,
                );
            }
            Page::Child(kid) => {
                let state = if kid.received {
                    format!("LV {}", kid.level)
                } else {
                    "NEW".into()
                };
                u.row(
                    r,
                    &c.rules.classes[&kid.class].icon,
                    &kid.name,
                    &format!("{}   /   {}", c.name(kid.parent), c.role_name(kid.class)),
                    &state,
                    i,
                    row == selected,
                );
            }
        }
    }
    u.page_keys(page, rows.len().div_ceil(6), 47., 600.);
    match selected {
        Page::Parent(p) => {
            let b = &g.people[&p];
            let d = &c.people[&p];
            let reason = g.invitation(c, p);
            let (moment, hero, partner) =
                b.expecting.as_ref().map_or(("You", g.hero, d.class), |w| {
                    ("At invitation", w.hero, w.partner)
                });
            let desc = if b.expecting.is_some() {
                format!(
                    "{} and {}. The clock runs in real time, even away. {} can still battle.",
                    c.role_name(hero),
                    c.role_name(partner),
                    d.name
                )
            } else {
                reason.as_ref().err().cloned().unwrap_or_else(||"You have made a home together. If you are ready, you can talk about a family.".into())
            };
            u.aside(
                avatar(p),
                &format!(
                    "{moment}  /  {}    +    {}",
                    c.role_name(hero),
                    c.role_name(partner)
                ),
                &d.name,
                &desc,
            );
            let state = |ok: bool| if ok { "yes" } else { "no" };
            u.hint(
                508.,
                "heart",
                "Each relationship is its own",
                &format!(
                    "Met  {}    ·    Recruited  {}    ·    Trust  {}/{}    ·    Bedroom  {}",
                    state(b.met),
                    state(b.joined),
                    b.trust,
                    c.rules.maximum,
                    state(g.built(Project::Bedroom))
                ),
            );
            if reason.is_ok() {
                u.primary(505., "E", "Discuss starting a family", Go(ConfirmInvite(p)));
            } else if b.expecting.is_some() {
                u.primary(505., "E", "Back to the city", Go(World));
            } else if !g.built(Project::Bedroom) && b.joined && b.trust == c.rules.maximum {
                u.primary(505., "E", "Prepare the bedroom", Go(Projects));
            } else if s.actor_at(p).is_some() {
                u.primary(505., "E", &format!("Visit {}", d.name), Action::Approach(p));
            } else {
                u.primary(505., "E", "Find her street", Go(Chart));
            }
        }
        Page::Child(kid) => {
            u.aside(
                "family",
                &format!(
                    "{}   +   {}",
                    c.role_name(kid.hero),
                    c.role_name(kid.partner)
                ),
                &kid.name,
                &class_next(s, kid),
            );
            u.hint(
                511.,
                "bell",
                &format!("{}    /    Level {}", c.role_name(kid.class), kid.level),
                "Growth is rolled once at birth, separately for each stat.",
            );
            if kid.received {
                u.primary(505., "E", "View growth", Go(Arrival(kid.id)));
            } else {
                u.primary(
                    505.,
                    "E",
                    &format!("Welcome {}", kid.name),
                    Do(Cmd::Welcome(kid.id)),
                );
            }
        }
    }
    u.alt(555., "Q", "Open the class book", Go(Classes));
}
pub fn child(u: &mut Pad, s: &Play, id: u64) {
    let c = &s.data;
    let Some(kid) = s.game.children.iter().find(|v| v.id == id) else {
        u.back();
        return;
    };
    u.cover();
    u.head(
        "bell",
        &format!(
            "Family   /   {}    +    {}",
            c.role_name(kid.hero),
            c.role_name(kid.partner)
        ),
        &format!("{}    ·    {}", kid.name, c.role_name(kid.class)),
    );
    u.back();
    u.frame("family", rect(48., 141., 338., 329.));
    u.label(420., 151., 310., "Growth per level", GOLD);
    u.right(963., 151., 210., "ROLL    /    100", GOLD);
    u.link(660., 48., 185., "G", "Growth table", Go(Growth(kid.id)));
    let rates = kid.growth(c);
    let now = kid.stats_at(c, kid.level);
    for (i, &name) in STATS.iter().enumerate() {
        let roll = kid.rolls[i];
        let tier = Tier::of(roll);
        let n = rates[i] as f32 * 0.01;
        let value = now[i] as f32 * 0.01;
        let plus = c.rules.growth_bonus[tier as usize] as f32 * 0.01;
        u.entry(
            rect(419., 177. + i as f32 * 58., 552., 53.),
            ["heart", "drop", "time", "sword", "flash"][i],
            name,
            &format!("{value:.2} now    /    +{n:.2} per level, incl. {plus:.2} bonus"),
            &format!("{}    {roll}", tier.key()),
            false,
            false,
        );
    }
    let growth = if kid.level >= c.rules.level_cap {
        "At level cap"
    } else {
        "+1 level at home per trip with a win"
    };
    u.hint(
        513.,
        "feather",
        &format!(
            "Level {}    /    {}    ·    {growth}",
            kid.level,
            c.name(kid.parent)
        ),
        &class_next(s, kid),
    );
    u.primary(506., "E", "Open the class book", Go(Classes));
    u.alt(555., "Q", "Back to the family book", s.back_or_open(Family));
}

fn class_art(cl: Class) -> &'static str {
    match cl {
        Class::Warden => "hero",
        Class::Lensmaker => "lens",
        Class::Guard => "venn",
        Class::Bellweaver => "bell",
        Class::Chimeguard => "shell",
        Class::Mage => "louse",
        Class::Rogue => "sela",
        Class::Ranger => "pike",
    }
}
pub fn classes(u: &mut Pad, s: &Play) {
    let g = &s.game;
    let c = &s.data;
    let rows = s.study_rows();
    let n = c.rules.study_beats;
    let page = s.page.min((rows.len() - 1) / 5);
    let page_rows = rows.chunks(5).nth(page).unwrap();
    let selected = page_rows[s.selected.min(page_rows.len() - 1)];
    let class = &c.rules.classes[&selected];
    let known = g.proficiency[&selected] >= n;
    let head = if selected == g.hero {
        "Equipped"
    } else if known {
        "Mastered"
    } else {
        "Learn"
    };
    let r = u.viewport;
    u.cover();
    u.flat(rect(r.left(), r.top(), 414. - r.left(), r.height()), NIGHT);
    u.art(
        class_art(selected),
        rect(413., r.top(), r.right() - 413., r.height()),
    );
    u.across(rect(413., r.top(), 236., r.height()), NIGHT, CLEAR);
    u.vertical(
        rect(413., 341., r.right() - 413., r.bottom() - 341.),
        CLEAR,
        alpha(NIGHT, 246),
    );
    u.vertical(
        rect(413., r.top(), r.right() - 413., 149. - r.top()),
        alpha(NIGHT, 199),
        CLEAR,
    );
    u.seal(&class.icon, 76., 67., 62.);
    u.label(121., 47., 340., "Class study    /    Hero", GOLD);
    u.title(
        120.,
        76.,
        405.,
        &format!("{head} {}", c.role_name(selected)),
        35.,
    );
    u.rule(47., 119., 481.);
    u.back();
    u.prose(
        rect(48., 139., 435., 60.),
        &format!(
            "{} Your current class is {}.",
            class.style,
            c.role_name(g.hero)
        ),
        18.,
        WHITE,
    );
    for (i, &cl) in page_rows.iter().enumerate() {
        let job = &c.rules.classes[&cl];
        let count = g.proficiency[&cl];
        let badge = if cl == g.hero {
            "ACTIVE".into()
        } else if count == n {
            "MASTERED".into()
        } else {
            format!("{count} / {n}")
        };
        let from = if let Some(a) = g.children.iter().find(|a| a.class == cl) {
            format!("From {}", a.name)
        } else if cl == Class::Warden {
            "Your first class".into()
        } else {
            format!("Practice   /   {}", job.opponent)
        };
        u.row(
            rect(48., 200. + i as f32 * 52., 438., 49.),
            &job.icon,
            c.role_name(cl),
            &from,
            &badge,
            i,
            selected == cl,
        );
    }
    u.page_keys(page, rows.len().div_ceil(5), 47., 478.);
    u.vertical(rect(495., 298., 529., 342.), CLEAR, alpha(NIGHT, 215));
    let next = if selected == g.hero {
        "You’re using this class now. Open the party to review your hero’s equipment and position."
    } else if known {
        "You’ve finished training. Switch to this class whenever you like."
    } else {
        "Your hero practises automatically. Each win adds proficiency. Once mastered, switch here when you choose."
    };
    u.prose(rect(653., 369., 317., 92.), next, 18.5, WHITE);
    let (label, title, detail) = if known {
        (
            "Auto attack    /    Hero",
            &class.attack,
            format!("Special    /    {}", class.special),
        )
    } else {
        (
            "Practice    /    Hero",
            &class.opponent,
            class.lesson.clone(),
        )
    };
    u.label(671., 481., 286., label, GOLD);
    u.title(671., 513., 306., title, 32.);
    u.rule(671., 538., 293.);
    u.prose(rect(671., 550., 295., 73.), &detail, 17.5, WHITE);
    if g.hero == selected {
        u.cmd(49., 505., 352., "E", "Open the party", true, Go(Crew));
    } else if known {
        u.cmd(
            49.,
            505.,
            352.,
            "E",
            &format!("Switch to {}", c.role_name(selected)),
            true,
            Do(Cmd::Switch(selected)),
        );
    } else {
        u.cmd(
            49.,
            505.,
            352.,
            "E",
            "Start auto training",
            true,
            Do(Cmd::Practice(selected)),
        );
    }
    u.cmd(
        49.,
        555.,
        352.,
        "Q",
        &format!("Keep {} and return", c.role_name(g.hero)),
        false,
        Go(World),
    );
}
