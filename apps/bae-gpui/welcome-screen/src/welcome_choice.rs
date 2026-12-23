use std::rc::Rc;

use bae_gpui_services::load_error::LoadError;
use gpui::{App, Window};

/// What the person chose on the welcome screen.
#[derive(Clone)]
pub enum WelcomeChoice {
    Create,
    ScanCode,
    EnterCode,
    /// Ask to discard the unfinished join or restore this computer can't read.
    DiscardInstallation,
    Open(String),
    /// Run the failed step again.
    Retry(LoadError),
    /// Read the computer's libraries again after a failed read.
    RetryListing,
    /// Delete the files a removal left.
    FinishRemoval,
}

pub type WelcomeChoose = Rc<dyn Fn(WelcomeChoice, &mut Window, &mut App)>;
