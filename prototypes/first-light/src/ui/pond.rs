//! The pointer hits the actual pond plane, even in a letterboxed window.
//! A throw outside the water can bounce in or leave a recoverable item.
use super::*;
use crate::controls::PondPress;
use crate::desktop::WishSize;
use crate::presentation::pond::{self as lake, BANK, BURST, WATER};
use Action::{Do, Go};
use Panel::{Companions, Pond, Tower, World};
use egui::{Pos2, pos2};

struct Lens {
    eye: bevy::prelude::Transform,
    focal: f32,
}
impl Lens {
    fn new(u: &Pad, s: &Play) -> Self {
        Self {
            eye: lake::camera(s),
            focal: u.viewport.height() * 0.5 / (lake::FOV.to_radians() * 0.5).tan(),
        }
    }
    fn pixel(&self, pt: Vec3) -> Pos2 {
        let v = self.eye.rotation.inverse() * (pt - self.eye.translation);
        pos2(512. - v.x * self.focal / v.z, 320. + v.y * self.focal / v.z)
    }
    fn water(&self, p: Pos2) -> Option<[i16; 2]> {
        if p.x >= 639. || p.x < 38. || p.y < 161. || p.y > 508. {
            return None;
        }
        let dir = self.eye.rotation
            * Vec3::new((p.x - 512.) / self.focal, (320. - p.y) / self.focal, -1.);
        if dir.y >= -0.01 {
            return None;
        }
        let delta =
            self.eye.translation + dir * ((WATER.y - self.eye.translation.y) / dir.y) - WATER;
        let cm = [delta.x, delta.z].map(|v| (v * 100.).round() as i16);
        ShoreCast::reachable(cm).then_some(cm)
    }
}

// Only the ready-to-cast view registers a Launch button. Share its basket
// and moving aim, but a click or hand drag uses the final pointer position.
pub(super) fn input(u: &mut Pad, s: &mut Play) {
    let owner = s.controls.pond_press.take();
    let Some(launch) = u.targets.iter().find_map(|(_, _, action)| match action {
        Do(Cmd::Launch(cast)) => Some(cast),
        _ => None,
    }) else {
        return;
    };
    if u.next.is_some() || !u.ctx.input(|i| i.focused) {
        return;
    }
    let lens = Lens::new(u, s);
    let aim = u.pointer.and_then(|p| lens.water(p));
    let shortcut = s.controls.shortcut.filter(|_| u.controller);
    let key = u.down("D");
    let drop = if key || matches!(shortcut, Some("LT" | "RT")) {
        key || shortcut == Some("LT")
    } else {
        let Some(at) = u.pointer else { return };
        let secondary = !u.controller
            && u.ctx
                .input(|i| i.pointer.button_pressed(egui::PointerButton::Secondary));
        let start = if secondary {
            aim.map(|_| PondPress::Drop)
        } else if u.pressed {
            if at.distance(lens.pixel(lake::HAND)) <= 57. {
                Some(PondPress::Hand)
            } else {
                aim.map(|_| PondPress::Aim)
            }
        } else {
            owner
                .filter(|(_, pad)| *pad == u.controller)
                .map(|(start, _)| start)
        };
        let Some(start) = start else { return };
        let (down, finish) = if start == PondPress::Drop {
            u.ctx
                .input(|i| (i.pointer.secondary_down(), i.pointer.secondary_clicked()))
        } else {
            let down = if u.controller {
                s.controls.held
            } else {
                u.ctx.input(|i| i.pointer.primary_down())
            };
            (down, u.clicked || start == PondPress::Hand && u.released)
        };
        if down && !finish {
            s.controls.pond_press = Some((start, u.controller));
        }
        if !finish || aim.is_none() {
            return;
        }
        start == PondPress::Drop
    };
    u.next = Some(Do(Cmd::Launch(ShoreCast {
        aim: if key {
            launch.aim
        } else {
            aim.unwrap_or(launch.aim)
        },
        drop,
        ..launch.clone()
    })));
}

