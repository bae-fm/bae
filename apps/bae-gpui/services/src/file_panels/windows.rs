use std::{
    ffi::OsString,
    os::windows::ffi::{OsStrExt, OsStringExt},
    path::{Path, PathBuf},
};

use bae_gpui_bae_kit::{diagnostics::warn_file_picker, picture_extensions};
use gpui::AsyncWindowContext;
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use windows::{
    core::{HRESULT, PCWSTR},
    Win32::{
        Foundation::{ERROR_CANCELLED, HWND},
        System::Com::{
            CoCreateInstance, CoInitializeEx, CoTaskMemFree, CoUninitialize, CLSCTX_INPROC_SERVER,
            COINIT_APARTMENTTHREADED,
        },
        UI::Shell::{
            Common::COMDLG_FILTERSPEC, FileOpenDialog, FileSaveDialog, IFileDialog,
            IFileOpenDialog, IFileSaveDialog, IShellItem, SHCreateItemFromParsingName,
            FILEOPENDIALOGOPTIONS, FOS_FILEMUSTEXIST, FOS_FORCEFILESYSTEM, FOS_NOCHANGEDIR,
            FOS_OVERWRITEPROMPT, FOS_PATHMUSTEXIST, FOS_PICKFOLDERS, SIGDN_FILESYSPATH,
        },
    },
};

use super::{FilePanelError, FilePanelMode, NativeResult};

pub(super) async fn pick(
    mode: &FilePanelMode,
    initial_directory: Option<&Path>,
    title: &str,
    images: &str,
    cx: &mut AsyncWindowContext,
) -> NativeResult {
    let hwnd = cx
        .update(|window, _| match HasWindowHandle::window_handle(window) {
            Ok(handle) => match handle.as_raw() {
                RawWindowHandle::Win32(handle) => Ok(HWND(handle.hwnd.get() as *mut _)),
                _ => Err(FilePanelError::Setup("The owner has no Win32 window".into())),
            },
            Err(error) => Err(FilePanelError::Setup(error.to_string())),
        })
        .map_err(|error| FilePanelError::Setup(error.to_string()))??;

    // Run on GPUI's STA with no App borrow across the native modal loop.
    let _apartment = Apartment::enter().map_err(setup_error)?;
    if let FilePanelMode::Save { suggested_name } = mode {
        // SAFETY: COM is initialized on this thread. The dialog stays on this thread.
        let dialog: IFileSaveDialog =
            unsafe { CoCreateInstance(&FileSaveDialog, None, CLSCTX_INPROC_SERVER) }
                .map_err(setup_error)?;
        configure(&dialog, initial_directory, title, FOS_OVERWRITEPROMPT).map_err(setup_error)?;
        let name = wide(suggested_name.as_ref());
        // SAFETY: The terminated string lives through the COM call.
        unsafe { dialog.SetFileName(PCWSTR(name.as_ptr())) }.map_err(setup_error)?;
        if !show(&dialog, hwnd)? {
            return Ok(None);
        }
        // SAFETY: Show succeeded on this dialog in its apartment.
        let item = unsafe { dialog.GetResult() }.map_err(dialog_error)?;
        return selected_path(&item);
    }

    // SAFETY: COM is initialized on this thread. The dialog stays on this thread.
    let dialog: IFileOpenDialog =
        unsafe { CoCreateInstance(&FileOpenDialog, None, CLSCTX_INPROC_SERVER) }
            .map_err(setup_error)?;
    let options = if *mode == FilePanelMode::Image {
        let label = wide(images.as_ref());
        let patterns = picture_extensions()
            .map(|extension| format!("*.{extension}"))
            .collect::<Vec<_>>()
            .join(";");
        let patterns = wide(patterns.as_ref());
        let filter = COMDLG_FILTERSPEC {
            pszName: PCWSTR(label.as_ptr()),
            pszSpec: PCWSTR(patterns.as_ptr()),
        };
        // SAFETY: The filter and its strings live through the COM call.
        unsafe { dialog.SetFileTypes(&[filter]) }.map_err(setup_error)?;
        FOS_FILEMUSTEXIST
    } else {
        FOS_PICKFOLDERS
    };
    configure(&dialog, initial_directory, title, options).map_err(setup_error)?;
    if !show(&dialog, hwnd)? {
        return Ok(None);
    }

    // SAFETY: Show succeeded. COM checks the result array and item index.
    let results = unsafe { dialog.GetResults() }.map_err(dialog_error)?;
    if unsafe { results.GetCount() }.map_err(dialog_error)? != 1 {
        return Err(FilePanelError::InvalidSelection);
    }
    let item = unsafe { results.GetItemAt(0) }.map_err(dialog_error)?;
    selected_path(&item)
}

