use bae_gpui_bae_kit::{
    bridge_words::Title, strings::Strings, text, BridgeBeforeRemoval, BridgeLibrary,
    BridgeLibraryState, BridgeStorageLocation,
};
use bae_gpui_bae_kit_services::RemovalLoss;

/// What ends a library on this computer: a synced library is removed. A never-synced one, which
/// exists only here, is deleted, and so is one that this computer keeps, whose other devices sync
/// with the copy here.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RemovalEnding {
    Remove,
    Delete,
}

impl RemovalEnding {
    /// A library that can't open is removed, unless this computer keeps it: whether it has a
    /// cloud copy can't be read.
    pub fn of(library: &BridgeLibrary) -> Self {
        if library.kept_here {
            return Self::Delete;
        }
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
    /// be lost. One that this computer keeps is deleted whole.
    pub fn warns_of_unsent(library: &BridgeLibrary, loss: &RemovalLoss) -> bool {
        match loss {
            RemovalLoss::Counted(before) => before.holds_unsent && !library.kept_here,
            RemovalLoss::Uncounted => false,
        }
    }

    /// The confirmation's text under its title, for removing `library` and losing `loss`. While
    /// the computer that keeps the library does not answer, this one leaves without telling it.
    pub fn message(library: &BridgeLibrary, loss: &RemovalLoss, strings: &Strings) -> String {
        if library.kept_here {
            return text!(strings, Core, "ui.gpui.library_remove.kept_here").into_owned();
        }
        match loss {
            RemovalLoss::Uncounted => {
                text!(strings, Core, "ui.gpui.library_remove.uncounted")
            }
            RemovalLoss::Counted(BridgeBeforeRemoval { computer_away: Some(computer), .. }) => {
                text!(strings, Core, "ui.gpui.library_remove.computer_not_reached", computer)
            }
            RemovalLoss::Counted(_) => match &library.state {
                BridgeLibraryState::Openable { storage: None } => {
                    text!(strings, Core, "ui.gpui.library_remove.never_synced")
                }
                BridgeLibraryState::Openable {
                    storage: Some(BridgeStorageLocation::OwnComputer { computer: Some(computer) }),
                } => text!(
                    strings,
                    KeptLibrary,
                    "The library will remain on %@ and on your other devices.",
                    computer.as_str()
                ),
                _ => text!(
                    strings,
                    Localizable,
                    "The library will remain in the cloud and on your other devices."
                ),
            },
        }
        .into_owned()
    }
}
