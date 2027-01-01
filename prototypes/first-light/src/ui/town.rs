use super::*;
use crate::presentation::land::plots;
use Action::{Do, Go};
use Panel::*;

pub(super) mod plans;

// A shore return must be picked up before another wish. The prior receipt
// can still exist after collection or a miss, so always check this cast.
fn shore_return(g: &Game) -> Option<(&'static str, &'static str)> {
    let cast = g.pond.shore.as_ref()?;
    Some(if cast.accepted() {
        (
            "Collect your brass",
            "Your wish came back. Pick up the brass at the wishing pond for the tinker’s house.",
        )
    } else {
        (
            "Recover your wish",
            "Your offering landed on the grass. Pick it up at the wishing pond and try again.",
        )
    })
}

// Ward, journal and East Street should agree even when the glassworks
// opened the site before the party completed Venn’s missing turn.
pub(super) fn stall_step(s: &Play) -> (&str, &str, Panel) {
    let (g, c) = (&s.game, &s.data);
    let cost = &c.rules.costs[&Project::Stall].cost;
    if cost.get("brass").is_some_and(|&n| g.amount("brass") < n) {
        if let Some((title, detail)) = shore_return(g) {
            return (title, detail, Pond);
        }
        return if g.junk_count(c) > 0 {
            (
                if g.proof_of_path {
                    "Venn’s pencilled roof"
                } else {
                    "A roof in Copper field"
                },
                "Take junk to the wishing pond in Lantern Ward. Trade it for brass to roof the tinker’s house in Copper field.",
                Pond,
            )
        } else {
            (
                "A wish for Copper field",
                "Collect junk in Lantern Wood and trade it for brass at the wishing pond in Lantern Ward.",
                Tower,
            )
        };
    }
    if !g.afford(cost) {
        return (
            "Wax for the tinker",
            "The brass is set aside. Bring wax from Lantern Wood to seal the roof in Copper field.",
            Tower,
        );
    }
    let beat = &c.story[&Moment::DryStall];
    (&beat.title, &beat.text, Plots)
}

/// The next opportunity is guidance, never a gate. Players can ignore it.
pub(super) fn suggestion(s: &Play) -> (&str, &str, Panel) {
    let (title, detail, panel, _) = next_step(s);
    (title, detail, panel)
}

// Keep a named destination and its button together. General invitations
// like a rescue or supply trip still open the regular chooser.
struct Review {
    row: usize,
    label: &'static str,
}

