//! The folder of the last export or release save, kept on this computer.

use std::{
    fs, io,
    path::{Path, PathBuf},
};

use bae_gpui_bae_kit::{path_bytes, path_from_bytes};
use bae_gpui_services::user_defaults_codable::replace_preference_file;

const FILE: &str = "output-folder";

/// The file in the app's preferences folder that keeps the folder's path, as its bytes.
#[derive(Clone)]
pub struct OutputFolderFile(PathBuf);

impl OutputFolderFile {
    pub fn new(edition_config: &Path) -> Self {
        Self(edition_config.to_owned())
    }

    /// The remembered folder, none before an output chose one. The folder only says where the
    /// next folder panel starts, so a file that can't be read is logged and names none.
    #[expect(clippy::disallowed_methods, reason = "device preferences live outside the library")]
    pub(crate) fn read(&self) -> Option<PathBuf> {
        let path = self.0.join(FILE);
        let failed = |error: String| {
            tracing::warn!(path = %path.display(), %error, "Could not read the output folder");
        };
        match fs::read(&path) {
            Ok(bytes) => path_from_bytes(bytes).map_err(|error| failed(format!("{error:?}"))).ok(),
            Err(error) if error.kind() == io::ErrorKind::NotFound => None,
            Err(error) => {
                failed(error.to_string());
                None
            }
        }
    }

    /// Remember `folder`.
    pub(crate) fn write(&self, folder: &Path) -> io::Result<()> {
        replace_preference_file(&self.0, FILE, &path_bytes(folder))
    }
}
