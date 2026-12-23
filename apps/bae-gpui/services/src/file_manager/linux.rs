use std::{fmt::Display, fs::File, path::PathBuf};

use ashpd::{
    desktop::{open_uri::OpenDirectoryRequest, ResponseError},
    zbus::{self, Connection},
};
use gpui::{App, Task, Window};
use url::Url;

use super::FileManagerError;
use crate::portal_owner::{portal_owner, PortalOwner};

/// The errors of a session whose file manager does not take a method.
const NO_METHOD: [&str; 4] = [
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
    let owner = portal_owner(window);
    cx.spawn(async move |_| {
        // The URI keeps each byte of the path, whatever its encoding.
        let address = Url::from_file_path(&folder)
            .map_err(|()| failed(&"the folder's path is not absolute"))?;
        if ask_file_manager("ShowItems", &address).await? {
            return Ok(());
        }
        match ask_portal(folder, owner).await? {
            PortalAnswer::Opened => Err(FileManagerError::NotSelected),
            PortalAnswer::Closed => Ok(()),
        }
    })
}

pub(super) fn open(
    folder: PathBuf,
    window: &mut Window,
    cx: &mut App,
) -> Task<Result<(), FileManagerError>> {
    let owner = portal_owner(window);
    cx.spawn(async move |_| {
        let address = Url::from_directory_path(&folder)
            .map_err(|()| failed(&"the folder's path is not absolute"))?;
        if !ask_file_manager("ShowFolders", &address).await? {
            // The portal has no request that opens a folder's contents, so it opens the
            // directory that contains the folder.
            ask_portal(folder, owner).await?;
        }
        Ok(())
    })
}

fn failed(error: &dyn Display) -> FileManagerError {
    tracing::warn!("Could not show a folder in the file manager: {error}");
    FileManagerError::Failed
}

/// Calls `method` of the session's file manager on `address`. False when the session has no
/// file manager that takes it.
async fn ask_file_manager(method: &str, address: &Url) -> Result<bool, FileManagerError> {
    let connection = Connection::session().await.map_err(|error| failed(&error))?;
    let answer = connection
        .call_method(
            Some("org.freedesktop.FileManager1"),
            "/org/freedesktop/FileManager1",
            Some("org.freedesktop.FileManager1"),
            method,
            &([address.as_str()].as_slice(), ""),
        )
        .await;
    match answer {
        Ok(_) => Ok(true),
        Err(zbus::Error::MethodError(name, ..)) if NO_METHOD.contains(&name.as_str()) => {
            tracing::info!("The file manager does not take {method}: {}", name.as_str());
            Ok(false)
        }
        Err(error) => Err(failed(&error)),
    }
}

/// How the portal's request for the containing directory ended.
enum PortalAnswer {
    Opened,
    /// The person closed the portal's dialog, so nothing opened and nothing failed.
    Closed,
}

/// Asks the desktop portal to open the directory that contains `folder`.
async fn ask_portal(folder: PathBuf, owner: PortalOwner) -> Result<PortalAnswer, FileManagerError> {
    let owner = owner.identifier().await;
    #[expect(
        clippy::disallowed_methods,
        reason = "opens the folder itself for the portal and reads no library file"
    )]
    let directory = File::open(&folder).map_err(|error| failed(&error))?;
    let request = OpenDirectoryRequest::default().identifier(owner).send(&directory).await;
    match request.and_then(|request| request.response()) {
        Ok(()) => Ok(PortalAnswer::Opened),
        Err(
            ashpd::Error::Response(ResponseError::Cancelled)
            | ashpd::Error::Portal(ashpd::PortalError::Cancelled(_)),
        ) => Ok(PortalAnswer::Closed),
        Err(error) => Err(failed(&error)),
    }
}
