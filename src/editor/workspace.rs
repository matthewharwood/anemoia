//! Render the editor shell and dispatch UI gestures to Studio transactions.
use super::*;
use egui::{Align, Key, Painter, ScrollArea};

fn from_right<R>(ui: &mut Ui, f: impl FnOnce(&mut Ui) -> R) -> R {
    ui.with_layout(egui::Layout::right_to_left(Align::Center), f)
        .inner
}

fn header(ui: &mut Ui, ed: &mut Studio, game: &mut Game, area: Box2) {
    let p = ui.painter().clone();
    p.rect_filled(area, 0., Ink::from_rgb(17, 25, 36));
    p.line_segment(
        [area.left_bottom(), area.right_bottom()],
        Stroke::new(1., LINE),
    );
    map::emblem(&p, area.min + vec2(31., 31.), 13.);
    p.text(
        area.min + vec2(58., 30.),
        Align2::LEFT_CENTER,
        "Anemoia",
        FontId::proportional(23.),
        PAPER,
    );
    let wide = area.width() > 1210.;
    if wide {
        let at = area.min + vec2(166., 32.);
        map::small(&p, at, Align2::LEFT_CENTER, "STUDIO", MUTED);
    }
    let inset = vec2(if wide { 240. } else { 175. }, 15.);
    let titles = Box2::from_min_max(area.min + inset, area.max - vec2(15., 6.));
    region(ui, "titles", titles, |ui| {
        ui.horizontal(|ui| {
            for (tab, title) in [
                (Tab::Floor, "Floor"),
                (Tab::Stack, "3D stack"),
                (Tab::Layout, "Layout"),
                (Tab::Scene, "Scene"),
            ] {
                if button(ui, title, ed.tab == tab).clicked() {
                    ed.switch(tab);
                }
            }
            from_right(ui, |ui| {
                if button(ui, "Play    F5", true).clicked() {
                    ed.load(game, true);
                }
                if button(ui, if ed.dirty { "Save *" } else { "Save" }, false).clicked() {
                    ed.save().ok();
                }
                if button(ui, "Redo", false).clicked() {
                    ed.undo(true);
                }
                if button(ui, "Undo", false).clicked() {
                    ed.undo(false);
                }
            });
        });
    });
}

/// Everything inside the selected card.
fn hierarchy(ui: &mut Ui, ed: &mut Studio) {
    let c = ed.card().clone();
    if button(ui, "All cards", false).clicked() {
        ed.switch(Tab::Floor);
        ed.atlas.focus(c.address);
    }
    ui.add_space(6.);
    tag(ui, "CURRENT CARD");
    let mut row = |ui: &mut Ui, item: Item, size: f32| {
        let title = RichText::new(item.title(&c)).size(size);
        if ui.selectable_label(item == ed.item, title).clicked() {
            ed.item = item;
            ed.tool = None;
        }
    };
    let body = egui::TextStyle::Button.resolve(ui.style()).size;
    row(ui, Item::Card, 19.);
    row(ui, Item::Bounds, body);
    for (title, items, count) in [
        ("ENTRIES", Item::Entry as fn(usize) -> Item, c.entries.len()),
        ("PASSAGES", Item::Exit, c.exits.len()),
        ("HOTSPOTS", Item::Hotspot, c.hotspots.len()),
        ("PROPS AND LIGHTS", Item::Prop, c.props.len()),
        ("COLLISION", Item::Block, c.blockers.len()),
    ] {
        if count == 0 && title == "COLLISION" {
            break;
        }
        ui.add_space(7.);
        tag(ui, title);
        for i in 0..count {
            row(ui, items(i), body);
        }
    }
}