fn next_step(s: &Play) -> (&str, &str, Panel, Option<Review>) {
    let g = &s.game;
    let c = &s.data;
    let tip = |key, view| {
        let beat = &c.story[&key];
        let route = |id, label| Review {
            row: Route::ALL.iter().position(|&r| r == id).unwrap(),
            label,
        };
        let review = match key {
            Moment::FirstDial | Moment::ReturnDial => route(Route::Orrery, "Review the Orrery"),
            Moment::UnderRoof => route(Route::Arcade, "Review the Rain Arcade"),
            Moment::SchoolOpens => route(Route::School, "Review the flooded school"),
            Moment::SpareRoom => Review {
                row: s
                    .sites()
                    .iter()
                    .position(|&p| p == Project::Bedroom)
                    .unwrap(),
                label: "Review the upstairs room",
            },
            _ => return (beat.title.as_str(), beat.text.as_str(), view, None),
        };
        (beat.title.as_str(), beat.text.as_str(), view, Some(review))
    };
    if g.here() != c.home() {
        return tip(Moment::Homeward, Chart);
    }
    if g.rescue_due {
        return tip(Moment::Travelers, Tower);
    }
    if g.children.iter().any(|v| !v.received) {
        return tip(Moment::NewArrival, Family);
    }
    if let Some(other) = g.other_traveller()
        && !g.joined(other)
    {
        if g.proof_of_path {
            return (
                if g.needs_to_listen(other) {
                    "Someone is waiting"
                } else {
                    "A promise kept"
                },
                g.path_story(true),
                Companions,
                None,
            );
        }
        if let Some(first) = g.first_companion
            && !g.group.contains(&first)
        {
            return (
                "Someone’s missing",
                "Bring your first companion out of reserve for Lantern Wood.",
                Crew,
                None,
            );
        }
        return (
            "Lantern Wood   /   Floor 1",
            "The last lantern is the third fight on floor 1 of Lantern Wood. Clear it with your first companion.",
            Tower,
            None,
        );
    }
    if !g.people[&Person::Nella].met {
        return tip(Moment::FindNella, Companions);
    }
    if !g.people[&Person::Venn].met {
        return tip(Moment::FindVenn, Companions);
    }
    if !g.people.values().any(|r| r.joined) {
        return tip(Moment::Recruit, Companions);
    }
    if g.sela_due {
        return (
            "An empty workbench",
            "Venn hears three taps in Lantern Wood. Win the first fight, then come home to lead the tinker to her new house.",
            Tower,
            None,
        );
    }
    if g.built(Project::Stall) && !g.people[&Person::Sela].met {
        return tip(Moment::FindSela, Chart);
    }
    if g.proof_of_path && !g.built(Project::Stall) {
        let (title, detail, panel) = stall_step(s);
        return (title, detail, panel, None);
    }
    if !g.built(Project::Glassworks) {
        let cost = &c.rules.costs[&Project::Glassworks].cost;
        if g.afford(cost) {
            return tip(Moment::FundedWheel, Projects);
        }
        let short = |item: &str| cost.get(item).is_some_and(|&price| g.amount(item) < price);
        if short("brass") {
            return if short("wax") {
                (
                    "Brass and wax",
                    "Win at the moss gate in Lantern Wood. Bring home brass and wax for the glassworks.",
                    Tower,
                    None,
                )
            } else {
                (
                    "Brass for the glassworks",
                    "Win at the moss gate in Lantern Wood. Bring the brass home to finish the glassworks.",
                    Tower,
                    None,
                )
            };
        }
        return tip(Moment::NeedWax, Tower);
    }
    if !g.has("sun_seen") {
        return if g.has("read_dial") {
            tip(Moment::ReturnDial, Tower)
        } else {
            tip(Moment::FirstDial, Tower)
        };
    }
    if !g.has("sluice") {
        if g.receipts
            .iter()
            .any(|r| r.route == Route::Arcade && r.reason == Reason::Defeat)
        {
            if !g.refined && !g.captures.is_empty() {
                return tip(Moment::FitLivingLight, Case);
            }
            if !g.built(Project::Stall) {
                let (title, detail, panel) = stall_step(s);
                return (
                    title,
                    detail,
                    if panel == Plots { Projects } else { panel },
                    None,
                );
            }
            if !g.people[&Person::Sela].joined {
                return tip(Moment::FindSela, Chart);
            }
            return tip(Moment::DressForFlood, Craft);
        }
        return tip(Moment::UnderRoof, Tower);
    }
    if !g.has("school_bell") {
        return tip(Moment::SchoolOpens, Tower);
    }
    if !g.built(Project::Bedroom) && s.display_site(Project::Bedroom) {
        return tip(Moment::SpareRoom, Projects);
    }
    if g.children.is_empty() {
        return tip(Moment::LifeTogether, Companions);
    }
    tip(Moment::WindowCloses, Classes)
}
/// Show the traveller who is waiting for the player, even if they met both
/// before choosing a party. Both the city menu and the guide use this portrait.
pub(super) fn next_face(g: &Game) -> &'static str {
    if let Some(p) = g.other_traveller().filter(|p| !g.joined(*p)) {
        avatar(p)
    } else if g.people[&Person::Nella].met {
        "venn"
    } else {
        "nella"
    }
}
pub(super) fn guidance(u: &mut Pad, s: &Play) {
    let sign = crate::presentation::land::SIGN;
    if s.game.here() == s.data.home()
        && (s.walker.eye - sign).with_y(0.).length() < 4.25
        && (s.walker.orient() * Vec3::NEG_Z)
            .dot((sign + Vec3::Y * 1.6 - s.walker.eye).normalize_or_zero())
            > 0.48
    {
        u.grad(rect(342., 381., 340., 43.), [alpha(NIGHT, 211); 4], 7.);
        u.text(
            512.,
            402.,
            318.,
            "Lantern Stair    ·    Left to Lantern Wood",
            BODY,
            19.,
            WHITE,
            MID,
        );
    }
    if !s.walker.path.is_empty() {
        for (i, pt) in u.trail.iter().enumerate() {
            if !u.viewport.shrink(15.).contains(*pt) || pt.y > 474. {
                continue;
            }
            let v = 0.5 + 0.5 * (s.real_time * 6. - i as f32 * 0.65).sin();
            u.dot(pt.x, pt.y, 5. + v * 4., alpha(GOLD, 41));
            u.gem(pt.x, pt.y, 2.6 + v * 1.6, alpha(GOLD, 226));
            u.gem(pt.x, pt.y, 1.4, WHITE);
        }
        return;
    }
    if !s.game.built(Project::Home) {
        return;
    }
    // A distant invitation occupies one point in the scene. The door of
    // the house serves as Nella's anchor until you actually go inside.
    let mut boxes = Vec::<egui::Rect>::new();
    for person in [Person::Nella, Person::Venn, Person::Sela, Person::Kiva] {
        if s.inside() && person != Person::Nella {
            continue;
        }
        let Some(pt) = u.anchors.get(&Some(person)).copied() else {
            continue;
        };
        let Some(origin) = s.actor_at(person) else {
            continue;
        };
        let rel = &s.game.people[&person];
        let inside = person == Person::Nella && !s.inside();
        let feet = if inside {
            crate::presentation::land::HOUSE + Vec3::new(0., 0., 1.99)
        } else {
            origin
        };
        let distance = (s.walker.eye - feet).with_y(0.).length();
        let near = distance <= 3.9;
        if distance > 18. || (!near && rel.joined) {
            continue;
        }
        let midpoint = pt.y - 19. - 1.5 * (s.real_time * 2.9).sin();
        let width = if near {
            if inside { 142. } else { 120. }
        } else {
            33.
        };
        let mut r = rect(pt.x - width * 0.5, midpoint - 16., width, 32.);
        let safe = rect(u.left() - 15., 128., u.right_edge() - u.left() + 30., 256.);
        if pt.y < 71. || pt.y > 405. {
            continue;
        }
        if r.top() < safe.top() {
            r = r.translate(egui::vec2(0., safe.top() - r.top()));
        }
        if boxes.iter().any(|b| b.intersects(r)) {
            r = r.translate(egui::vec2(
                0.,
                if r.top() < safe.top() + 41. {
                    40.
                } else {
                    -40.
                },
            ));
        }
        let minimap = rect(u.right_edge() - 130., 14., 143., 154.);
        if !safe.contains_rect(r) || r.intersects(minimap) || boxes.iter().any(|b| b.intersects(r))
        {
            continue;
        }
        boxes.push(r);
        let over = u.hit(r, "", Action::Approach(person));
        let tone = if over || rel.met { MINT } else { GOLD };
        let symbol = if !rel.met
            || (!s.game.needs_to_listen(person) && s.game.can_recruit(&s.data, person).is_ok())
        {
            "!"
        } else {
            "?"
        };
        let y = r.center().y;
        if near {
            u.grad(r, [alpha(NIGHT, if over { 246 } else { 218 }); 4], 7.);
            u.pin(Some(egui::pos2(r.left() + 19., y)));
            if rel.joined {
                u.mark("helm", r.left() + 18., y, 17., tone);
            } else {
                u.text(r.left() + 18., y, 16., symbol, HEAVY, 19., tone, MID);
            }
            let who = if inside {
                "Nella · Inside"
            } else {
                s.data.name(person)
            };
            u.text(r.left() + 35., y, width - 44., who, BODY, 18., WHITE, LEFT);
        } else {
            let at = r.center();
            u.pin(Some(at));
            if over {
                u.edge(r, alpha(tone, 182), 1.3);
            }
        }
        if near {
            u.gem(pt.x, r.bottom() + 2.8, 3., tone);
        }
    }
}
fn next_action(s: &Play) -> (String, Action) {
    let g = &s.game;
    let nearby = s
        .nearby()
        .unwrap_or_else(|| ("See the next street".into(), Go(Chart)));
    // A visit from the grass uses the same catalogue as walking into a
    // portal. The first house still has its own foundation ceremony.
    if s.at_pond() {
        let i = plots::index(s.walker.eye);
        if g.sela_due
            && plots::project(i) == Project::Stall
            && matches!(nearby.1, Action::OpenAt(Craft, _))
        {
            return ("Find Sela in Lantern Wood".into(), Go(Tower));
        }
        if i != plots::CENTER
            && matches!(nearby.1, Go(ConfirmBuild(_)) | Action::OpenAt(Plots, _))
            && let Some(row) = s.sites().iter().position(|&b| b == plots::project(i))
        {
            return ("See building plans".into(), Action::OpenAt(Projects, row));
        }
        if nearby.1 == Go(Board) {
            // An arrival outranks the stall in the Ward caption. Keep a
            // nearby door, person or pond ahead of this default action.
            if i == plots::CENTER && suggestion(s).2 == Family {
                return ("Open the family book".into(), Go(Family));
            }
            if g.sela_due {
                return ("Find Sela in Lantern Wood".into(), Go(Tower));
            }
            if g.built(Project::Stall) && !g.people[&Person::Sela].met {
                return (
                    "Visit Sela on East Street".into(),
                    Action::WalkExit("street".into()),
                );
            }
            if g.proof_of_path && !g.built(Project::Stall) {
                return match suggestion(s).2 {
                    Pond => (
                        shore_return(g)
                            .map_or("Wish for brass", |(title, _)| title)
                            .into(),
                        Action::WalkPond,
                    ),
                    Plots => (
                        "Walk to Copper field".into(),
                        Action::WalkPlot(plots::lot_for(Project::Stall)),
                    ),
                    _ => ("Find goods in Lantern Wood".into(), Go(Tower)),
                };
            }
        }
    }
    nearby
}

