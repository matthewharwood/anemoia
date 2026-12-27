//! Feed egui real pointer events rather than invoking editor commands directly.
use super::*;
use egui::{Event, PointerButton};
use std::fs;

fn editor() -> Studio {
    let source = ron::from_str(include_str!("../../tests/first-route.ron")).unwrap();
    let mut ed = Studio::new(
        source,
        std::env::temp_dir().join(format!("{}.ron", CardId::new_v4())),
    );
    ed.switch(Tab::Floor);
    ed
}

#[derive(Default)]
struct Pointer {
    ctx: egui::Context,
    clock: f64,
}
impl Pointer {
    fn frame(&mut self, ed: &mut Studio, events: Vec<Event>) {
        self.clock += 0.03;
        let raw = egui::RawInput {
            time: Some(self.clock),
            screen_rect: Some(Box2::from_min_size(Pos2::ZERO, vec2(800., 600.))),
            events,
            ..default()
        };
        let _ = self.ctx.run_ui(raw, |ui| {
            map::root(ui.ctx(), "editor", |ui, screen| {
                region(ui, "work-area", screen, |ui| {
                    workspace::stage(ui, ed, &mut View::default(), None, screen, 0.03)
                });
            });
        });
    }
    fn mouse(&mut self, ed: &mut Studio, pos: Pos2, pressed: bool) {
        self.frame(
            ed,
            vec![
                Event::PointerMoved(pos),
                Event::PointerButton {
                    pos,
                    button: PointerButton::Primary,
                    pressed,
                    modifiers: default(),
                },
            ],
        );
    }
    fn drag(&mut self, ed: &mut Studio, a: Pos2, b: Pos2) {
        self.clock += 0.6;
        self.frame(ed, vec![Event::PointerMoved(a)]);
        self.mouse(ed, a, true);
        self.frame(ed, vec![Event::PointerMoved(a.lerp(b, 0.44))]);
        self.frame(ed, vec![Event::PointerMoved(b)]);
        self.mouse(ed, b, false);
    }
    fn click(&mut self, ed: &mut Studio, p: Pos2, n: usize) {
        self.clock += 0.6;
        self.frame(ed, vec![Event::PointerMoved(p)]);
        for _ in 0..n {
            self.mouse(ed, p, true);
            self.mouse(ed, p, false);
        }
    }
}
#[test]
fn double_click_create_move_without_rekeying_and_undo() {
    let mut ed = editor();
    let mut ui = Pointer::default();
    let center = pos2(400., 300.);
    let east = center + vec2(ed.atlas.zoom, 0.);
    for _ in 0..3 {
        ui.frame(&mut ed, vec![]);
    }
    ui.click(&mut ed, east, 2);
    assert_eq!(ed.source.cards.len(), 4);
    assert_eq!(ed.card().address, Address::at(128, 1, 127).unwrap());
    let id = ed.selected;
    ui.drag(&mut ed, center, east);
    assert_eq!(ed.card().address, Address::at(129, 1, 127).unwrap());
    assert_eq!(ed.selected, id);
    ed.undo(false);
    assert_eq!(ed.card().address, Address::at(128, 1, 127).unwrap());
    ed.undo(false);
    assert_eq!(ed.source.cards.len(), 3);
    ed.undo(true);
    assert_eq!(
        ed.chart.at(Address::at(128, 1, 127).unwrap()).unwrap().id,
        id
    );
}

#[test]
fn layout_drag_place_move_draw_and_require_explicit_destinations() {
    let mut ed = editor();
    let mut ui = Pointer::default();
    ed.create(false);
    ed.switch(Tab::Layout);
    let center = pos2(400., 300.);
    let p = center + vec2(34., -68.);
    let to = p + vec2(51., 17.);
    for _ in 0..3 {
        ui.frame(&mut ed, vec![]);
    }
    ed.tool = Some(Item::Prop(0));
    ui.click(&mut ed, p, 1);
    assert_eq!(ed.card().props[0].at, [2., 0.5, -4.]);
    ui.drag(&mut ed, p, to);
    assert_eq!(ed.card().props[0].at, [5., 0.5, -3.]);
    ed.undo(false);
    assert_eq!(ed.card().props[0].at, [2., 0.5, -4.]);
    ed.tool = Some(Item::Block(0));
    ui.drag(&mut ed, p, to);
    assert_eq!(
        ed.card().blockers,
        [Bounds {
            min: [2., -4.],
            max: [5., -3.]
        }]
    );
    ed.tool = Some(Item::Exit(0));
    ui.click(&mut ed, center + vec2(68., 68.), 1);
    assert!(ed.card().exits[0].to.card.is_nil());
    assert!(ed.save().is_err() && !ed.path.exists());
    ed.picking = Some(0);
    ed.switch(Tab::Floor);
    ui.click(&mut ed, center - vec2(124., 0.), 1);
    assert_eq!(ed.tab, Tab::Layout);
    assert_eq!(ed.card().exits[0].to.card, ed.source.cards[1].id);
    assert!(ed.diagnostics.is_empty());
    ed.save().unwrap();
    assert_eq!(author::read::<Source>(&ed.path).unwrap(), ed.source);
    fs::write(&ed.path, "another session wrote a different document").unwrap();
    assert!(ed.save().is_err());
    assert!(fs::read_to_string(&ed.path).unwrap().starts_with("another"));
    fs::remove_file(&ed.path).unwrap();
}

#[test]
fn floor_slots_and_cloned_cards_are_independent() {
    let mut ed = editor();
    let grove = ed.selected;
    ed.change_level(-1);
    ed.create(true);
    assert_eq!(ed.card().address, Address::at(127, -1, 127).unwrap());
    assert_eq!(ed.card().scene, Setting::Grove);
    assert_ne!(ed.selected, grove);
    assert!(ed.card().exits.is_empty());
    assert!(ed.chart.disconnected.contains(&ed.selected));
    ed.change_level(254);
    ed.create(false);
    assert_eq!(ed.card().address.y(), 254);
    ed.change_level(0);
    ed.create(false);
    assert_eq!(ed.card().address, Address::at(128, 0, 127).unwrap());
    assert!(ed.diagnostics.is_empty());
}
