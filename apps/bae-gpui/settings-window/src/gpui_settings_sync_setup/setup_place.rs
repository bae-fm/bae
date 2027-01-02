//! A place where the setup sheet offers to keep a library.

use bae_gpui_bae_kit::{bridge_words::DisplayName, strings::Strings, text, BridgeCloudProvider};

/// How the sheet words `provider`, where this computer is one of the places.
pub(super) struct SetupPlace {
    /// Names its row in the window.
    pub(super) id: &'static str,
    pub(super) name: String,
    /// What the list says under the name.
    pub(super) summary: String,
}

impl SetupPlace {
    pub(super) fn of(provider: &BridgeCloudProvider, strings: &Strings) -> Self {
        let name = match provider {
            BridgeCloudProvider::OwnComputer => {
                text!(strings, Core, "ui.gpui.storage.destination")
            }
            provider => provider.display_name(strings),
        };
        let (id, summary) = match provider {
            BridgeCloudProvider::Dropbox => (
                "sync-setup-dropbox",
                text!(strings, Localizable, "A shared folder in your Dropbox."),
            ),
            BridgeCloudProvider::OneDrive => {
                ("sync-setup-onedrive", text!(strings, Localizable, "A folder in your OneDrive."))
            }
            BridgeCloudProvider::S3 => {
                ("sync-setup-s3", text!(strings, Localizable, "S3 storage you manage."))
            }
            BridgeCloudProvider::OwnComputer => (
                "sync-setup-this-computer",
                text!(strings, Core, "ui.gpui.sync_setup.this_computer_summary"),
            ),
            BridgeCloudProvider::CloudKit => unreachable!("these desktops offer no iCloud"),
            BridgeCloudProvider::StorageService => unreachable!("no app offers bae cloud"),
        };
        Self { id, name: name.into_owned(), summary: summary.into_owned() }
    }
}
