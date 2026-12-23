use std::path::PathBuf;

use ashpd::{
    desktop::{open_uri::OpenDirectoryRequest, ResponseError},
    zbus::{self, Connection},
    WindowIdentifier,
};
use gpui::{App, Task, Window};
use raw_window_handle::{HasDisplayHandle, HasWindowHandle};
use url::Url;

use super::FileManagerError;

/// The errors of a session whose file manager does not take `ShowItems`.
const NO_SHOW_ITEMS: [&str; 4] = [
    "org.freedesktop.DBus.Error.ServiceUnknown",
    "org.freedesktop.DBus.Error.UnknownObject",
    "org.freedesktop.DBus.Error.UnknownInterface",
    "org.freedesktop.DBus.Error.UnknownMethod",
];

pub(super) fn show(
    folder: PathBuf,
    window: &mut Window,
    cx: &mut App,
) -> Task<Result<(), FileManagerError>> {
    // Without its handles the window cannot own the portal's dialog, which the portal allows.
    let owner = match (HasWindowHandle::window_handle(window), window.display_handle()) {
        (Ok(window), Ok(display)) => Some((window.as_raw(), display.as_raw())),
        (Err(error), _) | (_, Err(error)) => {
            tracing::warn!("The file manager opens with no owner window: {error}");
            None
        }
    };
    cx.spawn(async move |_| {
        let failed = |error: &dyn std::fmt::Display| {
            tracing::warn!("Could not show a folder in the file manager: {error}");
            FileManagerError::Failed
        };
        // The URI keeps each byte of the path, whatever its encoding.
        let address = Url::from_file_path(&folder)
            .map_err(|()| failed(&"the folder's path is not absolute"))?;
        let connection = Connection::session().await.map_err(|error| failed(&error))?;
        let shown = connection
            .call_method(
                Some("org.freedesktop.FileManager1"),
                "/org/freedesktop/FileManager1",
                Some("org.freedesktop.FileManager1"),
                "ShowItems",
                &([address.as_str()].as_slice(), ""),
            )
            .await;
        match shown {
            Ok(_) => return Ok(()),
            Err(zbus::Error::MethodError(name, ..)) if NO_SHOW_ITEMS.contains(&name.as_str()) => {
                tracing::info!("The file manager cannot select a folder: {}", name.as_str());
            }
            Err(error) => return Err(failed(&error)),
        }
        // A compositor that cannot export the window gives no identifier.
        let owner = match owner {
            Some((window, display)) => {
                WindowIdentifier::from_raw_handle(&window, Some(&display)).await
            }
            None => None,
        };
        #[expect(
            clippy::disallowed_methods,
            reason = "a folder the person watches, outside the library store"
        )]
        let directory = std::fs::File::open(&folder).map_err(|error| failed(&error))?;
        let request = OpenDirectoryRequest::default().identifier(owner).send(&directory).await;
        match request.and_then(|request| request.response()) {
            Ok(()) => Err(FileManagerError::NotSelected),
            // The person closed the portal's dialog, so nothing opened and nothing failed.
            Err(
                ashpd::Error::Response(ResponseError::Cancelled)
                | ashpd::Error::Portal(ashpd::PortalError::Cancelled(_)),
            ) => Ok(()),
            Err(error) => Err(failed(&error)),
        }
    })
}
