//! Where an import puts a release: the `preferences` row's
//! `import_destination`.

use serde::{Deserialize, Serialize};

/// Where an import's files go: the one choice a person last made in an import
/// pane or in settings. Device-local. An import on the computer that keeps the
/// library leaves its files in place whatever the choice says, and that computer
/// serves them to the other devices.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum ImportDestination {
    /// The files stay in place on this device and are never uploaded.
    ThisDevice,
    /// The files are uploaded, so every device can play them. This device
    /// keeps them only until they are stored.
    #[default]
    Cloud,
}

impl ImportDestination {
    /// Where an import actually goes: the stored choice when the library has
    /// storage to upload to, this device otherwise.
    pub fn with_storage(self, storage_configured: bool) -> Self {
        if storage_configured {
            self
        } else {
            Self::ThisDevice
        }
    }

    /// Whether the files are uploaded.
    #[cfg(any(test, feature = "test-utils"))]
    pub fn goes_to_cloud(self) -> bool {
        match self {
            Self::ThisDevice => false,
            Self::Cloud => true,
        }
    }
}
