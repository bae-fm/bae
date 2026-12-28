use std::{
    io,
    path::{Path, PathBuf},
};

use bae_gpui_bae_kit::device_preferences::{read_json_file, replace_json_file};

use super::{placement::SavedFrame, CompanionWindow, WindowPlacementError};

pub(super) struct FramePreferences {
    path: PathBuf,
    saved: Option<SavedFrame>,
}

impl FramePreferences {
    pub(super) fn open(
        directory: &Path,
        role: CompanionWindow,
        compositor_places: bool,
    ) -> (Self, Option<WindowPlacementError>) {
        let filename = match (role, compositor_places) {
            (CompanionWindow::Settings { .. }, _) => "settings-window.json",
            (CompanionWindow::StorageManager, false) => "storage-window.json",
            (CompanionWindow::StorageManager, true) => "storage-wayland-window.json",
        };
        let path = directory.join(filename);
        let read = || -> io::Result<Option<SavedFrame>> {
            let Some(saved) = read_json_file::<SavedFrame>("the window frame", &path)? else {
                return Ok(None);
            };
            if !saved.valid_for(role, compositor_places) {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "Invalid saved window frame",
                ));
            }
            Ok(Some(saved))
        };
        let (saved, error) = match read() {
            Ok(saved) => (saved, None),
            Err(error) => (None, Some(WindowPlacementError::Read { path: path.clone(), error })),
        };
        (Self { path, saved }, error)
    }

    pub(super) fn saved(&self) -> Option<&SavedFrame> {
        self.saved.as_ref()
    }

    pub(super) fn save(&mut self, frame: SavedFrame) -> Result<bool, WindowPlacementError> {
        if self.saved.as_ref() == Some(&frame) {
            return Ok(false);
        }
        replace_json_file(&self.path, &frame)
            .map_err(|error| WindowPlacementError::Write { path: self.path.clone(), error })?;
        self.saved = Some(frame);
        Ok(true)
    }
}
