//! Handing text to Windows' share sheet. Linux has no share sheet, so its
//! screens offer Copy alone.

use std::borrow::Cow;

use bae_gpui_bae_kit::{strings::Strings, text};
use gpui::{App, Global, Window};
use windows::{
    core::{factory, Ref, HSTRING},
    ApplicationModel::DataTransfer::{DataRequestedEventArgs, DataTransferManager},
    Foundation::TypedEventHandler,
    Win32::UI::Shell::IDataTransferManagerInterop,
};

use crate::window_owner::window_owner;

/// Why the share sheet did not open.
#[derive(Debug, PartialEq, Eq)]
pub struct ShareError;

impl ShareError {
    pub fn message(&self, strings: &Strings) -> Cow<'static, str> {
        text!(strings, Core, "ui.gpui.share.failed")
    }
}

/// The handler that answers the open share sheet with its text. The next share
/// replaces it, so one window never answers with two texts.
struct Offer {
    manager: DataTransferManager,
    token: i64,
}

impl Global for Offer {}

impl Drop for Offer {
    fn drop(&mut self) {
        if let Err(error) = self.manager.RemoveDataRequested(self.token) {
            tracing::warn!("Windows kept a finished share's handler: {error}");
        }
    }
}

/// Open the share sheet over `window` to share `text` under `title`. The text
/// can be a pairing or invite code, so it never reaches the log.
pub fn share_text(
    title: &str,
    text: &str,
    window: &mut Window,
    cx: &mut App,
) -> Result<(), ShareError> {
    let failed = |error: &dyn std::fmt::Display| {
        tracing::warn!("Windows could not open the share sheet: {error}");
        ShareError
    };
    let owner = window_owner(window).map_err(|error| failed(&error))?;
    if cx.has_global::<Offer>() {
        cx.remove_global::<Offer>();
    }
    offer(HSTRING::from(title), HSTRING::from(text), owner, cx).map_err(|error| failed(&error))
}

fn offer(
    title: HSTRING,
    text: HSTRING,
    owner: windows::Win32::Foundation::HWND,
    cx: &mut App,
) -> windows::core::Result<()> {
    let interop = factory::<DataTransferManager, IDataTransferManagerInterop>()?;
    // SAFETY: `owner` is this process's live window.
    let manager: DataTransferManager = unsafe { interop.GetForWindow(owner) }?;
    let handler = TypedEventHandler::new(move |_, request: Ref<DataRequestedEventArgs>| {
        let data = request.ok()?.Request()?.Data()?;
        data.Properties()?.SetTitle(&title)?;
        data.SetText(&text)
    });
    let token = manager.DataRequested(&handler)?;
    cx.set_global(Offer { manager, token });
    // SAFETY: `owner` is this process's live window.
    unsafe { interop.ShowShareUIForWindow(owner) }
}
