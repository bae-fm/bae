use std::{
    fs, io,
    path::{Path, PathBuf},
};

use gpui::{Global, WindowAppearance};
use serde::{Deserialize, Serialize};

use crate::{
    device_preferences::replace_json_file,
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
    appearance: GpuiAppearance,
}

impl Global for GpuiAppearancePreferences {}

impl GpuiAppearancePreferences {
    #[expect(clippy::disallowed_methods, reason = "device preferences live outside the library")]
    pub fn open(edition_config: &Path) -> io::Result<Self> {
        let path = edition_config.join(FILE);
        let read_error = |kind, reason| {
            io::Error::new(
                kind,
                format!("Cannot read appearance preferences at {}. {reason}", path.display()),
            )
        };
        let invalid = |reason| read_error(io::ErrorKind::InvalidData, reason);
        let appearance = match fs::read(&path) {
            Ok(bytes) => {
                let stored: StoredAppearance =
                    serde_json::from_slice(&bytes).map_err(|error| invalid(error.to_string()))?;
                let tone = SurfaceTone::from_key(&stored.tone)
                    .ok_or_else(|| invalid(format!("Unknown tone {:?}", stored.tone)))?;
                let accent = AccentChoice::from_key(&stored.accent)
                    .ok_or_else(|| invalid(format!("Unknown accent {:?}", stored.accent)))?;
                GpuiAppearance { mode: stored.mode, accent, tone }
            }
            Err(error) if error.kind() == io::ErrorKind::NotFound => GpuiAppearance::default(),
            Err(error) => return Err(read_error(error.kind(), error.to_string())),
        };
        Ok(Self { edition_config: edition_config.to_owned(), appearance })
    }

    pub fn edition_config(&self) -> &Path {
        &self.edition_config
    }

    pub fn appearance(&self) -> GpuiAppearance {
        self.appearance
    }

    /// The file that keeps the choices.
    pub fn path(&self) -> PathBuf {
        self.edition_config.join(FILE)
    }

    /// Keeps the choices as `change` leaves them. A failed write keeps them as
    /// they were.
    pub fn change(&mut self, change: impl FnOnce(&mut GpuiAppearance)) -> io::Result<()> {
        let mut appearance = self.appearance;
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
        self.appearance = appearance;
        Ok(())
    }
}
