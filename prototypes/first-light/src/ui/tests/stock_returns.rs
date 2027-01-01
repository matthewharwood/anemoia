use super::*;

use Action::{OpenAt, Select};
use Panel::{Gear, Stores};
use Person::Hero;
use first_light::content::LootKind::Equipment;

mod gear;

fn load_stock(name: &str) -> Bench {
    let mut b = Bench::new();
    let mut w = Walk::start(&b.p.data, 7);
    w.opening().unwrap();
    let g = crate::proof::state(&mut w.stops, name).unwrap();
    drop(w);
    b.load(g);
    crate::proof::select(&mut b.p, name);
    b
}
fn tile(b: &mut Bench, action: Action) {
    let r = b
        .paint(vec![])
        .into_iter()
        .find(|(_, _, a)| *a == action)
        .unwrap_or_else(|| panic!("missing {action:?}"))
        .0
        .center();
    b.click(r.x, r.y);
}
fn gear_index(b: &Bench, p: Person, key: &str) -> usize {
    b.p.gear_rows(p)
        .iter()
        .position(|(id, _)| *id == key)
        .unwrap()
}
fn preview(b: &mut Bench, k: &str) -> Action {
    b.paint(vec![])
        .into_iter()
        .find(|(_, key, _)| key == k)
        .unwrap()
        .2
}
fn selected_loose(b: &Bench) -> String {
    // Rebuild the order from loose stock, without consulting the bookmark.
    let mut rows =
        b.p.data
            .rules
            .items
            .iter()
            .filter(|(k, i)| b.p.game.amount(k) > 0 && b.p.filter.is_none_or(|kind| kind == i.kind))
            .collect::<Vec<_>>();
    rows.sort_by_key(|(_, i)| i.kind);
    rows[b.p.page * 10 + b.p.selected].0.clone()
}
fn choose_loose(b: &mut Bench, key: &str) {
    let i =
        b.p.bag_rows()
            .items
            .iter()
            .position(|(k, _)| *k == key)
            .unwrap();
    while b.p.page < i / 10 {
        b.key("X")
    }
    while b.p.page > i / 10 {
        b.key("Z")
    }
    b.key(digit(i % 10));
    assert_eq!(selected_loose(b), key);
}
#[test]
fn a_nested_sort_restores_the_same_ring_finger_and_wearer() {
    use first_light::Command::EquipAt;
    for p in [Hero, Person::Nella] {
        for hand in [Slot::Band, Slot::Ring] {
            for sorts in 0..=2 {
                let mut b = load_stock("gear-band");
                let before = b.p.game.clone();
                if p != Hero {
                    tile(&mut b, Action::Wearer(p));
                }
                let i = gear_index(&b, p, "brook");
                tile(&mut b, Select(i));
                tile(&mut b, Action::RingHand(hand));
                let next = if hand == Slot::Ring {
                    Action::Do(Cmd::Equip(p, "brook".into()))
                } else {
                    Action::Do(EquipAt(p, "brook".into(), hand))
                };
                assert_eq!(preview(&mut b, "E"), next);
                b.key("I");
                tile(&mut b, Action::Filter(Some(Equipment)));
                assert_eq!(selected_loose(&b), "basalt");
                b.key("E");
                for _ in 0..sorts {
                    b.key("O");
                }
                b.key("Esc");
                assert_eq!(b.p.panel, Stores);
                assert_eq!(b.p.filter, Some(Equipment));
                assert_eq!(selected_loose(&b), "basalt");
                let i = gear_index(&b, Hero, "basalt");
                assert_eq!(focused(&mut b), Some(OpenAt(Gear(Hero), i)));
                b.key("Esc");
                assert_eq!(b.p.panel, Gear(p));
                assert_eq!(b.p.selected, gear_index(&b, p, "brook"));
                assert_eq!(b.p.ring_hand, Some(hand));
                assert_eq!(b.p.bag_sorted, sorts == 1);
                assert_eq!(focused(&mut b), Some(Action::Inventory));
                assert_eq!(preview(&mut b, "E"), next);
                assert_eq!(b.p.game, before);
            }
        }
    }
}

