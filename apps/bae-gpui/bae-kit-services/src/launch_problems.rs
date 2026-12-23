use bae_gpui_bae_kit::{strings::Strings, text, BridgeError};

use crate::{ActivityProblemId, AppProblem};

/// What launch found wrong that no library opening or closing changes. Recorded once, when the app
/// launches, and kept for the run, apart from any library's own failures.
#[derive(Clone, Default)]
pub struct LaunchProblems {
    /// Why this build can't sign in to Dropbox or OneDrive.
    pub sign_in_settings: Option<BridgeError>,
}

impl LaunchProblems {
    pub fn sign_in_problem(&self, strings: &Strings) -> Option<AppProblem> {
        Some(AppProblem {
            id: ActivityProblemId::SignInSettings,
            title: text!(strings, Core, "ui.load_error.sign_in_settings.title").into_owned(),
            advice: Some(text!(strings, Core, "ui.load_error.sign_in_settings.line").into_owned()),
            error: self.sign_in_settings.as_ref()?.clone(),
        })
    }
}
