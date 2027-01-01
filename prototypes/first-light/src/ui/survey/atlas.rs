//! The large slab shows events along one surveyed path. The two small
//! strata carry the actual adjoining endpoints, including downward stairs.
//! The dots between cell centres are waypoints, never new save addresses.
use super::*;
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Kind {
    Entry,
    Fight,
    Gather,
    Branch,
    Death,
    Road,
}
use Kind::*;
impl Kind {
    const KEY: [Self; 5] = [Entry, Fight, Gather, Branch, Death];
    fn badge(self) -> (&'static str, &'static str, Ink) {
        match self {
            Entry => ("gate", "Entry", GOLD),
            Fight => ("sword", "Fight", MINT),
            Gather => ("ore", "Gather", SKY),
            Branch => ("wood", "Log", Ink::from_rgb(248, 178, 110)),
            Death => ("fatal", "Death", ROSE),
            Road => ("gate", "Path", PALE),
        }
    }
}
struct Stop<'a> {
    leg: &'a Track,
    kind: Kind,
    location: egui::Vec2,
    choice: bool,
}
fn stops(legs: &[Track], fatal: bool) -> Vec<Stop<'_>> {
    let mut out = Vec::with_capacity(9);
    let Some(first) = legs.first() else {
        return out;
    };
    let at = |address| project(first.from, address);
    out.push(Stop {
        leg: first,
        kind: Entry,
        location: at(first.from),
        choice: false,
    });
    for leg in legs {
        if !leg.committed {
            break;
        }
        let a = at(leg.from);
        let b = at(leg.to);
        let mut path = vec![];
        if matches!(leg.log, Some(LogCrossing::Jumped | LogCrossing::Passed)) {
            path.push(Branch)
        }
        if leg.collected {
            path.push(Gather)
        }
        if leg.reached {
            path.push(if fatal && !leg.cleared { Death } else { Fight });
        } else if path.is_empty() {
            path.push(Road)
        }
        let n = path.len() + usize::from(!leg.reached);
        for (i, kind) in path.into_iter().enumerate() {
            out.push(Stop {
                leg,
                kind,
                location: a + (b - a) * ((i + 1) as f32 / n as f32),
                choice: i == 0,
            });
        }
    }
    out
}
fn fit(area: Rect, events: &[Stop]) -> Vec<Pos2> {
    let Some(first) = events.first() else {
        return Vec::new();
    };
    let (mut lo, mut hi) = (first.location, first.location);
    for e in events {
        lo = lo.min(e.location);
        hi = hi.max(e.location);
    }
    let d = (hi - lo).max(vec2(0.5, 0.25));
    let size = vec2(area.width() / d.x, area.height() / d.y);
    let scale = size.min(vec2(size.y * 0.93, size.x * 2.1));
    events
        .iter()
        .map(|e| area.center() + (e.location - (hi + lo) * 0.5) * scale)
        .collect()
}
fn plot(u: &Pad, area: Rect, rows: &[Stop], filter: Option<Kind>) {
    let radius = vec2(area.width() * 0.49, area.height() * 0.477);
    let ctr = area.center();
    // A shallow bevel keeps all four extreme corners on the cutaway even
    // on a straight nine-marker run.
    let slab = area.shrink2(vec2(7., 10.));
    let corner = 31.;
    let (l, r, t, b) = (slab.left(), slab.right(), slab.top(), slab.bottom());
    let lip = [
        pos2(l + corner, t),
        pos2(r - corner, t),
        pos2(r, t + corner),
        pos2(r, b - corner),
        pos2(r - corner, b),
        pos2(l + corner, b),
        pos2(l, b - corner),
        pos2(l, t + corner),
    ];
    polygon(u, &lip.map(|p| p + vec2(0., 6.)), Ink::from_rgb(14, 44, 58));
    polygon(u, &lip, Ink::from_rgb(20, 52, 65));
    for i in 0..8 {
        connect(u, lip[i], lip[(i + 1) % 8], alpha(SKY, 125), 1.);
    }
    shelf(u, ctr, radius * 0.88, true);
    for i in -5..=5 {
        let d = i as f32 * 0.13;
        for sign in [-1., 1.] {
            let side = vec2(sign, -0.66);
            let center = ctr + vec2(sign * d, d) * radius * 0.61;
            let extent = radius * side * (0.54 - d.abs() * 0.38);
            connect(u, center - extent, center + extent, alpha(MINT, 24), 1.);
        }
    }
    let points = fit(area.shrink2(vec2(36., 35.)), rows);
    let mut min = 54.0f32;
    for (i, p) in points.iter().enumerate() {
        for q in points.iter().skip(i + 1) {
            min = min.min(p.distance(*q));
        }
    }
    let rad = (min * 0.33).clamp(9., 15.);
    for seg in points.windows(2) {
        connect(u, seg[0], seg[1], NIGHT, 6.);
        connect(u, seg[0], seg[1], alpha(GOLD, 198), 2.2);
        let mid = seg[0].lerp(seg[1], 0.52);
        if seg[0].distance(seg[1]) > rad * 3. + 6. {
            u.gem(mid.x, mid.y, 3.6, GOLD)
        }
    }
    for (i, (&p, e)) in points.iter().zip(rows).enumerate() {
        let (icon, _, tone) = e.kind.badge();
        let light = filter.is_none_or(|f| f == e.kind);
        let color = if light { tone } else { alpha(PALE, 94) };
        if e.kind == Entry && light {
            lantern(u, p - vec2(0., rad - 4.), 0.65);
        }
        if filter == Some(e.kind) {
            for j in [6., 13., 19.] {
                u.dot(p.x, p.y, rad + j, alpha(tone, 31));
            }
            u.ring(p.x, p.y, rad + 5., 1.8, tone);
        }
        u.dot(p.x, p.y, rad + 2., NIGHT);
        u.ring(p.x, p.y, rad, 1.65, color);
        u.mark(icon, p.x, p.y, rad * 1.33, color);
        let q = p + vec2(rad * 0.91, rad * 0.76);
        u.dot(q.x, q.y, 7.6, NIGHT);
        u.text(
            q.x,
            q.y,
            14.,
            &i.to_string(),
            LABEL,
            13.5,
            if light { WHITE } else { PALE },
            MID,
        );
    }
}
fn symbol(u: &Pad, p: Pos2, t: Turn, manual: bool) {
    let color = if manual { GOLD } else { PALE };
    if manual {
        let pts = [
            (-8., -6.),
            (1., -7.),
            (6., -4.),
            (7., -1.),
            (2., 6.),
            (-2., 6.),
            (-3., 0.),
            (-8., -1.),
        ]
        .map(|(x, y)| p + vec2(x, y));
        for i in 0..pts.len() {
            connect(u, pts[i], pts[(i + 1) % pts.len()], color, 1.5);
        }
        connect(u, p + vec2(-5., -3.), p + vec2(2., -3.), color, 1.4);
    } else {
        let q = |a: f32| p + vec2(a.sin() * 8., (2. * a).sin() * 4.5);
        for i in 0..24 {
            let d = std::f32::consts::TAU / 24.;
            connect(u, q(i as f32 * d), q((i + 1) as f32 * d), color, 1.5);
        }
    }
    let a = p + vec2(21., 7.);
    let side = t.delta() as f32;
    if side == 0. {
        connect(u, a, a - vec2(0., 14.), color, 1.8);
        for k in [-1., 1.] {
            connect(u, a - vec2(0., 14.), a + vec2(k * 4., -9.), color, 1.8)
        }
    } else {
        let base = a - vec2(side * 6., 0.);
        let q = |v: f32| base + vec2(side * 13. * v * v, -10. * v * (2. - v));
        for i in 0..8 {
            connect(u, q(i as f32 / 8.), q((i + 1) as f32 / 8.), color, 1.8);
        }
        for k in [-1., 1.] {
            connect(u, q(1.), q(1.) + vec2(-side * 5., 4. * k), color, 1.8);
        }
    }
}
fn category(u: &mut Pad, r: Rect, kind: Kind) -> bool {
    let Some(i) = Kind::KEY.iter().position(|k| *k == kind) else {
        return false;
    };
    let target = u.targets.len();
    let hot = u.hit(r, "", Action::Highlight(i));
    u.prompt(system::Prompt::Caption);
    // The binding belongs in the footer. Leave the number and pin visible.
    u.pin(None);
    hot && (u.controller || u.focus.is_none_or(|focus| focus == target))
}

