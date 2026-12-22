use std::{
    fs, io,
    path::{Path, PathBuf},
};

use super::{placement::SavedFrame, CompanionWindow, WindowPlacementError};

pub(super) struct FramePreferences {
    path: PathBuf,
    saved: Option<SavedFrame>,
}

impl FramePreferences {
    #[expect(
        clippy::disallowed_methods,
        reason = "window placement is a device preference outside the library"
    )]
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
            let bytes = match fs::read(&path) {
                Ok(bytes) => bytes,
                Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
                Err(error) => return Err(error),
            };
            let saved: SavedFrame = serde_json::from_slice(&bytes)?;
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
        self.write(&frame)
            .map_err(|error| WindowPlacementError::Write { path: self.path.clone(), error })?;
        self.saved = Some(frame);
        Ok(true)
    }

    #[expect(
        clippy::disallowed_methods,
        reason = "window placement is a device preference outside the library"
    )]
    fn write(&self, frame: &SavedFrame) -> io::Result<()> {
        let parent = self.path.parent().expect("the frame file is in the configuration directory");
        fs::create_dir_all(parent)?;
        let mut staged = tempfile::NamedTempFile::new_in(parent)?;
        serde_json::to_writer(&mut staged, frame)?;
        staged.as_file().sync_all()?;
        staged.persist(&self.path)?;
        Ok(())
    }
}