#[test]
fn a_filtered_bag_follows_its_item_after_an_equip_or_the_last_copy() {
    for (item, wear) in [
        ("brook", None),
        ("brook", Some("bellcap")),
        ("brook", Some("greaves")),
        ("brook", Some("brook")),
        ("bellcap", Some("bellcap")),
    ] {
        let mut b = load_stock("gear-bag");
        choose_loose(&mut b, item);
        let original = b.p.game.amount(item);
        b.key("E");
        if let Some(k) = wear {
            let i = gear_index(&b, Hero, k);
            tile(&mut b, Select(i));
            b.key("E");
            assert!(b.p.game.members[&Hero].kit.values().any(|id| id == k));
        }
        let committed = b.p.game.clone();
        assert_eq!(
            committed.amount(item),
            original - u32::from(wear == Some(item))
        );
        b.key("Esc");
        assert_eq!(b.p.panel, Stores);
        assert_eq!(b.p.filter, Some(Equipment));
        let selected = selected_loose(&b);
        if committed.amount(item) > 0 {
            assert_eq!(selected, item);
            // A fresh confirm on the very first frame has to use today's grid.
            b.key("Enter");
            assert_eq!(b.p.panel, Gear(Hero));
            assert_eq!(b.p.selected, gear_index(&b, Hero, item));
        } else {
            assert_ne!(selected, item);
            assert_eq!(b.p.game.amount("bellcap"), 0);
            assert_eq!(
                preview(&mut b, "E"),
                OpenAt(Gear(Hero), gear_index(&b, Hero, &selected))
            );
            assert_eq!(focused(&mut b), None);
        }
        assert_eq!(b.p.game, committed);
        b.p.game.validate(&b.p.data).unwrap();
    }
}
#[test]
fn bag_returns_retarget_the_controller_and_clamp_a_removed_page_or_filter() {
    use bevy::prelude::GamepadButton::{East, South};
    let mut b = load_stock("gear-bag");
    choose_loose(&mut b, "brook");
    b.key("E");
    b.key("O");
    let id = gear_index(&b, Hero, "brook");
    let original = b.p.game.clone();
    let mut pad = device::PadInput::new();
    b.p.controls.pad = true;
    pad.paint(&mut b);
    for key in [East, South] {
        for down in [1., 1., 0.] {
            pad.button(key, down);
            pad.paint(&mut b);
            b.p.progress(0., b.p.game.time).unwrap();
        }
        if key == East {
            assert_eq!(b.p.panel, Stores);
            assert_eq!(focused(&mut b), Some(OpenAt(Gear(Hero), id)));
        }
    }
    assert_eq!(b.p.panel, Gear(Hero));
    assert_eq!(b.p.selected, id);
    assert_eq!(b.p.game, original);
    // Simulate a stock refresh while Help is open at the start of page 2.
    let mut b = load_stock("gear-bag");
    tile(&mut b, Action::Filter(None));
    b.key("X");
    b.key("1");
    let item = selected_loose(&b);
    b.key("F1");
    let first = b.p.bag_rows().items[0].0.clone();
    b.p.game.store.remove(&first);
    b.key("Esc");
    assert_eq!(selected_loose(&b), item);
    assert_eq!((b.p.page, b.p.selected), (0, 9));
    tile(&mut b, Action::Filter(Some(Equipment)));
    b.key("F1");
    let items = &b.p.data.rules.items;
    b.p.game.store.retain(|k, _| items[k].kind != Equipment);
    b.key("Esc");
    assert_eq!(b.p.filter, None);
    assert_eq!(b.p.page, 0);
    assert_ne!(b.p.data.rules.items[&selected_loose(&b)].kind, Equipment);
    assert!(focused(&mut b).is_none());
}

