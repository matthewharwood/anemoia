//! The title is read-only. Each New Game and each continuation of a
//! pre-title visit gets its own file. Nothing ever saves into an import.
use first_light::{Data, Game, Result};
use std::{
    fs,
    io::{ErrorKind, Write},
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};

#[derive(Debug)]
pub struct Entry {
    pub name: String,
    pub summary: String,
    pub source: PathBuf,
    pub legacy: bool,
    pub readable: bool,
    modified: SystemTime,
}
#[derive(Debug)]
pub struct Shelf {
    pub dir: PathBuf,
    pub profile: String,
    pub entries: Vec<Entry>,
    seed: Option<u64>,
}
impl Shelf {
    pub fn read(c: &Data, dir: &Path, profile: &str, seed: Option<u64>) -> Result<Self> {
        let mut entries = Vec::new();
        let suffix = format!("-{profile}.ron");
        if dir.try_exists().map_err(|e| e.to_string())? {
            for item in fs::read_dir(dir).map_err(|e| e.to_string())? {
                let item = item.map_err(|e| e.to_string())?;
                if !item.file_type().map_err(|e| e.to_string())?.is_file() {
                    continue;
                }
                let source = item.path();
                let Some(key) = source
                    .file_name()
                    .and_then(|v| v.to_str())
                    .and_then(|s| s.strip_suffix(&suffix))
                else {
                    continue;
                };
                let (legacy, name) = match key {
                    "grove" => (true, "Lantern Ward · previous build".into()),
                    "wood" => (true, "Lantern Wood · previous build".into()),
                    "light" => (true, "First Light · previous build".into()),
                    _ => match key
                        .strip_prefix("dawn-")
                        .and_then(|s| s.parse::<u32>().ok())
                    {
                        Some(n) if n > 0 && key == format!("dawn-{n:04}") => {
                            (false, format!("Journey {n:02}"))
                        }
                        _ => continue,
                    },
                };
                let modified = item
                    .metadata()
                    .and_then(|m| m.modified())
                    .unwrap_or(UNIX_EPOCH);
                let (readable, summary) = match Game::load(c, &source) {
                    Ok(g) => {
                        let place = if g.reading {
                            "Return report"
                        } else if let Some(t) = &g.expedition {
                            &c.road.routes[&t.route].title
                        } else if g.trips == 0 {
                            "The Meadow"
                        } else {
                            &c.world.get(g.here()).unwrap().name
                        };
                        (
                            true,
                            format!(
                                "{place}    /    {} {}    /    {} brass",
                                g.trips,
                                if g.trips == 1 { "trip" } else { "trips" },
                                g.amount("brass")
                            ),
                        )
                    }
                    Err(_) => (false, "Cannot read this visit. Original preserved.".into()),
                };
                entries.push(Entry {
                    name,
                    source,
                    modified,
                    summary,
                    legacy,
                    readable,
                });
            }
        }
        entries.sort_by(|a, b| {
            b.readable
                .cmp(&a.readable)
                .then_with(|| b.modified.cmp(&a.modified))
                .then_with(|| b.source.cmp(&a.source))
        });
        Ok(Self {
            entries,
            dir: dir.into(),
            profile: profile.into(),
            seed,
        })
    }
    pub fn start(&self, c: &Data, index: Option<usize>) -> Result<(Game, PathBuf)> {
        let game = if let Some(index) = index {
            let entry = self.entries.get(index).ok_or("Choose a saved journey.")?;
            let g = Game::load(c, &entry.source)?;
            if !entry.legacy {
                return Ok((g, entry.source.clone()));
            }
            g
        } else {
            let seed = self.seed.unwrap_or_else(|| {
                SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .unwrap_or_default()
                    .as_nanos() as u64
            });
            Game::new(c, seed, crate::desktop::clock())
        };
        game.validate(c)?;
        let text = ron::ser::to_string_pretty(&game, ron::ser::PrettyConfig::new().depth_limit(6))
            .map_err(|e| e.to_string())?;
        fs::create_dir_all(&self.dir).map_err(|e| e.to_string())?;
        // Atomic reservation also handles two windows clicking New Game together.
        for i in 1..=u32::MAX {
            let path = self.dir.join(format!("dawn-{i:04}-{}.ron", self.profile));
            match fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&path)
            {
                Err(e) if e.kind() == ErrorKind::AlreadyExists => continue,
                Err(e) => return Err(format!("Cannot create a new journey. {e}")),
                Ok(mut file) => {
                    file.write_all(text.as_bytes())
                        .and_then(|_| file.sync_all())
                        .map_err(|e| e.to_string())?;
                    return Ok((game, path));
                }
            }
        }
        Err("No free journey numbers.".into())
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn interrupted_write_preserves_last_commit_and_skips_incomplete_reservations() {
        let c = Data::bundled().unwrap();
        let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("scratch")
            .join(format!(
                "slot-recovery-{}-{}",
                std::process::id(),
                SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .unwrap()
                    .as_nanos()
            ));
        let (mut live, path) = Shelf::read(&c, &dir, "visit", Some(87))
            .unwrap()
            .start(&c, None)
            .unwrap();
        live.apply(&c, first_light::Command::Delve(false)).unwrap();
        live.advance(&c, 137).unwrap();
        live.apply(&c, first_light::Command::Pause).unwrap();
        live.save(&path).unwrap();
        let committed = fs::read(&path).unwrap();
        // Model being interrupted both before the atomic rename of a
        // normal checkpoint and while reserving a new slot.
        let tmp = dir.join(".58f526f9-ccaa-4977-becc-82de4c68520b.tmp");
        let partial = dir.join("dawn-0002-visit.ron");
        for p in [&tmp, &partial] {
            fs::write(p, &committed[..48]).unwrap();
        }
        let shelf = Shelf::read(&c, &dir, "visit", Some(733)).unwrap();
        assert_eq!(shelf.entries.len(), 2);
        assert!(shelf.entries[0].readable && !shelf.entries[1].readable);
        assert_eq!(shelf.start(&c, Some(0)).unwrap(), (live, path.clone()));
        assert!(shelf.start(&c, Some(1)).is_err());
        let (_, new) = shelf.start(&c, None).unwrap();
        assert_eq!(new, dir.join("dawn-0003-visit.ron"));
        assert_eq!(fs::read(&path).unwrap(), committed);
        for p in [&tmp, &partial] {
            assert_eq!(fs::read(p).unwrap(), committed[..48]);
        }
    }
    #[test]
    fn title_does_not_write_or_replace_any_other_visit() {
        let c = Data::bundled().unwrap();
        let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("scratch")
            .join(format!(
                "slot-test-{}-{}",
                std::process::id(),
                SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .unwrap()
                    .as_nanos()
            ));
        let shelf = Shelf::read(&c, &dir, "test", Some(9)).unwrap();
        assert!(!dir.exists());
        let (original, a) = shelf.start(&c, None).unwrap();
        let bytes = fs::read(&a).unwrap();
        let copy = dir.join("grove-test.ron");
        fs::copy(&a, &copy).unwrap();
        fs::write(dir.join("wood-test.ron"), "bad copy").unwrap();
        // Distinguish the second journey even when both starts happen in one
        // clock second. An import must match its own bytes and timestamp.
        let (second, b) = Shelf::read(&c, &dir, "test", Some(53))
            .unwrap()
            .start(&c, None)
            .unwrap();
        assert_ne!(second.seed, original.seed);
        let second_bytes = fs::read(&b).unwrap();
        let (_, other) = Shelf::read(&c, &dir, "other", None)
            .unwrap()
            .start(&c, None)
            .unwrap();
        assert_ne!(a, b);
        let shelf = Shelf::read(&c, &dir, "test", None).unwrap();
        assert_eq!(shelf.entries.len(), 4);
        assert!(shelf.entries.iter().all(|x| x.source != other));
        for (i, entry) in shelf.entries.iter().enumerate() {
            let result = shelf.start(&c, Some(i));
            if !entry.readable {
                assert!(result.is_err());
                continue;
            }
            let (g, path) = result.unwrap();
            assert_eq!(
                &g,
                if entry.source == b {
                    &second
                } else {
                    &original
                }
            );
            assert_eq!(path != entry.source, entry.legacy);
            assert_eq!(Game::load(&c, &path).unwrap(), g);
        }
        assert_eq!(second_bytes, fs::read(&b).unwrap());
        assert_eq!(bytes, fs::read(copy).unwrap());
        assert_eq!(bytes, fs::read(a).unwrap());
        assert_eq!(
            fs::read_to_string(dir.join("wood-test.ron")).unwrap(),
            "bad copy"
        );
    }
}
