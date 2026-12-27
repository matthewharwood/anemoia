//! Fields for the selected object. Every change goes through the undo history.
use super::*;
use std::{mem::discriminant, ops::RangeInclusive};

fn axes(ui: &mut Ui, names: &[&str], v: &mut [f32], speed: f64) {
    for (n, axis) in v.iter_mut().zip(names) {
        ui.add(
            egui::DragValue::new(n)
                .speed(speed)
                .prefix(*axis)
                .fixed_decimals(2),
        );
    }
}
fn triple(ui: &mut Ui, label: &str, v: &mut Point, speed: f64) {
    tag(ui, label);
    ui.horizontal_wrapped(|ui| axes(ui, &["X ", "Y ", "Z "], v, speed));
}
fn area(ui: &mut Ui, r: &mut Bounds) {
    for (label, corner) in [("Min", &mut r.min), ("Max", &mut r.max)] {
        ui.horizontal(|ui| {
            ui.label(label);
            axes(ui, &["X ", "Z "], corner, 0.025);
        });
    }
}
fn scalar(ui: &mut Ui, label: &str, n: &mut f32, range: RangeInclusive<f32>, speed: f64) {
    ui.horizontal(|ui| {
        ui.label(label);
        ui.add(
            egui::DragValue::new(n)
                .range(range)
                .speed(speed)
                .max_decimals(3),
        );
    });
}
fn color(ui: &mut Ui, label: &str, rgb: &mut Point) {
    ui.horizontal(|ui| {
        ui.label(label);
        // The button rounds every value it shows, so only take deliberate changes.
        let mut edited = *rgb;
        if ui.color_edit_button_rgb(&mut edited).changed() {
            *rgb = edited;
        }
    });
}
fn text(ui: &mut Ui, s: &mut String) {
    ui.add(egui::TextEdit::singleline(s).desired_width(f32::INFINITY));
}

fn picker<T: PartialEq>(
    ui: &mut Ui,
    id: &str,
    value: &mut T,
    shown: &str,
    options: impl Iterator<Item = (T, String)>,
) -> bool {
    let mut changed = false;
    egui::ComboBox::from_id_salt(id)
        .width(ui.available_width() - 6.)
        .selected_text(shown)
        .show_ui(ui, |ui| {
            for (option, name) in options {
                changed |= ui.selectable_value(value, option, name).changed();
            }
        });
    changed
}
fn card_picker(ui: &mut Ui, key: &str, id: &mut CardId, ed: &Studio) -> bool {
    let shown = ed
        .find(*id)
        .map_or("Select destination", |c| c.name.as_str());
    let name = |c: &Card| format!("{}   /   {}", c.address.label(), c.name);
    let options = ed.source.cards.iter().map(|c| (c.id, name(c)));
    picker(ui, key, id, shown, options)
}
fn entry_picker(ui: &mut Ui, key: &str, entry: &mut String, c: &Card) {
    let shown = c.entry(entry).map_or("Choose an arrival", Entry::title);
    let options = c.entries.iter().map(|e| (e.key.clone(), e.title().into()));
    picker(ui, key, entry, shown, options);
}
fn asset_picker(ui: &mut Ui, path: &mut String, ext: &str, library: &[String]) {
    let shown = match path.as_str() {
        "" => "Choose an asset".into(),
        path => path.to_owned(),
    };
    let options = library.iter().filter(|p| world::valid_asset(p, ext));
    let options = options.map(|p| (p.clone(), p.clone()));
    picker(ui, "library", path, &shown, options);
    text(ui, path);
}

