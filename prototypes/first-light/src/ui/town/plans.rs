//! One catalogue for every ring. Plans are free to compare. Payment belongs
//! only to the isolated confirmation panel and a successful Build command.
use super::*;
use crate::presentation::land::plots::LOTS;

#[cfg(test)]
mod tests;

pub(super) fn banner(u: &Pad, r: egui::Rect, b: Project) {
    if b == Project::Stall || b.build_seconds() > 0 {
        crate::ui::district::inset(u, r, plots::lot_for(b));
    } else {
        u.frame(project_art(b), r);
    }
    let mut shade = r;
    shade.min.y += r.height() * 0.29;
    u.vertical(shade, CLEAR, NIGHT);
    if b == Project::Stall || b.build_seconds() > 0 {
        u.vertical(shade, CLEAR, alpha(NIGHT, 158));
    }
}

pub(in crate::ui) fn duration(b: Project) -> String {
    if b.build_seconds() == 0 {
        "Ready immediately".into()
    } else {
        format!(
            "{} to build   /   Work continues offline",
            count(b.build_seconds() as u32)
        )
    }
}

pub(in crate::ui) fn benefit(s: &Play, b: Project) -> &str {
    let g = &s.game;
    let plan = &s.data.rules.costs[&b];
    match b {
        _ if !g.built(b) => &plan.detail,
        Project::Home if g.rescue_due => {
            "The hearth is empty. Win a fight in Lantern Wood to lead the travellers to their new home."
        }
        Project::Home => {
            "Nella stays by the fire. Venn guards the road. The wishing pond turns spare junk into brass."
        }
        Project::Stall if g.sela_due => &plan.raised,
        Project::Stall if !g.has("sun_seen") => {
            "Sela makes Rain blades and Keeper’s cuffs on East Street. Read the sun in the Orrery to open the high gutter."
        }
        Project::Stall => {
            "Meet Sela at the stall on East Street. Her workbench makes Rain blades and Keeper’s cuffs. The high gutter is open from the Rain Arcade."
        }
        Project::Glassworks => {
            "Copper is available for your party. Cut glass, grind polish and add sockets to tools. The upper stair now shows through the trees."
        }
        Project::Bedroom => {
            "The upstairs room is ready for an invitation. Check each person’s trust and availability separately."
        }
        _ => &plan.raised,
    }
}

fn gate(s: &Play, b: Project) -> Option<String> {
    let (c, g) = (&s.data, &s.game);
    let plan = &c.rules.costs[&b];
    if b == Project::Home && !g.has("first_light") {
        return Some("Follow the light into Lantern Wood first.".into());
    }
    let missing = plan
        .requires
        .iter()
        .filter(|&&p| !g.built(p))
        .map(|p| c.rules.costs[p].title.to_lowercase())
        .collect::<Vec<_>>();
    if !missing.is_empty() {
        return Some(format!("Build {} first.", missing.join(" and ")));
    }
    if !s.display_site(b) {
        return Some(
            match b {
                Project::Stall => {
                    "Finish the missing turn with your first companion or build the glassworks."
                }
                Project::Keeper => "Bring home two creatures before opening the keeper’s house.",
                Project::Bedroom => {
                    "Finish the missing turn and reach full trust with a recruited companion."
                }
                _ => "Finish the earlier building first.",
            }
            .into(),
        );
    }
    if b.build_seconds() > 0
        && let Some((p, due)) = g.construction
    {
        return Some(format!(
            "The builders are working on {} for another {}.",
            c.rules.costs[&p].title.to_lowercase(),
            count(due.saturating_sub(g.time) as u32)
        ));
    }
    None
}
pub(super) fn onsite(s: &Play, b: Project) -> bool {
    if b != Project::Stall && b.build_seconds() == 0 {
        return true;
    }
    let delta = s.walker.eye - plots::portal(plots::lot_for(b));
    s.at_pond() && delta.with_y(0.).length() <= 2.
}
pub(super) fn ready(s: &Play, b: Project) -> bool {
    onsite(s, b)
        && !s.game.built(b)
        && gate(s, b).is_none()
        && s.game.afford(&s.data.rules.costs[&b].cost)
}

