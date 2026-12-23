use std::rc::Rc;

use bae_gpui_bae_kit::{BridgeLibrary, BridgeReplacedBy};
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
    /// Reset this computer's copy of the library from the cloud.
    ResetFromCloud(String),
    /// Finish the reset or restore of the library's copy that stopped partway.
    FinishReplacement(String, BridgeReplacedBy),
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