fn configure(
    dialog: &IFileDialog,
    initial_directory: Option<&Path>,
    title: &str,
    options: FILEOPENDIALOGOPTIONS,
) -> windows::core::Result<()> {
    let title = wide(title.as_ref());
    // SAFETY: Strings passed to COM are terminated and live through each call.
    unsafe {
        dialog.SetOptions(options | FOS_FORCEFILESYSTEM | FOS_NOCHANGEDIR | FOS_PATHMUSTEXIST)?;
        dialog.SetTitle(PCWSTR(title.as_ptr()))?;
        if let Some(directory) = initial_directory {
            let directory = wide(directory.as_os_str());
            let opened: windows::core::Result<IShellItem> =
                SHCreateItemFromParsingName(PCWSTR(directory.as_ptr()), None);
            if let Err(error) = opened.and_then(|item| dialog.SetFolder(&item)) {
                warn_file_picker(&format!(
                    "Explorer cannot start in the requested folder: {error}"
                ));
            }
        }
    }
    Ok(())
}

fn show(dialog: &IFileDialog, owner: HWND) -> Result<bool, FilePanelError> {
    // SAFETY: GPUI provided the live owner HWND on this thread.
    match unsafe { dialog.Show(Some(owner)) } {
        Ok(()) => Ok(true),
        Err(error) if error.code() == HRESULT::from_win32(ERROR_CANCELLED.0) => Ok(false),
        Err(error) => Err(dialog_error(error)),
    }
}

fn selected_path(item: &IShellItem) -> NativeResult {
    // SAFETY: GetDisplayName returns a terminated string allocated by COM.
    let path = unsafe { item.GetDisplayName(SIGDN_FILESYSPATH) }.map_err(dialog_error)?;
    let selected = filesystem_path(unsafe { path.as_wide() });
    unsafe { CoTaskMemFree(Some(path.0.cast())) };
    Ok(Some(selected))
}

fn filesystem_path(path: &[u16]) -> PathBuf {
    PathBuf::from(OsString::from_wide(path))
}

#[test]
fn desktop_picker_result_preserves_unc_path() {
    let path: Vec<_> = r"\\server\share\folder".encode_utf16().collect();
    let result = filesystem_path(&path);
    assert!(result.as_os_str().encode_wide().eq(path));
}

#[test]
fn desktop_picker_result_preserves_verbatim_unc_path() {
    let path: Vec<_> = r"\\?\UNC\server\share\picture.jpg".encode_utf16().collect();
    let result = filesystem_path(&path);
    assert!(result.as_os_str().encode_wide().eq(path));
}

fn wide(value: &std::ffi::OsStr) -> Vec<u16> {
    value.encode_wide().chain([0]).collect()
}

struct Apartment;

impl Apartment {
    fn enter() -> windows::core::Result<Self> {
        // SAFETY: Each successful initialization is balanced by Drop.
        unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok()? };
        Ok(Self)
    }
}

impl Drop for Apartment {
    fn drop(&mut self) {
        // SAFETY: This value never leaves the thread that initialized COM.
        unsafe { CoUninitialize() };
    }
}

fn setup_error(error: windows::core::Error) -> FilePanelError {
    FilePanelError::Setup(error.to_string())
}

fn dialog_error(error: windows::core::Error) -> FilePanelError {
    FilePanelError::Dialog(error.to_string())
}
