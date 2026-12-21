use std::{
    fs,
    io::{self, Write},
    path::PathBuf,
};

use gpui::{App, Global, WindowAppearance};
use serde::{Deserialize, Serialize};

use crate::theme::{AccentChoice, SurfaceTone};

#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum GpuiAppearanceMode {
    #[default]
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
    #[serde(default)]
    accent: Option<String>,
    tone: String,
}

/// Device-local appearance choices shared by the app's windows.
pub struct GpuiAppearancePreferences {
    directory: PathBuf,
    appearance: GpuiAppearance,
}

impl Global for GpuiAppearancePreferences {}

impl GpuiAppearancePreferences {
    #[expect(clippy::disallowed_methods, reason = "device preferences live outside the library")]
    pub fn open(edition_config: PathBuf) -> io::Result<Self> {
        let path = edition_config.join("appearance.json");
        let appearance = match fs::read(&path) {
            Ok(bytes) => {
                let stored: StoredAppearance = serde_json::from_slice(&bytes)
                    .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
                let tone = SurfaceTone::from_key(&stored.tone).ok_or_else(|| {
                    io::Error::new(
                        io::ErrorKind::InvalidData,
                        format!("{}: Unknown tone {}", path.display(), stored.tone),
                    )
                })?;
                let accent = stored.accent.as_deref().and_then(AccentChoice::from_key);
                GpuiAppearance {
                    mode: stored.mode,
                    accent: accent.unwrap_or(AccentChoice::STANDARD),
                    tone,
                }
            }
            Err(error) if error.kind() == io::ErrorKind::NotFound => GpuiAppearance::default(),
            Err(error) => return Err(error),
        };
        Ok(Self { directory: edition_config, appearance })
    }

    pub fn appearance(&self) -> GpuiAppearance {
        self.appearance
    }

    /// Saves the three choices together before publishing the change to the windows.
    #[expect(clippy::disallowed_methods, reason = "device preferences live outside the library")]
    pub fn save(appearance: GpuiAppearance, cx: &mut App) -> io::Result<()> {
        let current = cx.global::<Self>();
        if current.appearance == appearance {
            return Ok(());
        }
        let directory = current.directory.clone();
        let stored = StoredAppearance {
            mode: appearance.mode,
            accent: Some(appearance.accent.key().to_owned()),
            tone: appearance.tone.key().to_owned(),
        };
        fs::create_dir_all(&directory)?;
        let mut staged = tempfile::NamedTempFile::new_in(&directory)?;
        serde_json::to_writer(&mut staged, &stored)?;
        staged.flush()?;
        staged.as_file().sync_all()?;
        staged.persist(directory.join("appearance.json")).map_err(|error| error.error)?;
        cx.set_global(Self { directory, appearance });
        Ok(())
    }
}
