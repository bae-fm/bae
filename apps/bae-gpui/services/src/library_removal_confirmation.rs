use bae_gpui_bae_kit::{
    bridge_words::Title, strings::Strings, text, BridgeLibrary, BridgeLibraryState,
};
use bae_gpui_bae_kit_services::RemovalLoss;

/// What ends a library on this computer: a synced library is removed, and a never-synced one,
/// which exists only here, is deleted.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RemovalEnding {
    Remove,
    Delete,
}

impl RemovalEnding {
    /// A library that can't open is removed: whether it has a cloud copy can't be read.
    pub fn of(library: &BridgeLibrary) -> Self {
        match library.state {
            BridgeLibraryState::Openable { storage: None } => Self::Delete,
            _ => Self::Remove,
        }
    }

    /// The button that ends the library, in a row and in the confirmation.
    pub fn action(self, strings: &Strings) -> String {
        match self {
            Self::Remove => text!(strings, Localizable, "Remove"),
            Self::Delete => text!(strings, Localizable, "Delete"),
        }
        .into_owned()
    }

    /// The menu item that asks to end the library.
    pub fn menu_item(self, strings: &Strings) -> String {
        match self {
            Self::Remove => text!(strings, Localizable, "Remove…"),
            Self::Delete => text!(strings, Localizable, "Delete…"),
        }
        .into_owned()
    }
}

/// The words of the confirmation for removing a library that isn't open.
pub struct LibraryRemovalConfirmation;

impl LibraryRemovalConfirmation {
    pub fn title(library: &BridgeLibrary, strings: &Strings) -> String {
        let name = library.title(strings);
        match RemovalEnding::of(library) {
            RemovalEnding::Remove => {
                text!(strings, Core, "ui.gpui.library_remove.title", name.as_ref())
            }
            RemovalEnding::Delete => text!(strings, Localizable, "Delete %@?", name.as_ref()),
        }
        .into_owned()
    }

    /// Whether the confirmation leads with a warning that changes this computer hasn't sent will
    /// be lost.
    pub fn warns_of_unsent(loss: RemovalLoss) -> bool {
        loss == RemovalLoss::Counted { holds_unsent: true }
    }

    /// The confirmation's text under its title, for removing `library` and losing `loss`.
    pub fn message(library: &BridgeLibrary, loss: RemovalLoss, strings: &Strings) -> String {
        match loss {
            RemovalLoss::Uncounted => {
                text!(strings, Core, "ui.gpui.library_remove.uncounted")
            }
            RemovalLoss::Counted { .. } => match RemovalEnding::of(library) {
                RemovalEnding::Remove => text!(
                    strings,
                    Localizable,
                    "The library will remain in the cloud and on your other devices."
                ),
                RemovalEnding::Delete => {
                    text!(strings, Core, "ui.gpui.library_remove.never_synced")
                }
            },
        }
        .into_owned()
    }
}
