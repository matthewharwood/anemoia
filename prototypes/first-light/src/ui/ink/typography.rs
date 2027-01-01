//! Named roles let the portable release and the installed Eiko set share
//! their hierarchy. No private font is embedded, copied or required.
use super::{BODY, CAPS, LABEL, SANS, TITLE};
use bevy_egui::egui::{FontData, FontDefinitions, FontFamily};
use std::{
    ffi::OsString,
    path::{Path, PathBuf},
};

/// Deliberately read only the installed user faces. Do not search the
/// checkout, downloads or system drives. "studio" keeps earlier previews usable.
pub(super) fn desktop_folder(mode: Option<&str>, local: Option<OsString>) -> Option<PathBuf> {
    if !matches!(mode, None | Some("auto" | "studio" | "eiko")) {
        return None;
    }
    let root = PathBuf::from(local?);
    root.is_absolute()
        .then(|| root.join("Microsoft/Windows/Fonts"))
}

impl super::Library {
    /// Each call site retains the portable face it used before the study.
    pub fn face(&self, study: &'static str, portable: &'static str) -> &'static str {
        if self.studio_faces { study } else { portable }
    }
}

pub const SECTION: &str = "section";
pub const COMMAND: &str = "command";
pub const KEYS: &str = "keys";
pub const VALUE: &str = "value";
pub const VOICE: &str = "voice";
pub const SIGNATURE: &str = "signature";

const FACES: [(&str, &str, &str); 6] = [
    (SECTION, "PPEiko-Medium", TITLE),
    (COMMAND, "PPFrama-Medium", SANS),
    (KEYS, "PPFraktionMono-Bold", LABEL),
    (VALUE, "PPFraktionMono-Regular", SANS),
    (VOICE, "PPFramaText-Regular", BODY),
    (SIGNATURE, "PPEiko-MediumItalic", CAPS),
];

// Only accept the expected, readable desktop faces. Use the bundled set
// together if a local font is missing, corrupt or a different face.
fn installed(dir: &Path, name: &str) -> Option<FontData> {
    let file = dir.join(format!("{name}.ttf"));
    let meta = file.metadata().ok()?;
    if !meta.is_file() || meta.len() > 4 * 1024 * 1024 {
        return None;
    }
    let bytes = std::fs::read(file).ok()?;
    verified(&bytes, name).then(|| FontData::from_owned(bytes))
}
fn verified(bytes: &[u8], name: &str) -> bool {
    use skrifa::{FontRef, MetadataProvider, string::StringId};
    let Ok(face) = FontRef::from_index(bytes, 0) else {
        return false;
    };
    let Some(post) = face
        .localized_strings(StringId::POSTSCRIPT_NAME)
        .english_or_first()
    else {
        return false;
    };
    let map = face.charmap();
    post.chars().eq(name.chars()) && "AQOZaqz0123456789".chars().all(|c| map.map(c).is_some())
}

pub(super) fn install(fonts: &mut FontDefinitions, dir: Option<&Path>) -> bool {
    let local: Option<Vec<_>> = dir.and_then(|root| {
        FACES
            .iter()
            .map(|(_, file, _)| installed(root, file))
            .collect()
    });
    let requested = local.is_some();
    let mut faces = local.into_iter().flatten();
    for (role, file, fallback) in FACES {
        let mut names = if matches!(role, KEYS | VALUE) {
            fonts.families[&FontFamily::Monospace].clone()
        } else {
            fonts.families[&FontFamily::Name(fallback.into())].clone()
        };
        if let Some(mut face) = faces.next() {
            // Balance Frama against DM Sans and keep the ascenders and
            // descenders of spoken lines inside the existing line spacing.
            face.tweak.scale = match role {
                COMMAND => 0.94,
                VOICE => 0.95,
                _ => 1.,
            };
            fonts.font_data.insert(file.to_owned(), face.into());
            names.insert(0, file.to_owned());
        }
        fonts.families.insert(FontFamily::Name(role.into()), names);
    }
    requested
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn first_light_eiko_is_automatic_with_an_explicit_portable_override() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let local = || Some(root.as_os_str().to_owned());
        for mode in [None, Some("auto"), Some("studio"), Some("eiko")] {
            assert_eq!(
                desktop_folder(mode, local()),
                Some(root.join("Microsoft/Windows/Fonts"))
            );
            assert_eq!(desktop_folder(mode, None), None);
            assert_eq!(desktop_folder(mode, Some(OsString::from("relative"))), None);
        }
        for mode in ["bundled", "off", "unknown"] {
            assert_eq!(desktop_folder(Some(mode), local()), None);
        }
    }

    #[test]
    fn type_roles_stay_available_when_the_local_study_is_incomplete() {
        let mut fonts = FontDefinitions::default();
        for id in [LABEL, SANS, BODY, TITLE, CAPS] {
            fonts
                .families
                .insert(FontFamily::Name(id.into()), vec![id.into()]);
        }
        let base = fonts.clone();
        let regular = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/fonts");
        for dir in [None, Some(regular.as_path())] {
            let mut fonts = base.clone();
            assert!(!install(&mut fonts, dir));
            assert_eq!(fonts.font_data.len(), base.font_data.len());
            for (role, _, fallback) in FACES {
                let family = if matches!(role, KEYS | VALUE) {
                    FontFamily::Monospace
                } else {
                    FontFamily::Name(fallback.into())
                };
                assert_eq!(
                    fonts.families[&FontFamily::Name(role.into())],
                    base.families[&family]
                );
            }
        }
        let name = "BarlowCondensed-SemiBold";
        let real = std::fs::read(regular.join("barlowcondensed.ttf")).unwrap();
        assert!(verified(&real, name));
        assert!(!verified(&real, "PPFramaText-Regular"));
        assert!(!verified(&real[..128], name));
        assert!(!verified(&[], name));
    }
}
