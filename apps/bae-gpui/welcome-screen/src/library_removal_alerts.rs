//! The alerts of removing a library from the welcome screen: the confirmation, and the failure
//! of the count before it or of the removal.

use bae_gpui_bae_kit::{
    bridge_words::{LocalizedFailure, Title},
    strings::Strings,
    text, BridgeLibrary,
};
use bae_gpui_bae_kit_services::{FailedRemoval, PendingRemoval};
use bae_gpui_bae_kit_views::{AlertAnswer, AlertButtonRole, AlertRequest, WindowAction};
use bae_gpui_services::library_removal_confirmation::{LibraryRemovalConfirmation, RemovalEnding};

/// Ask to end the library of `pending`, naming it. When this computer counted changes it hasn't
/// sent, the message leads with a warning.
pub(crate) fn confirmation(
    pending: &PendingRemoval,
    strings: &Strings,
    confirm: WindowAction,
    cancel: WindowAction,
) -> AlertRequest {
    let PendingRemoval { library, loss } = pending;
    let ending = RemovalEnding::of(library);
    let message = LibraryRemovalConfirmation::message(library, *loss, strings);
    let message = if LibraryRemovalConfirmation::warns_of_unsent(*loss) {
        text!(strings, Localizable, "Unsent changes will be lost. %@", message.as_str())
            .into_owned()
    } else {
        message
    };
    // Removing loses nothing (the library stays in the cloud), so only a never-synced library's
    // Delete is red.
    let role = match ending {
        RemovalEnding::Remove => AlertButtonRole::Action,
        RemovalEnding::Delete => AlertButtonRole::Destructive,
    };
    let answers = vec![
        AlertAnswer { label: ending.action(strings).into(), role, choose: confirm },
        cancel_answer(strings, cancel),
    ];
    let title = LibraryRemovalConfirmation::title(library, strings);
    request(title, message, false, answers)
}

/// Say why the count or the removal of `failed`'s library failed, with Retry and Cancel, or with
/// OK alone when a retry can't get past it. Nothing for a cancelled call, which is no failure.
pub(crate) fn failure(
    failed: &FailedRemoval,
    strings: &Strings,
    retry: WindowAction,
    dismiss: WindowAction,
) -> Option<AlertRequest> {
    let FailedRemoval { library, error, .. } = failed;
    let shown = error.display_error(strings)?;
    let answers = if shown.offers_retry {
        let label = text!(strings, Localizable, "Retry").into_owned();
        vec![
            AlertAnswer { label: label.into(), role: AlertButtonRole::Action, choose: retry },
            cancel_answer(strings, dismiss),
        ]
    } else {
        let label = text!(strings, Localizable, "OK").into_owned();
        vec![AlertAnswer { label: label.into(), role: AlertButtonRole::Action, choose: dismiss }]
    };
    Some(request(failure_title(library, strings), shown.line.clone(), true, answers))
}

fn failure_title(library: &BridgeLibrary, strings: &Strings) -> String {
    let name = library.title(strings);
    text!(strings, Localizable, "Could not remove %@", name.as_ref()).into_owned()
}

fn cancel_answer(strings: &Strings, choose: WindowAction) -> AlertAnswer {
    let label = text!(strings, Localizable, "Cancel").into_owned();
    AlertAnswer { label: label.into(), role: AlertButtonRole::Cancel, choose }
}

fn request(
    title: String,
    message: String,
    states_failure: bool,
    answers: Vec<AlertAnswer>,
) -> AlertRequest {
    AlertRequest {
        title: title.into(),
        message: Some(message.into()),
        details: None,
        suppression: None,
        answers,
        states_failure,
        scrim: true,
    }
}
