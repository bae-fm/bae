use std::borrow::Cow;

use bae_gpui_bae_kit::{
    bridge_reset_words,
    bridge_words::{BridgeErrorDetails, LocalizedFailure},
    strings::Strings,
    text, BridgeCloudProvider, BridgeError, BridgeErrorCategory, BridgeOpenError, BridgeStoredAt,
};
use bae_gpui_bae_kit_services::{ActivityProblemId, AppProblem};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LoadStep {
    List,
    Open {
        library_id: String,
    },
    /// A reset that loads the library again from where it is stored.
    Reset {
        library_id: String,
        from: BridgeStoredAt,
    },
    /// A development build's `--dev-reset` launch.
    DevReset,
}

impl LoadStep {
    pub fn title(&self, strings: &Strings) -> Cow<'static, str> {
        match self {
            Self::List => text!(strings, Core, "ui.load_error.library_list.title"),
            Self::Open { .. } => Self::open_title(strings),
            Self::Reset { from, .. } => {
                strings.message(&bridge_reset_words(from.clone()).failed).into_owned().into()
            }
            Self::DevReset => text!(strings, Localizable, "Dev reset failed"),
        }
    }

    /// What the person can do next, for a step that no button runs again.
    pub fn advice(&self, strings: &Strings) -> Option<Cow<'static, str>> {
        match self {
            Self::List | Self::Open { .. } | Self::Reset { .. } => None,
            Self::DevReset => Some(text!(strings, Core, "ui.gpui.load_error.dev_reset_advice")),
        }
    }

    /// The title of a failed open.
    pub fn open_title(strings: &Strings) -> Cow<'static, str> {
        text!(strings, Localizable, "Could not open")
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LoadAction {
    Retry,
    RetryAfterUnlock,
    /// Offer the reset that loads the library again from where it is stored.
    OfferReset(BridgeStoredAt),
    SignIn(BridgeCloudProvider),
    /// Finish the reset that stopped partway, which loads the library from there.
    FinishReset(BridgeStoredAt),
    FinishRestore,
    FinishDeletion,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LoadError {
    pub step: LoadStep,
    pub error: BridgeError,
    pub action: Option<LoadAction>,
}

impl LoadError {
    pub fn list(error: BridgeError) -> Option<Self> {
        let action = retry(&error);
        Self::new(LoadStep::List, error, action)
    }

    pub fn open(library_id: String, error: BridgeOpenError) -> Option<Self> {
        let (error, action) = match error {
            BridgeOpenError::ResetOffered { from, error } => {
                (error, Some(LoadAction::OfferReset(from)))
            }
            BridgeOpenError::ResetUnfinished { from, error } => {
                (error, Some(LoadAction::FinishReset(from)))
            }
            BridgeOpenError::RestoreUnfinished { error } => {
                (error, Some(LoadAction::FinishRestore))
            }
            BridgeOpenError::DeletionUnfinished { error } => {
                (error, Some(LoadAction::FinishDeletion))
            }
            BridgeOpenError::KeychainLocked { error } => {
                (error, Some(LoadAction::RetryAfterUnlock))
            }
            BridgeOpenError::Failed { error } => {
                let action = retry(&error);
                (error, action)
            }
        };
        Self::new(LoadStep::Open { library_id }, error, action)
    }

    pub fn reset(library_id: String, from: BridgeStoredAt, error: BridgeError) -> Option<Self> {
        let action = match &error {
            BridgeError::Diagnostic {
                category:
                    BridgeErrorCategory::SignedOut {
                        provider:
                            provider @ (BridgeCloudProvider::Dropbox | BridgeCloudProvider::OneDrive),
                    },
                ..
            } => Some(LoadAction::SignIn(provider.clone())),
            _ => retry(&error),
        };
        Self::new(LoadStep::Reset { library_id, from }, error, action)
    }

    /// A failed dev reset, which only another launch runs again.
    pub fn dev_reset(error: BridgeError) -> Option<Self> {
        Self::new(LoadStep::DevReset, error, None)
    }

    fn new(step: LoadStep, error: BridgeError, action: Option<LoadAction>) -> Option<Self> {
        (!error.is_silent()).then_some(Self { step, error, action })
    }

    /// The library whose open failed, when the failed step is an open.
    pub fn failed_open(&self) -> Option<&str> {
        match &self.step {
            LoadStep::Open { library_id } => Some(library_id),
            LoadStep::List | LoadStep::Reset { .. } | LoadStep::DevReset => None,
        }
    }

    pub fn problem(&self, strings: &Strings) -> AppProblem {
        AppProblem {
            id: ActivityProblemId::LibraryLoad,
            title: self.step.title(strings).into_owned(),
            advice: None,
            error: self.error.clone(),
        }
    }
}

fn retry(error: &BridgeError) -> Option<LoadAction> {
    error.offers_retry().then_some(LoadAction::Retry)
}