/// Pick an enum variant by name. Choosing another one replaces the value with its template.
fn variant<T, const N: usize>(
    ui: &mut Ui,
    id: &str,
    value: &mut T,
    templates: [(&'static str, T); N],
) {
    let current = discriminant(value);
    let name = |(name, t): &(&'static str, T)| (discriminant(t) == current).then_some(*name);
    egui::ComboBox::from_id_salt(id)
        .width(164.)
        .selected_text(templates.iter().find_map(name).unwrap_or_default())
        .show_ui(ui, |ui| {
            for (name, template) in templates {
                let selected = discriminant(&template) == current;
                if ui.selectable_label(selected, name).clicked() && !selected {
                    *value = template;
                }
            }
        });
}
/// Edit each row in place. A row goes away when `edit` returns false.
fn rows<T>(
    ui: &mut Ui,
    id: &str,
    list: &mut Vec<T>,
    mut edit: impl FnMut(&mut Ui, &mut T) -> bool,
) {
    let mut row = 0..;
    list.retain_mut(|item| ui.push_id((id, row.next()), |ui| edit(ui, item)).inner);
}
/// One rule: its kind, and a button that removes it.
fn rule<T, const N: usize>(ui: &mut Ui, value: &mut T, templates: [(&'static str, T); N]) -> bool {
    ui.horizontal(|ui| {
        variant(ui, "kind", value, templates);
        !ui.small_button("Remove").clicked()
    })
    .inner
}
fn conditions(ui: &mut Ui, list: &mut Vec<Condition>, ed: &Studio) {
    ui.add_space(7.);
    ui.separator();
    tag(ui, "CONDITIONS   /   ALL MUST MATCH");
    rows(ui, "if", list, |ui, condition| {
        let (flag, item) = (|| "seen".to_owned(), || "Viewing glass".to_owned());
        let templates = [
            ("Flag set", Condition::Flag(flag())),
            ("Flag absent", Condition::Unset(flag())),
            ("Owns item", Condition::Has(item())),
            ("Equipped", Condition::Equipped(item())),
            ("Visit at least", Condition::Visits(2)),
            ("Visit before", Condition::Before(2)),
            ("Local fact", Condition::Here(flag())),
            ("Visited card", Condition::Discovered(ed.source.start.card)),
        ];
        let keep = rule(ui, condition, templates);
        match condition {
            Condition::Flag(s)
            | Condition::Unset(s)
            | Condition::Has(s)
            | Condition::Equipped(s)
            | Condition::Here(s) => text(ui, s),
            Condition::Visits(n) | Condition::Before(n) => {
                ui.add(egui::DragValue::new(n).range(1..=u32::MAX));
            }
            Condition::Discovered(id) => {
                card_picker(ui, "discovered", id, ed);
            }
        }
        keep
    });
    if button(ui, "+ Condition", false).clicked() {
        list.push(Condition::Visits(2));
    }
}
fn effects(ui: &mut Ui, list: &mut Vec<Effect>) {
    tag(ui, "EFFECTS");
    rows(ui, "then", list, |ui, effect| {
        // Changing the kind keeps the name.
        let s = effect.name().clone();
        let templates = [
            ("Give item", Effect::Give(s.clone())),
            ("Equip item", Effect::Equip(s.clone())),
            ("Set flag", Effect::Set(s.clone())),
            ("Clear flag", Effect::Clear(s.clone())),
            ("Remember here", Effect::Remember(s)),
        ];
        let keep = rule(ui, effect, templates);
        text(ui, effect.name());
        keep
    });
    if button(ui, "+ Effect", false).clicked() {
        list.push(Effect::Set("seen".into()));
    }
}

fn card(ui: &mut Ui, c: &mut Card, ed: &mut Studio) {
    tag(ui, "NAME");
    text(ui, &mut c.name);
    ui.add_space(3.);
    tag(ui, "MAP ADDRESS");
    let (mut x, mut y, mut z) = c.address.into();
    ui.horizontal(|ui| {
        ui.add(egui::DragValue::new(&mut x).range(0..=254).prefix("X "));
        ui.add(egui::DragValue::new(&mut y).range(-1..=254).prefix("Y "));
        ui.add(egui::DragValue::new(&mut z).range(0..=254).prefix("Z "));
    });
    c.address = Address::try_from((x, y, z)).unwrap();
    ui.label(RichText::new(c.address.label()).color(SKY));
    ui.add_space(6.);
    tag(ui, "SCENE TEMPLATE");
    let mut models = ed.library.iter().filter(|p| world::valid_asset(p, "glb"));
    let model = models.next().cloned().unwrap_or_default();
    ui.horizontal(|ui| {
        for (name, scene) in [
            ("Studio", Setting::Studio),
            ("Grove", Setting::Grove),
            ("Blender", Setting::Glb(model)),
        ] {
            let selected = discriminant(&scene) == discriminant(&c.scene);
            if ui.selectable_label(selected, name).clicked() && !selected {
                let similar = ed.source.cards.iter().find(|other| other.scene == scene);
                c.look = similar.map(|c| c.look.clone()).unwrap_or_default();
                c.scene = scene;
            }
        }
    });
    if let Setting::Glb(path) = &mut c.scene {
        asset_picker(ui, path, "glb", &ed.library);
    }
    ui.label(
        RichText::new("Drop a self-contained .glb onto this window to import it.")
            .size(12.)
            .color(MUTED),
    );
    ui.add_space(6.);
    let [w, d] = c.bounds.size();
    tag(ui, "WALKABLE AREA");
    ui.label(RichText::new(format!("{w:.1} × {d:.1} m")).size(21.));
    if button(ui, "Edit layout", false).clicked() {
        ed.switch(Tab::Layout);
        ed.item = Item::Bounds;
    }
    ui.add_space(6.);
    ui.collapsing("Lens, atmosphere and light", |ui| {
        let look = &mut c.look;
        scalar(ui, "Field of view (rad)", &mut look.fov, 0.2..=2.6, 0.005);
        scalar(ui, "Exposure (EV)", &mut look.ev, -5.0..=24., 0.025);
        scalar(ui, "Aperture (f/)", &mut look.aperture, 0.5..=64., 0.02);
        scalar(ui, "Grade", &mut look.grade, 0.0..=1., 0.01);
        scalar(ui, "Ambient", &mut look.brightness, 0.0..=50000., 2.);
        color(ui, "Ambient tint", &mut look.ambient);
        triple(ui, "SKY   /   LINEAR RGB", &mut look.sky, 0.006);
        if c.scene == Setting::Grove {
            ui.label("The grove uses its baked volumetric fog.");
        } else {
            scalar(ui, "Fog start", &mut look.fog[0], 0.0..=1000., 0.1);
            scalar(ui, "Fog end", &mut look.fog[1], 0.1..=5000., 0.1);
        }
    });
    ui.collapsing("Arrival hints", |ui| {
        ui.small("Only the first matching hint appears.");
        rows(ui, "hint", &mut c.hints, |ui, hint| {
            ui.add(
                egui::TextEdit::multiline(&mut hint.text)
                    .desired_rows(2)
                    .desired_width(f32::INFINITY),
            );
            conditions(ui, &mut hint.when, ed);
            let keep = !ui.small_button("Remove hint").clicked();
            ui.separator();
            keep
        });
        if button(ui, "+ Hint", false).clicked() {
            c.hints.push(world::Hint {
                text: "Welcome".into(),
                when: vec![],
            });
        }
    });
    ui.collapsing("Identity", |ui| {
        ui.label(RichText::new(c.id.to_string()).monospace().size(11.));
        if ed.source.start.card == c.id {
            ui.label("This is the starting card.");
        } else if button(ui, "Set as start", false).clicked() {
            let start = c.destination();
            ed.history.edit(&mut ed.source, vec![], |s| s.start = start);
            ed.changed();
        }
    });
}

fn entry(ui: &mut Ui, e: &mut Entry, scene: &Setting, index: usize, ed: &mut Studio) {
    tag(ui, "NAME");
    ui.add(
        egui::TextEdit::singleline(&mut e.name)
            .hint_text(&e.key)
            .desired_width(f32::INFINITY),
    );
    ui.small(format!("Link key   {}", e.key));
    triple(ui, "EYE POSITION", &mut e.at, 0.025);
    scalar(ui, "Yaw", &mut e.yaw, -360.0..=360., 0.3);
    let before = e.pitch_radians(scene).to_degrees();
    let mut pitch = before;
    scalar(ui, "Pitch", &mut pitch, -88.0..=88., 0.2);
    if pitch != before {
        e.pitch = Some(pitch);
    }
    if ed.tab == Tab::Scene && button(ui, "Use camera pose", false).clicked() {
        *e = Entry {
            name: e.name.clone(),
            ..ed.cam.entry(e.key.clone())
        };
    }
    if button(ui, "Preview from here", false).clicked() {
        ed.cam.reset(e, scene);
        ed.trial.arrival = index;
        ed.switch(Tab::Scene);
    }
}

fn hotspot(ui: &mut Ui, h: &mut Hotspot, ed: &Studio) {
    tag(ui, "ACTION");
    text(ui, &mut h.label);
    tag(ui, "RESPONSE");
    text(ui, &mut h.message);
    triple(ui, "POSITION", &mut h.at, 0.02);
    scalar(ui, "Radius", &mut h.radius, 0.05..=100., 0.025);
    effects(ui, &mut h.effects);
    conditions(ui, &mut h.when, ed);
}

fn prop(ui: &mut Ui, p: &mut Prop, ed: &Studio) {
    text(ui, &mut p.name);
    let (lumens, reach) = (2100., 6.);
    let (path, volume) = ("sounds/leaves.ogg".into(), 0.24);
    let templates = [
        ("Blender model", Kind::Glb("cards/lens.glb".into())),
        ("Block", Kind::Block),
        ("Sphere", Kind::Orb),
        ("Point light", Kind::PointLight { lumens, reach }),
        ("Spatial sound", Kind::Sound { path, volume }),
    ];
    variant(ui, "asset", &mut p.asset, templates);
    match &mut p.asset {
        Kind::Glb(path) => {
            asset_picker(ui, path, "glb", &ed.library);
            ui.small("Drop a .glb here to replace this prop.");
        }
        Kind::Sound { path, volume } => {
            asset_picker(ui, path, "ogg", &ed.library);
            scalar(ui, "Gain", volume, 0.0..=4., 0.01);
        }
        Kind::PointLight { lumens, reach } => {
            ui.checkbox(&mut p.shadows, "Cast shadows");
            scalar(ui, "Lumens", lumens, 0.0..=500000., 10.);
            scalar(ui, "Reach", reach, 0.1..=100., 0.05);
        }
        Kind::Block | Kind::Orb => scalar(ui, "Glow", &mut p.glow, 0.0..=5000., 0.05),
    }
    let sound = matches!(p.asset, Kind::Sound { .. });
    if !sound && !matches!(p.asset, Kind::Glb(_)) {
        color(ui, "Color", &mut p.tint);
    }
    triple(ui, "POSITION   /   METRES", &mut p.at, 0.02);
    if !sound && !matches!(p.asset, Kind::PointLight { .. }) {
        triple(ui, "ROTATION   /   DEGREES", &mut p.rotation, 0.5);
        triple(ui, "SCALE", &mut p.scale, 0.01);
        ui.collapsing("Motion", |ui| {
            triple(ui, "SPIN   /   DEGREES PER SECOND", &mut p.spin, 0.1);
            scalar(ui, "Float amplitude (m)", &mut p.bob, 0.0..=10., 0.005);
        });
    }
    conditions(ui, &mut p.when, ed);
}

fn exit(ui: &mut Ui, e: &mut Exit, index: usize, ed: &mut Studio) {
    tag(ui, "PASSAGE LABEL");
    text(ui, &mut e.label);
    ui.horizontal(|ui| {
        ui.selectable_value(&mut e.trigger, Trigger::Use, "Interact");
        ui.selectable_value(&mut e.trigger, Trigger::Walk, "Walk through");
    });
    ui.checkbox(&mut e.secret, "Conceal until unlocked");
    triple(ui, "POSITION", &mut e.at, 0.03);
    scalar(ui, "Radius (m)", &mut e.radius, 0.05..=150., 0.025);
    ui.add_space(5.);
    tag(ui, "DESTINATION");
    if button(ui, "Pick on map", ed.picking.is_some()).clicked() {
        ed.switch(Tab::Stack);
        ed.picking = Some(index);
        ed.status = "Select a destination card in either stack".into();
    }
    let changed = card_picker(ui, "destination", &mut e.to.card, ed);
    let Some(target) = ed.find(e.to.card).cloned() else {
        return;
    };
    if changed {
        e.to = target.destination();
    }
    entry_picker(ui, "arrival", &mut e.to.entry, &target);
    if ed.selected != target.id {
        return_link(ui, &e.to, target, ed);
    }
    conditions(ui, &mut e.when, ed);
    effects(ui, &mut e.effects);
}
/// Offer the reciprocal passage, starting where this one arrives.
fn return_link(ui: &mut Ui, to: &Destination, mut target: Card, ed: &mut Studio) {
    let here = ed.card().clone();
    if here.entry(&ed.return_entry).is_none() {
        ed.return_entry = here.destination().entry;
    }
    tag(ui, "RETURN ARRIVAL");
    entry_picker(ui, "return entry", &mut ed.return_entry, &here);
    let back = here.arrival(here.entry(&ed.return_entry).unwrap());
    if target.exits.iter().any(|exit| exit.to == back) {
        ui.label(RichText::new("Return link exists").color(SKY));
    } else if button(ui, "Create return link", false).clicked()
        && let Some(arrival) = target.entry(&to.entry)
    {
        let label = format!("Return to {}", here.name);
        target.exits.push(Exit::new(label, arrival.at, back));
        if ed.put(target) {
            ed.changed();
            ed.status = "Created the return passage".into();
        }
    }
}

pub(super) fn panel(ui: &mut Ui, ed: &mut Studio) {
    let mut c = ed.card().clone();
    let item = ed.item;
    ui.horizontal(|ui| {
        tag(ui, "INSPECTOR");
        let kind = format!("  /  {}", item.kind());
        ui.label(RichText::new(kind).color(SKY).size(13.));
    });
    ui.add_space(4.);
    if item != Item::Card && button(ui, "Back to card", false).clicked() {
        ed.item = Item::Card;
    }
    ui.push_id((ed.selected, item), |ui| match item {
        Item::Card => card(ui, &mut c, ed),
        Item::Bounds => {
            area(ui, &mut c.bounds);
            ui.label(
                "Select Bounds in the layout toolbar and drag a rectangle to replace this frame.",
            );
        }
        Item::Block(i) => area(ui, &mut c.blockers[i]),
        Item::Entry(i) => entry(ui, &mut c.entries[i], &c.scene, i, ed),
        Item::Hotspot(i) => hotspot(ui, &mut c.hotspots[i], ed),
        Item::Exit(i) => exit(ui, &mut c.exits[i], i, ed),
        Item::Prop(i) => prop(ui, &mut c.props[i], ed),
    });
    if !matches!(item, Item::Card | Item::Bounds) {
        ui.add_space(8.);
        if button(ui, "Remove object", false).clicked() {
            if let Item::Entry(i) = item
                && (c.entries.len() == 1 || ed.linked(&c.arrival(&c.entries[i])))
            {
                ed.status = "Keep one entry and relink incoming exits before removal.".into();
                return;
            }
            item.remove(&mut c);
            ed.item = Item::Card;
            ed.picking = None;
            ed.draft = None;
        }
    }
    if &c != ed.card() {
        ed.modify(c);
    }
    ui.add_space(5.);
    ui.separator();
    ui.collapsing("Playtest state", |ui| trial(ui, ed));
    if !ed.diagnostics.is_empty() {
        ui.separator();
        for m in &ed.diagnostics {
            ui.colored_label(PINK, m);
        }
    }
}
fn trial(ui: &mut Ui, ed: &mut Studio) {
    let c = ed.card().clone();
    let trial = &mut ed.trial;
    tag(ui, "ARRIVAL");
    egui::ComboBox::from_id_salt("spawn")
        .selected_text(c.entries[trial.arrival].title())
        .show_ui(ui, |ui| {
            for (i, e) in c.entries.iter().enumerate() {
                ui.selectable_value(&mut trial.arrival, i, e.title());
            }
        });
    ui.horizontal(|ui| {
        ui.label("Visit");
        ui.add(egui::DragValue::new(&mut trial.visits).range(1..=u32::MAX));
    });
    tag(ui, "EQUIP");
    text(ui, &mut trial.item);
    tag(ui, "SET FLAG");
    text(ui, &mut trial.flag);
    if button(ui, "Apply to scene", false).clicked() {
        ed.cam.reset(&c.entries[trial.arrival], &c.scene);
        ed.switch(Tab::Scene);
    }
}
