//! Resetting a copy of a library that core found behind another installation of its device.

use bae_gpui_bae_kit::{
    bridge_words::DisplayError, diagnostics::report_bug, strings::Strings, BridgeCopyReset,
    BridgeCopyResetNotice, BridgeError, BridgeMessage, BridgeSyncResetCause,
};
use bae_gpui_bae_kit_services::{LibraryBootstrapHost, LibraryCalls};
use bae_gpui_services::desktop_services::DesktopServices;
use bae_gpui_welcome_screen::{ResetCause, ResetChoice, ResetPrompt};
use gpui::{Context, Task};

use crate::{app_service::AppService, diagnostics::log_failure, RootView};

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
    /// installation, which it decides at most once, and resets it. Dropping the task, as the
    /// library's close does, ends the wait.
    pub(super) fn wait_for_copy_reset(
        &self,
        service: &AppService<H::Handle>,
        cx: &mut Context<Self>,
    ) -> Task<()>
    where
        H::Handle: LibraryCalls,
    {
        let library_id = service.shared().library_id(cx).to_owned();
        let wait = service.copy_reset();
        cx.spawn(async move |root, cx| {
            let decided = wait.await;
            // A released view has no library left to reset.
            drop(root.update(cx, |root, cx| match decided {
                Ok(reset) => root.reset_copy_behind(library_id, reset, cx),
                // The library closed or bae shuts down first.
                Err(error @ (BridgeError::Cancelled | BridgeError::ShuttingDown)) => {
                    log_failure("Wait for a copy reset", &error)
                }
                Err(error) => {
                    let detail = format!("{error:?}");
                    report_bug(&root.reporter, "Wait for a copy reset", &detail, &detail);
                }
            }));
        })
    }

    /// Closes the library and resets this computer's copy of it at once, without asking.
    fn reset_copy_behind(
        &mut self,
        library_id: String,
        reset: BridgeCopyReset,
        cx: &mut Context<Self>,
    ) {
        tracing::info!(target: "bae_gpui", "Another installation uses this device's id; resetting");
        // The person's quit goes on. Core decides again once the library next opens.
        if self.lifecycle.closing_window.is_some() {
            return;
        }
        self.lifecycle.copy_reset = reset.notice.map(|notice| CopyReset {
            library_id: library_id.clone(),
            notice,
            finished: false,
        });
        let cause = ResetCause::Sync(BridgeSyncResetCause::Replaced);
        self.reset_chosen(&library_id, ResetPrompt::Offered(cause), ResetChoice::Reset, cx);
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
