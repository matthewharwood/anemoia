//! A journey is projected from the actual contiguous Track prefix. Travel
//! is never inferred from the seed after departure. At most three cutaways
//! and one detailed ledger are laid out, independent of the number visited.
use super::*;
use Action::Go;
mod atlas;
use anemoia::world::Address;
use egui::{Pos2, Rect, pos2, vec2};

const SEA: Ink = Ink::from_rgb(24, 67, 76);
pub(super) const SKY: Ink = Ink::from_rgb(116, 185, 202);
const VIEW: i32 = 250;
const GRID: i32 = 255;

fn describe(c: &Data, items: &Stacks) -> String {
    // Keep amounts next to their nouns even on the small route preview.
    c.goods(items)
        .split("  ·  ")
        .map(|s| s.replacen(' ', "\u{a0}", 1))
        .collect::<Vec<_>>()
        .join("  ·  ")
}
fn window(v: i32) -> i32 {
    (v - VIEW / 2).clamp(0, GRID - VIEW)
}

fn polygon(u: &Pad, points: &[Pos2], color: Ink) {
    u.painter.add(egui::Shape::convex_polygon(
        points.iter().map(|p| u.p(p.x, p.y)).collect(),
        color,
        egui::Stroke::NONE,
    ));
}
fn connect(u: &Pad, p: Pos2, q: Pos2, tone: Ink, weight: f32) {
    u.line(p.x, p.y, q.x, q.y, tone, weight);
}
fn lantern(u: &Pad, p: Pos2, s: f32) {
    let k = |a, b| p + vec2(a * s, b * s);
    for (size, opacity) in [(38., 15), (29., 27), (22., 54)] {
        u.dot(p.x, p.y - 17. * s, size * s, alpha(GOLD, opacity));
    }
    u.ring(p.x, p.y - s * 36., 4.5 * s, s * 2., GOLD);
    for (y, w) in [(-31., 10.), (-7., 9.), (-4., 11.)] {
        connect(u, k(-w, y), k(w, y), NIGHT, s * 5.);
        connect(u, k(-w, y), k(w, y), GOLD, s * 2.);
    }
    polygon(
        u,
        &[k(-10., -29.), k(10., -29.), k(8., -8.), k(-8., -8.)],
        NIGHT,
    );
    polygon(
        u,
        &[k(-7., -27.), k(7., -27.), k(5., -10.), k(-5., -10.)],
        GOLD,
    );
    u.gem(p.x, p.y - 18. * s, 6. * s, WHITE);
    connect(u, k(-10., -31.), k(0., -36.), GOLD, s * 2.);
    connect(u, k(10., -31.), k(0., -36.), GOLD, s * 2.);
}

/// The 250-cell lens remains a projection detail. No coordinate readout
/// competes with the place, floor, step and enemy that matter to the player.
fn project(origin: Address, address: Address) -> egui::Vec2 {
    let dx = i32::from(address.x()) - window(i32::from(origin.x()));
    let dz = i32::from(address.z()) - window(i32::from(origin.z()));
    vec2((dx - dz) as f32, (dx + dz) as f32 * 0.49)
}
fn recorded(trail: &[Track], floor: u32) -> &[Track] {
    let start = trail.partition_point(|leg| leg.floor < floor);
    let end = trail.partition_point(|leg| leg.floor <= floor);
    &trail[start..end]
}
fn band(page: usize, depth: usize) -> std::ops::Range<usize> {
    let count = depth.min(3);
    let start = page.saturating_sub(1).min(depth.saturating_sub(count));
    start..start + count
}

/// Thin strata connect the actual vertical transitions, including a
/// downward sweep. Gold indicates the floor being inspected.
fn shelf(u: &Pad, center: Pos2, radius: egui::Vec2, lit: bool) {
    let shape = [
        (-1., -0.02),
        (-0.89, -0.31),
        (-0.41, -0.80),
        (0.06, -1.),
        (0.58, -0.72),
        (0.94, -0.29),
        (1., 0.04),
        (0.74, 0.51),
        (0.26, 0.94),
        (-0.16, 1.),
        (-0.67, 0.65),
        (-0.95, 0.22),
    ];
    let roof = shape.map(|(x, y)| center + vec2(radius.x * x, radius.y * y));
    let lower = roof.map(|v| v + vec2(0., 6.));
    polygon(
        u,
        &lower,
        if lit {
            Ink::from_rgb(16, 40, 50)
        } else {
            NIGHT
        },
    );
    polygon(u, &roof, if lit { SEA } else { Ink::from_rgb(23, 41, 54) });
    for i in 0..roof.len() {
        connect(
            u,
            roof[i],
            roof[(i + 1) % roof.len()],
            alpha(if lit { MINT } else { SKY }, if lit { 125 } else { 56 }),
            1.,
        );
    }
    for i in 0..12 {
        let theta = i as f32 * 2.399;
        let p = center + vec2(theta.cos() * radius.x * 0.83, theta.sin() * radius.y * 0.78);
        let h = 4. + (i * 5 % 7) as f32;
        polygon(
            u,
            &[p + vec2(-3., 0.), p - vec2(0., h), p + vec2(3., 0.)],
            alpha(if lit { SKY } else { PALE }, 90),
        );
    }
}
fn root(u: &Pad, live: bool) -> Rect {
    let left = if live { u.left() } else { u.viewport.left() };
    let top = if live { 163. } else { u.viewport.top() };
    let right = u.left() + 185. + u.extra() * 0.46;
    rect(
        left,
        top,
        right - left,
        (if live { 541. } else { u.viewport.bottom() }) - top,
    )
}

