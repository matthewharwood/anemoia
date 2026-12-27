//! Exercise real editing transactions against a disposable document.
use super::*;
use bevy::render::view::screenshot::{Screenshot, save_to_disk};

#[derive(Default)]
pub(super) struct Check {
    frame: usize,
    start: Option<Instant>,
    extra: Option<CardId>,
    original: Option<Source>,
}
pub(super) fn exercise(
    mut cmd: Commands,
    run: Res<Run>,
    mut studio: ResMut<Studio>,
    mut game: ResMut<Game>,
    mut check: Local<Check>,
    mut exit: MessageWriter<AppExit>,
    window: Single<Entity, With<Window>>,
) {
    let age = check.start.get_or_insert_with(Instant::now).elapsed();
    assert!(
        age.as_secs() < 100,
        "Editor stalled on frame {}",
        check.frame
    );
    assert!(game.error.is_empty(), "{}", game.error);
    if !game.ready() {
        return;
    }
    let ed = &mut *studio;
    check.frame += 1;
    let mut shot = |name: &str| {
        cmd.spawn(Screenshot::primary_window())
            .observe(save_to_disk(format!("captures/studio-{name}.png")));
    };
    match check.frame {
        36 => shot("stack"),
        42 => {
            ed.switch(Tab::Floor);
            ed.atlas.ghost = true;
        }
        62 => shot("floor"),
        68 => {
            ed.switch(Tab::Layout);
            ed.item = Item::Exit(1);
        }
        94 => shot("layout"),
        100 => {
            ed.trial.item = "Viewing glass".into();
            ed.switch(Tab::Scene);
            ed.load(&mut game, false);
        }
        147 => shot("scene"),
        157 => {
            ed.switch(Tab::Floor);
            check.original = Some(ed.source.clone());
            ed.path = std::env::temp_dir().join(format!("anemoia-{}.ron", CardId::new_v4()));
            ed.saved = None;
            ed.create(false);
            check.extra = Some(ed.selected);
            let mut c = ed.card().clone();
            c.name = "Fourth card".into();
            c.bounds = Bounds {
                min: [-4., -6.],
                max: [4., 6.],
            };
            c.scene = Setting::Studio;
            ed.modify(c);
            ed.add(Item::Prop(0), [0., -2.]);
            ed.add(Item::Hotspot(0), [0., -1.5]);
            ed.add(Item::Entry(0), [-2., 1.]);
            ed.add(Item::Exit(0), [-2., -4.]);
            assert!(!ed.diagnostics.is_empty());
            let other = ed.source.start.card;
            ed.picking = Some(0);
            ed.switch(Tab::Stack);
            ed.select(other);
            assert_eq!(ed.card().exits[0].to, ed.source.start);
            assert!(ed.diagnostics.is_empty());
            ed.switch(Tab::Floor);
            let mut city = ed.find(other).unwrap().clone();
            let door = Exit::new("Fourth card", [0., 1.35, 0.], ed.card().destination());
            city.exits.push(door);
            assert!(ed.put(city));
            ed.changed();
            ed.undo(false);
            assert!(ed.chart.disconnected.contains(&ed.selected));
            ed.undo(true);
            assert!(!ed.chart.disconnected.contains(&ed.selected));
            if std::env::var_os("ANEMOIA_TEST_IMPORTS").is_some() {
                let root = author::assets_root();
                assert!(root.join(".disposable").is_file());
                ed.item = Item::Prop(0);
                ed.import(&root.join("cards/lens.glb")).unwrap();
                assert!(
                    matches!(&ed.card().props[0].asset,Kind::Glb(p) if p.starts_with("imports/")&&root.join(p).is_file())
                );
                ed.item = Item::Card;
                ed.import(&root.join("sounds/window.ogg")).unwrap();
                assert!(
                    matches!(&ed.card().props[1].asset,Kind::Sound{path,..} if path.starts_with("imports/")&&root.join(path).is_file())
                );
                println!("PASS · imported and assigned local GLB and Ogg assets");
            }
            cmd.write_message(WindowCloseRequested { window: *window });
        }
        164 => {
            assert!(ed.ask_close);
            ed.ask_close = false;
            println!("PASS · intercepted close request with unsaved changes");
            ed.save().unwrap();
            let disk: Source = author::read(&ed.path).unwrap();
            assert_eq!(ed.source, disk);
            ed.source = disk;
            ed.refresh();
            ed.item = Item::Card;
        }
        178 => shot("fourth"),
        192 => ed.load(&mut game, true),
        236 => {
            assert_eq!(game.current(), check.extra);
            shot("sandbox");
        }
        252 => {
            assert_eq!(game.page, Page::Play);
            ed.select(ed.source.start.card);
            ed.load(&mut game, false);
        }
        269 => {
            assert_eq!(
                &author::read::<Source>(&run.world_path()).unwrap(),
                check.original.as_ref().unwrap()
            );
            std::fs::remove_file(&ed.path).unwrap();
            println!(
                "PASS · fourth card created, linked, undone, redone, saved, reloaded and played. Campaign and source unchanged."
            );
            exit.write(AppExit::Success);
        }
        _ => {}
    }
}
