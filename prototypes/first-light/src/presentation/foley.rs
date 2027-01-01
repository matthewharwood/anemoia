//! Short, original water and metal transients for the pond. They run on the
//! local Bevy mixer. Neither the machine volume nor a save is changed.
use super::{Play, Stage, pond};
use bevy::{
    audio::{AddAudioSource, ChannelCount, SampleRate, Source, Volume},
    prelude::*,
};
use std::{
    f32::consts::TAU,
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    },
    time::Duration,
};

const RATE: u32 = 24_000;
const FADE: usize = (RATE / 250) as usize; // 4 ms in the mixer, before device buffering
#[derive(Asset, TypePath, Clone)]
struct Sound {
    pcm: Arc<[f32]>,
    generation: Arc<AtomicUsize>,
}
struct Samples {
    clip: Sound,
    generation: usize,
    at: usize,
    remaining: usize,
}
impl Iterator for Samples {
    type Item = f32;
    fn next(&mut self) -> Option<f32> {
        let mut v = self.clip.pcm.get(self.at).copied()?;
        if self.clip.generation.load(Ordering::Relaxed) != self.generation {
            if self.at == 0 || self.remaining == 0 {
                return None;
            }
            self.remaining -= 1;
            v *= self.remaining as f32 / FADE as f32;
        }
        self.at += 1;
        Some(v)
    }
}
impl Source for Samples {
    fn current_span_len(&self) -> Option<usize> {
        None
    }
    fn channels(&self) -> ChannelCount {
        ChannelCount::new(1).unwrap()
    }
    fn sample_rate(&self) -> SampleRate {
        SampleRate::new(RATE).unwrap()
    }
    fn total_duration(&self) -> Option<Duration> {
        Some(Duration::from_secs_f64(
            self.clip.pcm.len() as f64 / f64::from(RATE),
        ))
    }
}
impl Decodable for Sound {
    type Decoder = Samples;
    fn decoder(&self) -> Samples {
        Samples {
            clip: self.clone(),
            generation: self.generation.load(Ordering::Relaxed),
            at: 0,
            remaining: FADE,
        }
    }
}
#[derive(Clone, Copy)]
enum Hit {
    Skip,
    Plunge,
    Cascade,
    Coins,
}
fn effect(hit: Hit) -> Sound {
    let rate = RATE as f32;
    let mut pcm = vec![0.; (RATE * 3 / 5) as usize];
    let mut seed = 0x52e0_1a51_u32;
    let mut random = || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        (seed >> 8) as f32 / 16_777_216.
    };
    let (drops, power) = match hit {
        Hit::Skip => (5, 0.44),
        Hit::Plunge => (13, 0.89),
        Hit::Cascade => (18, 0.69),
        Hit::Coins => (7, 0.45),
    };
    for i in 0..drops {
        let metal = matches!(hit, Hit::Coins);
        let delay = if i == 0 { 0. } else { random().powi(2) * 0.213 };
        let grain = if metal {
            1760. + random() * 1120.
        } else if i == 0 {
            231.
        } else {
            430. + random() * 1300.
        };
        let gain = if i == 0 {
            0.22
        } else {
            0.041 + random() * 0.022
        };
        let mut filtered = 0.;
        for (n, sample) in pcm
            .iter_mut()
            .skip((delay * rate) as usize)
            .take(9000)
            .enumerate()
        {
            let t = n as f32 / rate;
            let noise = random() * 2. - 1.;
            let phase = TAU * t * grain;
            let env = (t * 850.).min(1.) * (-t * (18. + grain * 0.009)).exp();
            let sound = if metal {
                phase.sin() + 0.4 * (phase * 1.427).sin() + noise * (-t * 330.).exp()
            } else {
                // A shrinking bubble rises in pitch. The short rush broadens
                // the contact, keeping the second splash distinct from the skip.
                filtered += (noise - filtered) * 0.31;
                (phase * (1. + t * 1.95)).sin() + filtered * 1.12
            };
            *sample += gain * power * sound * env;
        }
    }
    Sound {
        pcm: pcm.into(),
        generation: Default::default(),
    }
}

