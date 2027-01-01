use std::rc::Rc;

use bae_gpui_bae_kit::{BridgeLibrary, BridgeStoredAt};
use bae_gpui_services::load_error::LoadError;
use gpui::{App, Bounds, Pixels, Window};

/// What the person chose on the welcome screen.
#[derive(Clone)]
pub enum WelcomeChoice {
    Create,
    ScanCode,
    EnterCode,
    /// Ask to discard the unfinished join or restore this computer can't read.
    DiscardInstallation,
    Open(String),
    /// Show how a library stands with its storage, beside its ⋯ button.
    Details {
        library: BridgeLibrary,
        anchor: Bounds<Pixels>,
    },
    /// Ask to remove a library.
    Remove(BridgeLibrary),
    /// Load the library on this computer again from where it is stored.
    Reset(String, BridgeStoredAt),
    /// Finish the reset of the library's copy that stopped partway.
    FinishReset(String, BridgeStoredAt),
    /// Finish the restore of the library's copy that stopped partway.
    FinishRestore(String),
    /// Finish a removal that stopped partway through the library's files.
    FinishDeletion(BridgeLibrary),
    /// Run the failed step again.
    Retry(LoadError),
    /// Read the computer's libraries again after a failed read.
    RetryListing,
    /// Delete the files a removal left.
    FinishRemoval,
}

pub type WelcomeChoose = Rc<dyn Fn(WelcomeChoice, &mut Window, &mut App)>;
