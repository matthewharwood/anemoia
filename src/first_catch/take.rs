//! Skeletal keys only. Each root is in grove space, all the other
//! channels stay in the coordinate system of their glTF parent.
use super::{MODELS, path};
use anemoia::{
    author,
    collection::{Action, Lesson},
};
use bevy::prelude::*;
use serde::Deserialize;
use std::{collections::HashMap, fs};

#[derive(Deserialize)]
pub struct Channel {
    pub id: String,
    pub key: String,
    first: usize,
    start: usize,
    last: usize,
}
#[derive(Deserialize)]
pub struct Line {
    pub actor: String,
    pub text: String,
    pub duration: f32,
    pub jaw: Vec<u8>,
    pub shape: Vec<u8>,
}
#[derive(Deserialize)]
pub struct Cue {
    pub name: String,
    pub at: f32,
    pub level: f32,
    pub speed: f32,
}
#[derive(Deserialize)]
pub struct Marker {
    pub at: f32,
    event: String,
}
impl Marker {
    pub fn action(&self) -> Option<Action> {
        match self.event.as_str() {
            "greet" => Some(Action::Greet),
            "jar" => Some(Action::Jar),
            "settled" => Some(Action::Settled),
            "pocket" => Some(Action::Pocket),
            "butterfly" => Some(Action::Butterfly),
            "collector" => Some(Action::Collector),
            "gift" => Some(Action::Gift),
            _ => None,
        }
    }
}

#[derive(Deserialize)]
pub struct Take {
    fps: f32,
    frames: usize,
    pub tracks: Vec<Channel>,
    pub gate: f32,
    pub cues: Vec<Cue>,
    pub record: Vec<Marker>,
    #[serde(skip)]
    pub speech: Vec<Line>,
    #[serde(skip)]
    samples: Vec<f32>,
    #[serde(skip)]
    roots: HashMap<String, usize>,
    #[serde(skip)]
    soil: Vec<u8>,
}
impl Take {
    pub fn load() -> Result<Self, String> {
        let read = |file: &str| {
            fs::read(author::assets_root().join(path(file)))
                .map_err(|e| format!("First Catch · {file} · {e}"))
        };
        let mut take: Take =
            serde_json::from_slice(&read("FirstCatch.json")?).map_err(|e| e.to_string())?;
        take.speech = serde_json::from_slice(&read("speech.json")?).map_err(|e| e.to_string())?;
        let packed = read("FirstCatch.bin")?;
        take.samples = packed
            .as_chunks()
            .0
            .iter()
            .copied()
            .map(f32::from_le_bytes)
            .collect();
        take.soil = read("Grove.rgba")?
            .as_chunks::<4>()
            .0
            .iter()
            .map(|p| p[0])
            .collect();
        if take.soil.len() != 925 * 925
            || take.frames < 2
            || take.fps != 30.
            || take.speech.len() != 7
            || take.record.len() != 10
            || !take.samples.iter().all(|v| v.is_finite())
        {
            return Err("Incomplete First Catch recording".to_owned());
        }
        let mut end = 0;
        for (i, c) in take.tracks.iter().enumerate() {
            if c.first != end || c.last >= take.frames || c.last < c.start {
                return Err(format!("Bad channel · {} {}", c.id, c.key));
            }
            end += 11 * (1 + c.last - c.start);
            if c.key == "@" {
                take.roots.insert(c.id.clone(), i);
            }
        }
        let mut state = Lesson::Waiting;
        for marker in &take.record {
            let action = marker.action().ok_or("Unrecognized Grove action")?;
            state = state.advance(action);
        }
        if !take.roots.contains_key("Eye")
            || MODELS.iter().any(|(id, _)| !take.roots.contains_key(*id))
            || end != take.samples.len()
            || state != Lesson::Complete
        {
            return Err("The lesson needs all of its actors and actions".into());
        }
        Ok(take)
    }
    pub fn duration(&self) -> f32 {
        (self.frames - 1) as f32 / self.fps
    }
    pub fn mark(&self, stage: Lesson) -> f32 {
        if stage == Lesson::Waiting {
            0.
        } else {
            self.record[stage as usize - 1].at
        }
    }
    pub fn phase(&self, t: f32) -> Lesson {
        self.record
            .iter()
            .take_while(|m| m.at <= t)
            .fold(Lesson::Waiting, |s, m| s.advance(m.action().unwrap()))
    }
    pub fn root(&self, id: &str, t: f32) -> Transform {
        self.pose(self.roots[id], t).0
    }
    pub fn pose(&self, index: usize, seconds: f32) -> (Transform, bool) {
        let c = &self.tracks[index];
        let f = (self.fps * seconds).clamp(c.start as f32, c.last as f32);
        let low = f as usize;
        let get = |i| {
            let start = c.first + 11 * (i - c.start);
            let p: &[f32] = &self.samples[start..start + 11];
            (
                Transform {
                    translation: Vec3::from_slice(p),
                    rotation: Quat::from_xyzw(p[3], p[4], p[5], p[6]).normalize(),
                    scale: Vec3::from_slice(&p[7..]),
                },
                p[10] > 0.5,
            )
        };
        let (a, show) = get(low);
        let factor = f.fract();
        if factor < 1e-5 || low == c.last {
            return (a, show);
        }
        let (b, visible) = get(low + 1);
        (
            blend(&a, &b, factor),
            if factor >= 0.5 { visible } else { show },
        )
    }
    pub fn ground(&self, p: Vec2) -> f32 {
        let v = ((p + Vec2::splat(22.)) * 21.).clamp(Vec2::ZERO, Vec2::splat(923.999));
        let i = v.y as usize * 925 + v.x as usize;
        let lerp = |k: usize| (self.soil[k] as f32).lerp(self.soil[k + 1] as f32, v.x.fract());
        lerp(i).lerp(lerp(i + 925), v.y.fract()) / 127.5 - 0.25
    }
}
pub fn blend(a: &Transform, b: &Transform, k: f32) -> Transform {
    Transform {
        translation: a.translation.lerp(b.translation, k),
        rotation: a.rotation.slerp(b.rotation, k),
        scale: a.scale.lerp(b.scale, k),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn continuity_of_the_grove_take() {
        let t = Take::load().unwrap();
        let mut prior = t.root("Eye", 0.);
        assert_eq!(t.phase(t.duration()), Lesson::Complete);
        for n in 0..t.frames {
            let s = n as f32 / t.fps;
            let eye = t.root("Eye", s);
            assert!(prior.translation.distance(eye.translation) < 0.075);
            assert!(prior.rotation.angle_between(eye.rotation) < 0.12);
            assert!(eye.scale.min_element() > 0.);
            if t.phase(s) == Lesson::Equipped {
                assert!(!t.pose(t.roots["Rose"], s).1)
            }
            // While the rim is going over the wings, the insect is outside.
            // From the moment it has settled inside it stays near the centre.
            if s >= 69.80 {
                assert!(
                    t.root("Rose", s)
                        .translation
                        .distance(t.root("Copper", s).translation)
                        < 0.017
                );
            }
            prior = eye;
        }
    }
}