#[test]
fn a_last_loose_helmet_follows_its_socket_or_goes_back_to_the_grid() {
    let mut b = load_stock("gear-band");
    let i = gear_index(&b, Hero, "bellcap");
    let slot = b.p.data.rules.items["bellcap"].slot.unwrap();
    tile(&mut b, Select(i));
    for new in ["bellcap", "hood"] {
        b.key("I");
        tile(&mut b, Action::Filter(Some(Equipment)));
        choose_loose(&mut b, new);
        b.key("E");
        b.key("E");
        let paid = b.p.game.clone();
        assert_eq!(paid.members[&Hero].kit[&slot], new);
        b.key("Esc");
        tile(&mut b, Action::Back);
        assert_eq!(b.p.panel, Gear(Hero));
        assert_eq!(b.p.selected, gear_index(&b, Hero, "bellcap"));
        if new == "bellcap" {
            assert_eq!(b.p.socket, Some(slot));
            assert_eq!(preview(&mut b, "E"), Action::Do(Cmd::Remove(Hero, slot)));
        } else {
            assert_eq!(b.p.socket, None);
            assert_eq!(
                preview(&mut b, "E"),
                Action::Do(Cmd::Equip(Hero, "bellcap".into()))
            );
        }
        assert_eq!(b.p.game, paid);
    }
}

fn bag_receipt(b: &mut Bench, rows: usize) {
    let paid = b.p.payments.last().unwrap().at;
    for [w, h] in [[1024., 640.], [1280., 720.], [1440., 900.], [3440., 1440.]] {
        for pad in [false, true] {
            b.p.controls.pad = pad;
            let mut initial = None;
            for age in [0., 0.11, 0.65, 1.92, 2.3] {
                b.p.real_time = paid + age;
                let screen = Rect::from_min_size(Pos2::ZERO, [w, h].into());
                b.ctx.begin_pass(RawInput {
                    screen_rect: Some(screen),
                    ..Default::default()
                });
                let mut u = Pad::new(&b.p, &b.ctx, &b.resources);
                scene(&mut u, &b.p);
                let pond = u
                    .targets
                    .iter()
                    .find(|t| t.2 == Action::WalkPond)
                    .map(|t| t.0);
                if b.p.inspecting_bag() {
                    assert!(pond.is_none());
                } else {
                    assert!(pond.is_some());
                }
                let rects = u.targets.iter().map(|t| u.area(t.0)).collect::<Vec<_>>();
                if let Some(baseline) = &initial {
                    assert_eq!(baseline, &rects);
                } else {
                    initial = Some(rects.clone());
                }
                let mut tag = None;
                let mut receipts = Vec::new();
                let mut texts = Vec::new();
                for item in b.ctx.end_pass().shapes {
                    match item.shape {
                        egui::Shape::Text(t) => {
                            let name = t.galley.text();
                            if name.contains("/    INVENTORY") {
                                tag = Some(Rect::from_min_size(t.pos, t.galley.size()));
                            }
                            texts.push(name.to_owned());
                        }
                        egui::Shape::Mesh(m) => {
                            let r = m.calc_bounds();
                            if (r.width() / u.scale - 250.).abs() < 0.2
                                && [63., 89., 91.]
                                    .iter()
                                    .any(|height| (r.height() / u.scale - height).abs() < 0.2)
                            {
                                receipts.push(r);
                            }
                        }
                        _ => {}
                    }
                }
                if age >= 2.2 {
                    assert!(receipts.is_empty());
                    continue;
                }
                assert_eq!(
                    receipts.len(),
                    1,
                    "every payment must clear the category tabs"
                );
                let strip = receipts[0];
                assert!(screen.contains_rect(strip));
                assert!(tag.unwrap().right() + 4. * u.scale <= strip.left());
                for (r, t) in rects.iter().zip(&u.targets) {
                    assert!(!r.intersects(strip), "{w} {rows} {age} {t:?} {strip:?}");
                }
                let expected: &[&str] = if b.p.payments.len() == 2 {
                    &["YOU", "−1 Bell circlet", "−1 Lock boots", "0 left"]
                } else if rows == 1 {
                    &["YOU", "−1 Bell circlet", "0 left"]
                } else if rows == 2 {
                    &["BREEDING HOUSE", "Fern snail №1", "Lamp louse №6"]
                } else {
                    &["−16 Brass", "−2 Iron ore", "−1 Fern polish"]
                };
                for &text in expected {
                    assert!(texts.iter().any(|s| s == text), "{text} {texts:?}");
                }
            }
        }
    }
    b.p.real_time = paid + 0.4;
    b.p.controls = Default::default();
}

