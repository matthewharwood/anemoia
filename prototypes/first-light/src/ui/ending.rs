//! The final live frame is held behind an illustrated chapter break.
//! Geometry is in the same reference space as the surrounding interface.
use super::*;
use egui::{Shape, Stroke, pos2, vec2};

fn ease(t: f32) -> f32 {
    let x = t.clamp(0., 1.);
    x * x * (3. - 2. * x)
}

pub fn draw(u: &mut Pad, s: &Play, t: f32) {
    let Some(r) = s.game.receipts.front() else {
        return;
    };
    let death = r.reason == Reason::Defeat;
    let end = s.ending_time();
    let fade = ease((end - t) / 0.34);
    let opacity = u.painter.opacity();
    if !death {
        // Keep the result readable from the first frame. Let the gold rule
        // open beneath it while the clearing stays visible above the title.
        u.painter.set_opacity(opacity * fade);
        let vp = u.viewport;
        let shade = alpha(NIGHT, 218);
        u.vertical(rect(vp.left(), 304., vp.width(), 108.), CLEAR, shade);
        u.vertical(
            rect(vp.left(), 412., vp.width(), vp.bottom() - 412.),
            shade,
            alpha(NIGHT, 245),
        );
        let line = if r.reason == Reason::Retreat {
            "Safe retreat"
        } else {
            "Passage complete"
        };
        u.text(512., 456., 820., line, HEAVY, 48., WHITE, MID);
        let site = &s.data.road.routes[&r.route].title;
        let half = 130. * ease(t / 0.18);
        u.line(512. - half, 494., 512. + half, 494., GOLD, 1.);
        u.gem(512., 494., 5., GOLD);
        u.text(
            512.,
            519.,
            760.,
            &format!("{site}    /    {}", fights_won(r.wins)),
            SANS,
            18.,
            GOLD,
            MID,
        );
        u.painter.set_opacity(opacity);
        return;
    }
    let vp = u.viewport;
    let blood = Ink::from_rgb(144, 17, 45);
    let sun = Ink::from_rgb(255, 80, 48);
    let black = Ink::from_rgb(22, 6, 22);
    u.flat(vp, alpha(RED, (165. * (1. - ease(t / 0.35))) as u8));
    u.painter
        .set_opacity(opacity * ease(t / 0.32) * (0.72 + 0.28 * fade));
    let horizon = 328.;
    u.vertical(
        rect(vp.left(), vp.top(), vp.width(), horizon - vp.top()),
        black,
        blood,
    );
    u.vertical(
        rect(vp.left(), horizon, vp.width(), vp.bottom() - horizon),
        blood,
        black,
    );
    let center = u.p(512., horizon - 74.);
    let radius = 138. - 24. * ease(t / 1.4);
    for i in (0..8).rev() {
        let k = i as f32;
        u.painter.circle_filled(
            center,
            (radius + k * 13.) * u.scale,
            alpha(sun, if i == 0 { 255 } else { 19 }),
        );
    }
    u.painter.circle_stroke(
        center,
        (radius + 11.) * u.scale,
        Stroke::new(u.scale, alpha(GOLD, 149)),
    );
    for sign in [-1., 1.] {
        for i in 0..14 {
            let d = 68. + i as f32 * 53.;
            let height = 42. + (i * 31 % 53) as f32 + d * 0.32;
            let x = 512. + sign * d;
            let pts = [
                (x - 50., horizon),
                (x - 28., horizon - 39.),
                (x, horizon - height),
                (x + 19., horizon - height * 0.67),
                (x + 44., horizon),
            ];
            u.painter.add(Shape::convex_polygon(
                pts.map(|(x, y)| u.p(x, y)).to_vec(),
                alpha(black, (90. + d * 0.32).min(246.) as u8),
                Stroke::NONE,
            ));
        }
    }
    // Boots, cloak, hood and hat share a pivot by the front foot. The
    // water closes over the reflection at the same rate the hero falls.
    let fall = ease((t - 0.36) / 0.87);
    let angle = 1.44 * fall;
    let (si, co) = angle.sin_cos();
    let opacity2 = u.painter.opacity();
    u.painter
        .set_opacity(opacity2 * (1. - ease((t - 1.1) / 0.55)));
    let base = pos2(498. - fall * 33., horizon - 4. + fall * 12.);
    let tx = |x: f32, y: f32| base + vec2(x * co - y * si, x * si + y * co);
    let polygon = |points: &[(f32, f32)], ink: Ink| {
        let pts = points
            .iter()
            .map(|&(x, y)| {
                let v = tx(x, y);
                u.p(v.x, v.y)
            })
            .collect();
        u.painter.add(Shape::convex_polygon(pts, ink, Stroke::NONE));
    };
    for x in [-12., 8.] {
        polygon(
            &[
                (x, -38.),
                (x + 10., -38.),
                (x + 10., -8.),
                (x + 15., -2.),
                (x + 15., 4.),
                (x - 1., 4.),
            ],
            black,
        );
    }
    let breeze = -10. * (t * 3.8).sin() - fall * 20.;
    polygon(
        &[
            (-11., -100.),
            (-33., -66.),
            (-61. + breeze, -28.),
            (-22., -36.),
            (10., -62.),
        ],
        black,
    );
    polygon(
        &[
            (-17., -100.),
            (16., -101.),
            (36., -29.),
            (8., -21.),
            (-32., -27.),
        ],
        black,
    );
    polygon(&[(7., -106.), (31., -68.), (13., -75.)], black);
    let head = tx(0., -113.);
    u.painter
        .circle_filled(u.p(head.x, head.y), 27. * u.scale, black);
    polygon(
        &[
            (-45., -119.),
            (-7., -177.),
            (8., -161.),
            (40., -119.),
            (36., -113.),
            (-42., -114.),
        ],
        black,
    );
    polygon(
        &[(-29., -133.), (30., -133.), (34., -128.), (-34., -128.)],
        blood,
    );
    let eye = tx(15., -107.);
    u.gem(eye.x, eye.y, 3. * (1. - fall), GOLD);
    u.painter.set_opacity(opacity2);
    u.vertical(
        rect(vp.left(), horizon, vp.width(), vp.bottom() - horizon),
        Ink::from_rgb(62, 6, 26),
        black,
    );
    u.line(260., horizon, 764., horizon, alpha(GOLD, 145), 1.);
    for i in 0..22 {
        let d = i as f32;
        let y = horizon + 2. + d * 2.95;
        let x = 512. + (d * 5.2 + t * 1.6).sin() * (2. + d);
        let w = (0.8 + (d * 0.5).sin() * 0.27) * (105. - d * 3.4);
        u.line(x - w, y, x + w, y, alpha(sun, (183. - d * 8.) as u8), 1.2);
    }
    for i in 0..40 {
        let h = (i * 1381 % 211) as f32 / 211.;
        let a = (i * 19 % 79) as f32 + t;
        let dy = (h * 300. + t * (36. + h * 90.)).rem_euclid(300.);
        let w = 1. + 1.4 * (a * 2.).sin().abs();
        u.gem(
            512. + a.sin() * (63. + dy * 0.49) + 34. * (1. - fall),
            horizon - dy,
            w,
            alpha(GOLD, (200. * (1. - dy / 300.)) as u8),
        );
    }
    let rising = ease((t - 1.04) / 0.98);
    let point = horizon - 143. * rising;
    u.line(512., point, 512., horizon, alpha(GOLD, 109), 1.3);
    u.gem(512., point, 19. * rising, alpha(GOLD, 60));
    u.gem(512., point, 9. * rising, WHITE);
    u.painter
        .set_opacity(opacity * fade * ease((t - 0.65) / 0.38));
    u.text(
        512.,
        414. + 8. * (1. - fall),
        730.,
        "Death",
        HEAVY,
        78.,
        WHITE,
        MID,
    );
    u.text(
        512.,
        480.,
        760.,
        &format!(
            "{}   /   {}",
            s.data.road.routes[&r.route].title,
            fights_won(r.wins)
        ),
        LABEL,
        20.,
        GOLD,
        MID,
    );
    u.text(
        512.,
        514.,
        790.,
        "Your lantern carries you home.",
        BODY,
        24.,
        WHITE,
        MID,
    );
    u.painter.set_opacity(opacity);
}