#[derive(Resource)]
struct Effects([Handle<Sound>; 4]);
pub(super) fn plugin(app: &mut App) {
    app.add_audio_source::<Sound>()
        .add_systems(
            Startup,
            |mut cmd: Commands, mut assets: ResMut<Assets<Sound>>| {
                cmd.insert_resource(Effects(
                    [Hit::Skip, Hit::Plunge, Hit::Cascade, Hit::Coins]
                        .map(|hit| assets.add(effect(hit))),
                ));
            },
        )
        .add_systems(Update, play.after(super::sync));
}
fn play(
    mut cmd: Commands,
    state: Res<Play>,
    (clips, assets): (Res<Effects>, Res<Assets<Sound>>),
    voices: Query<(Entity, &AudioPlayer<Sound>, Has<AudioSink>)>,
    mut previous: Local<f32>,
    root: Query<Entity, With<Stage>>,
    exercise: Option<Res<crate::exercise::Check>>,
) {
    let t = state.cast_age.unwrap_or(0.);
    let last = std::mem::replace(&mut *previous, t);
    if !state.water_sound
        || state.proof
        || t == 0.
        || state.panel != crate::desktop::Panel::Pond
        || state
            .game
            .pond
            .shore
            .as_ref()
            .is_some_and(|b| !b.accepted())
    {
        // Cancel pending players before Bevy can attach them. Sources already
        // in the mixer taper to zero, then DESPAWN cleans up their sinks.
        // A fresh decoder gets the new generation. Old tails never resume.
        for (id, player, started) in &voices {
            if !started {
                cmd.entity(id).despawn();
            } else if let Some(clip) = assets.get(&player.0) {
                clip.generation.fetch_add(1, Ordering::Relaxed);
            }
        }
        return;
    }
    if t <= last {
        return;
    }
    let Ok(parent) = root.single() else {
        return;
    };
    let (skip, sink) = pond::timing(state.game.pond.last.as_ref().map_or(state.arc, |r| r.arc));
    for (index, when) in [skip, sink, pond::BURST, pond::BANK - 0.27]
        .into_iter()
        .enumerate()
    {
        if index == 0
            && state
                .game
                .pond
                .shore
                .as_ref()
                .is_some_and(|b| b.drop || !first_light::ShoreCast::water(b.aim))
        {
            continue;
        }
        if last < when && when <= t {
            let level = if exercise.is_some() { 0. } else { 0.72 };
            cmd.spawn((
                ChildOf(parent),
                AudioPlayer(clips.0[index].clone()),
                PlaybackSettings::DESPAWN.with_volume(Volume::Linear(level)),
            ));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::desktop::{Action, Panel};
    use first_light::{Command, Data, ShoreCast, ThrowArc, scenario::Walk};

    #[test]
    fn pond_fade_does_not_resurrect_old_tails_or_start_an_unread_decoder() {
        for hit in [Hit::Skip, Hit::Plunge, Hit::Cascade, Hit::Coins] {
            let clip = effect(hit);
            let mut waiting = clip.decoder();
            let mut active = clip.decoder();
            let original = active.by_ref().take(1200).collect::<Vec<_>>();
            assert_eq!(original, clip.pcm[..1200]);
            clip.generation.fetch_add(1, Ordering::Relaxed);
            assert_eq!(waiting.next(), None);
            let fresh = clip.decoder();
            let tail = active.by_ref().collect::<Vec<_>>();
            assert_eq!(tail.len(), FADE);
            for (i, &sample) in tail.iter().enumerate() {
                let gain = (FADE - i - 1) as f32 / FADE as f32;
                assert_eq!(sample, clip.pcm[1200 + i] * gain);
            }
            assert_eq!(active.next(), None);
            assert_eq!(fresh.collect::<Vec<_>>(), clip.pcm.as_ref());
        }
    }

    #[test]
    fn muting_cancels_queued_pond_effects_without_catch_up() {
        // No audio plugin or output device. Only run the production scheduler.
        let data = Data::bundled().unwrap();
        let mut walk = Walk::start(&data, 7);
        walk.opening().unwrap();
        let game = walk.stops.remove("party").unwrap();
        drop(walk);
        let mut state = Play::new(data, game, "content".into(), None);
        state.go(Panel::Pond);
        let first = ShoreCast {
            items: state.wish_items(),
            aim: [0, 0],
            drop: false,
            arc: ThrowArc::Skip,
        };
        state.perform(Action::Do(Command::Launch(first))).unwrap();
        let mut clips = Assets::<Sound>::default();
        let effects = Effects(
            [Hit::Skip, Hit::Plunge, Hit::Cascade, Hit::Coins].map(|hit| clips.add(effect(hit))),
        );
        let mut app = App::new();
        app.insert_resource(state)
            .insert_resource(clips)
            .insert_resource(effects)
            .add_systems(Update, play);
        app.world_mut().spawn(Stage);
        let tick = |app: &mut App, age: f32, enabled: bool, panel: Panel| {
            {
                let mut play = app.world_mut().resource_mut::<Play>();
                play.panel = panel;
                play.cast_age = Some(age);
                if play.water_sound != enabled {
                    play.perform(Action::ToggleWater).unwrap();
                }
            }
            app.update();
            let w = app.world_mut();
            w.query::<&AudioPlayer<Sound>>().iter(w).count()
        };
        for age in [0.64, 0.94, pond::BURST, pond::BANK - 0.27] {
            assert_eq!(tick(&mut app, age - 0.01, false, Panel::Pond), 0);
            assert_eq!(tick(&mut app, age + 0.001, true, Panel::Pond), 1);
            assert_eq!(tick(&mut app, age + 0.002, false, Panel::Pond), 0);
            assert_eq!(tick(&mut app, age + 0.003, true, Panel::Pond), 0);
        }
        assert_eq!(tick(&mut app, 0., false, Panel::Pond), 0);
        assert_eq!(tick(&mut app, 1.5, false, Panel::Pond), 0);
        assert_eq!(tick(&mut app, 1.6, true, Panel::Pond), 0);
        assert_eq!(tick(&mut app, 2.4, true, Panel::Pond), 1);
        assert_eq!(tick(&mut app, 2.5, true, Panel::World), 0);
        assert_eq!(tick(&mut app, 3., true, Panel::Pond), 0);
        app.world_mut()
            .resource_mut::<Play>()
            .perform(Action::Do(Command::CollectShore))
            .unwrap();
        let start = |app: &mut App, aim| {
            let mut p = app.world_mut().resource_mut::<Play>();
            p.go(Panel::Pond);
            let cast = ShoreCast {
                items: p.wish_items(),
                aim,
                drop: false,
                arc: ThrowArc::Skip,
            };
            p.perform(Action::Do(Command::Launch(cast))).unwrap();
            app.update();
        };
        start(&mut app, [505, 350]);
        assert_eq!(tick(&mut app, 3., true, Panel::Pond), 0);
        app.world_mut()
            .resource_mut::<Play>()
            .perform(Action::Do(Command::CollectShore))
            .unwrap();
        start(&mut app, [132, 247]);
        assert_eq!(tick(&mut app, 0.8, true, Panel::Pond), 0);
        assert_eq!(tick(&mut app, 1., true, Panel::Pond), 1);
    }
    #[test]
    fn individual_water_effects_are_finite_bounded_and_fade_to_silence() {
        for hit in [Hit::Skip, Hit::Plunge, Hit::Cascade, Hit::Coins] {
            let frames: Vec<_> = effect(hit).decoder().collect();
            assert_eq!(frames.len(), 14_400);
            assert!(frames.iter().any(|a| a.abs() > 0.04));
            assert!(frames.iter().all(|a| a.is_finite() && a.abs() < 0.88));
            assert_eq!(frames.last().copied(), Some(0.));
        }
    }
}