// The cards walk to a traveller. Describe the next step without
// promising an invitation until the conversation can offer one.
fn ward_contact(s: &Play, p: Person) -> &'static str {
    let g = &s.game;
    let r = &g.people[&p];
    if r.joined {
        "Talk"
    } else if g.needs_to_listen(p) {
        "Listen"
    } else if r.trust < s.data.rules.threshold {
        "Build trust"
    } else if g.can_recruit(&s.data, p).is_ok() {
        if g.other_traveller() != Some(p) {
            "Can join"
        } else if p == Person::Nella {
            "Show flame"
        } else {
            "Show turn"
        }
    } else if r.talks > 0 && g.other_traveller() == Some(p) && !g.proof_of_path {
        if p == Person::Nella {
            "Find flame"
        } else {
            "Find turn"
        }
    } else {
        // A gift can earn enough trust before the first reply.
        "Talk"
    }
}

// Return the opacity of the announcement, so its type can be set over the
// moving payment seals without moving the sparks above the rest of the HUD.
pub fn field(u: &mut Pad, s: &Play) -> Option<f32> {
    let c = &s.data;
    let g = &s.game;
    let home = g.built(Project::Home);
    let ward = g.here() == c.home();
    let card = c.world.get(g.here()).unwrap();
    if !home && !g.has("first_light") {
        super::dawn::meadow(u, s);
        return None;
    }
    u.shade(0);
    let reveal =
        (home && ward && s.arrivals < 3.6).then(|| ((3.6 - s.arrivals) / 0.78).clamp(0., 1.));
    if let Some(f) = reveal {
        let t = s.arrivals * 0.69;
        for i in 0..28 {
            let angle = i as f32 * 2.4;
            let d = (t * 0.52 + i as f32 * 0.27).fract();
            let x = 406. + angle.cos() * (48. + d * 136.);
            let y = 337. - d * 204. + angle.sin() * 37.;
            u.gem(
                x,
                y,
                1. + (1. - d) * 2.2,
                alpha(GOLD, (f * 203. * (1. - d)) as u8),
            );
        }
    }
    let lot = plots::index(s.walker.eye);
    let local = home && ward && lot != plots::CENTER;
    let location = if local {
        plots::LOTS[lot].name
    } else if !home {
        "The meadow"
    } else if s.inside() {
        "By the fire"
    } else {
        &card.name
    };
    u.text(u.left(), 51., 345., location, TITLE, 33., WHITE, LEFT);
    if home {
        super::district::minimap(u, s);
        if let Some((b, due)) = g.construction {
            u.label(
                u.left(),
                82.,
                360.,
                &format!(
                    "{}   /   {}",
                    c.rules.costs[&b].title,
                    count(due.saturating_sub(g.time) as u32)
                ),
                GOLD,
            );
        }
    }
    let street = |key| {
        let beat = &c.story[&key];
        (beat.tag.as_str(), beat.title.as_str(), beat.text.as_str())
    };
    let (tag, title, body) = if !home {
        if g.has("first_light") {
            street(Moment::Foundation)
        } else {
            street(Moment::Reflection)
        }
    } else if local {
        super::district::caption(s, lot)
    } else if g.rescue_due {
        street(Moment::Travelers)
    } else if ward {
        let (title, detail, _) = suggestion(s);
        ("Lantern Ward", title, detail)
    } else if card.address.x() == 128 && card.address.z() == 127 {
        if g.sela_due {
            (
                "East street",
                "Three taps in the rain",
                "The stall is dry, but nobody is here. Follow the hammer taps to Lantern Wood. One win will bring Sela home.",
            )
        } else if g.built(Project::Stall) {
            street(Moment::DryCounter)
        } else {
            let (tag, title, intro) = street(Moment::StreetRain);
            let detail = if s.display_site(Project::Stall) {
                stall_step(s).1
            } else {
                intro
            };
            (tag, title, detail)
        }
    } else if card.address.x() == 128 {
        street(Moment::Tea)
    } else {
        street(Moment::Garden)
    };
    let x = u.left();
    let right = u.right_edge();
    let start = right - 337.;
    u.icon("cog", x + 10., 452., 16.);
    u.label(x + 29., 452., 484., tag, GOLD);
    u.title(x, 489., 539., title, 39.);
    u.rule(x, 518., 486.);
    u.prose(
        rect(x, 531., (start - x - 58.).min(593.), 84.),
        body,
        19.,
        WHITE,
    );
    guidance(u, s);
    let free = s.walker.path.is_empty();
    if free {
        let (label, action) = next_action(s);
        if action == Action::WalkSite {
            if let Some(at) = u.waylight.filter(|v| u.viewport.shrink(12.).contains(*v)) {
                let cx = at.x.clamp(x + 110., right - 110.);
                let top = (at.y - 41.).clamp(152., 365.);
                u.line(cx, top + 36., at.x, at.y + 26., GOLD, 1.);
                u.gem(at.x, at.y + 26., 4., GOLD);
                u.grad(
                    rect(cx - 110., top - 4., 220., 40.),
                    [alpha(NIGHT, 224); 4],
                    8.,
                );
                u.link(cx - 101., top + 16., 202., "E", &label, action);
            } else {
                u.link(start, 566., 262., "E", "Find the light by the pond", action);
            }
        } else {
            u.cmd(start, 552., 329., "E", &label, true, action);
        }
    } else {
        let destination = if let Some(p) = s.walker.target {
            format!("Walking to {}", c.name(p))
        } else if let Some(i) = s.walker.plot {
            format!("Walking to {}", plots::LOTS[i].name)
        } else if s.walker.site {
            "Walking to the light".into()
        } else if s.walker.shore {
            "Walking to the pond".into()
        } else if s.walker.stair {
            "Following the lanterns".into()
        } else {
            "Following the street".into()
        };
        u.icon("feather", start + 10., 571., 21.);
        u.label(start + 37., 572., 270., &destination, GOLD);
    }
    if home {
        u.link(start, 514., 159., "Tab", "Menu", Go(Board));
        if ward {
            u.link(start + 173., 514., 163., "T", "Expedition", Go(Tower));
        } else {
            u.link(start + 173., 514., 163., "T", "Streets", Go(Chart));
        }
        // Preserve direct keyboard access without painting a second strip.
        // Each destination and its key has a visible home on the city menu.
        if u.next.is_none() {
            u.next = if u.down("M") {
                Some(Go(Chart))
            } else if u.down("J") {
                Some(Go(Journal))
            } else if u.down("H") {
                g.receipts.front().map(|r| Go(Trace(r.id, false)))
            } else if u.down("L") && ward {
                Some(super::district::survey(s))
            } else if u.down("P") && g.auto_talk {
                Some(Do(Cmd::AutoTalk(false)))
            } else if u.down("P") && ward {
                Some(Action::WalkPond)
            } else {
                None
            };
        }
        if g.auto_talk
            && let Some(p) = g.focus
        {
            u.link(
                u.left(),
                114.,
                251.,
                "P",
                &format!("Stop Auto  /  {}", c.name(p)),
                Do(Cmd::AutoTalk(false)),
            );
        }
        if ward
            && free
            && !local
            && !g.rescue_due
            && (!g.joined(Person::Nella) || !g.joined(Person::Venn))
        {
            let people = [
                (Person::Nella, "N", "Nella   /   Inside"),
                (Person::Venn, "V", "Venn   /   Outside"),
            ];
            u.grad(
                rect(start - 10., 401., 350., 94.),
                [
                    alpha(NIGHT, 168),
                    alpha(NIGHT, 151),
                    alpha(NIGHT, 177),
                    alpha(NIGHT, 178),
                ],
                9.,
            );
            u.label(
                start + 4.,
                419.,
                317.,
                if g.first_companion.is_none() {
                    "Choose who to meet   /   Auto-walk"
                } else {
                    "Walk to a traveller"
                },
                GOLD,
            );
            for (i, (p, k, label)) in people.into_iter().enumerate() {
                let px = start + i as f32 * 170.;
                let focus = g.proof_of_path && g.other_traveller() == Some(p) && !g.joined(p);
                let r = rect(px, 436., 164., 51.);
                let over = u.hit(r, k, Action::Approach(p));
                // The long location has a full line. The shorter verb and
                // its confirmation share the second one, clear of the face.
                let action = ward_contact(s, p);
                if u.controller && !u.roam {
                    u.pin(Some(egui::pos2(r.right() - system::INSET, 472.)));
                    u.prompt(system::Prompt::Contact {
                        portrait: avatar(p),
                        name: label,
                        verb: action,
                        ready: focus,
                    });
                    continue;
                }
                u.flat(
                    r,
                    if over {
                        alpha(GOLD, 48)
                    } else {
                        alpha(NAVY, 170)
                    },
                );
                u.portrait(avatar(p), px + 22., 461., 35.);
                u.text(
                    px + 45.,
                    452.,
                    114.,
                    label,
                    BODY,
                    16.,
                    if over { GOLD } else { WHITE },
                    LEFT,
                );
                let prompt = if u.controller {
                    action.into()
                } else {
                    format!("{k}    {action}")
                };
                u.text(
                    px + 45.,
                    472.,
                    112.,
                    &prompt,
                    LABEL,
                    14.,
                    if focus || over { MINT } else { GOLD },
                    LEFT,
                );
            }
        }
    } else {
        if g.has("first_light") {
            let good = g.foundation_ready(c);
            u.icon("gate", start + 10., 500., 22.);
            u.body(
                start + 35.,
                500.,
                290.,
                &format!(
                    "{} wood     /     {} stone",
                    g.amount("wood"),
                    g.amount("rock")
                ),
                21.,
                if good { MINT } else { GOLD },
            );
        }
        u.link(
            start,
            453.,
            309.,
            "T",
            "Walk to Lantern Wood again",
            Action::WalkStair,
        );
        u.link(right - 134., 47., 134., "F1", "Controls", Go(Help));
    }
    reveal
}

