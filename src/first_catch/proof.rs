//! A separate preview mode. Never opens or writes the player's campaign.
use super::{Encounter, Lesson};
use bevy::{
    prelude::*,
    render::view::screenshot::{Screenshot, save_to_disk},
};
pub(super) const SHOT: [f32; 14] = [
    0., 3.93, 9.4, 30.5, 33.8, 36.75, 39.22, 47.2, 53.12, 57.29, 69.08, 70.82, 84.27, 91.64,
];
pub(super) fn check(
    panel: Res<crate::camera::Panel>,
    mut set: Single<&mut Encounter>,
    mut frame: Local<usize>,
    pending: Query<(), With<Screenshot>>,
    mut cmd: Commands,
    mut exit: MessageWriter<AppExit>,
) {
    let n = set.play.proof;
    *frame += 1;
    if n >= SHOT.len() {
        // Readbacks can finish out of order, especially during another
        // render. Bevy despawns each request after its save callback.
        assert!(*frame < 1200, "Timed out saving native screenshots");
        if pending.is_empty() {
            assert_eq!(set.play.phase, Lesson::Complete);
            assert_eq!(set.rig.count().0 + 1, set.take.tracks.len());
            assert!(set.rig.count().1 > 30);
            info!(
                "First Catch native tour finished with {} proof frames",
                SHOT.len()
            );
            exit.write(AppExit::Success);
        }
        return;
    }
    let warm = if n == 0 { 54 } else { 14 };
    if *frame == warm {
        let dir = "captures/first-catch";
        std::fs::create_dir_all(dir).expect("capture directory");
        info!(
            "First Catch · {n:02} {:.2} s · {:?}",
            set.play.t, set.play.phase
        );
        cmd.spawn(Screenshot::image(panel.0.clone()))
            .observe(save_to_disk(format!("{dir}/{n:02}.png")));
    }
    if *frame >= warm + 4 {
        set.play.proof += 1;
        *frame = 0;
    }
}
