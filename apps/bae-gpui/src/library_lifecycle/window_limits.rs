//! The window's size limits for what it shows, and the alert when it can't be placed.

use bae_gpui_bae_kit_services::LibraryBootstrapHost;
use bae_gpui_services::desktop_services::DesktopServices;
use gpui::{Context, Window};

use crate::{
    app_screen::AppScreen,
    companion_root::report_placement_failure,
    main_window::{self, MainWindowLimits, WelcomeWindow},
    RootView, WindowPlacementError,
};

impl<H: LibraryBootstrapHost<Handle: DesktopServices>> RootView<H> {
    /// Says in the window's alert that bae could not place the window.
    pub(crate) fn report_placement_failure(
        &self,
        error: &WindowPlacementError,
        window: &Window,
        cx: &mut Context<Self>,
    ) {
        report_placement_failure(&self.alert, &self.strings, error, window, cx);
    }

    /// The window's size limits for what it shows: the library's, or a setup screen's. Loading
    /// keeps the limits the window has.
    fn screen_limits(&self) -> Option<MainWindowLimits> {
        match &self.screen {
            AppScreen::Loading(_) => None,
            AppScreen::Home if self.lifecycle.service.is_some() => Some(MainWindowLimits::Library),
            _ => Some(MainWindowLimits::Fixed(WelcomeWindow::SIZE)),
        }
    }

    pub(crate) fn follow_screen_limits(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(limits) = self.screen_limits() else { return };
        // A window leaves full screen or maximized only by a toggle, which a second one sent
        // before the desktop answers would undo, so the window takes limits as they change.
        if self.limits == Some(limits) {
            return;
        }
        let leaves_setup = matches!(self.limits.replace(limits), Some(MainWindowLimits::Fixed(_)));
        if leaves_setup && limits == MainWindowLimits::Library {
            if let Err(error) = main_window::open_library_size(window, cx) {
                self.report_placement_failure(&error, window, cx);
            }
        } else {
            limits.apply(window);
        }
        cx.notify();
    }
}
