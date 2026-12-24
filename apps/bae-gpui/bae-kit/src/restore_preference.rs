//! Whether this computer restores the last session as bae opens a library.

use std::{
    fs, io,
    path::{Path, PathBuf},
};

use serde::{Deserialize, Serialize};

use crate::device_preferences::replace_json_file;

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct StoredRestore {
    restore_on_launch: bool,
}

const FILE: &str = "restore.json";

/// The Restore on launch choice of this computer, off to start, which bae keeps outside its
/// libraries.
#[derive(Clone)]
pub struct GpuiRestorePreference {
    path: PathBuf,
    on: bool,
}

impl GpuiRestorePreference {
    #[expect(clippy::disallowed_methods, reason = "device preferences live outside the library")]
    pub fn open(edition_config: &Path) -> io::Result<Self> {
        let path = edition_config.join(FILE);
        let read_error = |kind, reason| {
            io::Error::new(
                kind,
                format!("Cannot read the restore preference at {}. {reason}", path.display()),
            )
        };
        let on = match fs::read(&path) {
            Ok(bytes) => {
                serde_json::from_slice::<StoredRestore>(&bytes)
                    .map_err(|error| read_error(io::ErrorKind::InvalidData, error.to_string()))?
                    .restore_on_launch
            }
            Err(error) if error.kind() == io::ErrorKind::NotFound => false,
            Err(error) => return Err(read_error(error.kind(), error.to_string())),
        };
        Ok(Self { path, on })
    }

    /// Whether the next library bae opens restores the last session.
    pub fn on(&self) -> bool {
        self.on
    }

    /// The file that keeps the choice.
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Keeps `on`. A failed write keeps the choice as it was.
    pub fn set(&mut self, on: bool) -> io::Result<()> {
        replace_json_file(&self.path, &StoredRestore { restore_on_launch: on })?;
        self.on = on;
        Ok(())
    }
}