pub(super) fn home_banner(u: &Pad, f: f32) {
    // The window in the roof is almost the same gold as the lettering.
    // Hold the backing below the receipt even after the payment clears.
    let a = (f * 255.) as u8;
    u.grad(
        rect(310., 132., 404., 34.),
        [alpha(NIGHT, (f * 227.) as u8); 4],
        6.,
    );
    u.line(367., 165., 657., 165., alpha(GOLD, a / 2), 0.9);
    u.text(
        512.,
        148.,
        479.,
        "The reflection has found its home",
        HEAVY,
        17.7,
        alpha(GOLD, a),
        MID,
    );
}

pub fn board(u: &mut Pad, s: &Play) {
    u.cover();
    let g = &s.game;
    let (title, detail, focus, review) = next_step(s);
    let x = u.left();
    let end = u.right_edge();
    let side = 344. + u.extra() * 0.72;
    let card_x = end - side;
    let shelf = card_x - 35. - x;
    u.heading("gate", "Lantern Ward    /    City menu", "Between visits");
    u.close();
    u.supplies(g, end - 340., 46.);
    let in_ward = s.at_pond();
    let log = g.receipts.front().map(|r| Go(Trace(r.id, false)));
    let utilities = [
        (
            "P",
            "drop",
            "Wishing pond",
            if in_ward {
                shore_return(g).map_or("Junk for brass", |(title, _)| title)
            } else {
                "In Lantern Ward"
            },
            in_ward.then_some(Action::WalkPond),
        ),
        (
            "J",
            "book",
            "Field guide",
            "History & finds",
            Some(Go(Journal)),
        ),
        ("M", "map", "City map", "Streets & tower", Some(Go(Chart))),
        (
            "H",
            "sword",
            "Last battle log",
            if log.is_some() {
                "Review the fight"
            } else {
                "No battles yet"
            },
            log,
        ),
        (
            "L",
            "gate",
            "City plots",
            if in_ward {
                "Walk to a site"
            } else {
                "In Lantern Ward"
            },
            in_ward.then(|| super::district::survey(s)),
        ),
        ("F1", "cog", "Controls", "How to play", Some(Go(Help))),
    ];
    let bar = rect(x, 107., end - x, 48.);
    for (idx, (key, icon, label, description, action)) in utilities.into_iter().enumerate() {
        let r = system::cell(bar, 6, idx);
        let enabled = action.is_some();
        let hot = action.is_some_and(|a| u.hit(r, key, a));
        let ax = r.left();
        u.across(
            r,
            alpha(if hot { GOLD } else { NAVY }, if hot { 76 } else { 226 }),
            alpha(NAVY, 151),
        );
        u.mark(
            icon,
            ax + 16.,
            121.,
            17.,
            if hot {
                MINT
            } else if enabled {
                GOLD
            } else {
                PALE
            },
        );
        u.body(
            ax + 30.,
            121.,
            r.width() - 67.,
            label,
            18.5,
            if enabled { WHITE } else { PALE },
        );
        u.text(
            ax + 9.,
            141.,
            r.width() - 48.,
            description,
            SANS,
            12.5,
            if enabled { GOLD } else { PALE },
            LEFT,
        );
        if enabled {
            u.keycap(key, r.right() - 34., 131., hot);
        }
        if hot {
            u.flat(rect(ax, 153., r.width(), 2.), MINT);
        }
    }
    let options = [
        ("gate", "Expeditions", "Choose where to climb", Tower),
        ("helm", "Party", "Formation & equipment", Crew),
        ("heart", "People", "Talk, visit or recruit", Companions),
        ("cog", "Build", "Streets & workshops", Projects),
        ("sword", "Workbench", "Recipes & requirements", Craft),
        if !s.field_case_open() {
            ("locked", "???", "Undiscovered", Case)
        } else if !g.refined {
            ("net", "Catches", "Inspect   /   ???", Case)
        } else {
            ("net", "Creatures", "Captures & sockets", Case)
        },
        ("bell", "Classes", "Study & switch", Classes),
        ("book", "Family", "Arrivals & growth", Family),
        ("moth", "Keeper", "Pair creatures", Keeper),
    ];
    let joined = g.people.values().any(|v| v.joined);
    let available = |panel: &Panel| match panel {
        Tower => g.here() == s.data.home(),
        Companions => !g.rescue_due,
        Crew => joined || g.built(Project::Glassworks),
        Projects => g.built(Project::Home),
        Craft => {
            g.proof_of_path
                || g.built(Project::Glassworks)
                || s.work_recipes().iter().any(|k| s.ready(k))
        }
        Classes => s.can_study(),
        Family => s.family_open(),
        Case => g.built(Project::Home),
        Keeper => g.built(Project::Keeper),
        _ => true,
    };
    let visible = options
        .into_iter()
        .enumerate()
        .filter(|(_, v)| available(&v.3))
        .collect::<Vec<_>>();
    let early = visible.len() <= 6 && !g.built(Project::Glassworks) && g.here() == s.data.home();
    let col = (shelf + 12.) * 0.5;
    for (i, (k, (icon, name, desc, p))) in visible.into_iter().enumerate() {
        let r = rect(
            x + (i % 2) as f32 * col,
            166. + (i / 2) as f32 * 64.,
            col - 12.,
            57.,
        );
        let hidden = p == Case && !s.field_case_open();
        let hot = !hidden && u.hit(r, digit(k), Go(p.clone()));
        u.entry(
            r,
            icon,
            name,
            desc,
            if u.controller || hidden { "" } else { digit(k) },
            p == focus,
            hot,
        );
    }
    if early && !g.rescue_due {
        u.rule(x, 358., shelf);
        u.label(x, 374., shelf, "At the house    /    Walk to someone", GOLD);
        for (i, p) in [Person::Nella, Person::Venn].into_iter().enumerate() {
            let px = x + i as f32 * col;
            let r = rect(px, 390., col - 12., 95.);
            let v = &g.people[&p];
            let key = if i == 0 { "N" } else { "V" };
            let hot = u.hit(r, key, Action::Approach(p));
            u.across(
                r,
                alpha(NAVY, 191),
                alpha(if hot { GOLD } else { NAVY }, 94),
            );
            u.portrait(avatar(p), px + 41., 437., 70.);
            if u.controller {
                u.pin(Some(egui::pos2(r.right() - 23., 409.)));
            }
            let text = px + 88.;
            let w = col - 112.;
            u.body(text, 409., w - 27., s.data.name(p), 22., WHITE);
            u.keycap(key, r.right() - 36., 409., hot);
            let place = if i == 0 { "Inside" } else { "Outside" };
            u.small(
                text,
                432.,
                w,
                &format!("{}   /   {place}", s.data.role_name(g.role(&s.data, p))),
                PALE,
            );
            let state = people::status(s, p);
            u.label(
                text,
                454.,
                w,
                state,
                if v.joined || hot { MINT } else { GOLD },
            );
            if v.met && !v.joined {
                u.bar(
                    rect(text, 471., w, 3.),
                    ratio(v.trust, s.data.rules.threshold),
                    MINT,
                );
            }
        }
    }
    let r = rect(card_x, 166., side, 301.);
    let art = match focus {
        Projects | Plots => "home",
        Chart if g.built(Project::Stall) && !g.people[&Person::Sela].met => "sela",
        Tower if g.sela_due => "ward",
        Case => "louse",
        Crew => "hero",
        Tower if g.has("sluice") => "school",
        Companions => next_face(g),
        Classes => "bell",
        Family => "family",
        _ => "ward",
    };
    u.frame(art, r);
    u.vertical(
        rect(card_x + 1., 315., side - 2., 151.),
        CLEAR,
        alpha(NIGHT, 250),
    );
    u.label(card_x + 21., 410., side - 42., "Next step", GOLD);
    u.title(card_x + 20., 439., side - 40., title, 25.);
    u.rule(x, 494., shelf);
    u.icon("feather", x + 9., 518., 17.);
    u.label(
        x + 27.,
        518.,
        shelf - 29.,
        &format!(
            "{}    /    {} expeditions    /    {} in party",
            s.data.role_name(g.hero),
            g.trips,
            g.group.len()
        ),
        GOLD,
    );
    u.prose(rect(x, 539., shelf - 15., 76.), detail, 19., WHITE);
    let open = if let Some(ref target) = review {
        Action::OpenAt(focus, target.row)
    } else if focus == Pond {
        Action::WalkPond
    } else if focus == Plots {
        Action::WalkPlot(plots::lot_for(Project::Stall))
    } else if focus == Chart
        && s.at_pond()
        && g.built(Project::Stall)
        && !g.people[&Person::Sela].met
    {
        Action::WalkExit("street".into())
    } else if focus == Companions
        && let Some(p) = g.other_traveller().filter(|p| !g.joined(*p))
    {
        Action::Approach(p)
    } else if focus == Companions && !g.people[&Person::Venn].met && g.people[&Person::Nella].met {
        Action::OpenAt(Companions, 1)
    } else {
        Go(focus)
    };
    let label = match &open {
        Action::WalkPond => {
            let price = &s.data.rules.costs[&Project::Stall].cost;
            let gap = price
                .get("brass")
                .copied()
                .unwrap_or(0)
                .saturating_sub(g.amount("brass"));
            let note = if g.pond.shore.as_ref().is_some_and(ShoreCast::accepted)
                && let Some(receipt) = &g.pond.last
            {
                format!("{} brass on shore  ·  {gap} needed", receipt.brass)
            } else {
                format!("{gap} more brass for the house")
            };
            u.label(card_x + 13., 483., side - 26., &note, GOLD);
            shore_return(g).map_or("Trade junk at the pond", |(title, _)| title)
        }
        Action::WalkPlot(_) => "Walk to Copper field",
        Action::WalkExit(_) => "Visit Sela on East Street",
        Go(Tower) if g.sela_due => "Find Sela in Lantern Wood",
        _ => review.map_or(title, |target| target.label),
    };
    u.cmd(card_x + 10., 501., side - 20., "E", label, true, open);
    u.cmd(
        card_x + 10.,
        553.,
        side - 20.,
        "Q",
        "Walk in the city",
        false,
        Go(World),
    );
}
pub fn projects(u: &mut Pad, s: &Play) {
    plans::show(u, s);
}
pub fn build(u: &mut Pad, s: &Play, p: Project) {
    let (g, c) = (&s.game, &s.data);
    let plan = &c.rules.costs[&p];
    let allowed = !g.built(p) && plan.requires.iter().all(|&b| g.built(b));
    let ready = plans::ready(s, p);
    // A completion panel keeps the scene and the place of work in view.
    // No key, entry frame, hover, or hit region on the material rows.
    let x = u.right_edge() - 450.;
    let w = 412.;
    let outer = rect(x - 21., 20., w + 42., 594.);
    u.shade(58);
    u.grad(
        outer,
        [alpha(NIGHT, 236), NIGHT, NAVY, alpha(NIGHT, 241)],
        13.,
    );
    u.edge(outer.shrink(4.), alpha(GOLD, 124), 1.);
    u.mark(&plan.icon, x + 11., 51., 21., GOLD);
    u.label(
        x + 32.,
        51.,
        235.,
        if ready {
            "Ready to build"
        } else {
            "Building plans"
        },
        GOLD,
    );
    u.link(x + w - 109., 51., 109., "Esc", "Back", Action::Back);
    plans::banner(u, rect(x, 78., w, 145.), p);
    u.title(x + 15., 194., w - 30., &plan.title, 32.);
    u.prose(rect(x, 239., w, 66.), &plan.detail, 19., WHITE);
    u.rule(x, 311., w);
    u.label(x, 338., 128., "Materials", GOLD);
    for (j, key) in ["In bag", "Spend", "Left"].into_iter().enumerate() {
        u.right(x + 244. + j as f32 * 79., 338., 72., key, GOLD);
    }
    for (i, (key, qty)) in plan.cost.iter().enumerate() {
        let item = &c.rules.items[key];
        let y = 376. + i as f32 * 36.;
        let have = g.amount(key);
        let enough = have >= *qty;
        u.item_mark(key, &item.icon, x + 12., y, 22.);
        u.body(x + 34., y, 130., &item.name, 20., WHITE);
        u.right(
            x + 244.,
            y,
            68.,
            &have.to_string(),
            if enough { WHITE } else { ROSE },
        );
        u.right(x + 323., y, 67., &format!("−{qty}"), GOLD);
        u.right(
            x + 402.,
            y,
            67.,
            &have
                .checked_sub(*qty)
                .map_or(String::from("Short"), |n| n.to_string()),
            if enough { MINT } else { ROSE },
        );
    }
    u.rule(x, 442., w);
    let duration = plans::duration(p);
    let note = if !allowed {
        "Finish the earlier building first."
    } else if !plans::onsite(s, p) {
        "Approach this plot’s ring to build."
    } else if g.construction.is_some() && p.build_seconds() > 0 {
        "The crew is already at work."
    } else if !ready {
        "Bring back more materials from a climb."
    } else if p.build_seconds() > 0 {
        duration.as_str()
    } else {
        "Only building spends these materials."
    };
    u.text(
        x + w * 0.5,
        469.,
        w,
        note,
        SANS,
        17.,
        if ready { PALE } else { ROSE },
        MID,
    );
    if ready {
        u.cmd(
            x,
            502.,
            w,
            "E",
            if p == Project::Home {
                "Build the house"
            } else {
                "Build here"
            },
            true,
            Do(Cmd::Build(p)),
        );
    }
    u.cmd(
        x,
        552.,
        w,
        "Q",
        if p == Project::Home && s.back_to_shore() {
            "Back to pond   /   Keep materials"
        } else {
            "Back   /   Keep materials"
        },
        false,
        Action::Back,
    );
}

