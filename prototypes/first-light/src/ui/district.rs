//! Two views of one chart. Crossing a card boundary always resolves the
//! authored exit. Only the nine clearings use local, continuous coordinates.
mod atlas;
mod paper;

use super::*;
use crate::presentation::land::plots::{self, LOTS};
use Action::{OpenAt, WalkPlot};
pub(super) use atlas::{inset, minimap};
use egui::{Pos2, Rect, pos2, vec2};

pub(super) fn survey(s: &Play) -> Action {
    OpenAt(Panel::Plots, plots::index(s.walker.eye))
}

fn local_xy(p: Vec3) -> (f32, f32) {
    let [west, north] = plots::MIN;
    (
        63. + (p.x - west) / (3. * plots::SIDE) * 474.,
        34. + (p.z - north) / (3. * plots::SIDE) * 332.,
    )
}

fn state(s: &Play, i: usize) -> (&'static str, Ink) {
    let p = plots::project(i);
    let g = &s.game;
    if g.built(p) {
        if (p == Project::Stall && g.sela_due) || (p == Project::Home && g.rescue_due) {
            return ("Awaiting residents", GOLD);
        }
        ("Built", MINT)
    } else if g.construction.is_some_and(|(project, _)| project == p) {
        ("Building", GOLD)
    } else if !s.display_site(p) {
        ("Plans locked", PALE)
    } else if p.build_seconds() > 0 && g.construction.is_some() {
        ("Crew busy", PALE)
    } else if g.afford(&s.data.rules.costs[&p].cost) {
        ("Ready", GOLD)
    } else {
        ("Needs goods", ROSE)
    }
}

pub(super) fn caption(s: &Play, i: usize) -> (&str, &str, &str) {
    let p = plots::project(i);
    let plan = &s.data.rules.costs[&p];
    let body = if p == Project::Stall && s.game.sela_due {
        "Three taps echo from Lantern Wood. Win the first fight there to bring the tinker home."
    } else if s.game.built(p) {
        if p == Project::Stall {
            "The workbench is open. Sela works at the stall on East Street."
        } else {
            &plan.raised
        }
    } else if s.game.construction.is_some_and(|(b, _)| b == p) {
        "The crew is at work. Open the plans to see when they will finish. You can go climbing while they build."
    } else {
        "Step into the ring to compare plans, meet the future neighbours and see what it costs to build here."
    };
    let tag = if s.game.sela_due && p == Project::Stall {
        "Waiting for the tinker"
    } else if s.game.construction.is_some_and(|(b, _)| b == p) {
        "Under construction"
    } else {
        p.trade()
    };
    (tag, &plan.title, body)
}

pub fn show(u: &mut Pad, s: &Play) {
    u.cover();
    let x = u.left();
    let end = u.right_edge();
    let side = x + (end - x) * 0.615;
    let w = end - side;
    let selected = s.selected.min(LOTS.len() - 1);
    let pos = plots::index(s.walker.eye);
    u.heading(
        "map",
        "Lantern Ward    /    City plots",
        "The nine clearings",
    );
    u.close();
    u.label(
        x,
        124.,
        side - x - 30.,
        &format!("Walking in   /   {}", LOTS[pos].name),
        GOLD,
    );
    let sheet = rect(x, 150., side - x - 31., 387.);
    atlas::plots(u, s, sheet, selected);
    atlas::legend(u, sheet, 573., true);
    let plot = LOTS[selected];
    let b = plots::project(selected);
    let plan = &s.data.rules.costs[&b];
    let (name, role) = b.specialist();
    let (status, tone) = state(s, selected);
    u.label(side, 124., w, status, tone);
    u.title(side, 159., w, plot.name, 35.);
    u.prose(rect(side, 187., w, 66.), plot.ecology, 19., PALE);
    u.rule(side, 262., w);
    u.seal(&plan.icon, side + 23., 303., 45.);
    u.body(side + 57., 291., w - 58., &plan.title, 23., WHITE);
    u.small(
        side + 57.,
        315.,
        w - 58.,
        &format!("{}   /   {name}, {}", b.trade(), s.data.role_name(role)),
        GOLD,
    );
    let detail = super::town::plans::benefit(s, b);
    u.prose(rect(side, 342., w, 86.), detail, 19., WHITE);
    if let Some((p, due)) = s.game.construction
        && p == b
    {
        u.label(
            side,
            450.,
            w,
            &format!("Opens in {}", count(due.saturating_sub(s.game.time) as u32)),
            MINT,
        );
    } else if !s.game.built(b) {
        u.body(side, 450., w, &s.data.goods(&plan.cost), 19., GOLD);
        u.small(side, 476., w, &super::town::plans::duration(b), PALE);
    }
    if let Some(i) = s.sites().iter().position(|&p| p == b) {
        u.cmd(
            side + 9.,
            502.,
            w - 21.,
            "C",
            "Compare all plans",
            false,
            OpenAt(Panel::Projects, i),
        );
    }
    u.cmd(
        side + 9.,
        556.,
        w - 21.,
        "E",
        &format!("Walk to {}", plot.name),
        true,
        WalkPlot(selected),
    );
}

