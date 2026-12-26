//! Resetting a copy of a library that core found behind another installation of its device.

use bae_gpui_bae_kit::{
    bridge_words::DisplayError, strings::Strings, BridgeCopyResetNotice, BridgeError,
    BridgeMessage, BridgeSyncResetCause,
};
use bae_gpui_bae_kit::{diagnostics::AppBug, unless_released::UpdateUnlessReleased};
use bae_gpui_bae_kit_services::{LibraryBootstrapHost, LibraryCalls, ResetLibrary};
use bae_gpui_services::desktop_services::DesktopServices;
use bae_gpui_welcome_screen::{ResetCause, ResetPrompt};
use gpui::{Context, Task};

use super::LibraryRequest;
use crate::{app_service::AppService, RootView};

/// A reset that core had bae run at once and that did not keep some unsent work, which the app
/// says once that library opens again.
pub(super) struct CopyReset {
    library_id: String,
    notice: BridgeCopyResetNotice,
    /// Whether the reset has finished. A library that opens without one has nothing to say.
    finished: bool,
}

impl CopyReset {
    /// The notice's sentences, in the person's language.
    fn words(&self, strings: &Strings) -> String {
        let intro = BridgeMessage { key: self.notice.intro_key.clone(), args: Vec::new() };
        std::iter::once(strings.message(&intro))
            .chain(self.notice.counts.iter().map(|count| strings.count_label(count)))
            .collect::<Vec<_>>()
            .join(" ")
    }
}

impl<H: LibraryBootstrapHost<Handle: DesktopServices>> RootView<H> {
    /// Waits for core to decide that the copy of `service`'s library is behind another
    /// installation, which it decides at most once, and has the open library keep that decision
    /// until its reset runs. Dropping the task, as the library's close does, ends the wait.
    pub(super) fn wait_for_copy_reset(
        &self,
        service: &AppService<H::Handle>,
        cx: &mut Context<Self>,
    ) -> Task<()>
    where
        H::Handle: LibraryCalls,
    {
        let wait = service.copy_reset();
        cx.spawn(async move |root, cx| {
            let decided = wait.await;
            // A released view has no library left to reset.
            root.update_unless_released(cx, |root, cx| match decided {
                Ok(reset) => match &mut root.lifecycle.service {
                    Some(service) => {
                        tracing::debug!(target: "bae_gpui", "Core found this copy behind");
                        service.hold_copy_reset(reset);
                        root.reset_copy_behind(cx);
                    }
                    // The library's close drops this wait, so no decision comes without one.
                    None => {
                        let detail = "no library is open";
                        root.reporter.bug_reports().report("Reset a copy that is behind", detail);
                    }
                },
                Err(BridgeError::Cancelled | BridgeError::ShuttingDown) => tracing::debug!(
                    target: "bae_gpui",
                    "The library closed or bae shut down before core decided on a copy reset"
                ),
                Err(error) => {
                    let bug = AppBug::of_error("Waiting for a copy reset failed", &error);
                    root.reporter.bug_reports().report("Wait for a copy reset", bug);
                }
            });
        })
    }

    /// Closes the open library and resets this computer's copy of it at once, without asking,
    /// when core found that copy behind. A quit goes on instead, and the library keeps core's
    /// decision: the reset runs once the library shows again, or when the quit's save fails.
    pub(super) fn reset_copy_behind(&mut self, cx: &mut Context<Self>) {
        if self.lifecycle.closing_window.is_some() {
            return;
        }
        let Some(service) = &mut self.lifecycle.service else { return };
        let Some(reset) = service.take_copy_reset() else { return };
        let library_id = service.shared().library_id(cx).to_owned();
        tracing::info!(target: "bae_gpui", "Another installation uses this device's id; resetting");
        self.lifecycle.copy_reset = reset.notice.map(|notice| CopyReset {
            library_id: library_id.clone(),
            notice,
            finished: false,
        });
        let reset = ResetLibrary::Confirm { library_id, device_name: self.reset_device_name() };
        let cause = ResetCause::Sync(BridgeSyncResetCause::Replaced);
        // The person asked for no reset, so this is no new request: why their last switch failed
        // stays for Activity to show once the library opens again.
        let request = LibraryRequest::Reset(reset, ResetPrompt::Offered(cause), None);
        self.perform(request, None, cx);
    }

    /// The reset of `library_id` has finished.
    pub(super) fn copy_reset_finished(&mut self, library_id: &str) {
        if let Some(reset) = &mut self.lifecycle.copy_reset {
            if reset.library_id == library_id {
                reset.finished = true;
            }
        }
    }

    /// Says what the reset of the library that has just opened did not keep.
    pub(super) fn show_copy_reset_notice(&mut self, library_id: &str, cx: &mut Context<Self>) {
        let Some(reset) = self.lifecycle.copy_reset.take_if(|reset| reset.library_id == library_id)
        else {
            return;
        };
        if reset.finished {
            let words = reset.words(self.strings.read(cx));
            let shown = DisplayError { offers_retry: false, ..DisplayError::new(words) };
            let window = self.window.window_id();
            self.alert.update(cx, |alert, cx| alert.report(window, shown, None, cx));
        }
    }
}