fn ledger(
    u: &mut Pad,
    c: &Data,
    area: Rect,
    events: &[Stop],
    filter: Option<Kind>,
    result: Option<&Receipt>,
) -> Option<Kind> {
    let mut preview = None;
    let (x, w) = (area.left(), area.width());
    let h = ((area.height() - 32.) / events.len().max(1) as f32).min(50.);
    let bounds = |n: usize| rect(x, area.top() + 32. + h * n as f32, w, h - 2.);
    // Resolve the whole ledger before drawing its first row. A later
    // fight can preview all earlier fights over a retained gathering pin.
    let mut target = u.targets.len();
    for (number, event) in events.iter().enumerate() {
        if category(u, bounds(number), event.kind) {
            preview = Some(event.kind);
        }
    }
    let filter = preview.or(filter);
    u.label(x + 7., area.top() + 13., w * 0.44, "Trail ledger", GOLD);
    u.right(
        area.right() - 6.,
        area.top() + 13.,
        w * 0.54,
        if result.is_some() {
            "Before losses"
        } else {
            "In the field"
        },
        PALE,
    );
    for (number, event) in events.iter().enumerate() {
        let leg = event.leg;
        let row = bounds(number);
        let y = row.top();
        let mid = row.center().y;
        let (icon, _, dye) = event.kind.badge();
        let marked = filter == Some(event.kind);
        let lit = filter.is_none() || marked;
        let tone = if lit { dye } else { alpha(PALE, 130) };
        let title = if lit { WHITE } else { PALE };
        u.across(
            row,
            if marked {
                alpha(dye, 63)
            } else {
                alpha(NAVY, 223)
            },
            alpha(NIGHT, 180),
        );
        u.flat(
            rect(x, y, if marked { 4. } else { 1.5 }, row.height()),
            tone,
        );
        u.text(
            x + 14.,
            mid,
            16.,
            &number.to_string(),
            LABEL,
            16.,
            tone,
            MID,
        );
        u.mark(icon, x + 33., mid, 17., tone);
        let (name, note) = match event.kind {
            Entry => (
                "Lantern gate".to_string(),
                if leg.committed {
                    format!("Level {}   /   {}", leg.floor, Floor::terrain(leg.floor))
                } else if result.is_some() {
                    "Left before the fork".into()
                } else {
                    "Choosing a path".into()
                },
            ),
            Death => {
                let summary = result
                    .and_then(|r| {
                        r.log
                            .iter()
                            .map(|s| exchange(s))
                            .find(|(_, s)| s.contains("damage to") && s.contains("down"))
                    })
                    .map_or_else(
                        || "Party fell here".into(),
                        |(at, line)| format!("{at}   {line}"),
                    );
                (
                    format!("Fell to {}", c.road.species[&leg.foe].name),
                    summary,
                )
            }
            Fight => {
                let foe = &c.road.species[&leg.foe].name;
                let loot = if !leg.finds.is_empty() {
                    describe(c, &leg.finds)
                } else {
                    c.road.routes[&Route::FirstLight].waves[leg.section]
                        .name
                        .clone()
                };
                (
                    format!(
                        "{}  /  {foe}",
                        if leg.cleared {
                            "Won"
                        } else if result.is_some() {
                            "Retreated"
                        } else {
                            "Fighting"
                        }
                    ),
                    loot,
                )
            }
            Gather => (leg.turn.harvest().into(), describe(c, &leg.harvest)),
            Branch => {
                if leg.obstacle_reward() == 1 {
                    ("Jumped the log".into(), "+1 brass".into())
                } else {
                    ("Passed the log".into(), "Stepped around it".into())
                }
            }
            Road => (
                if result.is_some() {
                    "Turned home"
                } else {
                    "On foot"
                }
                .into(),
                c.road.routes[&Route::FirstLight].waves[leg.section]
                    .name
                    .clone(),
            ),
        };
        u.text(
            x + 52.,
            mid - 8.,
            w - if event.choice { 110. } else { 59. },
            &name,
            SANS,
            14.8,
            title,
            LEFT,
        );
        if event.kind == Fight && !leg.finds.is_empty() {
            let size = ((w - 59.) / leg.finds.len() as f32).min(47.);
            for (i, (item, n)) in leg.finds.iter().enumerate() {
                let x = x + 59. + i as f32 * size;
                u.icon(&c.rules.items[item].icon, x, mid + 9., 15.);
                u.text(
                    x + 11.,
                    mid + 9.,
                    size - 18.,
                    &n.to_string(),
                    LABEL,
                    14.,
                    title,
                    LEFT,
                );
            }
        } else {
            let line = if event.kind == Death {
                note.split_once(' ').map_or("Party fell".into(), |(at, _)| {
                    format!("{at}    ·    Party fell")
                })
            } else {
                note.clone()
            };
            u.text(
                x + 52.,
                mid + 8.,
                w - 60.,
                &line,
                LABEL,
                14.3,
                if lit { PALE } else { alpha(PALE, 160) },
                LEFT,
            );
        }
        if event.kind != Road {
            let full = if event.choice {
                format!(
                    "{}   /   {}\n{}",
                    if leg.chosen {
                        "Player choice"
                    } else {
                        "Party choice"
                    },
                    leg.turn.label(),
                    note
                )
            } else {
                note
            };
            u.tips.insert(target, (name, full));
            target += 1;
        }
        if event.choice {
            symbol(u, pos2(area.right() - 39., mid - 5.), leg.turn, leg.chosen);
        }
    }
    preview
}

