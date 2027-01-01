//! The alerts that ask before an album, one of its releases or a playlist is deleted: what
//! goes with it, what stays, and the delete itself. A window's `Presentations` closes the alert on either
//! button, so the delete runs once.

use std::rc::Rc;

use bae_gpui_bae_kit::{strings::Strings, text, LibraryHome};
use bae_gpui_bae_kit_views::{AlertButtonRole, AlertRequest};
use gpui::{App, SharedString, Window};

/// The alert before an album is deleted from a library kept at `home`; Delete runs `delete`. Where a
/// computer keeps the library, another of the person's computers may have imported the files.
pub fn delete_album_confirmation(
    home: &LibraryHome,
    strings: &Strings,
    delete: impl Fn(&mut Window, &mut App) + 'static,
) -> AlertRequest {
    confirmation(
        text!(strings, Localizable, "Delete album").into_owned().into(),
        match home {
            LibraryHome::Cloud => text!(
                strings,
                Localizable,
                "bae will permanently delete every release of this album from your devices and the cloud, and keep the original files in your folders."
            ),
            LibraryHome::ThisComputer | LibraryHome::Computer(_) => text!(
                strings,
                Localizable,
                "bae will permanently delete every release of this album from your devices, and keep the original files in the folders they were imported from."
            ),
        }
        .into_owned()
        .into(),
        strings,
        delete,
    )
}

/// The alert before one release of an album is deleted from a library kept at `home`; Delete runs
/// `delete`.
pub fn delete_release_confirmation(
    home: &LibraryHome,
    strings: &Strings,
    delete: impl Fn(&mut Window, &mut App) + 'static,
) -> AlertRequest {
    confirmation(
        text!(strings, Localizable, "Delete release").into_owned().into(),
        match home {
            LibraryHome::Cloud => text!(
                strings,
                Localizable,
                "bae will permanently delete this release from your devices and the cloud, and keep the original files in your folders."
            ),
            LibraryHome::ThisComputer | LibraryHome::Computer(_) => text!(
                strings,
                Localizable,
                "bae will permanently delete this release from your devices, and keep the original files in the folders they were imported from."
            ),
        }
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
    let label = text!(strings, Localizable, "Delete").into_owned().into();
    let role = AlertButtonRole::Destructive;
    AlertRequest::confirmation(title, Some(message), label, role, strings, Rc::new(delete))
}