// Direct a shortage to a useful next step, even when a more exotic
// ingredient on the same plan is already in the bag.
fn material_source(s: &Play, goods: &Stacks) -> (String, Action) {
    let (g, c) = (&s.game, &s.data);
    if g.here() != c.home() {
        return ("Find the way home".into(), Go(Chart));
    }
    let short = |k: &str| goods.get(k).is_some_and(|&n| g.amount(k) < n);
    let route = |r: Route| Action::OpenAt(Tower, Route::ALL.iter().position(|&v| v == r).unwrap());
    for (k, name) in [
        ("brass", "brass"),
        ("ore", "iron ore"),
        ("wax", "wax"),
        ("herb", "lantern mint"),
    ] {
        if short(k) {
            return (format!("Lantern Wood for {name}"), route(Route::FirstLight));
        }
    }
    if short("glass") && g.route_open(c, Route::Arcade).is_ok() {
        return ("Rain Arcade for green glass".into(), route(Route::Arcade));
    }
    if short("polish") || short("glass") {
        if !g.built(Project::Glassworks) {
            let row = s
                .sites()
                .iter()
                .position(|&p| p == Project::Glassworks)
                .unwrap();
            return (
                "Review the glassworks first".into(),
                Action::OpenAt(Projects, row),
            );
        }
        if short("polish")
            && s.ready("polish")
            && let Some(row) = s.work_recipes().iter().position(|&k| k == "polish")
        {
            return ("View Fern polish recipe".into(), Action::OpenAt(Craft, row));
        }
        if g.route_open(c, Route::Orrery).is_ok() {
            let lead = if short("glass") {
                "Read the sun in the Orrery first"
            } else {
                "Orrery for Fern polish"
            };
            return (lead.into(), route(Route::Orrery));
        }
    }
    ("Review expeditions".into(), Go(Tower))
}