fn pushpin(u: &Pad, p: Pos2, ink: Ink, filled: bool) {
    let outline = [
        (-5., -7.),
        (5., -7.),
        (3., -4.),
        (3., 0.),
        (6., 3.),
        (-6., 3.),
        (-3., 0.),
        (-3., -4.),
    ]
    .map(|(x, y)| p + vec2(x, y));
    if filled {
        polygon(u, &[outline[0], outline[1], outline[2], outline[7]], ink);
        polygon(u, &outline[3..7], ink);
        u.flat(rect(p.x - 3., p.y - 4., 6., 4.), ink);
    }
    u.painter.add(egui::Shape::closed_line(
        outline.map(|v| u.p(v.x, v.y)).to_vec(),
        egui::Stroke::new(1.6 * u.scale, ink),
    ));
    u.line(p.x, p.y + 3., p.x, p.y + 9., ink, 1.7);
}

fn legend(u: &Pad, cells: &[Rect; 5], preview: Option<Kind>, pinned: Option<Kind>) {
    for (&r, item) in cells.iter().zip(Kind::KEY) {
        let (icon, label, tone) = item.badge();
        let active = preview == Some(item);
        let set = pinned == Some(item);
        let ink = if active {
            NIGHT
        } else if set {
            WHITE
        } else {
            tone
        };
        let face = if active {
            WHITE
        } else if set {
            alpha(tone, 56)
        } else {
            alpha(NIGHT, 165)
        };
        u.grad(r, [face; 4], 4.);
        u.mark(icon, r.left() + 11., r.center().y, 15., ink);
        u.text(
            r.center().x,
            r.center().y,
            r.width() - 39.,
            label,
            SANS,
            16.,
            ink,
            MID,
        );
        if set || active {
            pushpin(u, pos2(r.right() - 10.5, r.center().y), ink, set);
        }
    }
    let Some(item) = preview else { return };
    let noun = match item {
        Entry => "entry",
        Fight => "fights",
        Gather => "gathering",
        Branch => "logs",
        Death => "deaths",
        Road => return,
    };
    let verb = if pinned == Some(item) { "Unpin" } else { "Pin" };
    let x = cells[0].left();
    let y = 586.;
    let width = if u.controller {
        pointer::badge(u, pos2(x + 13., y), "A", true);
        26.
    } else if u.focus.is_some() {
        u.keycap("Enter", x, y, true)
    } else {
        u.text(x, y, 52., "Click", SANS, 15., GOLD, LEFT)
    };
    u.body(
        x + width + 10.,
        y,
        183.,
        &format!("{verb} {noun}"),
        19.,
        WHITE,
    );
}
// Left to right is chronological. Save offsets still count backwards from
// the latest visit. The strip stays at seven cells even for a long climb.
fn numbers(n: usize, level: usize) -> Vec<Option<usize>> {
    if n <= 7 {
        return (1..=n).map(Some).collect();
    }
    let (start, end) = if level <= 4 {
        (2, 5)
    } else if level >= n - 3 {
        (n - 4, n - 1)
    } else {
        (level - 1, level + 1)
    };
    let mut pages = vec![Some(1)];
    if start > 2 {
        pages.push(None)
    }
    pages.extend((start..=end).map(Some));
    if end < n - 1 {
        pages.push(None)
    }
    pages.push(Some(n));
    pages
}
fn pagination(u: &mut Pad, r: Rect, count: usize, page: usize) {
    if count <= 1 {
        return;
    }
    let level = count - page;
    let numbers = numbers(count, level);
    let cap = 52.;
    let step = ((r.width() - cap * 2.) / numbers.len() as f32).min(53.);
    let start = r.center().x - step * numbers.len() as f32 * 0.5;
    for (i, n) in numbers.iter().enumerate() {
        let cell = rect(start + step * i as f32 + 1., r.top(), step - 2., r.height());
        let y = r.center().y;
        let Some(n) = *n else {
            u.text(cell.center().x, y, cell.width(), "…", BODY, 19., PALE, MID);
            continue;
        };
        let selected = n == level;
        let key = if n == 1 {
            "F"
        } else if n == count {
            "G"
        } else {
            ""
        };
        let hot = !selected && u.hit(cell, key, Action::Offset(count - n));
        if !selected {
            u.pin(Some(pos2(cell.center().x, cell.bottom() - 11.5)));
        }
        u.flat(
            cell,
            if selected {
                GOLD
            } else if hot {
                SEA
            } else {
                alpha(NIGHT, 229)
            },
        );
        u.text(
            cell.center().x,
            y - if !selected && u.controller { 10. } else { 0. },
            cell.width() - 3.,
            &n.to_string(),
            SANS,
            16.,
            if selected { NIGHT } else { WHITE },
            MID,
        );
    }
    for (which, x, k, dir, glyph) in [
        (level > 1, start - cap, "X", 1, "‹"),
        (level < count, r.right() - (start - r.left()), "Z", -1, "›"),
    ] {
        let b = rect(x + 2., r.top(), cap - 4., r.height());
        let y = b.center().y;
        if which {
            let hot = u.hit(b, k, Action::Flip(dir));
            u.flat(b, if hot { SEA } else { alpha(NIGHT, 219) });
            u.keycap(k, x + 5., y, hot);
            u.text(x + 39., y, 15., glyph, BODY, 26., GOLD, MID);
        }
    }
}
fn adjoining(u: &Pad, r: Rect, trail: &[Track], count: usize, page: usize) {
    let range = band(page, count);
    let mut joint: Option<Pos2> = None;
    let step = r.height() / range.len() as f32;
    for (i, slot) in range.enumerate() {
        let center = pos2(r.center().x, r.top() + step * (i as f32 + 0.5));
        let legs = recorded(trail, (count - slot) as u32);
        let list = stops(legs, false);
        shelf(u, center, vec2(r.width() * 0.47, step * 0.3), slot == page);
        let points = fit(
            Rect::from_center_size(center, vec2(r.width() * 0.56, step * 0.32)),
            &list,
        );
        if let (Some(p), Some(&q)) = (joint, points.last()) {
            for j in (0..8).step_by(2) {
                connect(
                    u,
                    p.lerp(q, j as f32 / 8.),
                    p.lerp(q, (j + 1) as f32 / 8.),
                    GOLD,
                    1.1,
                );
            }
        }
        for seg in points.windows(2) {
            connect(
                u,
                seg[0],
                seg[1],
                if slot == page { GOLD } else { MINT },
                1.4,
            );
        }
        if let Some(p) = points.first() {
            u.dot(p.x, p.y, 2., WHITE);
        }
        joint = points.first().copied();
        u.text(
            center.x,
            center.y + step * 0.395,
            r.width(),
            &(count - slot).to_string(),
            SANS,
            13.8,
            if slot == page { GOLD } else { PALE },
            MID,
        );
    }
}