fn guide(u: &mut Pad, s: &Play, basket: &Stacks, lens: &Lens, floor: u64, count: u64) -> [i16; 2] {
    let hand = lens.pixel(lake::HAND);
    let by_hand = u.pointer.is_some_and(|p| p.distance(hand) <= 57.);
    let pulling = u.pressed && by_hand
        || s.controls.pond_press == Some((PondPress::Hand, u.controller)) && !u.released;
    let mouse = u.pointer.and_then(|p| lens.water(p));
    if by_hand || pulling || mouse.is_some() {
        u.ctx.set_cursor_icon(if pulling {
            egui::CursorIcon::Grabbing
        } else if by_hand {
            egui::CursorIcon::Grab
        } else {
            egui::CursorIcon::Crosshair
        });
    }
    let sweep = [((s.panel_age * 1.87).sin() * 197.).round() as i16, 0];
    let target = mouse.unwrap_or(sweep);
    let cast = |aim, drop| ShoreCast {
        items: basket.clone(),
        aim,
        arc: s.arc,
        drop,
    };
    // Key players time the sweep. Do not punish them for a stationary mouse
    // left over the pond. A click or a drag explicitly uses the pointer.
    let preview = cast(target, false);
    let hit = lake::point(target);
    let ring = lens.pixel(hit);
    let centre = PondReturn::on_light(target);
    let tone = if centre {
        GOLD
    } else if !preview.accepted() {
        ROSE
    } else {
        WHITE
    };
    let moving = lens.pixel(lake::point(sweep));
    if mouse.is_some() {
        u.gem(moving.x, moving.y, 7., NIGHT);
        u.gem(moving.x, moving.y, 5., MINT);
    }
    for i in 1..20 {
        let t = (i as f32 + (s.panel_age * 2.).fract()) / 20.;
        let p = lens.pixel(lake::flight(&preview, t * lake::timing(s.arc).1, 0));
        u.dot(
            p.x,
            p.y,
            if i % 3 == 0 { 2.6 } else { 1.6 },
            alpha(tone, 199),
        );
    }
    // On a tall window the projected hand sits closer to the captions.
    let rim = (519. - hand.y).clamp(35., 47.);
    u.ring(hand.x, hand.y, rim - 4., 1., alpha(GOLD, 161));
    u.ring(hand.x, hand.y, rim, 1., alpha(GOLD, 86));
    u.gem(hand.x, hand.y + rim - 4., 4., GOLD);
    u.ring(ring.x, ring.y, 13., 1.8, alpha(NIGHT, 176));
    u.ring(ring.x, ring.y, 11., 1.6, tone);
    u.gem(
        ring.x,
        ring.y,
        5.,
        if mouse.is_some() { tone } else { MINT },
    );
    // The same mark can lead to two different landings. Keep both readings
    // fixed below the playable surface, clear of the hand and moving cue.
    let (throw, drop) = if u.controller {
        (
            if mouse.is_some() {
                "A or RT   /   Throw"
            } else {
                "RT   /   Throw"
            },
            "LT   /   Drop",
        )
    } else if mouse.is_some() {
        ("Left click   /   Throw", "Right click   /   Drop")
    } else {
        ("E   /   Throw", "D   /   Drop")
    };
    for (x, label, landing) in [(180., throw, &preview), (467., drop, &cast(target, true))] {
        let (what, col) = if landing.accepted() {
            let place = if PondReturn::on_light(landing.landing()) {
                "Window"
            } else if ShoreCast::water(target) {
                "Water"
            } else {
                "Bounces in"
            };
            let min = floor + count * u64::from(PondReturn::on_light(landing.landing()));
            (
                format!("{place}   ·   {min}+ brass"),
                if centre { GOLD } else { MINT },
            )
        } else {
            ("Grass   ·   recover   ·   0 brass".into(), ROSE)
        };
        u.text(x, 529., 269., &label.to_uppercase(), LABEL, 14., PALE, MID);
        u.text(x, 551., 269., &what, BODY, 22., col, MID);
    }
    u.line(324., 523., 324., 559., alpha(PALE, 100), 1.);
    let hint = if !u.controller {
        "E throw or D drop at the moving diamond    ·    Window +1 each    ·    L / S / H arc"
    } else if mouse.is_none() {
        "Triggers aim at the moving diamond. Point at the water to aim by hand."
    } else {
        "Hit the window for +1 each. Pick up the return with A."
    };
    u.text(324., 576., 575., hint, BODY, 18., WHITE, MID);
    if !ShoreCast::water(target) && preview.accepted() {
        let end = lens.pixel(lake::point(preview.landing()));
        u.ring(end.x, end.y, 6.5, 1.5, MINT);
    }
    if pulling
        && mouse.is_none()
        && let Some(p) = u.pointer
    {
        u.ring(p.x, p.y, 18., 1.7, ROSE);
    }
    sweep
}
fn pickup(u: &mut Pad, lens: &Lens, t: f32, batch: &ShoreCast, brass: u32) {
    let paid = batch.accepted();
    if t < lake::ready(batch) {
        u.label(
            680.,
            480.,
            290.,
            if paid {
                "Watch where the brass falls"
            } else {
                "The offering is bouncing…"
            },
            GOLD,
        );
        return;
    }
    let at = if paid {
        lake::coins(lake::point(batch.landing()), 0, t)
    } else {
        lake::flight(batch, t, 0)
    };
    let p = lens.pixel(at);
    let pulse = 1.5 * (t * 5.).sin();
    let tint = if paid { GOLD } else { MINT };
    // Only actual visible pickups have spatial targets. The same action is
    // always reachable from the side panel and E, including letterboxing.
    // The discs share a single reward. Include the edges of the whole
    // scattered pile. Aiming at the last disc must work like the first.
    let mut clickable = rect(p.x - 32., p.y - 28., 64., 56.);
    let count = if paid {
        (brass as usize).min(lake::DISCS)
    } else {
        batch
            .items
            .values()
            .copied()
            .fold(0, u32::saturating_add)
            .min(lake::VISIBLE as u32) as usize
    };
    for i in 1..count {
        let at = if paid {
            lake::coins(lake::point(batch.landing()), i, t)
        } else {
            lake::flight(batch, t, i as u8)
        };
        let point = lens.pixel(at);
        clickable = clickable.union(rect(point.x - 20., point.y - 20., 40., 40.));
    }
    let clickable = clickable
        .intersect(u.viewport)
        .intersect(rect(4., 144., 638., 407.));
    if clickable.contains(p) {
        let hot = u.hit(clickable, "", Do(Cmd::CollectShore));
        u.pin(Some(pos2(p.x + 19., p.y - 16.)));
        u.ring(p.x, p.y, 25. + pulse, if hot { 2.5 } else { 1.55 }, tint);
        u.gem(p.x, p.y - 34. - pulse, 5., tint);
    }
    u.label(
        681.,
        467.,
        286.,
        if paid {
            "On the bank   /   Uncollected"
        } else {
            "Recover the whole batch"
        },
        tint,
    );
    u.cmd(
        678.,
        508.,
        292.,
        "E",
        if paid {
            "Pick up brass"
        } else {
            "Pick up your offering"
        },
        true,
        Do(Cmd::CollectShore),
    );
    u.small(680., 578., 290., "It stays here if you leave.", PALE);
}
fn payout(u: &mut Pad, s: &Play, lens: &Lens, t: f32, receipt: &PondReturn) {
    let c = &s.data;
    let p = lens.pixel(lake::point(receipt.landing));
    let (name, col) = match receipt.glint {
        Glint::Gold => ("Golden wish", GOLD),
        Glint::Silver => ("Silver wish", MINT),
        Glint::Brass => ("Brass wish", WHITE),
    };
    let before = t < BURST;
    let count = receipt.count;
    let (skip, sink) = lake::timing(receipt.arc);
    let nameplate = if count == 1 {
        Game::pond_name(c, &receipt.item).to_owned()
    } else {
        format!("{count} pieces of junk")
    };
    u.label(
        680.,
        135.,
        296.,
        if count == 1 {
            "One offering"
        } else {
            "Together   /   Brightest wish"
        },
        GOLD,
    );
    u.title(678., 174., 294., &nameplate, 31.);
    u.rule(680., 205., 282.);
    if before {
        u.body(
            680.,
            258.,
            291.,
            if s.game.pond.shore.as_ref().is_some_and(|b| b.drop) && t < sink {
                "Letting go…"
            } else if t < skip {
                "Watch the light…"
            } else if t < sink {
                if s.game
                    .pond
                    .shore
                    .as_ref()
                    .is_some_and(|b| !ShoreCast::water(b.aim))
                {
                    "Off the bank…"
                } else {
                    "One skip…"
                }
            } else {
                "Something stirs below."
            },
            23.,
            PALE,
        );
        return;
    }
    let centre = PondReturn::on_light(receipt.landing);
    let progress = ((t - BURST) / 0.28).clamp(0., 1.);
    let swell = 1. - (1. - progress).powi(3);
    u.label(680., 244., 285., name, col);
    u.text(
        678.,
        296.,
        301.,
        &format!("+{} brass", receipt.brass),
        TITLE,
        37. + 8. * swell,
        col,
        LEFT,
    );
    let b = receipt.base_value(c);
    let aim = u32::from(centre) * count;
    let add = receipt.brass.saturating_sub(b + aim);
    let text = format!("{b} base   ·   +{add} glint   ·   +{aim} aim");
    u.body(680., 339., 301., &text, 18., PALE);
    if !receipt.other_gifts.is_empty() {
        let items = receipt
            .gift_stacks()
            .iter()
            .map(|(k, n)| format!("{} ×{n}", c.rules.items[k].name))
            .collect::<Vec<_>>()
            .join("   ·   ");
        u.prose(rect(680., 368., 299., 84.), &items, 20., GOLD);
    } else if let Some(gift) = &receipt.gift {
        let person = c
            .people
            .values()
            .find(|d| d.favorite == *gift)
            .map(|a| a.name.as_str())
            .unwrap_or("a friend");
        u.seal(&c.rules.items[gift].icon, 704., 400., 48.);
        u.body(740., 385., 241., &c.rules.items[gift].name, 22., GOLD);
        u.small(740., 413., 245., &format!("A gift for {person}"), WHITE);
    } else {
        u.prose(
            rect(680., 374., 296., 78.),
            "Keep the brass for the city or give a few coins to a friend.",
            19.,
            PALE,
        );
    }
    if t < BURST + 0.57 {
        let x = p.x.clamp(123., 526.);
        let y = p.y + 61. - swell * 15.;
        let words = if centre { "In the light" } else { name };
        u.grad(
            rect(x - 89., y - 17., 178., 35.),
            [alpha(NIGHT, 210); 4],
            12.,
        );
        u.text(x, y, 165., words, BODY, 20., col, MID);
    }
    if let Some(batch) = &s.game.pond.shore {
        pickup(u, lens, t, batch, receipt.brass);
    } else if t >= BANK {
        u.label(680., 471., 288., "In your bag", MINT);
        let copper = s.game.proof_of_path
            && !s.game.built(Project::Stall)
            && s.game.afford(&s.data.rules.costs[&Project::Stall].cost);
        let build = Action::WalkPlot(crate::presentation::land::plots::lot_for(Project::Stall));
        // Funding the stall must never remove the player's next throw.
        if s.game.junk_count(c) > 0 {
            u.cmd(678., 508., 292., "E", "Make another wish", true, Go(Pond));
            if copper {
                u.link(425., 601., 212., "C", "Copper field", build);
            }
        } else if copper {
            u.cmd(678., 508., 292., "E", "Walk to Copper field", true, build);
        } else {
            u.cmd(
                678.,
                508.,
                292.,
                "E",
                if s.game.rescue_due {
                    "Find the travellers"
                } else {
                    "Go on a climb"
                },
                true,
                Go(Tower),
            );
        }
        if let Some((who, info)) = c.people.iter().find(|(who, info)| {
            s.game.present(c, **who)
                && !s.game.people[who].gift
                && receipt.gifts().any(|gift| *gift == info.favorite)
        }) {
            if *who == Person::Sela {
                u.cmd(
                    678.,
                    561.,
                    292.,
                    "H",
                    "Go to Sela’s street",
                    false,
                    Action::WalkExit("street".into()),
                );
            } else {
                u.cmd(
                    678.,
                    561.,
                    292.,
                    "H",
                    &format!("Walk to {}", info.name),
                    false,
                    Action::Approach(*who),
                );
            }
        } else if c.people.keys().any(|&p| s.game.present(c, p)) {
            u.cmd(
                678.,
                561.,
                292.,
                "H",
                "Visit a friend",
                false,
                Go(Companions),
            );
        }
    }
}