#[test]
fn bag_receipts_keep_the_pond_and_categories_free_during_the_whole_return() {
    use Panel::*;
    for input in ["key", "pointer", "pad"] {
        let mut b = load_stock("gear-bag");
        choose_loose(&mut b, "brook");
        b.key("E");
        let i = gear_index(&b, Hero, "bellcap");
        tile(&mut b, Select(i));
        b.key("E");
        b.key("Esc");
        let paid = b.p.game.clone();
        assert_eq!(selected_loose(&b), "brook");
        bag_receipt(&mut b, 1);
        match input {
            "key" => b.key("P"),
            "pointer" => tile(&mut b, Action::WalkPond),
            _ => {
                b.p.controls.pad = true;
                b.p.controls.enter();
                b.p.controls.restore = Some(Action::WalkPond);
                let mut pad = device::PadInput::new();
                pad.paint(&mut b);
                assert_eq!(focused(&mut b), Some(Action::WalkPond));
                for held in [1., 1., 0.] {
                    pad.button(bevy::prelude::GamepadButton::South, held);
                    pad.paint(&mut b);
                    b.p.progress(0., b.p.game.time).unwrap();
                }
            }
        }
        assert_eq!(b.p.panel, World);
        assert!(b.p.walker.shore || b.p.cast_age.is_some());
        assert_eq!(b.p.game, paid);
    }
    let mut b = Bench::new();
    let mut w = Walk::start(&b.p.data, 7);
    w.full().unwrap();
    b.load(w.stops["case"].clone());
    b.p.go(Case);
    for k in ["Q", "1", "Q", "6", "Q", "E", "E", "I"] {
        b.key(k);
    }
    assert_eq!(b.p.panel, Stores);
    let paid = b.p.game.clone();
    bag_receipt(&mut b, 2);
    b.key("Esc");
    assert_eq!(b.p.panel, Book);
    assert_eq!(b.p.game, paid);
}

#[test]
fn a_fast_second_equip_keeps_both_debits_above_the_category_row() {
    let mut b = load_stock("gear-bag");
    choose_loose(&mut b, "brook");
    b.key("E");
    for key in ["bellcap", "greaves"] {
        let i = gear_index(&b, Hero, key);
        tile(&mut b, Select(i));
        b.key("E");
        b.p.real_time += 0.16;
    }
    b.key("Esc");
    assert_eq!(b.p.panel, Stores);
    assert_eq!(b.p.payments.len(), 2);
    assert_eq!(selected_loose(&b), "brook");
    let paid = b.p.game.clone();
    bag_receipt(&mut b, 1);
    assert_eq!(b.p.game, paid);
}

#[test]
fn three_workbench_materials_fit_above_the_bag() {
    let mut b = load_stock("gear-bag");
    b.p.game.buildings.insert(Project::Stall);
    b.p.game.sela_due = false;
    for (key, count) in [("brass", 22), ("polish", 2), ("ore", 3)] {
        b.p.game.store.insert(key.into(), count);
    }
    b.p.go(Panel::Craft);
    b.p.perform(Action::Do(Cmd::Craft("blade".into()))).unwrap();
    b.key("I");
    assert_eq!(b.p.panel, Stores);
    assert_eq!(b.p.payments.last().unwrap().debits.len(), 3);
    bag_receipt(&mut b, 3);
}