/// Floors, cards and routes across the whole world.
fn navigation(ui: &mut Ui, ed: &mut Studio) {
    tag(ui, "STACK");
    levels(ui, ed);
    ui.add_space(7.);
    ui.separator();
    ui.add_space(5.);
    tag(ui, "CARDS");
    let search = egui::TextEdit::singleline(&mut ed.filter)
        .hint_text("Find a card")
        .desired_width(f32::INFINITY);
    if ui.add(search).changed() {
        ed.filter_sites();
    }
    card_list(ui, ed);
    ui.add_space(7.);
    ui.horizontal_wrapped(|ui| {
        if button(ui, "+ New", false).clicked() {
            ed.create(false);
        }
        if button(ui, "Duplicate", false).clicked() {
            ed.create(true);
        }
    });
    if ed.ask_delete {
        ui.colored_label(PINK, "Remove this card and all incoming links?");
        ui.horizontal(|ui| {
            if button(ui, "Remove", false).clicked() {
                ed.ask_delete = false;
                match ed.history.delete(&mut ed.source, ed.selected) {
                    Ok(()) => {
                        ed.changed();
                        ed.status = "Removed. Use Undo to recover.".into();
                    }
                    Err(e) => ed.status = e,
                }
            }
            if button(ui, "Cancel", false).clicked() {
                ed.ask_delete = false;
            }
        });
    } else if ui.small_button("Delete selected card").clicked() {
        ed.ask_delete = true;
    }
    ui.add_space(9.);
    ui.separator();
    ui.add_space(6.);
    tag(ui, "ROUTE INSPECTION");
    route(ui, ed);
}
fn levels(ui: &mut Ui, ed: &mut Studio) {
    let level = ed.atlas.level;
    ui.horizontal(|ui| {
        if button(ui, "City", level == 0).clicked() {
            ed.change_level(0);
        }
        if button(ui, "Tower", level != 0).clicked() && level == 0 {
            ed.change_level(1);
        }
    });
    if level == 0 {
        return;
    }
    ui.add_space(5.);
    ui.horizontal(|ui| {
        // The tower has no floor zero. Step over it in either direction.
        let mut next = level;
        if button(ui, "−", false).clicked() {
            next = if level <= 1 { -1 } else { level - 1 };
        }
        ui.add(
            egui::DragValue::new(&mut next)
                .range(-1..=254)
                .prefix("Y   "),
        );
        if button(ui, "+", false).clicked() {
            next = (level + 1).clamp(1, 254);
        }
        if next == 0 {
            next = if level < 0 { 1 } else { -1 };
        }
        if next != level {
            ed.change_level(next);
        }
    });
    if ed.atlas.stacked {
        ui.checkbox(&mut ed.atlas.slice, "Cut above this floor");
    } else {
        ui.checkbox(&mut ed.atlas.ghost, "Adjacent floors");
    }
}
fn card_list(ui: &mut Ui, ed: &mut Studio) {
    let mut chosen = None;
    ScrollArea::vertical()
        .id_salt("list")
        .max_height(242.)
        .auto_shrink([false, true])
        .show_rows(ui, 25., ed.filtered.len(), |ui, range| {
            for &i in &ed.filtered[range] {
                let site = &ed.chart.sites[i];
                let level = match site.address.y() {
                    0 => "C".into(),
                    -1 => "B".into(),
                    y => format!("{y:02}"),
                };
                let selected = site.id == ed.selected;
                let color = if ed.chart.disconnected.contains(&site.id) {
                    PINK
                } else if selected {
                    SKY
                } else {
                    PAPER
                };
                let title = RichText::new(format!("{level}    {}", site.name))
                    .color(color)
                    .size(14.);
                if ui.selectable_label(selected, title).clicked() {
                    chosen = Some(site.id);
                }
            }
        });
    if let Some(id) = chosen {
        ed.select(id);
    }
}
fn route(ui: &mut Ui, ed: &mut Studio) {
    if let Some(id) = ed.route_from {
        if let Some(site) = ed.chart.get(id) {
            ui.label(format!("From {}", site.name));
        }
        let route = &ed.chart.route;
        if route.is_empty() {
            ui.colored_label(PINK, "No directed route");
        }
        for (i, id) in route.iter().take(18).enumerate() {
            if let Some(site) = ed.chart.get(*id) {
                ui.label(RichText::new(format!("{}    {}", i + 1, site.name)).color(GOLD));
            }
        }
        if route.len() > 18 {
            ui.label(format!("+ {} more", route.len() - 18));
        }
        if button(ui, "Clear route", false).clicked() {
            ed.route_from = None;
            ed.refresh();
        }
    } else if button(ui, "Start here", false).clicked() {
        ed.route_from = Some(ed.selected);
        ed.refresh();
    }
    ui.label(
        RichText::new("Select a destination to trace links. Includes gated paths.")
            .size(12.)
            .color(MUTED),
    );
    let unreachable = ed.chart.disconnected.len();
    if unreachable > 0 {
        ui.colored_label(PINK, format!("{unreachable} unreachable from start"));
    }
}

