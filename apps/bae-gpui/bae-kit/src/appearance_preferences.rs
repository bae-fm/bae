use std::{
    io,
    path::{Path, PathBuf},
};

use gpui::{Global, WindowAppearance};
use serde::{Deserialize, Serialize};

use crate::{
    bridge_words::DisplayError,
    device_preferences::{failure_notice_words, read_error, read_json_file, replace_json_file},
    diagnostics::error_preference_read,
    strings::Strings,
    theme::{AccentChoice, SurfaceTone},
};

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum GpuiAppearanceMode {
    System,
    Light,
    Dark,
}

impl GpuiAppearanceMode {
    pub(crate) fn resolve(self, system: WindowAppearance) -> WindowAppearance {
        match (self, system) {
            (Self::Dark, _)
            | (Self::System, WindowAppearance::Dark | WindowAppearance::VibrantDark) => {
                WindowAppearance::Dark
            }
            _ => WindowAppearance::Light,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct GpuiAppearance {
    pub mode: GpuiAppearanceMode,
    pub accent: AccentChoice,
    pub tone: SurfaceTone,
}

impl Default for GpuiAppearance {
    fn default() -> Self {
        Self {
            mode: GpuiAppearanceMode::System,
            accent: AccentChoice::STANDARD,
            tone: SurfaceTone::STANDARD,
        }
    }
}

#[derive(Deserialize, Serialize)]
struct StoredAppearance {
    mode: GpuiAppearanceMode,
    #[serde(default = "standard_accent_key")]
    accent: String,
    tone: String,
}

fn standard_accent_key() -> String {
    AccentChoice::STANDARD.key().to_owned()
}

const FILE: &str = "appearance.json";

/// Device-local appearance choices shared by the app's windows.
pub struct GpuiAppearancePreferences {
    edition_config: PathBuf,
    /// The saved choices, or why bae can't read them.
    saved: Result<GpuiAppearance, io::Error>,
}

impl Global for GpuiAppearancePreferences {}

impl GpuiAppearancePreferences {
    /// The choices saved in `edition_config`. A file that can't be read is logged, and bae says so
    /// where [`Self::read_failure`] is shown.
    pub fn open(edition_config: &Path) -> Self {
        let path = edition_config.join(FILE);
        let saved = read_appearance(&path);
        if let Err(error) = &saved {
            error_preference_read(&path, error);
        }
        Self { edition_config: edition_config.to_owned(), saved }
    }

    pub fn edition_config(&self) -> &Path {
        &self.edition_config
    }

    /// The saved choices, which are the default ones while they can't be read.
    pub fn appearance(&self) -> GpuiAppearance {
        match &self.saved {
            Ok(appearance) => *appearance,
            Err(_) => GpuiAppearance::default(),
        }
    }

    /// Why the saved choices can't be read, in words for a notice.
    pub fn read_failure(&self, strings: &Strings) -> Option<DisplayError> {
        let error = self.saved.as_ref().err()?;
        let line = text!(strings, Core, "ui.gpui.settings.appearance.unread");
        Some(failure_notice_words(line, error))
    }

    /// The file that keeps the choices.
    pub fn path(&self) -> PathBuf {
        self.edition_config.join(FILE)
    }

    /// Keeps the choices as `change` leaves them, which replaces a file bae can't read. A failed
    /// write keeps them as they were.
    pub fn change(&mut self, change: impl FnOnce(&mut GpuiAppearance)) -> io::Result<()> {
        let mut appearance = self.appearance();
        change(&mut appearance);
        self.save(appearance)
    }

    /// Keeps `appearance`. A failed write keeps the choices as they were.
    fn save(&mut self, appearance: GpuiAppearance) -> io::Result<()> {
        replace_json_file(
            &self.path(),
            &StoredAppearance {
                mode: appearance.mode,
                accent: appearance.accent.key().to_owned(),
                tone: appearance.tone.key().to_owned(),
            },
        )?;
        self.saved = Ok(appearance);
        Ok(())
    }
}

/// The choices in the file at `path`, which are the default ones while there is no file.
fn read_appearance(path: &Path) -> io::Result<GpuiAppearance> {
    const WHAT: &str = "appearance preferences";
    let invalid = |reason| read_error(WHAT, path, io::ErrorKind::InvalidData, reason);
    let Some(stored) = read_json_file::<StoredAppearance>(WHAT, path)? else {
        return Ok(GpuiAppearance::default());
    };
    let tone = SurfaceTone::from_key(&stored.tone)
        .ok_or_else(|| invalid(format!("Unknown tone {:?}", stored.tone)))?;
    let accent = AccentChoice::from_key(&stored.accent)
        .ok_or_else(|| invalid(format!("Unknown accent {:?}", stored.accent)))?;
    Ok(GpuiAppearance { mode: stored.mode, accent, tone })
}