#[test]
fn spending_a_gear_row_in_the_workshop_keeps_the_bag_button_on_back() {
    use bevy::prelude::GamepadButton::{East, South};
    use first_light::content::LootKind::{Material, Ore};

    let mut b = Bench::new();
    let mut walk = Walk::start(&b.p.data, 7);
    walk.full().unwrap();
    let mut game = walk.stops["venn"].clone();
    drop(walk);
    for (id, n) in [("ore", 2), ("polish", 1), ("herb", 4), ("brass", 80)] {
        game.store.insert(id.into(), n);
    }
    game.validate(&b.p.data).unwrap();
    let traveller = Person::Nella;
    for (kind, item, recipe) in [(Material, "herb", "polish"), (Ore, "ore", "blade")] {
        for controller in [false, true] {
            b.p.controls = Default::default();
            b.load(game.clone());
            b.p.go(Gear(traveller));
            b.p.filter = Some(kind);
            b.p.selected = gear_index(&b, traveller, item);
            let mut pad = device::PadInput::new();
            let mut press = |b: &mut Bench, input| {
                for value in [1., 0.] {
                    pad.button(input, value);
                    pad.paint(b);
                    b.p.progress(0., b.p.game.time).unwrap();
                }
            };
            if controller {
                pad_click(&mut b, Action::Inventory);
            } else {
                b.key("I");
            }
            assert_eq!(b.p.panel, Stores);
            pad_click(&mut b, Action::Filter(Some(kind)));
            let i =
                b.p.bag_rows()
                    .items
                    .iter()
                    .position(|v| v.0 == item)
                    .unwrap();
            pad_click(&mut b, Select(i));
            let work = preview(&mut b, "E");
            pad_click(&mut b, work);
            assert_eq!(b.p.panel, Panel::Craft);
            let i =
                b.p.work_recipes()
                    .iter()
                    .position(|v| *v == recipe)
                    .unwrap();
            pad_click(&mut b, Select(i));
            pad_click(&mut b, Action::Do(Cmd::Craft(recipe.into())));
            let committed = b.p.game.clone();
            assert_eq!(committed.amount(item), 0);
            for panel in [Stores, Gear(traveller)] {
                if controller {
                    press(&mut b, East);
                } else {
                    b.p.controls.mouse_mode();
                    b.key("Esc");
                }
                assert_eq!(b.p.panel, panel);
            }
            assert_eq!(b.p.filter, (kind == Material).then_some(Material));
            assert_eq!(preview(&mut b, "I"), Action::Inventory);
            assert_eq!(focused(&mut b), Some(Action::Inventory));
            if controller {
                press(&mut b, South);
            } else {
                b.key("Enter");
            }
            assert_eq!(b.p.panel, Stores);
            assert_eq!(b.p.game, committed);
        }
    }
}

#[test]
fn returning_from_craft_keeps_only_the_same_bag_command() {
    use bevy::prelude::GamepadButton::{East, South};
    use first_light::content::LootKind::Material;

    let mut b = Bench::new();
    let mut w = Walk::start(&b.p.data, 7);
    w.full().unwrap();
    let g = w.stops["venn"].clone();
    drop(w);
    let mut pad = device::PadInput::new();
    let workbench = Action::Go(Panel::Craft);
    for filtered in [true, false] {
        for controller in [false, true] {
            b.p.controls = Default::default();
            b.load(g.clone());
            b.key("I");
            if filtered {
                tile(&mut b, Action::Filter(Some(Material)));
            }
            choose_loose(&mut b, "polish");
            assert_eq!(preview(&mut b, "E"), workbench);
            if controller {
                pad_click(&mut b, workbench.clone());
            } else {
                b.key("E");
            }
            let mut press = |b: &mut Bench, key| {
                for value in [1., 0.] {
                    pad.button(key, value);
                    pad.paint(b);
                    b.p.progress(0., b.p.game.time).unwrap();
                }
            };
            for _ in 0..g.amount("polish") {
                let i =
                    b.p.work_recipes()
                        .iter()
                        .position(|r| *r == "blade")
                        .unwrap();
                if controller {
                    pad_click(&mut b, Select(i));
                    pad_click(&mut b, Action::Do(Cmd::Craft("blade".into())));
                } else {
                    b.key(digit(i));
                    b.key("E");
                }
            }
            let committed = b.p.game.clone();
            assert_eq!(committed.amount("polish"), 0);
            if controller {
                press(&mut b, East);
            } else {
                b.key("Esc");
            }
            assert_eq!(b.p.panel, Stores);
            let next = preview(&mut b, "E");
            if filtered {
                assert_eq!(selected_loose(&b), "wax");
                assert_eq!(next, workbench);
                assert_eq!(focused(&mut b), Some(workbench.clone()));
                if controller {
                    press(&mut b, South);
                } else {
                    b.key("Enter");
                }
                assert_eq!(b.p.panel, Panel::Craft);
            } else {
                // A new blade sorts ahead of the spent stack. The mint now at
                // that index opens a particular recipe instead of the list.
                assert_eq!(selected_loose(&b), "herb");
                assert!(matches!(next, OpenAt(Panel::Craft, _)));
                let row = b.p.selected;
                assert_eq!(focused(&mut b), controller.then_some(Select(row)));
                if controller {
                    press(&mut b, South);
                }
                assert_eq!(b.p.panel, Stores);
            }
            assert_eq!(b.p.game, committed);
        }
    }
}

