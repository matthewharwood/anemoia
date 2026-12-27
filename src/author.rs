//! Shared transactions for the inspector, validation tool and runtime.
use crate::{story::Condition, world::*};
use serde::{Serialize, de::DeserializeOwned};
use std::{
    collections::VecDeque,
    fs,
    io::{self, Write},
    path::{Path, PathBuf},
};

pub fn read<T: DeserializeOwned>(path: &Path) -> Result<T, String> {
    let bytes = fs::read(path).map_err(|e| format!("{} · {e}", path.display()))?;
    ron::de::from_bytes(&bytes).map_err(|e| format!("{} · {e}", path.display()))
}
pub fn write<T: Serialize>(path: &Path, value: &T) -> Result<(), String> {
    let cfg = ron::ser::PrettyConfig::new()
        .struct_names(false)
        .depth_limit(6);
    let mut text = ron::ser::to_string_pretty(value, cfg).map_err(|e| e.to_string())?;
    text.push('\n');
    atomic(path, text.as_bytes()).map_err(|e| format!("{} · {e}", path.display()))
}
pub fn atomic(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let dir = path.parent().unwrap_or(Path::new("."));
    fs::create_dir_all(dir)?;
    let tmp = dir.join(format!(".{}.tmp", CardId::new_v4()));
    let mut f = fs::OpenOptions::new()
        .create_new(true)
        .write(true)
        .open(&tmp)?;
    let result = (|| {
        f.write_all(bytes)?;
        f.sync_all()?;
        drop(f);
        fs::rename(&tmp, path)
    })();
    if result.is_err() {
        let _ = fs::remove_file(tmp);
    }
    result
}

pub fn assets_root() -> PathBuf {
    if let Some(root) = std::env::var_os("ANEMOIA_ASSETS") {
        return PathBuf::from(root);
    }
    if let Ok(exe) = std::env::current_exe()
        && let Some(dir) = exe.parent()
    {
        let root = dir.join("assets");
        if root.is_dir() {
            return root;
        }
        // The Studio bundle sits under target/ and edits the project in place.
        #[cfg(feature = "editor")]
        if exe.file_stem().is_some_and(|name| name == "Anemoia Studio")
            && let Some(workspace) = exe.ancestors().nth(5)
            && workspace.join("Cargo.toml").is_file()
            && workspace.join("assets").is_dir()
        {
            return workspace.join("assets");
        }
    }
    Path::new(env!("CARGO_MANIFEST_DIR")).join("assets")
}
pub fn check_assets(s: &Source, root: &Path, read_headers: bool) -> Vec<String> {
    let mut seen = std::collections::HashSet::new();
    let mut errors = vec![];
    for c in &s.cards {
        for asset in c.assets() {
            if !seen.insert(asset) {
                continue;
            }
            if !valid_asset(asset, "glb") && !valid_asset(asset, "ogg") {
                errors.push(format!("{} · Invalid path", c.name));
                continue;
            }
            let path = root.join(asset);
            if !path.is_file() {
                errors.push(format!("{} · Missing {}", c.name, asset));
            } else if read_headers {
                let data = fs::read(&path).map_err(|e| e.to_string());
                if let Err(e) = data.and_then(|data| validate_media(asset, &data)) {
                    errors.push(format!("{} · {asset} · {e}", c.name));
                }
            }
        }
    }
    errors
}

