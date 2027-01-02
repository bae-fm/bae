use bae_bridge_shared::{BridgeError, BridgeOpenError, BridgeStoredAt};
use std::sync::Arc;

/// What starting the app, or opening a library from a list, is doing, so the
/// app shows the screen of that work.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeStartWork {
    /// Reading the unfinished removals and the libraries on this device.
    FindingLibraries,
    /// Opening a library, whose steps `BridgeLibraryLoading.opening` reports.
    Opening,
    /// Finishing a reset of this device's copy, which loads the library from
    /// there. `BridgeLibraryLoading.setup` reports its steps.
    FinishingReset { from: BridgeStoredAt },
    /// Finishing a restore of this device's copy of `library_id`, whose steps
    /// `BridgeLibraryLoading.setup` reports.
    FinishingRestore { library_id: String },
}

impl BridgeStartWork {
    pub(crate) fn from_core(work: bae_app_base::StartWork) -> Self {
        match work {
            bae_app_base::StartWork::FindingLibraries => Self::FindingLibraries,
            bae_app_base::StartWork::Opening => Self::Opening,
            bae_app_base::StartWork::FinishingReset(from) => {
                Self::FinishingReset { from: BridgeStoredAt::from_core(from) }
            }
            bae_app_base::StartWork::FinishingRestore(store) => {
                Self::FinishingRestore { library_id: store.to_string() }
            }
        }
    }
}

/// What the app shows once it started.
#[derive(uniffi::Record)]
pub struct BridgeStartup {
    #[expect(
        clippy::owner_hands_out_dependency,
        reason = "gives the app the library that its call opened"
    )]
    pub answer: BridgeStartupAnswer,
    /// A removal that stopped before its library was deleted, which is still
    /// on this device. The app tells of it over whatever `answer` shows: no
    /// later start finds it.
    pub not_removed: Option<crate::BridgeUnfinishedRemoval>,
}

#[derive(uniffi::Enum)]
pub enum BridgeStartupAnswer {
    /// A removal has files left to delete, and the app opens no library until
    /// it finishes.
    RemovalUnfinished {
        removal: crate::BridgeUnfinishedRemoval,
    },
    /// The unfinished removals or the libraries on this device can't be read.
    LibrariesNotFound {
        error: BridgeError,
    },
    NoLibrary,
    /// The first library's settings can't be read, so it can't open.
    Unreadable {
        library_id: String,
        error: BridgeError,
    },
    /// The first library opened.
    Opened {
        library_id: String,
        opened: BridgeOpened,
    },
    /// The first library did not open.
    NotOpened {
        library_id: String,
        error: BridgeOpenError,
    },
}

/// A library that opened.
#[derive(uniffi::Record)]
pub struct BridgeOpened {
    #[expect(
        clippy::owner_hands_out_dependency,
        reason = "gives the app the library that its call opened"
    )]
    pub library: Arc<crate::AppHandle>,
    /// What failed once a reset or restore that bae finished first had put the
    /// library in place.
    pub warning: Option<BridgeError>,
}