pub(super) fn stage(
    ui: &mut Ui,
    ed: &mut Studio,
    v: &mut View,
    current: Option<&Current>,
    screen: Box2,
    dt: f32,
) {
    match ed.tab {
        Tab::Stack | Tab::Floor => atlas(ui, ed),
        Tab::Layout => canvas::layout(ui, ed),
        Tab::Scene => {
            if let Some(current) = current {
                canvas::scene(ui, ed, v, current, screen, dt);
            }
        }
    }
}
fn atlas(ui: &mut Ui, ed: &mut Studio) {
    let hit = ed.atlas.canvas(ui, &ed.chart, Some(ed.selected), true);
    if let Some((id, address)) = hit.moved
        && let Some(card) = ed.find(id).cloned()
        && ed.put(Card { address, ..card })
    {
        if id != ed.selected {
            ed.select(id);
        }
        ed.item = Item::Card;
        ed.atlas.empty = None;
        ed.changed();
    }
    if let Some(a) = hit.click {
        if let Some(id) = ed.chart.at(a).map(|site| site.id) {
            ed.select(id);
            if hit.double {
                ed.switch(Tab::Layout);
            }
        } else if ed.picking.is_none() {
            ed.atlas.empty = Some(a);
            if hit.double {
                ed.create(false);
            }
        }
    }
    if let Some(a) = hit.hover {
        map::small(
            ui.painter(),
            ui.clip_rect().right_bottom() - vec2(18., 16.),
            Align2::RIGHT_CENTER,
            &format!("X {}  Y {}  Z {}", a.x(), a.y(), a.z()),
            GOLD,
        );
    }
}

fn tools(ui: &mut Ui, ed: &mut Studio) {
    ui.horizontal(|ui| match ed.tab {
        Tab::Stack | Tab::Floor => atlas_tools(ui, ed),
        Tab::Layout => {
            for (tool, title) in [
                (Item::Prop(0), "Prop"),
                (Item::Entry(0), "Entry"),
                (Item::Hotspot(0), "Hotspot"),
                (Item::Exit(0), "Exit"),
                (Item::Block(0), "Blocker"),
                (Item::Bounds, "Bounds"),
            ] {
                let active = ed.tool == Some(tool);
                if button(ui, title, active).clicked() {
                    ed.tool = (!active).then_some(tool);
                }
            }
            if ui.small_button("Fit").clicked() {
                ed.layout = default();
            }
        }
        Tab::Scene => {
            if button(ui, "Reset view", false).clicked() {
                let c = ed.card().clone();
                ed.cam.reset(&c.entries[ed.trial.arrival], &c.scene);
            }
            if button(ui, "Drop entry", false).clicked() {
                let mut c = ed.card().clone();
                let key = format!("camera-{}", &CardId::new_v4().to_string()[..6]);
                ed.item = Item::Entry(c.entries.len());
                c.entries.push(ed.cam.entry(key));
                ed.modify(c);
            }
            ui.checkbox(&mut ed.markers, "Handles");
            if button(ui, "Refresh", false).clicked() {
                ed.reload = Some(Instant::now());
            }
        }
    });
}
fn atlas_tools(ui: &mut Ui, ed: &mut Studio) {
    let selected = ed.card().address;
    let floor = Address::at(0, ed.atlas.level as i32, 0).unwrap();
    ui.label(RichText::new(floor.label()).color(PAPER).size(17.));
    if let Some(a) = ed.atlas.empty {
        tag(ui, &format!("  NEW AT  {} / {} / {}", a.x(), a.y(), a.z()));
    }
    if ed.picking.is_some() {
        ui.colored_label(GOLD, "Choose a destination");
        if button(ui, "Cancel", false).clicked() {
            ed.switch(Tab::Layout);
        }
    }
    from_right(ui, |ui| {
        if button(ui, "+", false).clicked() {
            ed.atlas.zoom = (ed.atlas.zoom * 1.2).min(226.);
        }
        if button(ui, "−", false).clicked() {
            ed.atlas.zoom = (ed.atlas.zoom / 1.2).max(1.);
        }
        if button(ui, "Fit", false).clicked() {
            ed.atlas.fit = true;
        }
        if button(ui, "Locate", false).clicked() {
            ed.atlas.focus(selected);
            ed.atlas.empty = None;
        }
    });
}