#[test]
fn stock_links_survive_a_device_change_on_back() {
    use first_light::content::LootKind::Material;

    let mut b = Bench::new();
    let mut walk = Walk::start(&b.p.data, 7);
    walk.full().unwrap();
    let game = walk.stops["venn"].clone();
    drop(walk);
    let who = Person::Nella;
    for (caller, key, action, next) in [
        (Gear(who), "I", Action::Inventory, Stores),
        (Gear(who), "E", Action::Go(Stores), Stores),
        (Stores, "E", Action::Go(Panel::Craft), Panel::Craft),
    ] {
        for (pad_in, pad_out) in [(true, false), (true, true), (false, true)] {
            b.p.controls = Default::default();
            b.load(game.clone());
            b.p.go(caller.clone());
            b.p.filter = Some(Material);
            b.p.selected = if caller == Stores {
                b.p.bag_rows()
                    .items
                    .iter()
                    .position(|r| r.0 == "polish")
                    .unwrap()
            } else {
                gear_index(&b, who, "polish")
            };
            assert_eq!(preview(&mut b, key), action);
            if pad_in {
                pad_click(&mut b, action.clone());
            } else {
                b.key(key);
            }
            assert_eq!(b.p.panel, next);
            b.p.game.store.remove("polish");
            let committed = b.p.game.clone();
            if pad_out {
                tap_pad(&mut b, "Esc");
            } else {
                b.p.controls.mouse_mode();
                b.key("Esc");
            }
            assert_eq!(b.p.panel, caller);
            assert_eq!(focused(&mut b), Some(action.clone()));
            b.p.controls.mouse_mode();
            b.key("Enter");
            assert_eq!(b.p.panel, next);
            assert_eq!(b.p.game, committed);
        }
    }
}

#[test]
fn gear_enter_follows_an_explicit_sort_and_rejects_a_replaced_link() {
    use first_light::content::LootKind::Material;

    let mut b = Bench::new();
    let mut walk = Walk::start(&b.p.data, 7);
    walk.full().unwrap();
    let game = walk.stops["venn"].clone();
    drop(walk);
    let who = Person::Nella;
    for sort in [true, false] {
        b.p.controls = Default::default();
        b.load(game.clone());
        b.p.go(Gear(who));
        b.p.bag_sorted = false;
        b.p.filter = Some(Material);
        b.p.selected = gear_index(&b, who, "polish");
        b.key("E");
        tap_pad(&mut b, "Esc");
        assert_eq!(focused(&mut b), Some(Action::Go(Stores)));
        if sort {
            let rows = b.paint(vec![]);
            b.p.controls
                .snap_to(rows.iter().find(|t| t.2 == Action::SortBag).unwrap());
            assert_eq!(focused(&mut b), Some(Action::SortBag));
            b.p.controls.mouse_mode();
            b.key("Enter");
            assert!(b.p.bag_sorted);
        } else {
            // A layout replacement after the return must not inherit Enter.
            b.p.filter = None;
            b.p.selected = gear_index(&b, who, "lens");
            b.p.controls.mouse_mode();
            let events = [true, false].map(|pressed| Event::Key {
                key: Key::Enter,
                physical_key: Some(Key::Enter),
                pressed,
                repeat: false,
                modifiers: Default::default(),
            });
            let rows = b.paint(events.into());
            assert!(rows.iter().any(
                |(_, k, a)| k == "E" && matches!(a, Action::Do(Cmd::Remove(Person::Nella, _)))
            ));
            assert_eq!(b.p.pending, None);
        }
        assert_eq!(b.p.panel, Gear(who));
        assert_eq!(b.p.game, game);
    }
}