#[derive(Clone, Debug)]
struct Change {
    before: Vec<(usize, Card)>,
    after: Vec<(usize, Card)>,
    start: (Destination, Destination),
}
impl Change {
    fn apply(&self, source: &mut Source, forward: bool) {
        let (remove, add, start) = if forward {
            (&self.before, &self.after, &self.start.1)
        } else {
            (&self.after, &self.before, &self.start.0)
        };
        for (i, _) in remove.iter().rev() {
            source.cards.remove(*i);
        }
        for (i, c) in add {
            source.cards.insert(*i, c.clone());
        }
        source.start = start.clone();
    }
}
/// Store only the touched cards in history, even for a multi-card link or deletion.
#[derive(Default)]
pub struct History {
    undo: VecDeque<Change>,
    redo: Vec<Change>,
}
impl History {
    pub fn edit(&mut self, s: &mut Source, mut ids: Vec<CardId>, f: impl FnOnce(&mut Source)) {
        ids.sort_unstable();
        ids.dedup();
        let collect = |s: &Source| {
            s.cards
                .iter()
                .enumerate()
                .filter(|(_, c)| ids.binary_search(&c.id).is_ok())
                .map(|(i, c)| (i, c.clone()))
                .collect::<Vec<_>>()
        };
        let before = collect(s);
        let start = s.start.clone();
        f(s);
        let after = collect(s);
        if before == after && start == s.start {
            return;
        }
        self.undo.push_back(Change {
            before,
            after,
            start: (start, s.start.clone()),
        });
        self.redo.clear();
        if self.undo.len() > 128 {
            self.undo.pop_front();
        }
    }
    /// Returns whether there was anything to undo.
    pub fn undo(&mut self, s: &mut Source) -> bool {
        let Some(change) = self.undo.pop_back() else {
            return false;
        };
        change.apply(s, false);
        self.redo.push(change);
        true
    }
    pub fn redo(&mut self, s: &mut Source) -> bool {
        let Some(change) = self.redo.pop() else {
            return false;
        };
        change.apply(s, true);
        self.undo.push_back(change);
        true
    }
    pub fn put(&mut self, s: &mut Source, c: Card) -> Result<(), String> {
        if s.cards
            .iter()
            .any(|other| c.id != other.id && c.address == other.address)
        {
            return Err("That cell is occupied".into());
        }
        self.edit(s, vec![c.id], |s| {
            if let Some(slot) = s.cards.iter_mut().find(|it| it.id == c.id) {
                *slot = c;
            } else {
                s.cards.push(c);
            }
        });
        Ok(())
    }
    pub fn delete(&mut self, s: &mut Source, id: CardId) -> Result<(), String> {
        if id == s.start.card {
            return Err("Choose another starting card first".into());
        }
        let depends = |rules: &[Condition]| rules.contains(&Condition::Discovered(id));
        if s.cards.iter().any(|c| {
            c.id != id
                && (c.hints.iter().any(|p| depends(&p.when))
                    || c.props.iter().any(|p| depends(&p.when))
                    || c.hotspots.iter().any(|p| depends(&p.when))
                    || c.exits.iter().any(|p| p.to.card != id && depends(&p.when)))
        }) {
            return Err("A discovery condition still refers to this card".into());
        }
        let ids = s
            .cards
            .iter()
            .filter(|c| c.id == id || c.exits.iter().any(|e| e.to.card == id))
            .map(|c| c.id)
            .collect();
        self.edit(s, ids, |s| {
            s.cards.retain(|c| c.id != id);
            for c in &mut s.cards {
                c.exits.retain(|e| e.to.card != id);
            }
        });
        Ok(())
    }
}

/// Check the contents of an asset whose name already ends in .glb or .ogg.
pub fn validate_media(name: &str, data: &[u8]) -> Result<(), String> {
    if valid_asset(name, "glb") {
        validate_glb(data)
    } else {
        validate_sound(data)
    }
}

/// Check a self-contained Blender export before it enters the project's library.
/// Bevy still performs full glTF decoding when it stages the destination.
pub fn validate_glb(data: &[u8]) -> Result<(), String> {
    let word = |offset| u32::from_le_bytes(data[offset..offset + 4].try_into().unwrap()) as usize;
    if data.len() < 20 || &data[..4] != b"glTF" || word(4) != 2 || &data[16..20] != b"JSON" {
        return Err("Expected binary glTF 2.0".into());
    }
    if data.len() != word(8) || !word(12).is_multiple_of(4) {
        return Err("Invalid GLB length".into());
    }
    let end = 20 + word(12);
    let json: serde_json::Value =
        serde_json::from_slice(data.get(20..end).ok_or("Truncated GLB description")?)
            .map_err(|e| e.to_string())?;
    if json["asset"]["version"] != "2.0" || !json["scenes"][0].is_object() {
        return Err("Missing glTF 2.0 scene 0".into());
    }
    for k in ["buffers", "images"] {
        if let Some(list) = json[k].as_array()
            && list
                .iter()
                .any(|v| v["uri"].as_str().is_some_and(|p| !p.starts_with("data:")))
        {
            return Err("Embed textures and buffers before export".into());
        }
    }
    if let Some(req) = json["extensionsRequired"].as_array()
        && req.iter().any(|k| {
            matches!(
                k.as_str(),
                Some("KHR_draco_mesh_compression" | "EXT_meshopt_compression")
            )
        })
    {
        return Err("Export the GLB with mesh compression disabled".into());
    }
    if let Some(size) = json["buffers"][0]["byteLength"].as_u64()
        && json["buffers"][0]["uri"].is_null()
        && (data.len() < end + 8
            || &data[end + 4..end + 8] != b"BIN\0"
            || (word(end) as u64) < size
            || end + 8 + word(end) > data.len())
    {
        return Err("Truncated GLB mesh buffer".into());
    }
    Ok(())
}

pub fn validate_sound(data: &[u8]) -> Result<(), String> {
    // The first Ogg page begins with a lacing table and a Vorbis identification packet.
    if !data.starts_with(b"OggS\0")
        || data.len() < 27
        || !data[27..]
            .get(data[26] as usize..)
            .is_some_and(|packet| packet.starts_with(b"\x01vorbis"))
    {
        return Err("Expected Ogg Vorbis audio".into());
    }
    Ok(())
}