fn footer(p: &Painter, ed: &Studio, error: &str, area: Box2) {
    p.rect_filled(area, 0., Ink::from_rgb(11, 17, 27));
    p.line_segment([area.left_top(), area.right_top()], Stroke::new(1., LINE));
    let (state, ink) = match ed.diagnostics.len() {
        0 => (format!("{} CARDS   /   VALID", ed.source.cards.len()), SKY),
        errors => (format!("{errors} ERRORS"), PINK),
    };
    let left = area.left_center() + vec2(16., 0.);
    map::small(p, left, Align2::LEFT_CENTER, &state, ink);
    let hint = match ed.tab {
        Tab::Stack => "Drag to orbit    Shift + drag to pan",
        Tab::Floor => "Double click to create    Drag to move",
        Tab::Layout => "Right drag to pan    Shift to snap    Wheel to zoom",
        Tab::Scene => "Right drag to look    WASD to fly    Q / E down and up",
    };
    let right = area.right_center() - vec2(16., 0.);
    map::small(p, right, Align2::RIGHT_CENTER, hint, MUTED);
    let message = match ed.diagnostics.first() {
        _ if !error.is_empty() => error,
        Some(problem) => problem,
        None => &ed.status,
    };
    let status = Box2::from_min_max(area.min + vec2(185., 0.), area.max - vec2(398., 0.));
    p.with_clip_rect(status).text(
        status.left_center(),
        Align2::LEFT_CENTER,
        message,
        FontId::proportional(13.),
        PAPER,
    );
}

/// The only editor control during a playtest. Returns whether it was clicked.
fn playtest_banner(ctx: &egui::Context) -> bool {
    let layer = egui::LayerId::new(egui::Order::Foreground, "testing".into());
    let p = ctx.layer_painter(layer);
    let corner = ctx.content_rect().left_bottom() + vec2(16., -38.);
    let b = Box2::from_min_size(corner, vec2(202., 25.));
    p.rect_filled(b, 4., NIGHT);
    let text = "PLAYTEST   /   F5 TO RETURN";
    map::small(&p, b.center(), Align2::CENTER_CENTER, text, GOLD);
    let clicked = ctx.input(|i| {
        i.pointer
            .primary_clicked()
            .then(|| i.pointer.interact_pos())
    });
    clicked.flatten().is_some_and(|m| b.contains(m))
}
fn shortcuts(ctx: &egui::Context, ed: &mut Studio) {
    let pressed = |key| ctx.input(|i| i.key_pressed(key));
    let modifiers = ctx.input(|i| i.modifiers);
    if modifiers.command && pressed(Key::S) {
        ed.save().ok();
    }
    if ed.ask_close {
        return;
    }
    if modifiers.command && pressed(Key::Z) && !ctx.egui_wants_keyboard_input() {
        ed.undo(modifiers.shift);
    }
    if pressed(Key::Escape) {
        ed.tool = None;
        ed.picking = None;
        ed.draft = None;
        ed.ask_delete = false;
        ed.layout.drag = None;
    }
}

