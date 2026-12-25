//! The reset that a development build's `--dev-reset` launch runs before any library opens.

use std::{future::Future, rc::Weak};

use bae_gpui_bae_kit::unless_released::UpdateUnlessReleased;
use bae_gpui_bae_kit::{text, BridgeError};
use bae_gpui_bae_kit_services::LibraryBootstrapHost;
use bae_gpui_components::GpuiProgressContainer;
use bae_gpui_services::{desktop_services::DesktopServices, load_error::LoadError};
use gpui::{AsyncApp, Context, WeakEntity};

use super::{log_progress_failure, HostServices};
use crate::{
    app_screen::{AppScreen, LoadingWork, ProgressScreen},
    diagnostics::log_failure,
    RootView,
};

impl<H: LibraryBootstrapHost<Handle: DesktopServices>> RootView<H> {
    /// Shows the steps of a dev reset from the profile file at `profile`, and gives the call that
    /// runs it.
    pub(super) fn start_dev_reset(
        &mut self,
        services: &HostServices<H>,
        profile: String,
        cx: &mut Context<Self>,
    ) -> impl Future<Output = Result<String, BridgeError>> + use<H> {
        let (setup, steps) = services.wiring.setup_steps(log_progress_failure, cx);
        let view = GpuiProgressContainer::of_steps(
            |strings| text!(strings, Localizable, "Setting up the library…"),
            steps.steps(),
            self.strings.clone(),
            self.theme.clone(),
            cx,
        );
        let screen = LoadingWork::SettingUp(ProgressScreen { view, _read: steps });
        self.set_screen(AppScreen::Loading(screen), cx);
        services.host.clone().dev_reset(profile, services.computer.name.clone(), setup)
    }

    /// The library that `reset` made, for the window to open: none when the reset failed, which
    /// the welcome says, or when a newer request, such as a quit, replaced it.
    pub(super) async fn finish_dev_reset(
        reset: impl Future<Output = Result<String, BridgeError>>,
        root: &WeakEntity<Self>,
        wanted: &Weak<()>,
        cx: &mut AsyncApp,
    ) -> Option<String> {
        match reset.await {
            Ok(library_id) => (wanted.strong_count() != 0).then_some(library_id),
            Err(error) => {
                log_failure("Dev reset", &error);
                if wanted.strong_count() != 0 {
                    root.update_unless_released(cx, |root, cx| {
                        root.set_load_error(LoadError::dev_reset(error), cx);
                        root.show_home(cx);
                    });
                }
                None
            }
        }
    }
}