pub(super) fn draw(
    u: &mut Pad,
    s: &Play,
    trail: &[Track],
    area: Rect,
    result: Option<&Receipt>,
    count: usize,
    page: usize,
) {
    let level = (count - page) as u32;
    let w = (area.width() * 0.38).clamp(281., 394.);
    let left = rect(
        area.left(),
        area.top(),
        area.width() - w - 13.,
        area.height(),
    );
    let right = rect(area.right() - w, area.top(), w, area.height());
    let nav = rect(left.left(), left.bottom() - 45., left.width(), 45.);
    pagination(u, nav, count, page);
    let keys = rect(
        left.left(),
        if count > 1 {
            nav.top() - 39.
        } else {
            left.bottom() - 36.
        },
        left.width(),
        33.,
    );
    let rows = stops(
        recorded(trail, level),
        page == 0 && result.is_some_and(|r| r.reason == Reason::Defeat),
    );
    let y = left.top() + 14.;
    u.across(
        rect(
            left.left(),
            left.top(),
            left.width(),
            keys.top() - left.top() - 5.,
        ),
        alpha(NAVY, 225),
        alpha(NIGHT, 145),
    );
    u.label(
        left.left() + 10.,
        y,
        left.width() - 135.,
        &format!("{}     /     Level {level}", Floor::terrain(level)),
        GOLD,
    );
    u.right(
        left.right() - 10.,
        y,
        117.,
        &format!("{} of {count}", level),
        PALE,
    );
    let band = if count > 1 {
        (left.width() * 0.15).min(89.)
    } else {
        0.
    };
    let plot_area = rect(
        left.left(),
        y + 15.,
        left.width() - band,
        keys.top() - y - 27.,
    );
    let pinned = s
        .topic
        .checked_sub(10)
        .and_then(|i| Kind::KEY.get(i))
        .copied();
    let step = keys.width() / Kind::KEY.len() as f32;
    let cells = std::array::from_fn(|i| {
        rect(
            keys.left() + step * i as f32,
            keys.top(),
            step - 3.,
            keys.height(),
        )
    });
    let mut preview = None;
    for (&r, item) in cells.iter().zip(Kind::KEY) {
        if category(u, r, item) {
            preview = Some(item);
        }
    }
    let row = ledger(u, &s.data, right, &rows, preview.or(pinned), result);
    let active = preview.or(row);
    legend(u, &cells, active, pinned);
    plot(u, plot_area, &rows, active.or(pinned));
    if count > 1 {
        adjoining(
            u,
            rect(plot_area.right(), plot_area.top(), band, plot_area.height()),
            trail,
            count,
            page,
        );
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pages_include_neighboring_and_endpoint_levels() {
        for n in [1, 2, 4, 7, 8, 9, 70, 100, 255, 512, 16_384] {
            for level in 1..=n {
                let links = numbers(n, level);
                assert!(links.len() <= 7);
                let mut previous = 0;
                for &k in links.iter().flatten() {
                    assert!(k > previous && k <= n);
                    previous = k;
                }
                for dst in [1, n, level, (level - 1).max(1), (level + 1).min(n)] {
                    assert!(links.contains(&Some(dst)));
                }
            }
        }
    }
}
