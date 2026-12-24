//! The question a save asks once core refuses it because it deletes tracks that have a rating,
//! a play in the history or a playlist entry.

use bae_gpui_bae_kit::{strings::Strings, text};
use bae_gpui_bae_kit_views::{AlertButtonRole, AlertRequest, WindowAction};

/// The alert, whose Save runs `save`.
pub(crate) fn drop_tracks_confirmation(strings: &Strings, save: WindowAction) -> AlertRequest {
    let title = text!(strings, Localizable, "Delete track data?").into_owned();
    let message = text!(
        strings,
        Localizable,
        "Saving changes the release’s track layout, which deletes the current tracks’ ratings, play history and playlist entries."
    )
    .into_owned();
    AlertRequest::confirmation(
        title.into(),
        Some(message.into()),
        text!(strings, Localizable, "Save").into_owned().into(),
        AlertButtonRole::Destructive,
        strings,
        save,
    )
}