fn journal(u: &mut Pad, s: &Play, trail: &[Track], depth: u32, result: Option<&Receipt>) {
    let live = result.is_none();
    let rail = root(u, live);
    let start = rail.right() + 26.;
    let end = u.right_edge();
    let count = depth.max(1) as usize;
    let page = s.page.min(count - 1);
    let level = (count - page) as u32;
    let top = if live { 164. } else { 101. };
    spire::elevation(
        u,
        s,
        rail,
        &s.data.road.routes[&Route::FirstLight].title,
        level,
        depth,
    );
    let work = rect(start, top, end - start, 541. - top);
    atlas::draw(u, s, trail, work, result, count, page);
}

pub(super) fn live(u: &mut Pad, s: &Play, t: &Expedition) {
    journal(u, s, &t.trail, t.depth(), None);
}

pub(super) fn arrival(u: &Pad, s: &Play, id: Route) -> f32 {
    let rail = root(u, false);
    spire::elevation(
        u,
        s,
        rail,
        &s.data.road.routes[&id].title,
        if id == Route::FirstLight { 1 } else { 0 },
        1,
    );
    rail.right() + 26.
}
/// The only preview is a lantern marking the entry. Never materialize
/// an unvisited route just to decorate a screen.
pub(super) fn first_step(u: &Pad, s: &Play, id: Route, area: Rect) {
    let c = &s.data;
    u.across(area, alpha(SEA, 183), alpha(NIGHT, 133));
    let center = area.center() - vec2(0., 12.);
    shelf(u, center, vec2((area.width() * 0.31).min(184.), 45.), true);
    lantern(u, center, 1.69);
    u.text(
        center.x,
        center.y + 64.,
        area.width() - 18.,
        if id == Route::FirstLight {
            "Woodland    /    Level 1    /    The moss gate"
        } else {
            &c.road.routes[&id].waves[0].name
        },
        BODY,
        23.,
        GOLD,
        MID,
    );
}

fn archived(u: &Pad, s: &Play, r: &Receipt, x: f32) {
    let w = u.right_edge() - x;
    let c = &s.data;
    let t = &c.road.routes[&r.route];
    let legacy = r.route == Route::FirstLight;
    let n = (r.wins as usize + usize::from(r.reason == Reason::Defeat)).min(t.waves.len());
    if legacy || n == 0 {
        u.prose(rect(x,178.,w-20.,115.),"No individual trail was recorded for this visit. Open the battle log to review the last exchanges.",22.,WHITE);
        return;
    }
    let step = (340. / n as f32).min(79.);
    for (i, wave) in t.waves.iter().take(n).enumerate() {
        let y = 169. + step * i as f32;
        let fatal = i >= r.wins as usize;
        let tone = if fatal { ROSE } else { MINT };
        u.across(
            rect(x, y - step * 0.45, w, step - 4.),
            alpha(NAVY, 239),
            alpha(NAVY, 115),
        );
        u.mark(if fatal { "fatal" } else { "sword" }, x + 21., y, 22., tone);
        u.body(x + 47., y, w * 0.49 - 36., &wave.name, 22., WHITE);
        u.label(
            x + 0.52 * w,
            y,
            w * 0.47,
            &format!(
                "{}   /   {}",
                if fatal { "Death" } else { "Won" },
                c.road.species[&wave.foe].name
            ),
            tone,
        );
    }
    u.prose(
        rect(x, 498., w, 57.),
        &format!("Found on this route    {}", describe(c, &r.earned)),
        17.,
        PALE,
    );
}
pub(super) fn standalone(u: &mut Pad, s: &Play, id: Route, past: Option<u64>) {
    u.shade(179);
    let receipt = past.and_then(|k| s.game.receipts.iter().find(|r| r.id == k));
    let title = &s.data.road.routes[&id].title;
    let x = root(u, false).right() + 26.;
    let end = u.right_edge();
    u.label(
        x,
        40.,
        end - x - 268.,
        &receipt.map_or_else(
            || "Lantern stair   /   Departure".into(),
            |r| {
                format!(
                    "Route map   /   Expedition {}   /   {}",
                    r.id,
                    fights_won(r.wins)
                )
            },
        ),
        GOLD,
    );
    u.title(x, 69., end - x - 260., title, 34.);
    u.rule(x, 93., end - x);
    u.close();
    match receipt {
        Some(r) if r.depth > 0 && !r.trail.is_empty() => journal(u, s, &r.trail, r.depth, Some(r)),
        Some(r) => {
            arrival(u, s, id);
            archived(u, s, r, x);
        }
        None => {
            arrival(u, s, id);
            first_step(u, s, id, rect(x, 122., end - x, 275.));
            u.prose(rect(x+24.,430.,end-x-50.,84.),if id==Route::FirstLight{
                "Cross the wood, climb the foothills and enter the tower at level 10. Choose a direction at each fork or let the party lead."
            }else{&s.data.road.routes[&id].detail},22.,WHITE);
            if let Some(r) = s.game.receipts.iter().find(|r| r.route == id) {
                u.link(
                    end - 316.,
                    47.,
                    192.,
                    "L",
                    "Last journey",
                    Go(Panel::Survey(id, Some(r.id))),
                );
            }
        }
    }
    u.cmd(end - 294., 561., 281., "Q", "Back", false, Action::Back);
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn view_never_wraps_or_chops_an_address_at_a_boundary() {
        for p in 0..GRID {
            let start = window(p);
            assert!(start >= 0 && start + VIEW <= GRID && (start..start + VIEW).contains(&p));
        }
    }

    #[test]
    fn every_floor_can_be_selected_with_only_three_slices_in_memory() {
        for depth in [1, 2, 3, 6, 100, 512, 16384] {
            for p in 0..depth {
                let r = band(p, depth);
                assert!(r.contains(&p) && r.end <= depth && r.len() <= 3);
            }
        }
    }
}
