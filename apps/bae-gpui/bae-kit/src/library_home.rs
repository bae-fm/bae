use std::borrow::Cow;

use crate::{bridge_words::StorageWords, strings::Strings, BridgeStorageLocation};

/// Where the library is kept, as the words for a release's storage name it. A release there is on
/// the person's other devices too, and a release that is not there yet is local to one device.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LibraryHome {
    /// With a storage provider, or with none until the library syncs.
    Cloud,
    /// On this computer, which keeps the library. Each release it has is where the person
    /// imported it from, so nothing moves and nothing is pinned.
    ThisComputer,
    /// On another of the person's computers, by its name.
    Computer(String),
}

impl LibraryHome {
    /// The home of a library stored at `location`, as core records it; `None` while the library
    /// does not sync.
    pub fn of(location: Option<&BridgeStorageLocation>) -> Self {
        match location {
            Some(BridgeStorageLocation::OwnComputer { computer: Some(name) }) => {
                Self::Computer(name.clone())
            }
            Some(BridgeStorageLocation::OwnComputer { computer: None }) => Self::ThisComputer,
            Some(
                BridgeStorageLocation::S3 { .. }
                | BridgeStorageLocation::Dropbox { .. }
                | BridgeStorageLocation::OneDrive { .. }
                | BridgeStorageLocation::CloudKit { .. }
                | BridgeStorageLocation::StorageService,
            )
            | None => Self::Cloud,
        }
    }

    /// The home's name: what the Storage Manager's column says of a release there, its filter's
    /// last segment, and where an import goes.
    pub fn name(&self, strings: &Strings) -> Cow<'static, str> {
        match self {
            Self::Cloud => text!(strings, Localizable, "Cloud"),
            Self::ThisComputer => StorageWords::destination(strings),
            Self::Computer(name) => name.clone().into(),
        }
    }

    /// What a release's Storage sheet says of a release there.
    pub fn resting_line(&self, strings: &Strings) -> Cow<'static, str> {
        match self {
            Self::Cloud => text!(strings, Localizable, "In cloud"),
            Self::ThisComputer => text!(strings, Core, "ui.gpui.storage.on_this_computer"),
            Self::Computer(name) => text!(strings, KeptLibrary, "On %@", name),
        }
    }

    /// The action that moves a local release there. The computer that keeps the library moves
    /// none.
    pub fn move_label(&self, strings: &Strings) -> Cow<'static, str> {
        match self {
            Self::Cloud | Self::ThisComputer => text!(strings, Localizable, "Move to cloud"),
            Self::Computer(name) => text!(strings, Localizable, "Move to %@", name),
        }
    }

    /// What says that a release's move there failed.
    pub fn move_failed_label(&self, strings: &Strings) -> Cow<'static, str> {
        match self {
            Self::Cloud | Self::ThisComputer => {
                text!(strings, Localizable, "Could not move to the cloud")
            }
            Self::Computer(name) => text!(strings, Localizable, "Could not move to %@", name),
        }
    }
}

#[cfg(test)]
#[path = "library_home_tests.rs"]
mod tests;