pub(super) fn draw(
    mut contexts: EguiContexts,
    mut studio: ResMut<Studio>,
    mut game: ResMut<Game>,
    keys: Res<ButtonInput<KeyCode>>,
    mut view: ResMut<View>,
    mut active: Option<ResMut<Current>>,
    time: Res<Time<Real>>,
) -> Result {
    let ctx = contexts.ctx_mut()?;
    let ed = &mut *studio;
    let toggle = keys.just_pressed(KeyCode::F5) && !ed.ask_close;
    if game.page != Page::Editor {
        if playtest_banner(ctx) || toggle {
            ed.load(&mut game, false);
        }
        return Ok(());
    }
    if toggle {
        ed.load(&mut game, true);
        return Ok(());
    }
    shortcuts(ctx, ed);
    map::root(ctx, "card-studio", |ui, screen| {
        let p = ui.painter().clone();
        let (min, max) = (screen.min, screen.max);
        let left = min.x + (screen.width() * 0.173).clamp(211., 260.);
        let right = max.x - (screen.width() * 0.239).clamp(292., 364.);
        let (top, bottom) = (min.y + 62., max.y - 36.);
        let browse = Box2::from_min_max(pos2(min.x, top), pos2(left, bottom));
        let inspect = Box2::from_min_max(pos2(right, top), pos2(max.x, bottom));
        let bar = Box2::from_min_max(pos2(left, top), pos2(right, top + 51.));
        let work = Box2::from_min_max(bar.left_bottom(), pos2(right, bottom));
        if ed.tab != Tab::Scene {
            p.rect_filled(screen, 0., NIGHT);
        }
        p.rect_filled(browse, 0., DEEP);
        p.rect_filled(inspect, 0., DEEP);
        p.rect_filled(bar, 0., Ink::from_rgb(19, 27, 39));
        header(ui, ed, &mut game, Box2::from_min_max(min, pos2(max.x, top)));
        region(ui, "browse", browse.shrink(16.), |ui| {
            ScrollArea::vertical()
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    if ed.tab.map() {
                        navigation(ui, ed);
                    } else {
                        hierarchy(ui, ed);
                    }
                });
        });
        region(ui, "tool-bar", bar.shrink2(vec2(13., 9.)), |ui| {
            tools(ui, ed)
        });
        region(ui, "work-area", work, |ui| {
            let dt = time.delta_secs().min(0.05);
            stage(ui, ed, &mut view, active.as_deref(), screen, dt)
        });
        region(ui, "inspect", inspect.shrink(17.), |ui| {
            ScrollArea::vertical()
                .id_salt(ed.selected)
                .auto_shrink([false, false])
                .show(ui, |ui| inspector::panel(ui, ed));
        });
        let foot = Box2::from_min_max(pos2(min.x, bottom), max);
        footer(&p, ed, &game.error, foot);
    });

    if ed.tab != Tab::Scene || game.page != Page::Editor {
        return Ok(());
    }
    if let Some(draft) = &ed.draft {
        // Move the live props with a drag, before it is committed.
        if let Some(live) = active.as_mut().filter(|a| a.card.id == ed.selected)
            && live.card.props.len() == draft.props.len()
            && live.card.props != draft.props
        {
            live.card.props.clone_from(&draft.props);
        }
    } else if ed.reload.is_some_and(|at| at <= Instant::now())
        && !ctx.input(|i| i.pointer.any_down())
    {
        ed.load(&mut game, false);
    }
    Ok(())
}
