//! A write that a button of a sheet starts.

use std::future::Future;

use bae_gpui_bae_kit::{diagnostics::error_failed_call, BridgeError};
use bae_gpui_bae_kit_services::ImageCore;
use bae_gpui_picture_gallery::PictureServices;
use gpui::{Context, Window};

/// Run `write`, which goes on after the sheet closes. A write that ends well runs `done` on the
/// sheet while it lives. One that fails runs `failed` on it, and shows why in the window's alert.
pub(crate) fn run_sheet_write<T: 'static, S: 'static, H: ImageCore>(
    services: &PictureServices<S, H>,
    operation: &'static str,
    write: impl Future<Output = Result<(), BridgeError>> + 'static,
    done: fn(&mut T, &mut Window, &mut Context<T>),
    failed: fn(&mut T, &mut Context<T>),
    window: &mut Window,
    cx: &mut Context<T>,
) {
    let mut sent = services.unanswered().command();
    let failures = services.clone();
    let window = window.window_handle();
    cx.spawn(async move |sheet, cx| {
        match sent.run(write).await {
            // A window that has closed took its sheet with it.
            Ok(()) => {
                drop(window.update(cx, |_, window, cx| {
                    sheet.update(cx, |sheet, cx| done(sheet, window, cx))
                }))
            }
            Err(error) => {
                error_failed_call(operation, &error);
                // A closed sheet has no button to turn back on.
                drop(sheet.update(cx, failed));
                cx.update(|cx| failures.show_error(window.window_id(), &error, cx));
            }
        }
        drop(sent);
    })
    .detach();
}
