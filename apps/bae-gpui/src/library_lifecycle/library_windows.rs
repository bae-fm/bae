use std::rc::Rc;

use bae_gpui_bae_kit::{theme::GpuiWindowTheme, BridgeScreen, BugReporter};
use bae_gpui_bae_kit_services::{ImageCore, LibraryBootstrapHost, LibraryCalls};
use bae_gpui_bae_kit_views::WindowAction;
use bae_gpui_services::desktop_services::DesktopServices;
#[cfg(any(test, feature = "test-utils"))]
use bae_gpui_services::settings_navigation::SettingsPage;
#[cfg(all(debug_assertions, feature = "test-utils"))]
use bae_gpui_services::settings_navigation::SettingsNavigation;
use bae_gpui_settings_window::GpuiSettingsWindow;
use bae_gpui_storage_manager::{ChooseFolder, GpuiStorageWindow, StorageWindowApp};
use gpui::{App, AppContext, Context, Entity, Window};

use crate::RootView;

impl<H: LibraryBootstrapHost<Handle: DesktopServices>> RootView<H> {
    /// Shows `page` in the open library's Settings window, as another window
    /// does, which a test stands in for.
    #[cfg(any(test, feature = "test-utils"))]
    pub fn select_settings_page(&self, page: SettingsPage, cx: &mut App) {
        let service = self.lifecycle.service.as_ref().expect("a library is open");
        service.select_settings_page(page, cx);
    }

    /// The content of the open library's Settings window, for `window`, which
    /// shows it with its `theme`. `None` while no library is open.
    pub fn settings_window(
        &self,
        theme: Entity<GpuiWindowTheme>,
        window: &mut Window,
        cx: &mut App,
    ) -> Option<Entity<GpuiSettingsWindow>>
    where
        H::Handle: DesktopServices<Host = H> + LibraryCalls,
    {
        let services = self.lifecycle.services.as_ref()?;
        let service = self.lifecycle.service.as_ref()?;
        let settings = service.settings_window(
            services.host.clone(),
            self.strings.clone(),
            services.restore.clone(),
            theme,
            self.alert.clone(),
            self.bundled_fonts,
            services.build,
            services.computer.network_names.clone(),
            window,
            cx,
        );
        (services.report_screen)(BridgeScreen::Settings);
        Some(settings)
    }

    /// The pictures the open library has been asked for and has yet to answer.
    #[cfg(all(debug_assertions, any(test, feature = "test-utils")))]
    pub fn unanswered_images(&self) -> usize {
        self.lifecycle.service.as_ref().map_or(0, |service| service.unanswered_images())
    }

    /// The content of the Storage Manager window, for `window`, which shows it with its
    /// `theme`. `open_settings` shows Settings.
    pub fn storage_window(
        &self,
        theme: Entity<GpuiWindowTheme>,
        open_settings: WindowAction,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Entity<GpuiStorageWindow>
    where
        H::Handle: DesktopServices<Host = H> + LibraryCalls + ImageCore,
    {
        let reporter = self.reporter.clone();
        let app = StorageWindowApp {
            strings: self.strings.clone(),
            theme,
            bundled_fonts: self.bundled_fonts,
            alert: self.alert.clone(),
            report_bug: Rc::new(move |bug| reporter.report("Storage Manager", bug)),
        };
        let view = cx.new(|cx| GpuiStorageWindow::new(app, window, cx));
        let (Some(services), Some(service)) =
            (self.lifecycle.services.as_ref(), self.lifecycle.service.as_ref())
        else {
            return view;
        };
        let root = cx.weak_entity();
        let choose_folder: ChooseFolder = Rc::new(move |panel, answer, _, cx| {
            let asked = root.update(cx, |root, cx| root.open_library_file_panel(panel, answer, cx));
            match asked {
                Ok(asked) => asked,
                Err(error) => {
                    tracing::debug!(%error, "A folder was asked for after the app's view closed");
                    None
                }
            }
        });
        service.open_in_storage_window(
            &view,
            services.host.clone(),
            open_settings,
            choose_folder,
            window,
            cx,
        );
        view
    }
}
