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
    let message = LibraryRemovalConfirmation::message(library, loss, strings);
    let message = if LibraryRemovalConfirmation::warns_of_unsent(library, loss) {
        text!(strings, Localizable, "Unsent changes will be lost. %@", message.as_str())
            .into_owned()
    } else {
        message
    };
    // Removing loses nothing (the library stays in its storage), so only Delete, which deletes
    // the last copy or the one other devices sync with, is red.
    let role = match ending {
        RemovalEnding::Remove => AlertButtonRole::Action,
        RemovalEnding::Delete => AlertButtonRole::Destructive,
    };
    let confirm = AlertAnswer { label: ending.action(strings).into(), role, choose: confirm };
    let cancel = AlertAnswer::cancel(cancel, strings);
    let title = LibraryRemovalConfirmation::title(library, strings);
    request(title, message, false, confirm, vec![cancel])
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
    let (first_answer, other_answers) = if shown.offers_retry {
        let label = text!(strings, Localizable, "Retry").into_owned();
        let retry =
            AlertAnswer { label: label.into(), role: AlertButtonRole::Action, choose: retry };
        (retry, vec![AlertAnswer::cancel(dismiss, strings)])
    } else {
        (AlertAnswer::ok(AlertButtonRole::Action, dismiss, strings), Vec::new())
    };
    let title = failure_title(library, strings);
    Some(request(title, shown.line.clone(), true, first_answer, other_answers))
}

fn failure_title(library: &BridgeLibrary, strings: &Strings) -> String {
    let name = library.title(strings);
    text!(strings, Localizable, "Could not remove %@", name.as_ref()).into_owned()
}

fn request(
    title: String,
    message: String,
    states_failure: bool,
    first_answer: AlertAnswer,
    other_answers: Vec<AlertAnswer>,
) -> AlertRequest {
    AlertRequest {
        title: title.into(),
        message: Some(message.into()),
        details: None,
        suppression: None,
        first_answer,
        other_answers,
        states_failure,
    }
}