fn row(u: &mut Pad, s: &Play, r: egui::Rect, b: Project, index: usize, chosen: bool) {
    let (c, g) = (&s.data, &s.game);
    let plan = &c.rules.costs[&b];
    let active = u.hit(r, digit(index), Action::Select(index));
    let pad = u.reserve(r);
    let x = r.left();
    let y = r.center().y;
    let edge = r.right() - pad - 11.;
    let status = if g.built(b) {
        if b == Project::Stall && g.sela_due || b == Project::Home && g.rescue_due {
            "EMPTY"
        } else {
            "BUILT"
        }
    } else if g.construction.is_some_and(|(p, _)| p == b) {
        "BUILDING"
    } else if !s.display_site(b) {
        "LOCKED"
    } else if b.build_seconds() > 0 && g.construction.is_some() {
        "CREW BUSY"
    } else if g.afford(&plan.cost) {
        "READY"
    } else {
        "SHORT"
    };
    let tone = match status {
        "BUILT" | "READY" => MINT,
        "LOCKED" | "CREW BUSY" => PALE,
        _ => GOLD,
    };
    let bg = if chosen {
        Ink::from_rgb(101, 68, 39)
    } else if active {
        Ink::from_rgb(47, 72, 78)
    } else {
        NAVY
    };
    u.across(r, alpha(bg, 225), alpha(bg, 168));
    if chosen {
        u.flat(rect(x, r.top(), 2.5, r.height()), GOLD);
        u.gem(x + 1., r.center().y, 4., GOLD);
    }
    if !u.controller {
        u.text(x + 17., y, 20., digit(index), LABEL, 15., PALE, MID);
    }
    let lead = x + if u.controller { 23. } else { 45. };
    u.mark(
        &plan.icon,
        lead,
        y,
        24.,
        if chosen || active { GOLD } else { PALE },
    );
    let label_x = lead + 22.;
    let avail = edge - label_x - 104.;
    u.body(
        label_x,
        y - 9.,
        avail,
        &plan.title,
        19.,
        if chosen || active { GOLD } else { WHITE },
    );
    let detail = if g.built(b) {
        format!("{}   /   {}", LOTS[plots::lot_for(b)].name, b.trade())
    } else {
        c.goods(&plan.cost)
    };
    u.text(label_x, y + 10., avail, &detail, SANS, 13.2, PALE, LEFT);
    u.right(edge, y - 8., 99., status, tone);
    let time = if let Some((p, due)) = g.construction
        && p == b
    {
        count(due.saturating_sub(g.time) as u32)
    } else if g.built(b) {
        b.specialist().0.into()
    } else if b.build_seconds() == 0 {
        "Instant".into()
    } else {
        count(b.build_seconds() as u32)
    };
    u.text(edge, y + 10., 99., &time, SANS, 12.8, WHITE, RIGHT);
}

fn unbuilt(s: &Play, b: Project) -> (String, String, Action) {
    let (c, g) = (&s.data, &s.game);
    let plan = &c.rules.costs[&b];
    let outside = !s.at_pond();
    if let Some(info) = gate(s, b) {
        if let Some(p) = plan.requires.iter().find(|&&p| !g.built(p))
            && let Some(i) = s.sites().iter().position(|v| v == p)
        {
            return (
                info,
                format!("View {}", c.rules.costs[p].title.to_lowercase()),
                Action::Select(i),
            );
        }
        if outside {
            return (info, "Find the way home".into(), Go(Chart));
        }
        if b == Project::Bedroom && !g.rescue_due {
            return (info, "Visit your companions".into(), Go(Companions));
        }
        return (info, "Choose an expedition".into(), Go(Tower));
    }
    if !g.afford(&plan.cost) {
        let short = plan
            .cost
            .iter()
            .filter_map(|(k, &n)| {
                let need = n.saturating_sub(g.amount(k));
                (need > 0).then_some((k.to_owned(), need))
            })
            .collect::<Stacks>();
        let need = format!("Still needed   /   {}", c.goods(&short));
        if outside {
            return (need, "Find the way home".into(), Go(Chart));
        }
        if short.contains_key("brass")
            && let Some((label, _)) = shore_return(g)
        {
            return (need, label.into(), Action::WalkPond);
        }
        if short.contains_key("brass") && g.junk_count(c) > 0 {
            return (
                need,
                "Trade junk for brass at the pond".into(),
                Action::WalkPond,
            );
        }
        return (need, "Find goods in Lantern Wood".into(), Go(Tower));
    }
    if !onsite(s, b) {
        if outside {
            return (
                "Step into the ring on the plot to build.".into(),
                "Find the way home".into(),
                Go(Chart),
            );
        }
        let i = plots::lot_for(b);
        return (
            "The materials are ready. Step into the ring to build here.".into(),
            format!("Walk to {}", LOTS[i].name),
            Action::WalkPlot(i),
        );
    }
    (
        duration(b),
        "Review construction".into(),
        Go(ConfirmBuild(b)),
    )
}

