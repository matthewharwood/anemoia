//! Bevy's real exit systems, with a real Windows sharing violation on a disposable journey.
use super::*;
use bevy::window::{ClosingWindow, ExitSystems, PrimaryWindow, WindowCloseRequested, WindowPlugin};
use std::{fs, os::windows::fs::OpenOptionsExt};

fn journey_dir(root: &std::path::Path, now: SystemTime) -> PathBuf {
    use std::sync::atomic::{AtomicU64, Ordering};
    // Parallel tests can see exactly the same Windows clock reading.
    static NEXT: AtomicU64 = AtomicU64::new(0);
    root.join("scratch").join(format!(
        "close-{}-{}-{}",
        std::process::id(),
        now.duration_since(UNIX_EPOCH).unwrap().as_nanos(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ))
}

#[test]
fn simultaneous_close_checks_use_distinct_journeys() {
    let root = std::path::Path::new("test");
    let tick = SystemTime::now();
    assert_ne!(journey_dir(root, tick), journey_dir(root, tick));
}

fn desktop() -> (App, Entity, PathBuf) {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let dir = journey_dir(&root, SystemTime::now());
    fs::create_dir_all(dir.parent().unwrap()).unwrap();
    fs::create_dir(&dir).unwrap();
    let data = Data::bundled().unwrap();
    let game = Game::new(&data, 43, 100);
    let play = Play::new(data, game, root.join("content"), None);
    let mut app = App::new();
    app.add_plugins(WindowPlugin {
        close_when_requested: false,
        ..default()
    })
    .insert_resource(play)
    .add_systems(Last, save_on_close.before(ExitSystems));
    app.update();
    let w = app.world_mut();
    let primary = w
        .query_filtered::<Entity, With<PrimaryWindow>>()
        .single(w)
        .unwrap();
    (app, primary, dir)
}

fn dirty_journey(app: &mut App, dir: &std::path::Path) -> (PathBuf, Vec<u8>, fs::File) {
    let file = dir.join("test.ron");
    let mut p = app.world_mut().resource_mut::<Play>();
    p.game.save(&file).unwrap();
    let bytes = fs::read(&file).unwrap();
    let lock = fs::OpenOptions::new()
        .read(true)
        .share_mode(1)
        .open(&file)
        .unwrap();
    p.file = Some(file.clone());
    p.game.time += 20;
    p.dirty = true;
    (file, bytes, lock)
}

fn request(app: &mut App, window: Entity) {
    app.world_mut()
        .write_message(WindowCloseRequested { window });
}
fn close(app: &mut App, window: Entity) {
    request(app, window);
    app.update();
    app.update();
}

#[test]
fn denied_close_preserves_journey_and_retries_on_either_exit() {
    for menu in [false, true] {
        for repeated in [false, true] {
            let (mut a, main, dir) = desktop();
            let (file, prior, lock) = dirty_journey(&mut a, &dir);
            for _ in 0..if repeated { 4 } else { 1 } {
                if menu {
                    a.world_mut()
                        .resource_mut::<Play>()
                        .perform(Action::Quit)
                        .unwrap();
                } else {
                    if repeated {
                        request(&mut a, main);
                    }
                    close(&mut a, main);
                }
                let p = a.world().resource::<Play>();
                assert!(!p.quit && p.dirty && p.warning.contains("try closing again"));
                assert!(!p.warning.contains("test.ron"));
                let message = p.warning.clone();
                a.world_mut().resource_mut::<Play>().save();
                let p = a.world().resource::<Play>();
                assert_eq!(
                    p.warning, message,
                    "an autosave must keep the retry guidance"
                );
                assert!(a.should_exit().is_none() && a.world().get::<Window>(main).is_some());
                assert!(a.world().get::<ClosingWindow>(main).is_none());
                assert_eq!(fs::read(&file).unwrap(), prior);
                assert_eq!(Game::load(&p.data, &file).unwrap().time, 100);
                assert_eq!(p.game.time, 120);
            }
            drop(lock);
            // A veto does not leave a latent close request waiting for unlock.
            a.update();
            assert!(a.world().get::<Window>(main).is_some());
            if menu {
                a.world_mut()
                    .resource_mut::<Play>()
                    .perform(Action::Quit)
                    .unwrap();
                assert!(a.world().resource::<Play>().quit);
            } else {
                close(&mut a, main);
                assert!(a.should_exit().is_some());
            }
            let p = a.world().resource::<Play>();
            assert!(!p.dirty && p.warning.is_empty());
            assert_eq!(Game::load(&p.data, &file).unwrap(), p.game);
        }
    }
}

#[test]
fn close_checks_the_final_frame_and_ignores_auxiliary_windows() {
    for blocked in [false, true] {
        let (mut a, main, dir) = desktop();
        let (file, prior, lock) = dirty_journey(&mut a, &dir);
        let other = a.world_mut().spawn(Window::default()).id();
        close(&mut a, other);
        assert!(a.world().get::<Window>(other).is_none());
        assert!(a.world().resource::<Play>().warning.is_empty());
        let mut lock = Some(lock);
        if !blocked {
            drop(lock.take());
        }
        a.world_mut().resource_mut::<Play>().dirty = false;
        request(&mut a, main);
        a.update();
        assert!(a.world().get::<ClosingWindow>(main).is_some());
        a.world_mut().resource_mut::<Play>().dirty = true;
        a.update();
        assert_eq!(a.should_exit().is_none(), blocked);
        if blocked {
            assert!(a.world().get::<Window>(main).is_some());
            assert!(a.world().get::<ClosingWindow>(main).is_none());
            assert_eq!(fs::read(&file).unwrap(), prior);
            drop(lock);
            close(&mut a, main);
        }
        let p = a.world().resource::<Play>();
        assert!(a.should_exit().is_some());
        assert_eq!(Game::load(&p.data, &file).unwrap(), p.game);
    }
}

#[test]
fn title_and_clean_close_do_not_create_or_rewrite_a_journey() {
    let (mut a, main, dir) = desktop();
    let data = Data::bundled().unwrap();
    let shelf = crate::visits::Shelf::read(&data, &dir, "visit", Some(43)).unwrap();
    a.insert_resource(Play::title(
        data,
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("content"),
        shelf,
    ));
    close(&mut a, main);
    assert!(a.should_exit().is_some());
    assert_eq!(fs::read_dir(&dir).unwrap().count(), 0);
    for dirty in [false, true] {
        let (mut a, main, dir) = desktop();
        let (file, prior, lock) = dirty_journey(&mut a, &dir);
        a.world_mut().resource_mut::<Play>().dirty = dirty;
        if dirty {
            drop(lock);
        }
        close(&mut a, main);
        assert!(a.should_exit().is_some());
        assert_eq!(fs::read(&file).unwrap() == prior, !dirty);
        assert_eq!(
            Game::load(&a.world().resource::<Play>().data, &file)
                .unwrap()
                .time,
            if dirty { 120 } else { 100 }
        );
    }
}
