//! Closing the open library: for another request, for the window's close and for the quit.
use std::sync::Arc;

#[cfg(any(target_os = "linux", target_os = "windows"))]
use bae_gpui_bae_kit::BridgeCopyReset;
use bae_gpui_bae_kit::{text, BridgeError};
use bae_gpui_bae_kit_services::{LibraryBootstrapHost, LibrarySessionHandle};
use bae_gpui_services::desktop_services::DesktopServices;
use gpui::{AnyWindowHandle, App, Context, Task, Window};

use super::{LibraryOperation, LibraryRequest, QuitChange};
use crate::{
    app_screen::{AppScreen, LoadingWork},
    app_service::AppService,
    diagnostics::log_failure,
    library_shutdown_coordinator::LibraryShutdown,
    RootView,
};

/// What a close that the window asked for waits on.
pub(super) enum WindowClose {
    /// Playback saves before the library closes. Dropping the task stops what follows the save.
    #[cfg(any(target_os = "linux", target_os = "windows"))]
    Saving {
        _then_close: Task<()>,
        /// The copy reset core decided on while the save ran, for the library's id. It runs
        /// if the save fails.
        behind: Option<(String, BridgeCopyReset)>,
    },
    /// The library closes, or the open that runs ends.
    Closing,
}

impl<H: LibraryBootstrapHost<Handle: DesktopServices>> RootView<H> {
    /// The window's close quits bae on Windows and Linux, the platforms bae ships it on.
    pub(super) fn start_closing_window(&mut self, close: WindowClose, cx: &mut Context<Self>) {
        self.lifecycle.closing_window = Some(close);
        #[cfg(any(target_os = "linux", target_os = "windows"))]
        cx.emit(QuitChange::Started);
        #[cfg(not(any(target_os = "linux", target_os = "windows")))]
        let _ = cx;
    }

    /// The window stays open: a new request replaced its close, or the save or the close that it
    /// waited on failed. What an earlier request answers leaves the close to go on. Answers
    /// with the close that stopped, when one ran.
    pub(super) fn stop_closing_window(&mut self, cx: &mut Context<Self>) -> Option<WindowClose> {
        self.lifecycle.closing_window.as_ref()?;
        #[cfg(any(target_os = "linux", target_os = "windows"))]
        {
            if let Some(updates) = &self.updates {
                updates.read(cx).cancel_quit();
            }
            cx.emit(QuitChange::Cancelled);
        }
        #[cfg(not(any(target_os = "linux", target_os = "windows")))]
        let _ = cx;
        self.lifecycle.closing_window.take()
    }

    /// Says that closing a library failed, over whatever the window shows next.
    pub(super) fn report_close_failure(&mut self, error: &BridgeError, cx: &mut Context<Self>) {
        let strings = self.strings.read(cx);
        let title = text!(strings, Core, "ui.gpui.library_close.title").into_owned();
        // A cancelled close has no line, so it shows nothing.
        self.alert_failure(self.window.window_id(), error, Some(title), cx);
    }

    /// Closes the open library for this request and each one that comes while it closes. A
    /// failure shows once, whichever request is the newest when the close gives it.
    pub(super) fn close_open_library(
        &mut self,
        service: AppService<H::Handle>,
        progress: Arc<<H::Handle as LibrarySessionHandle>::Closing>,
        cx: &mut Context<Self>,
    ) -> LibraryShutdown {
        let close = service.close(cx.background_executor().clone(), Some(progress), cx);
        let close = cx.spawn(async move |weak, cx| {
            let result = close.await;
            if let Err(error) = &result {
                log_failure("Close the library", error);
                drop(weak.update(cx, |root, cx| root.report_close_failure(error, cx)));
            }
            result
        });
        self.lifecycle.shutdown.begin(close)
    }

    /// Closes the window as its own close does, then has the installer open bae again.
    #[cfg(any(target_os = "linux", target_os = "windows"))]
    pub(crate) fn restart_for_update(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.can_begin_close() {
            return;
        }
        let updates = self.updates.as_ref().expect("the update check asked for the restart");
        updates.read(cx).request_restart();
        if self.begin_close(window.window_handle(), cx) {
            window.remove_window();
        }
    }

    /// A file panel keeps the window open, and a close that runs has its own end.
    fn can_begin_close(&self) -> bool {
        self.file_panels.can_close() && self.lifecycle.closing_window.is_none()
    }

    /// Quit bae. An installed release's installer may then run.
    pub(super) fn finish_app_quit(&self, cx: &mut App) {
        #[cfg(any(target_os = "linux", target_os = "windows"))]
        {
            if let Some(updates) = &self.updates {
                updates.read(cx).finish_quit();
            }
            cx.defer(|cx| cx.quit());
        }
        #[cfg(not(any(target_os = "linux", target_os = "windows")))]
        let _ = cx;
    }

    pub(crate) fn should_close(&mut self, window: AnyWindowHandle, cx: &mut Context<Self>) -> bool {
        self.can_begin_close() && self.begin_close(window, cx)
    }

    /// Close `window`, or start what has to end first. True when it closes now.
    fn begin_close(&mut self, window: AnyWindowHandle, cx: &mut Context<Self>) -> bool {
        #[cfg(any(target_os = "linux", target_os = "windows"))]
        {
            if let Some(updates) = &self.updates {
                updates.read(cx).begin_quit();
            }
            if let Some(service) = &self.lifecycle.service {
                let saving = service.save_playback();
                let then_close = cx.spawn(async move |weak, cx| {
                    let result = saving.await;
                    drop(weak.update(cx, |root, cx| match result {
                        // A save that its library's close cancelled is no failure.
                        Ok(()) | Err(BridgeError::Cancelled | BridgeError::ShuttingDown) => {
                            root.request(LibraryRequest::CloseWindow(window), cx)
                        }
                        Err(error) => {
                            log_failure("Save playback before quitting", &error);
                            let stopped = root.stop_closing_window(cx);
                            root.report_close_failure(&error, cx);
                            if let Some(WindowClose::Saving {
                                behind: Some((library_id, reset)),
                                ..
                            }) = stopped
                            {
                                root.reset_copy_behind(library_id, reset, cx);
                            }
                        }
                    }));
                });
                let saving = WindowClose::Saving { _then_close: then_close, behind: None };
                self.start_closing_window(saving, cx);
                return false;
            }
        }
        let working = match &self.screen {
            AppScreen::Loading(work) => !matches!(work, LoadingWork::FindingLibraries),
            _ => false,
        };
        if self.lifecycle.service.is_some() || working {
            self.start_closing_window(WindowClose::Closing, cx);
            self.request(LibraryRequest::CloseWindow(window), cx);
            return false;
        }
        self.finish_app_quit(cx);
        true
    }

    /// Closes the main window, which quits bae, as *Quit bae* and the window's close command do.
    pub(crate) fn close_main_window(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.should_close(window.window_handle(), cx) {
            window.remove_window();
        }
    }

    pub(crate) fn shutdown(&mut self, cx: &mut App) -> Task<()> {
        let prior = self.lifecycle.operation.take().map(LibraryOperation::supersede);
        self.screen = AppScreen::Home;
        let service = self.lifecycle.service.take();
        let background = cx.background_executor().clone();
        let closing = service.map(|service| service.close(background, None, cx));
        cx.foreground_executor().spawn(async move {
            if let Some(prior) = prior {
                prior.await;
            }
            if let Some(closing) = closing {
                if let Err(error) = closing.await {
                    log_failure("Close the library on shutdown", &error);
                }
            }
        })
    }
}
