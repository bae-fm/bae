use std::{
    ffi::OsString,
    os::unix::ffi::OsStringExt,
    path::{Path, PathBuf},
};

use ashpd::{
    desktop::{
        file_chooser::{FileFilter, SelectedFiles},
        ResponseError,
    },
    WindowIdentifier,
};
use bae_gpui_bae_kit::picture_mime_types;
use gpui::AsyncWindowContext;
use raw_window_handle::{HasDisplayHandle, HasWindowHandle};

use super::{FilePanelError, FilePanelMode, NativeResult};

pub(super) async fn pick(
    mode: &FilePanelMode,
    initial_directory: Option<&Path>,
    title: &str,
    images: &str,
    cx: &mut AsyncWindowContext,
) -> NativeResult {
    let setup = |error: raw_window_handle::HandleError| FilePanelError::Setup(error.to_string());
    let (window, display) = cx
        .update(|window, _| {
            Ok::<_, FilePanelError>((
                HasWindowHandle::window_handle(window).map_err(setup)?.as_raw(),
                window.display_handle().map_err(setup)?.as_raw(),
            ))
        })
        .map_err(|error| FilePanelError::Setup(error.to_string()))??;
    // FilePanels prevents the owner from closing while the modal request runs.
    let owner =
        WindowIdentifier::from_raw_handle(&window, Some(&display)).await.ok_or_else(|| {
            FilePanelError::Setup("The compositor did not export the owner window".into())
        })?;

    let request = match mode {
        FilePanelMode::Save { suggested_name } => {
            SelectedFiles::save_file()
                .identifier(owner)
                .title(title)
                .modal(true)
                .current_name(suggested_name.as_str())
                .current_folder::<&Path>(initial_directory)
                .map_err(|error| FilePanelError::Setup(error.to_string()))?
                .send()
                .await
        }
        mode => {
            let mut request = SelectedFiles::open_file()
                .identifier(owner)
                .title(title)
                .modal(true)
                .multiple(false)
                .directory(matches!(
                    mode,
                    FilePanelMode::Directory | FilePanelMode::OutputDirectory
                ))
                .current_folder::<&Path>(initial_directory)
                .map_err(|error| FilePanelError::Setup(error.to_string()))?;
            if *mode == FilePanelMode::Image {
                let mut filter = FileFilter::new(images);
                for mime in picture_mime_types() {
                    filter = filter.mimetype(mime);
                }
                request = request.filter(filter.clone()).current_filter(filter);
            }
            request.send().await
        }
    };
    let response = request.and_then(|request| request.response());
    let files = match response {
        Ok(files) => files,
        Err(
            ashpd::Error::Response(ResponseError::Cancelled)
            | ashpd::Error::Portal(ashpd::PortalError::Cancelled(_)),
        ) => return Ok(None),
        Err(ashpd::Error::Response(error)) => {
            return Err(FilePanelError::Dialog(error.to_string()))
        }
        Err(error) => return Err(FilePanelError::Portal(error.to_string())),
    };
    let [uri] = files.uris() else {
        return Err(FilePanelError::InvalidSelection);
    };
    local_path(uri.as_str()).map(Some)
}

/// Decode the portal's local file URI without normalizing path segments or
/// converting the path to Unicode.
pub fn local_path(uri: &str) -> Result<PathBuf, FilePanelError> {
    let invalid = FilePanelError::InvalidSelection;
    let (scheme, path) = uri.split_once(':').ok_or(FilePanelError::InvalidSelection)?;
    if !scheme.eq_ignore_ascii_case("file") {
        return Err(invalid);
    }
    let path = if let Some(authority) = path.strip_prefix("//") {
        let slash = authority.find('/').ok_or(FilePanelError::InvalidSelection)?;
        let (host, path) = authority.split_at(slash);
        if !host.is_empty() && !host.eq_ignore_ascii_case("localhost") {
            return Err(invalid);
        }
        path
    } else {
        path
    };
    if !path.starts_with('/') || path.contains(['?', '#']) {
        return Err(invalid);
    }
    for (index, byte) in path.bytes().enumerate() {
        if byte == b'%'
            && !path
                .as_bytes()
                .get(index + 1..index + 3)
                .is_some_and(|escape| escape.iter().all(u8::is_ascii_hexdigit))
        {
            return Err(invalid);
        }
    }
    let bytes: Vec<u8> = percent_encoding::percent_decode_str(path).collect();
    if bytes.contains(&0) {
        return Err(invalid);
    }
    Ok(OsString::from_vec(bytes).into())
}