pub fn draw(u: &mut Pad, s: &Play) {
    let g = &s.game;
    let c = &s.data;
    let rules = &c.rules.pond;
    let lens = Lens::new(u, s);
    let v = u.viewport;
    let throwing = s.cast_age.zip(g.pond.last.as_ref());

    u.vertical(
        rect(v.left(), v.top(), v.width(), 217. - v.top()),
        alpha(NIGHT, 243),
        CLEAR,
    );
    u.vertical(
        rect(v.left(), 421., v.width(), 112.),
        CLEAR,
        alpha(NIGHT, 201),
    );
    u.vertical(
        rect(v.left(), 533., v.width(), v.bottom() - 533.),
        alpha(NIGHT, 201),
        alpha(NIGHT, 245),
    );
    u.across(
        rect(558., v.top(), 94., v.height()),
        CLEAR,
        alpha(NIGHT, 232),
    );
    u.flat(
        rect(652., v.top(), v.right() - 652., v.height()),
        alpha(NIGHT, 232),
    );
    u.line(651., 42., 651., 598., alpha(GOLD, 159), 0.95);
    for y in [39., 601.] {
        u.gem(651., y, 4., GOLD);
    }
    u.label(48., 48., 410., "Lantern Ward      /      The meadow", GOLD);
    u.title(46., 94., 497., "The wishing pond", 44.);
    u.link(45., 601., 180., "Q", "Back to shore", Go(World));
    u.link(
        241.,
        602.,
        175.,
        "M",
        if s.water_sound {
            "Sound on"
        } else {
            "Sound off"
        },
        Action::ToggleWater,
    );
    u.label(681., 66., 273., "Wishes   /   At the water", GOLD);
    u.rule(680., 99., 286.);
    if let Some(batch) = &g.pond.shore
        && !batch.accepted()
    {
        let t = s.cast_age.unwrap_or(BANK);
        u.label(680., 142., 284., "On the grass", ROSE);
        u.title(678., 181., 300., "Missed the water", 30.);
        u.prose(rect(680.,237.,290.,122.),"Your offering is on the bank. Pick it up, then aim at the reflection to try again. No wish spent.",21.,WHITE);
        u.body(
            680.,
            365.,
            287.,
            &match batch.items.values().sum::<u32>() {
                1 => "One piece to recover".into(),
                n => format!("{n} pieces to recover"),
            },
            20.,
            GOLD,
        );
        pickup(u, &lens, t, batch, 0);
        return;
    }
    if let Some((t, r)) = throwing {
        payout(u, s, &lens, t, r);
        let text = if t >= BANK && g.pond.shore.is_some() {
            "The brass landed on the near bank."
        } else if t >= BANK {
            "The water settles."
        } else {
            "The window is listening."
        };
        u.text(319., 539., 532., text, BODY, 24., WHITE, MID);
        return;
    }
    let stock = g.junk(c);
    if stock.is_empty() {
        u.title(679., 161., 300., "A quiet shore", 35.);
        u.prose(rect(679.,201.,289.,140.),"Bring junk home from the woods. Land it in water for brass. Gear and supplies stay in your bag.",21.,WHITE);
        u.cmd(
            678.,
            509.,
            292.,
            "E",
            if g.rescue_due {
                "Find the travellers"
            } else {
                "Choose an expedition"
            },
            true,
            Go(Tower),
        );
        if c.people.keys().any(|&p| g.present(c, p)) {
            u.cmd(
                678.,
                562.,
                292.,
                "H",
                "Visit a friend",
                false,
                Go(Companions),
            );
        }
        return;
    };
    // Keep quantity, launch angles and the toss button visible during dwell.
    u.help_band = Some(rect(47., 135., 531., 61.));
    let basket = s.wish_items();
    let count = basket.values().map(|&n| u64::from(n)).sum::<u64>();
    let total = g.junk_count(c);
    let value = basket
        .iter()
        .map(|(id, n)| u64::from(*n) * u64::from(rules.values[id]))
        .sum::<u64>();
    u.mark("scraps", 691., 123., 22., GOLD);
    u.title(712., 123., 248., &format!("Junk    {count} / {total}"), 26.);
    u.small(
        679.,
        152.,
        297.,
        "Only junk goes in. All other items stay.",
        MINT,
    );
    let measures = [
        ("U", "One", WishSize::One, count == 1),
        ("Z", "−", WishSize::Fewer, false),
        ("X", "+", WishSize::More, false),
        ("F", "All", WishSize::All, count == u64::from(total)),
    ];
    for (i, (key, label, m, on)) in measures.into_iter().enumerate() {
        let r = system::cell(rect(677., 171., 299., 39.), 4, i);
        let disabled = (i == 1 && count <= 1) || (i == 2 && count >= u64::from(total));
        let hot = !disabled && u.hit(r, key, Action::PlanWish(m));
        let q = if !disabled && u.controller {
            u.reserve(r)
        } else {
            0.
        };
        let tone = if disabled {
            alpha(PALE, 90)
        } else if on {
            GOLD
        } else if hot {
            MINT
        } else {
            WHITE
        };
        u.flat(
            r,
            if on {
                alpha(GOLD, 47)
            } else if hot {
                alpha(MINT, 39)
            } else {
                alpha(NAVY, 239)
            },
        );
        u.edge(r, alpha(tone, if on || hot { 233 } else { 104 }), 1.);
        if !u.controller && !disabled {
            u.text(r.left() + 11., 190., 14., key, LABEL, 13., PALE, MID);
        }
        let left = if u.controller || disabled { 0. } else { 16. };
        let w = r.width() - left - q;
        u.text(
            r.left() + left + w * 0.5,
            190.,
            w - 3.,
            label,
            SANS,
            if i == 1 || i == 2 { 22. } else { 16. },
            tone,
            MID,
        );
        if !disabled {
            u.tip("Choose a quantity","One, fewer, more or all. Select a stack below to add or remove all of it. Nothing is spent until the throw.");
        }
    }
    let mut order = stock.iter().collect::<Vec<_>>();
    order.sort_by_key(|(k, _)| k.as_str() != "pebble");
    u.label(678., 232., 297., "Include a stack   /   Selected", GOLD);
    for (i, (k, have)) in order.into_iter().enumerate() {
        let item = &c.rules.items[k];
        let n = basket.get(k).copied().unwrap_or(0);
        let r = rect(677., 249. + i as f32 * 39., 299., 35.);
        let hot = u.hit(r, digit(i), Action::PlanWish(WishSize::Stack(k.clone())));
        let end = r.right() - u.reserve(r) - 5.;
        let y = r.center().y;
        let tone = if hot {
            GOLD
        } else if n > 0 {
            MINT
        } else {
            PALE
        };
        u.flat(
            r,
            if hot {
                alpha(GOLD, 51)
            } else if n > 0 {
                alpha(MINT, 20)
            } else {
                NAVY
            },
        );
        u.flat(rect(r.left(), r.top(), 2.3, r.height()), tone);
        u.icon(&item.icon, 696., y, 20.);
        u.body(716., y, end - 792., &item.name, 17., WHITE);
        u.right(end, y, 75., &format!("{n} / {have}"), tone);
        u.tip(
            &item.name,
            &format!(
                "{} brass each in water, before bonuses. Select this row to change the complete stack.",
                rules.values[k]
            ),
        );
    }
    u.label(678., 384., 292., "Choose a throw   /   Same odds", PALE);
    for (i, (label, key, mode, mark)) in [
        ("Low", "L", ThrowArc::Low, "skim"),
        ("Skip", "S", ThrowArc::Skip, "skip"),
        ("High", "H", ThrowArc::Loft, "loft"),
    ]
    .into_iter()
    .enumerate()
    {
        let r = system::cell(rect(677., 401., 299., 36.), 3, i);
        u.tab(r,key,Action::SetThrow(mode),system::Tab{icon:mark,label,help:"The dotted path previews your throw. All three angles can reach the same target.",selected:s.arc==mode,tone:GOLD});
    }
    if count == 0 {
        u.body(678., 546., 294., "Select junk to throw", 20., GOLD);
        return;
    }
    // Count the least possible Gold across the whole basket, including
    // earlier wishes. Never sample the stream or predict an actual roll.
    let left = if rules.gold_percent == 100 {
        1
    } else {
        rules.gold_by.saturating_sub(g.pond.since_gold).max(1)
    };
    let gold = if rules.gold_percent == 100 {
        count
    } else if count >= u64::from(left) {
        1 + (count - u64::from(left)) / u64::from(rules.gold_by)
    } else {
        0
    };
    let silver = if rules.gold_percent + rules.silver_percent == 100 {
        count - gold
    } else {
        0
    };
    let floor = value + 5 * gold + 2 * silver;
    let note = if left == 1 {
        "Next piece is Gold".to_owned()
    } else {
        format!("Gold within {left} pieces")
    };
    u.body(679., 456., 182., &note, 20., GOLD);
    if gold > 0 {
        u.right(974., 456., 108., &format!("{gold} guaranteed"), GOLD);
    }
    u.small(
        679.,
        479.,
        297.,
        &format!(
            "Base odds    Silver {}%  +2    ·    Gold {}%  +5",
            rules.silver_percent, rules.gold_percent
        ),
        PALE,
    );
    let eligible = basket
        .keys()
        .filter(|k| g.pond_recipient(c, k).is_some())
        .count();
    let gifts = if eligible == basket.len() {
        "Gold also brings a resident’s favorite."
    } else if eligible == 0 {
        "No eligible resident. Gold pays brass only."
    } else {
        "A gift if a resident favors a different item."
    };
    u.small(679., 500., 297., gifts, WHITE);
    let sweep = guide(u, s, &basket, &lens, floor, count);
    let moving = floor + count * u64::from(PondReturn::on_light(sweep));
    u.cmd(
        678.,
        520.,
        294.,
        "E",
        &format!("Toss {count}   ·   {moving}+ brass"),
        true,
        Do(Cmd::Launch(ShoreCast {
            items: basket,
            aim: sweep,
            arc: s.arc,
            drop: false,
        })),
    );
    u.gem(684., 577., 5., MINT);
    u.small(697., 577., 279., "Toss uses the moving diamond.", MINT);
    u.small(
        678.,
        598.,
        299.,
        if count > lake::VISIBLE as u64 {
            "9 flights shown. Each piece in water counts."
        } else {
            "One wish per piece in water. Collect on shore."
        },
        WHITE,
    );
}
