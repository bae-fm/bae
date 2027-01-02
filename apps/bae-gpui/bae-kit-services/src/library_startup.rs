use std::sync::Arc;

use bae_bridge::{AppHandle, BridgeOpened, BridgeStartup, BridgeStartupAnswer};
use bae_gpui_bae_kit::{BridgeError, BridgeOpenError, BridgeUnfinishedRemoval};

/// A library that opened.
pub struct OpenedHandle<H> {
    pub library: Arc<H>,
    /// What failed once a reset, a restore or a join had put the library in place.
    pub warning: Option<BridgeError>,
}

/// What starting the app came to, with `O`, what opening the first library came to.
pub struct LibraryStartup<O> {
    pub answer: StartupAnswer<O>,
    /// A removal that stopped before its library was deleted, which the app tells of over whatever
    /// `answer` shows.
    pub not_removed: Option<BridgeUnfinishedRemoval>,
}

pub enum StartupAnswer<O> {
    /// A removal has files left to delete, and no library opens until it finishes.
    RemovalUnfinished(BridgeUnfinishedRemoval),
    /// Why the unfinished removals or the libraries on this computer can't be read.
    LibrariesNotFound(BridgeError),
    NoLibrary,
    /// The first library can't open, because its settings can't be read.
    Unreadable {
        library_id: String,
        error: BridgeError,
    },
    Library {
        library_id: String,
        opened: O,
    },
}

/// What opening a library came to, as core says it.
pub type OpenAnswer<H> = Result<OpenedHandle<H>, BridgeOpenError>;

impl From<BridgeOpened> for OpenedHandle<AppHandle> {
    fn from(opened: BridgeOpened) -> Self {
        Self { library: opened.library, warning: opened.warning }
    }
}

impl From<BridgeStartup> for LibraryStartup<OpenAnswer<AppHandle>> {
    fn from(startup: BridgeStartup) -> Self {
        let answer = match startup.answer {
            BridgeStartupAnswer::RemovalUnfinished { removal } => {
                StartupAnswer::RemovalUnfinished(removal)
            }
            BridgeStartupAnswer::LibrariesNotFound { error } => {
                StartupAnswer::LibrariesNotFound(error)
            }
            BridgeStartupAnswer::NoLibrary => StartupAnswer::NoLibrary,
            BridgeStartupAnswer::Unreadable { library_id, error } => {
                StartupAnswer::Unreadable { library_id, error }
            }
            BridgeStartupAnswer::Opened { library_id, opened } => {
                StartupAnswer::Library { library_id, opened: Ok(opened.into()) }
            }
            BridgeStartupAnswer::NotOpened { library_id, error } => {
                StartupAnswer::Library { library_id, opened: Err(error) }
            }
        };
        Self { answer, not_removed: startup.not_removed }
    }
}