/// A pin and its ledger row resolve through the exact same gate. The guide
/// may be read mid-climb but it cannot issue a walk until the party returns.
fn reachable(s: &Play, key: &str) -> Option<Action> {
    if s.in_field() {
        return None;
    }
    let g = &s.game;
    let card = s.data.world.get(g.here())?;
    let exit = card
        .exits
        .iter()
        .find(|e| e.key == key && g.progress.allows(card.id, &e.when))?;
    let target = s.data.world.get(exit.to.card)?;
    Some(if target.address.is_city() {
        Action::WalkExit(key.into())
    } else {
        Action::WalkStair
    })
}

pub(super) fn chart(u: &mut Pad, s: &Play, x: f32, side: f32) {
    let (c, g) = (&s.data, &s.game);
    let here = c.world.get(g.here()).unwrap();
    let sheet = rect(x, 162., side - x - 31., 388.);
    atlas::city(u, s, sheet);
    atlas::legend(u, sheet, 586., false);
    let w = u.right_edge() - side;
    u.label(side, 174., w, "Your location", GOLD);
    u.title(side, 206., w, &here.name, 32.);
    let location = if s.at_pond() && plots::index(s.walker.eye) != plots::CENTER {
        format!(
            "{}   /   Visit {}",
            LOTS[plots::index(s.walker.eye)].name,
            g.progress.visits(here.id)
        )
    } else {
        format!("Visit {}", g.progress.visits(here.id))
    };
    u.small(side, 235., w, &location, PALE);
    u.rule(side, 255., w);
    for (i, e) in here
        .exits
        .iter()
        .filter(|e| !e.secret || g.progress.allows(here.id, &e.when))
        .enumerate()
    {
        let target = c.world.get(e.to.card).unwrap();
        let r = rect(side, 270. + i as f32 * 55., w, 50.);
        let pass = g.progress.allows(here.id, &e.when);
        let route = reachable(s, &e.key);
        let enabled = route.is_some();
        let over = route.is_some_and(|a| u.hit(r, digit(i), a));
        let name = if target.address.is_city() {
            &e.label
        } else if here.address.is_city() {
            "Lantern Stair"
        } else {
            &target.name
        };
        let detail = if !pass {
            "Closed"
        } else if s.in_field() {
            "Travel after returning"
        } else if target.address.is_city() {
            "Walk to this street"
        } else {
            "Walk to choose an expedition"
        };
        let key = if !enabled || u.controller {
            ""
        } else {
            digit(i)
        };
        u.entry(
            r,
            if pass { "gate" } else { "locked" },
            name,
            detail,
            key,
            false,
            over,
        );
    }
    if s.at_pond() {
        for (i, (key, id, cap, action)) in [
            (
                "N",
                "heart",
                "Walk to Nella",
                Action::Approach(Person::Nella),
            ),
            ("V", "helm", "Walk to Venn", Action::Approach(Person::Venn)),
            ("P", "drop", "Wishing pond", Action::WalkPond),
            ("L", "map", "City plots", survey(s)),
        ]
        .into_iter()
        .filter(|(_, _, _, a)| !matches!(a,Action::Approach(p) if s.actor_at(*p).is_none()))
        .enumerate()
        {
            let px = side + (i % 2) as f32 * w / 2.;
            let py = 466. + (i / 2) as f32 * 44.;
            u.icon(id, px + 8., py, 16.);
            u.link(px + 21., py, w / 2. - 25., key, cap, action);
        }
    } else if s.actor_at(Person::Sela).is_some() && !s.in_field() {
        u.link(
            side,
            474.,
            w,
            "S",
            "Walk to Sela",
            Action::Approach(Person::Sela),
        );
    } else if s.in_field() {
        u.prose(
            rect(side, 458., w, 77.),
            "The city is here for reference. Leave the expedition before you travel.",
            17.,
            PALE,
        );
    }
}
