//! Retries a locked library's open when the desktop says the person's session unlocked.

#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "windows")]
mod windows;

use gpui::{Context, Task, Window};

use crate::RootView;

/// Follows the unlocks of `window`'s session for as long as the returned task is kept. A desktop
/// that reports none keeps *Try again*.
pub(super) fn listen(window: &Window, cx: &mut Context<RootView>) -> Task<()> {
    let (unlocked, unlocks) = async_channel::unbounded();
    #[cfg(target_os = "linux")]
    let watching = {
        let _ = window;
        cx.background_executor().spawn(async move {
            if let Err(error) = linux::watch(unlocked).await {
                tracing::warn!(%error, "Could not watch for the session's unlock");
            }
        })
    };
    #[cfg(target_os = "windows")]
    if let Err(error) = windows::watch(window, unlocked) {
        tracing::warn!(%error, "Could not watch for the session's unlock");
    }
    cx.spawn(async move |root, cx| {
        #[cfg(target_os = "linux")]
        let _watching = watching;
        // The channel closes when the desktop stops reporting, and the root view goes with its
        // window.
        while unlocks.recv().await.is_ok() {
            if root.update(cx, |root, cx| root.retry_locked_open(cx)).is_err() {
                return;
            }
        }
    })
}