pub fn craft(u: &mut Pad, s: &Play) {
    let (g, c) = (&s.game, &s.data);
    u.cover();
    let (left, end) = (u.left(), u.right_edge());
    let span = end - left;
    let w = span * 0.48;
    let x = left + w + 38.;
    let width = end - x;
    u.heading("sword", "City   /   Workshops", "At the workbench");
    u.close();
    u.supplies(g, end - 322., 49.);
    let all = s.work_recipes();
    let page = s.page.min((all.len().saturating_sub(1)) / 6);
    let Some(items) = all.chunks(6).nth(page) else {
        u.hint(
            210.,
            "cog",
            "No recipes yet",
            "Finish a workshop to discover its first design.",
        );
        return;
    };
    let chosen = s.selected.min(items.len() - 1);
    let n = all.iter().filter(|&&v| s.ready(v)).count();
    let several = all.iter().filter(|k| s.introduced(k)).count() > 1;
    u.preview_heading(
        left,
        118.,
        w,
        &format!("recipes   /   {n} ready"),
        several.then_some("Recipe"),
    );
    for (i, &key) in items.iter().enumerate() {
        let (station, goods) = s.bench(key);
        let plan = &c.rules.costs[&station];
        let r = rect(left, 140. + i as f32 * 66., w, 61.);
        if !s.introduced(key) {
            u.flat(r, alpha(NIGHT, 178));
            u.icon("locked", left + 28., r.center().y, 19.);
            u.label(left + 62., r.center().y, w - 203., "???", PALE);
            u.right(r.right() - 18., r.center().y, 143., "Undiscovered", PALE);
            continue;
        }
        let state = if station == Project::Stall && g.sela_due {
            "EMPTY"
        } else if s.ready(key) {
            "READY"
        } else if key == "rim" && g.refined {
            "DONE"
        } else if !g.built(station) {
            "BUILD"
        } else {
            "SHORT"
        };
        let (icon, name) = if key == "rim" {
            ("glass", "Cut a second rim")
        } else {
            let a = &c.rules.items[key];
            (a.icon.as_str(), a.name.as_str())
        };
        u.row(
            r,
            icon,
            name,
            &format!("{}   /   {}", plan.title, c.goods(goods)),
            state,
            i,
            i == chosen,
        );
        u.preview_cue(r);
    }
    u.body(
        left,
        556.,
        w,
        "Selecting a recipe spends nothing.",
        17.,
        PALE,
    );
    u.page_keys(page, all.len().div_ceil(6), left, 600.);
    let key = items[chosen];
    if !s.introduced(key) {
        u.title(x, 174., width, "Undiscovered", 30.);
        u.prose(
            rect(x, 213., width, 79.),
            "Buildings and exploration reveal new recipes. No materials spent.",
            19.,
            PALE,
        );
        if !u.controller {
            u.cmd(x + 9., 544., width - 20., "Q", "Back", false, Action::Back);
        }
        return;
    }
    let (place, goods) = s.bench(key);
    let (art, name, detail, act) = if key == "rim" {
        (
            "lens",
            "A second rim",
            "Give tools a socket for a captured creature. Changing tools returns it to storage.",
            Cmd::Refine,
        )
    } else {
        let a = &c.rules.items[key];
        (
            item_art(key),
            a.name.as_str(),
            a.use_text.as_str(),
            Cmd::Craft(key.into()),
        )
    };
    let shop = &c.rules.costs[&place].title;
    let r = rect(x, 115., width, 195.);
    u.frame(art, r);
    u.vertical(r, CLEAR, NIGHT);
    u.label(
        x + 14.,
        246.,
        width - 28.,
        &format!(
            "{}   /   {shop}",
            if place == Project::Stall && g.sela_due {
                "Waiting for Sela"
            } else if g.built(place) {
                "Workshop"
            } else {
                "Build first"
            }
        ),
        GOLD,
    );
    u.title(x + 13., 281., width - 27., name, 31.);
    u.prose(rect(x, 326., width, 54.), detail, 19., WHITE);
    u.rule(x, 383., width);
    u.label(x, 402., width, "In your bag   /   Required", GOLD);
    for (i, (id, n)) in goods.iter().enumerate() {
        let col = width / goods.len() as f32;
        let ax = x + col * i as f32;
        let item = &c.rules.items[id];
        let have = g.amount(id);
        u.icon(&item.icon, ax + 14., 444., 23.);
        u.text(
            ax + 34.,
            432.,
            col - 39.,
            &item.name,
            SANS,
            15.5,
            WHITE,
            LEFT,
        );
        u.label(
            ax + 34.,
            455.,
            col - 39.,
            &format!("{have} / {n}"),
            if have >= *n { MINT } else { ROSE },
        );
    }
    let (label, action) = if key == "rim" && g.refined {
        ("View your catches".into(), Go(Case))
    } else if !g.built(place) {
        let index = s.sites().iter().position(|&p| p == place).unwrap_or(0);
        (
            format!("View build   /   {shop}"),
            Action::OpenAt(Projects, index),
        )
    } else if place == Project::Stall && g.sela_due {
        if s.at_pond() {
            ("Find Sela in Lantern Wood".into(), Go(Tower))
        } else {
            ("Return to Lantern Ward".into(), Go(Chart))
        }
    } else if s.ready(key) {
        (
            if key == "rim" {
                "Refine all tools".into()
            } else {
                format!("Craft {name}   ×{}", c.rules.recipes[key].count)
            },
            Do(act),
        )
    } else {
        material_source(s, goods)
    };
    u.cmd(x + 9., 495., width - 21., "E", &label, true, action);
    if !u.controller {
        u.cmd(x + 9., 552., width - 21., "Q", "Back", false, Action::Back);
    }
}
