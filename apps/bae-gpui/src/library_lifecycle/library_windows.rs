use std::rc::Rc;

use bae_gpui_bae_kit::{
    diagnostics::report_bug, theme::GpuiWindowTheme, BridgeError, BridgeScreen, BugReporter,
};
use bae_gpui_bae_kit_services::{ImageCore, LibraryBootstrapHost, LibraryCalls};
use bae_gpui_bae_kit_views::WindowAction;
#[cfg(any(test, feature = "test-utils"))]
use bae_gpui_services::settings_navigation::SettingsPage;
use bae_gpui_services::{desktop_services::DesktopServices, file_panels::FilePanel};
use bae_gpui_settings_window::{ChoosePicture, GpuiSettingsWindow, SyncFixActions, SyncPageApp};
use bae_gpui_storage_manager::{ChooseFolder, GpuiStorageWindow, StorageWindowApp};
use bae_gpui_welcome_screen::ResetCause;
use gpui::{AppContext, Context, Entity, Window};

use super::{AfterClose, LibraryRequest};
use crate::{app_screen::AppScreen, RootView};

impl<H: LibraryBootstrapHost<Handle: DesktopServices>> RootView<H> {
    /// Shows `page` in the open library's Settings window, as another window
    /// does, which a test stands in for.
    #[cfg(any(test, feature = "test-utils"))]
    pub fn select_settings_page(&self, page: SettingsPage, cx: &mut gpui::App) {
        let service = self.lifecycle.service.as_ref().expect("a library is open");
        service.select_settings_page(page, cx);
    }

    /// The content of the open library's Settings window, for `window`, which
    /// shows it with its `theme`. `None` while no library is open.
    pub fn settings_window(
        &self,
        theme: Entity<GpuiWindowTheme>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<Entity<GpuiSettingsWindow>>
    where
        H::Handle: LibraryCalls + ImageCore,
    {
        let root = cx.weak_entity();
        // The picker is the app window's, which keeps it across library changes.
        let choose_picture: ChoosePicture = Rc::new(move |answer, cx| {
            let picker = FilePanel::image(None);
            let asked =
                root.update(cx, |root, cx| root.open_library_file_panel(picker, answer, cx));
            match asked {
                Ok(asked) => asked,
                Err(error) => {
                    tracing::debug!(%error, "A picture was asked for after the app's view closed");
                    None
                }
            }
        });
        self.settings_window_choosing(theme, choose_picture, window, cx)
    }

    /// What the Sync page's fixes do to the open library, which the main window shows.
    fn sync_fix_actions(&self, cx: &Context<Self>) -> SyncFixActions {
        let fix = |run: fn(&mut Self, String, &mut Context<Self>)| -> WindowAction {
            let root = cx.weak_entity();
            Rc::new(move |window, cx| {
                let pressed = window.window_handle().window_id();
                // A released view has no library left to fix.
                drop(root.update(cx, |root, cx| {
                    let service = root.lifecycle.service.as_ref();
                    let Some(library_id) =
                        service.map(|open| open.shared().library_id(cx).to_owned())
                    else {
                        let detail = "The Sync page offers a fix with no library open";
                        report_bug(&root.reporter, "Fix what stops sync", detail, detail);
                        root.alert_failure(pressed, &BridgeError::internal(detail), None, cx);
                        return;
                    };
                    drop(root.window.update(cx, |_, window, _| window.activate_window()));
                    run(root, library_id, cx)
                }));
            })
        };
        SyncFixActions {
            reset_device: fix(|root, library_id, cx| {
                root.lifecycle.load_error = None;
                let cause = ResetCause::Replaced;
                root.set_screen(AppScreen::ResetRequired { library_id, cause }, cx);
            }),
            restore_from_code: fix(|root, library_id, cx| {
                root.request(LibraryRequest::Close(AfterClose::Restore(library_id)), cx)
            }),
            remove_library: fix(|root, _, cx| {
                root.request(LibraryRequest::Close(AfterClose::Welcome), cx)
            }),
        }
    }

    /// [`Self::settings_window`] whose *Choose…* asks `choose_picture`, which a test answers in
    /// the system picker's place.
    pub fn settings_window_choosing(
        &self,
        theme: Entity<GpuiWindowTheme>,
        choose_picture: ChoosePicture,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<Entity<GpuiSettingsWindow>>
    where
        H::Handle: LibraryCalls + ImageCore,
    {
        let services = self.lifecycle.services.as_ref()?;
        let service = self.lifecycle.service.as_ref()?;
        let settings = service.settings_window(
            self.strings.clone(),
            services.restore.clone(),
            SyncPageApp { actions: self.sync_fix_actions(cx), now: services.computer.now.clone() },
            theme,
            self.alert.clone(),
            self.bundled_fonts,
            services.build,
            services.computer.network_names.clone(),
            choose_picture,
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
        H::Handle: LibraryCalls + ImageCore,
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
        let Some(service) = self.lifecycle.service.as_ref() else {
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
        service.open_in_storage_window(&view, open_settings, choose_folder, window, cx);
        view
    }
}
