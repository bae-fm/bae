use std::{fs, io, path::Path};

use gpui::{Global, WindowAppearance};
use serde::Deserialize;

use crate::theme::{AccentChoice, SurfaceTone};

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq)]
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

#[derive(Deserialize)]
struct StoredAppearance {
    mode: GpuiAppearanceMode,
    #[serde(default = "standard_accent_key")]
    accent: String,
    tone: String,
}

fn standard_accent_key() -> String {
    AccentChoice::STANDARD.key().to_owned()
}

/// Device-local appearance choices shared by the app's windows.
pub struct GpuiAppearancePreferences {
    appearance: GpuiAppearance,
}

impl Global for GpuiAppearancePreferences {}

impl GpuiAppearancePreferences {
    #[expect(clippy::disallowed_methods, reason = "device preferences live outside the library")]
    pub fn open(edition_config: &Path) -> io::Result<Self> {
        let path = edition_config.join("appearance.json");
        let invalid = |reason| {
            io::Error::new(
                io::ErrorKind::InvalidData,
                format!("Cannot read appearance preferences at {}. {reason}", path.display()),
            )
        };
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
            Err(error) => {
                return Err(io::Error::new(
                    error.kind(),
                    format!("Cannot read appearance preferences at {}. {error}", path.display()),
                ));
            }
        };
        Ok(Self { appearance })
    }

    pub fn appearance(&self) -> GpuiAppearance {
        self.appearance
    }
}