fn built(s: &Play, b: Project) -> (&'static str, Action) {
    let g = &s.game;
    if !s.at_pond() && b == Project::Stall {
        return if s.actor_at(Person::Sela).is_some() {
            ("Walk to Sela", Action::Approach(Person::Sela))
        } else {
            ("View the streets", Go(Chart))
        };
    }
    match b {
        Project::Home if g.rescue_due => ("Find the travellers", Go(Tower)),
        Project::Home => ("Spend time together", Go(Companions)),
        Project::Glassworks => (
            "Open the glassworks",
            Action::OpenAt(
                Craft,
                s.work_recipes()
                    .iter()
                    .position(|&k| s.bench(k).0 == b)
                    .unwrap_or_default(),
            ),
        ),
        Project::Stall if g.sela_due => ("Find Sela in Lantern Wood", Go(Tower)),
        Project::Stall => ("Walk to East Street", Action::WalkExit("street".into())),
        Project::Bedroom => ("Open the family book", Go(Family)),
        Project::Keeper => ("Visit the keeper", Go(Keeper)),
        _ if onsite(s, b) => ("See the workshop", Go(World)),
        _ if s.at_pond() => ("Walk to the workshop", Action::WalkPlot(plots::lot_for(b))),
        _ => ("View the streets", Go(Chart)),
    }
}

pub fn show(u: &mut Pad, s: &Play) {
    let g = &s.game;
    let c = &s.data;
    let sites = s.sites();
    let current = sites[s.selected.min(sites.len() - 1)];
    let plan = &c.rules.costs[&current];
    let (x, end) = (u.left(), u.right_edge());
    let left = (end - x) * 0.505;
    let side = x + left + 33.;
    let w = end - side;
    let lot = LOTS[plots::lot_for(current)];
    let (name, role) = current.specialist();
    u.cover();
    u.heading("cog", "City    /    Building plans", "A place for everyone");
    u.close();
    u.supplies(g, end - 270., 53.);
    u.label(x, 119., left - 124., "Building    /    Cost", GOLD);
    u.right(x + left - 12., 119., 104., "BUILD TIME", GOLD);
    for (i, &p) in sites.iter().enumerate() {
        row(
            u,
            s,
            rect(x, 137. + i as f32 * 47., left, 44.),
            p,
            i,
            current == p,
        );
    }
    let r = rect(side, 119., w, 158.);
    banner(u, r, current);
    u.label(side + 14., 217., w - 28., lot.name, GOLD);
    u.title(side + 13., 249., w - 26., &plan.title, 32.);
    u.seal(&plan.icon, side + 20., 312., 38.);
    u.body(
        side + 54.,
        302.,
        w - 56.,
        &format!("{name}   /   {}", c.role_name(role)),
        22.,
        WHITE,
    );
    u.label(side + 54., 326., w - 56., current.trade(), GOLD);
    u.prose(rect(side, 350., w, 78.), benefit(s, current), 19., WHITE);
    u.rule(side, 432., w);
    let (info, verb, action) = if g.built(current) {
        let (label, action) = built(s, current);
        let info = if current == Project::Stall && g.sela_due
            || current == Project::Home && g.rescue_due
        {
            "House complete    /    Waiting for travellers"
        } else {
            "Complete    /    Permanent"
        };
        (info.to_owned(), label.to_owned(), action)
    } else if let Some((p, due)) = g.construction
        && p == current
    {
        let time = due.saturating_sub(g.time) as u32;
        u.bar(
            rect(side, 482., w, 4.),
            1. - time as f32 / current.build_seconds() as f32,
            MINT,
        );
        (
            format!(
                "Paid    /    {} left    /    Work continues offline",
                count(time)
            ),
            "Return to the city".into(),
            Go(World),
        )
    } else {
        unbuilt(s, current)
    };
    u.paragraph(rect(side, 442., w, 38.), &info, 17., GOLD, true);
    u.cmd(side + 9., 502., w - 21., "E", &verb, true, action);
    if current == Project::Stall
        && g.built(current)
        && !g.sela_due
        && let Some(i) = s
            .work_recipes()
            .iter()
            .position(|&k| s.bench(k).0 == current)
    {
        u.cmd(
            side + 9.,
            555.,
            w - 21.,
            "P",
            "Work at the stall",
            false,
            Action::OpenAt(Craft, i),
        );
    } else if s.at_pond() {
        u.cmd(
            side + 9.,
            555.,
            w - 21.,
            "L",
            "View city plots",
            false,
            Action::OpenAt(Plots, plots::lot_for(current)),
        );
    }
}
