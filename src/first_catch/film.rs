//! Frame-accurate native playback through the normal 3D renderer. Keep a
//! bounded number of offscreen readbacks in flight. Each readback carries
//! its own sequence number because GPU completions can arrive out of order.
use super::{Encounter, runtime};
use crate::camera::Panel;
use bevy::{
    prelude::*,
    render::view::screenshot::{Screenshot, ScreenshotCaptured},
    time::TimeUpdateStrategy,
};
use std::{
    collections::BTreeMap,
    io::Write,
    path::PathBuf,
    process::{Child, Command, Stdio},
    time::Duration,
};

pub(super) const FPS: usize = 60;
const WARM: usize = 96;
#[derive(Resource)]
struct Recorder {
    tick: usize,
    next: usize,
    snapshots: BTreeMap<usize, Vec<u8>>,
    child: Child,
    path: PathBuf,
}
impl Recorder {
    fn receive(&mut self, index: usize, data: &Image) {
        assert_eq!(data.width(), 1920);
        assert_eq!(data.height(), 1200);
        let bytes = data.data.as_ref().expect("Offscreen colour");
        assert_eq!(bytes.len(), 1920 * 1200 * 4);
        assert!(
            index >= self.next && self.snapshots.insert(index, bytes.clone()).is_none(),
            "Duplicate callback"
        );
        while let Some(rgba) = self.snapshots.remove(&self.next) {
            self.child
                .stdin
                .as_mut()
                .expect("Video pipe")
                .write_all(&rgba)
                .expect("Writing native frame");
            self.next += 1;
            if self.next.is_multiple_of(FPS * 5) {
                println!("Bevy · {} frames · {} s", self.next, self.next / FPS);
            }
        }
        assert!(
            self.snapshots.len() < 20,
            "Missing readback at frame {}",
            self.next
        );
    }
}
pub(super) fn install(app: &mut App, path: PathBuf) {
    assert!(
        !path.exists(),
        "Choose a new destination for the native recording"
    );
    let child = Command::new("ffmpeg")
        .args([
            "-hide_banner",
            "-nostdin",
            "-loglevel",
            "warning",
            "-n",
            "-f",
            "rawvideo",
            "-pix_fmt",
            "rgba",
            "-s",
            "1920x1200",
            "-framerate",
            "60",
            "-i",
            "pipe:0",
            "-vf",
            "scale=out_color_matrix=bt709:out_range=tv,format=yuv420p",
            "-c:v",
            "libx264",
            "-preset",
            "medium",
            "-threads",
            "8",
            "-crf",
            "15",
            "-g",
            "120",
            "-colorspace",
            "bt709",
            "-color_primaries",
            "bt709",
            "-color_trc",
            "iec61966-2-1",
            "-movflags",
            "+faststart",
            "-an",
        ])
        .arg(&path)
        .stdin(Stdio::piped())
        .spawn()
        .expect("ffmpeg is required for native capture");
    app.insert_resource(Recorder {
        tick: 0,
        next: 0,
        snapshots: BTreeMap::new(),
        child,
        path,
    })
    .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f64(
        1. / FPS as f64,
    )))
    .add_systems(
        Last,
        collect
            .run_if(runtime::free)
            .run_if(any_with_component::<Encounter>),
    );
}
fn collect(
    mut sink: ResMut<Recorder>,
    panel: Res<Panel>,
    mut cmd: Commands,
    mut set: Single<&mut Encounter>,
    mut exit: MessageWriter<AppExit>,
) {
    let length = (set.take.duration() * FPS as f32).round() as usize;
    let tick = sink.tick;
    sink.tick += 1;
    if tick < WARM {
        return;
    }
    let frame = tick - WARM;
    if frame < length {
        assert_eq!(frame, set.play.proof);
        cmd.spawn(Screenshot::image(panel.0.clone())).observe(
            move |ev: On<ScreenshotCaptured>, mut output: ResMut<Recorder>| {
                output.receive(frame, &ev.image);
            },
        );
        set.play.proof += 1;
    } else if sink.next == length {
        drop(sink.child.stdin.take());
        assert!(sink.child.wait().expect("Waiting for H.264").success());
        println!("Finished · {} frames · {}", sink.next, sink.path.display());
        exit.write(AppExit::Success);
    } else if frame > length + 240 {
        panic!("Incomplete callback after frame {}", sink.next);
    }
}
