//! The alerts that ask before an album, one of its releases or a playlist is deleted: what
//! goes with it, what stays, and the delete itself. A window's `Presentations` closes the alert on either
//! button, so the delete runs once.

use std::rc::Rc;

use bae_gpui_bae_kit::{strings::Strings, text};
use bae_gpui_bae_kit_views::{AlertAnswer, AlertButtonRole, AlertRequest};
use gpui::{App, SharedString, Window};

/// The alert before an album is deleted; Delete runs `delete`.
pub fn delete_album_confirmation(
    strings: &Strings,
    delete: impl Fn(&mut Window, &mut App) + 'static,
) -> AlertRequest {
    confirmation(
        text!(strings, Localizable, "Delete album").into_owned().into(),
        text!(
            strings,
            Localizable,
            "bae will permanently delete every release of this album from your devices and the cloud, and keep the original files in your folders."
        )
        .into_owned()
        .into(),
        strings,
        delete,
    )
}

/// The alert before one release of an album is deleted; Delete runs `delete`.
pub fn delete_release_confirmation(
    strings: &Strings,
    delete: impl Fn(&mut Window, &mut App) + 'static,
) -> AlertRequest {
    confirmation(
        text!(strings, Localizable, "Delete release").into_owned().into(),
        text!(
            strings,
            Localizable,
            "bae will permanently delete this release from your devices and the cloud, and keep the original files in your folders."
        )
        .into_owned()
        .into(),
        strings,
        delete,
    )
}

/// The alert before the playlist `name` is deleted; Delete runs `delete`.
pub fn delete_playlist_confirmation(
    strings: &Strings,
    name: &str,
    delete: impl Fn(&mut Window, &mut App) + 'static,
) -> AlertRequest {
    confirmation(
        text!(strings, Localizable, "playlist.delete.title", name).into_owned().into(),
        text!(
            strings,
            Localizable,
            "bae will delete this playlist from every device. Its tracks stay in the library."
        )
        .into_owned()
        .into(),
        strings,
        delete,
    )
}

fn confirmation(
    title: SharedString,
    message: SharedString,
    strings: &Strings,
    delete: impl Fn(&mut Window, &mut App) + 'static,
) -> AlertRequest {
    let answer = |label: std::borrow::Cow<'_, str>, role, choose| AlertAnswer {
        label: label.into_owned().into(),
        role,
        choose,
    };
    AlertRequest {
        title,
        message: Some(message),
        details: None,
        suppression: None,
        answers: vec![
            answer(
                text!(strings, Localizable, "Delete"),
                AlertButtonRole::Destructive,
                Rc::new(delete),
            ),
            answer(
                text!(strings, Localizable, "Cancel"),
                AlertButtonRole::Cancel,
                Rc::new(|_: &mut Window, _: &mut App| {}),
            ),
        ],
        states_failure: false,
        scrim: true,
    }
}
