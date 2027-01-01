//! The title and first camera ride are distinct. The narrator has no
//! targets or captions on top of the dissolving ornament.
use super::*;
use egui::vec2;

fn vignette(u: &Pad) {
    let v = u.viewport;
    u.vertical(
        rect(v.left(), v.top(), v.width(), 147. - v.top()),
        alpha(NIGHT, 132),
        CLEAR,
    );
    u.vertical(
        rect(v.left(), 361., v.width(), v.bottom() - 361.),
        CLEAR,
        alpha(NIGHT, 190),
    );
}
fn frame(u: &Pad, f: f32) {
    let r = u
        .viewport
        .shrink((72. / u.scale).min(u.viewport.height() * 0.14));
    let toned = |a| alpha(GOLD, (a * f) as u8);
    // Warp and weft withdraw at different speeds on the way out.
    for (i, (p, q)) in [
        (r.left_top(), r.right_top()),
        (r.right_top(), r.right_bottom()),
        (r.right_bottom(), r.left_bottom()),
        (r.left_bottom(), r.left_top()),
    ]
    .into_iter()
    .enumerate()
    {
        for j in 0..74 {
            // Light travels from each pair of corners to the midpoint. On
            // departure it breaks into short flecks along the same path.
            let dist = 1. - (2. * (j as f32 + 0.5) / 74. - 1.).abs();
            let pulse = 0.105 * ((j * 43 + i * 3) % 73) as f32 / 73.;
            let opacity = ((f - 0.74 * dist - pulse) * 7.).clamp(0., 1.);
            let a = p.lerp(q, j as f32 / 74.);
            let b = p.lerp(q, (j + 1) as f32 / 74.);
            u.line(a.x, a.y, b.x, b.y, toned(165. * opacity), 1.);
        }
        let x = if p.x < 512. { 1. } else { -1. };
        let y = if p.y < 320. { 1. } else { -1. };
        let v = |a, b| p + vec2(a * x, b * y);
        for (a, b) in [
            (v(4., 4.), v(87., 4.)),
            (v(4., 4.), v(4., 87.)),
            (v(28., 0.), v(0., 28.)),
            (v(6., 6.), v(31., 31.)),
            (v(31., 31.), v(22., 29.)),
            (v(31., 31.), v(29., 22.)),
        ] {
            u.line(a.x, a.y, b.x, b.y, toned(222.), 1.1);
        }
        for (a, b, h) in [
            (0., 0., 6.),
            (14., 14., 4.),
            (87., 4., 2.),
            (4., 87., 2.),
            (29., 29., 2.),
        ] {
            let k = v(a, b);
            u.gem(k.x, k.y, h, toned(247.));
            u.gem(k.x, k.y, h * 0.56, alpha(NIGHT, (211. * f) as u8));
        }
        for n in 0..9 {
            let z = n as f32 / 8.;
            let at = v(41. * z * z + 3., 41. * (1. - z).powi(2) + 3.);
            u.gem(at.x, at.y, 1.4, toned(231.));
        }
        let mid = p.lerp(q, 0.5);
        u.gem(mid.x, mid.y, 6., toned(224.));
        u.gem(mid.x, mid.y, 4., alpha(NIGHT, (231. * f) as u8));
        u.gem(mid.x, mid.y, 2.3, toned(253.));
    }
}
fn large(u: &Pad, text: &str, y: f32, size: f32, opacity: f32) {
    let color = alpha(WHITE, (opacity * 255.) as u8);
    let face = if text == "The Meadow" {
        HEAVY
    } else if u.lib.studio_faces && text == "Anemoia" {
        SECTION
    } else {
        CAPS
    };
    // Eiko has more room below its baseline. Center the visible title
    // between the two glints without moving either rule or any action.
    let ink_y = if face == SECTION { y + 17. } else { y };
    u.text(
        512.,
        ink_y + 2.,
        787.,
        text,
        face,
        size,
        alpha(NIGHT, (opacity * 202.) as u8),
        MID,
    );
    u.text(512., ink_y, 787., text, face, size, color, MID);
    let baseline = y + size * 0.72;
    for side in [-1., 1.] {
        u.line(
            512. + side * 11.,
            baseline,
            512. + side * 139.,
            baseline,
            alpha(GOLD, (opacity * 202.) as u8),
            1.,
        );
        u.gem(512. + side * 139., baseline, 2.1, color);
    }
    u.gem(512., baseline, 5., alpha(GOLD, (opacity * 245.) as u8));
}
pub(super) fn title(u: &mut Pad, s: &Play) {
    vignette(u);
    u.flat(u.viewport, alpha(NIGHT, 75));
    u.vertical(
        rect(
            u.viewport.left(),
            u.viewport.top(),
            u.viewport.width(),
            299. - u.viewport.top(),
        ),
        alpha(NIGHT, 117),
        CLEAR,
    );
    frame(u, 1.);
    // The little reflected window carries the old subtitle's spacing.
    // Animate its glints only. A control never moves under a fingertip.
    for side in [-1., 1.] {
        let d = |v: f32| 512. + side * v;
        u.line(d(24.), 102., d(71.), 102., alpha(GOLD, 178), 1.);
        for (n, rad) in [(18., 1.8), (75., 2.2), (85., 1.2)] {
            u.gem(d(n), 102., rad, GOLD);
        }
    }
    let t = s.real_time;
    let flare = ((t * 0.83).cos() * 0.5 + 0.5).powi(2);
    u.gem(512., 102., 14. + flare * 4., alpha(GOLD, 36));
    u.gem(512., 102., 10., GOLD);
    u.gem(512., 102., 7.8, NIGHT);
    u.gem(512., 102., 4., WHITE);
    large(u, "Anemoia", 160., 88., 1.);
    for side in [-1., 1.] {
        let phase = (t * 0.24).fract();
        let x = 512. + side * (11. + 128. * phase);
        let c = alpha(
            WHITE,
            (245. * (std::f32::consts::PI * phase).sin().powi(2)) as u8,
        );
        u.gem(x, 223.4, 2.5, c);
    }
    let entries = s
        .shelf
        .as_ref()
        .map(|s| s.entries.as_slice())
        .unwrap_or_default();
    let current = entries.get(s.page);
    let ready = current.is_some_and(|v| v.readable);
    let multi = entries.len() > 1;
    // An empty shelf says nothing about other profiles. Show only the
    // spelling supplied at launch, even on a case-insensitive filesystem.
    let recovery = s
        .shelf
        .as_ref()
        .filter(|shelf| !shelf.entries.iter().any(|entry| entry.readable))
        .map(|shelf| format!("Profile   ·   {}", shelf.profile));
    let width = recovery.as_ref().map_or(398., |line| {
        let name = u.painter.layout_no_wrap(
            line.clone(),
            egui::FontId::new(16. * u.scale, egui::FontFamily::Name(SANS.into())),
            GOLD,
        );
        (name.size().x / u.scale + 44.).max(398.)
    });
    let h = if current.is_some() {
        if multi { 280. } else { 243. }
    } else if recovery.is_some() {
        176.
    } else {
        132.
    };
    let y = if current.is_some() { 261. } else { 315. };
    let r = rect(512. - width * 0.5, y, width, h);
    u.grad(
        r,
        [
            alpha(NIGHT, 202),
            alpha(NAVY, 232),
            alpha(NIGHT, 246),
            alpha(NIGHT, 211),
        ],
        10.,
    );
    for a in [y + 1., y + h - 1.] {
        u.line(
            r.left() + 16.,
            a,
            r.right() - 16.,
            a,
            alpha(GOLD, 152),
            0.95,
        );
        u.gem(512., a, 3., GOLD);
    }
    let top = y + 23.;
    u.cmd(354., top, 316., "N", "New Game", !ready, Action::NewGame);
    if ready {
        u.cmd(
            354.,
            top + 50.,
            316.,
            "E",
            "Continue",
            true,
            Action::ContinueVisit,
        );
    }
    u.cmd(
        354.,
        top + if ready { 100. } else { 50. },
        316.,
        "Q",
        "Quit",
        false,
        Action::Quit,
    );
    if let Some(profile) = recovery {
        u.text(512., y + 128., width - 36., &profile, SANS, 16., GOLD, MID);
        u.text(
            512.,
            y + 150.,
            width - 36.,
            "Missing a save? Match the original capitalization.",
            SANS,
            14.,
            WHITE,
            MID,
        );
    }
    if let Some(entry) = current {
        let label = if entry.legacy && ready {
            format!("{}   /   Copy on open", entry.name)
        } else {
            entry.name.clone()
        };
        u.line(353., y + 173., 671., y + 173., alpha(GOLD, 85), 0.9);
        u.text(512., y + 194., 373., &label, BODY, 19., GOLD, MID);
        u.text(
            512.,
            y + 217.,
            371.,
            &entry.summary,
            SANS,
            15.,
            if ready { WHITE } else { ROSE },
            MID,
        );
        if multi {
            u.page_keys(s.page, entries.len(), 374., y + 248.);
        }
    }
}
pub(super) fn meadow(u: &mut Pad, s: &Play) {
    vignette(u);
    if s.opening() {
        let t = s.intro;
        let landed = t - crate::desktop::LAND_AT;
        let f = ((landed - 0.06) / 0.75)
            .min((7.96 - t) / 1.16)
            .clamp(0., 1.);
        let f = f * f * (3. - 2. * f);
        frame(u, f);
        let a = ((landed - 0.25) / 0.84).clamp(0., 1.) * f;
        let a = a * a * (3. - 2. * a);
        let y = u.viewport.bottom() - (72. / u.scale).min(u.viewport.height() * 0.14) - 85.;
        large(u, "The Meadow", y + (1. - a) * 11., 78., a);
        // Carry the glint from the reflected window along the lower rule.
        let shine = ((landed - 0.71) / 1.88).clamp(0., 1.);
        let bright = a * (shine * std::f32::consts::PI).sin().max(0.);
        for side in [-1., 1.] {
            let x = 512. + side * (11. + shine * 128.);
            let y = y + (1. - a) * 11. + 78. * 0.72;
            u.gem(x, y, 6., alpha(GOLD, (bright * 86.) as u8));
            u.gem(x, y, 3., alpha(WHITE, (bright * 252.) as u8));
            for i in 1..=5 {
                let lag = i as f32;
                u.gem(
                    x - side * lag * 4.,
                    y - lag * lag * 0.27,
                    2.4 - lag * 0.32,
                    alpha(GOLD, (bright * (195. - lag * 32.)) as u8),
                );
            }
        }
        u.hit(u.viewport, "E", Action::SkipIntro);
        if u.live && (u.down("E") || u.down("Enter") || u.down("Esc") || u.clicked) {
            u.next = Some(Action::SkipIntro);
        }
        return;
    }
    if s.passage.is_some() {
        return;
    }
    let a = u.painter.opacity();
    let reveal = ((s.intro - crate::desktop::NARRATE_AT) / 0.65).clamp(0., 1.);
    u.painter.set_opacity(a * reveal);
    if s.walker.path.is_empty() {
        // A tether touches the world-space reflection, not the HUD.
        // When it leaves view, remove the hint. The keyboard still works.
        if let Some(p) = u.anchors.get(&None).copied()
            && u.viewport.shrink(8.).contains(p)
            && (70.0..526.).contains(&p.y)
        {
            let dx = if p.x < 512. { 53. } else { -357. };
            let x = (p.x + dx).clamp(u.left(), u.right_edge() - 304.);
            let y = (p.y + 9.).clamp(350., 449.);
            let end = if p.x < x { x + 8. } else { x + 296. };
            u.line(p.x, p.y, end, y + 26., alpha(NIGHT, 157), 2.4);
            u.line(p.x, p.y, end, y + 26., GOLD, 0.9);
            u.ring(p.x, p.y, 6.8, 0.9, GOLD);
            u.gem(p.x, p.y, 2.8, WHITE);
            u.grad(
                rect(x, y, 304., 74.),
                [
                    alpha(NIGHT, 211),
                    alpha(NAVY, 193),
                    alpha(NIGHT, 184),
                    alpha(NIGHT, 213),
                ],
                9.,
            );
            u.prose(
                rect(x + 18., y + 10., 269., 59.),
                &s.data.story[&Moment::Reflection].text,
                20.,
                WHITE,
            );
        }
        if let Some(p) = u.waylight.filter(|p| u.viewport.shrink(3.).contains(*p)) {
            let x = p.x.clamp(u.left() + 110., u.right_edge() - 110.);
            let y = (p.y - 66.).clamp(112., 286.);
            let pulse = (s.real_time * 3.).sin();
            let r = rect(x - 101., y - 19., 202., 40.);
            let hot = u.hit(r, "E", Action::WalkStair);
            // Keep the free pointer on the frame while the words move beneath it.
            u.timing_ink.push(r);
            // Bind the key to the callout before the separate point of light
            // can become the last target. Its label keeps the whole line.
            let cap = r.left() + 15.;
            if u.controller && !u.roam {
                u.pin(Some(egui::pos2(cap + 12.5, y + 1.)));
                u.prompt(system::Prompt::Caption);
            }
            if (p.y - y).abs() > 26. {
                u.line(x, y + 18., p.x, p.y, alpha(GOLD, 190), 1.);
                u.dot(p.x, p.y, 14. + pulse * 3., alpha(GOLD, 85));
                u.ring(p.x, p.y, 12. + pulse * 3., 1.3, GOLD);
                u.gem(p.x, p.y, 6., WHITE);
                let light = rect(p.x - 17., p.y - 17., 34., 34.);
                if !light.intersects(r) && u.viewport.shrink(4.).contains_rect(light) && p.y < 315.
                {
                    u.hit(light, "", Action::WalkStair);
                    u.prompt(system::Prompt::Caption);
                }
            }
            u.grad(r, [alpha(NIGHT, if hot { 237 } else { 191 }); 4], 7.);
            if !u.controller || u.roam {
                u.keycap("E", cap, y + 1., hot);
            }
            u.text(
                x + 18.,
                y,
                148.,
                "Follow the glint",
                BODY,
                21.,
                if hot { MINT } else { WHITE },
                MID,
            );
        } else {
            // A point in front of the camera may still be outside the view.
            // A, E and click need the same target even if the pond is visible.
            let r = rect(407., 131., 210., 34.);
            u.timing_ink.push(r);
            u.grad(r, [alpha(NIGHT, 222); 4], 6.);
            u.link(415., 148., 194., "E", "Find the glint", Action::WalkStair);
            u.prompt(system::Prompt::Caption);
        }
    } else {
        // A camera move takes the words across both sun and shade. Keep
        // the two sentences at reading size, below the last trail glint.
        u.painter.set_opacity(a);
        u.grad(rect(320., 489., 384., 72.), [alpha(NIGHT, 231); 4], 9.);
        for (y, words) in [
            (512., "The lanterns remember the way."),
            (538., "They’ll lead you through the wood."),
        ] {
            u.text(512., y, 352., words, BODY, 22., WHITE, MID);
        }
    }
    super::town::guidance(u, s);
    // The camera carries both the label and the input cue across the sky.
    let help = u.right_edge() - 132.;
    u.grad(rect(help - 8., 35., 144., 34.), [alpha(NIGHT, 231); 4], 6.);
    u.link(help, 52., 132., "F1", "Controls", Action::Go(Panel::Help));
    u.painter.set_opacity(a);
}
