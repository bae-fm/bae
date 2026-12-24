use std::{path::Path, rc::Rc};

use bae_gpui_bae_kit::{
    diagnostics::report_bug, theme::GpuiWindowTheme, BridgeError, BridgeScreen,
    BridgeSyncResetCause,
};
use bae_gpui_bae_kit_services::{ImageCore, LibraryBootstrapHost, LibraryCalls};
use bae_gpui_bae_kit_views::WindowAction;
#[cfg(any(test, feature = "test-utils"))]
use bae_gpui_services::settings_navigation::SettingsPage;
use bae_gpui_services::{desktop_services::DesktopServices, file_panels::FilePanel};
use bae_gpui_settings_window::{
    ChoosePicture, GpuiSettingsNoLibrary, GpuiSettingsWindow, SyncFixActions, SyncPageApp,
};
use bae_gpui_storage_manager::{ChooseFolder, GpuiStorageWindow, StorageWindowApp};
use bae_gpui_welcome_screen::ResetCause;
use gpui::{App, AppContext, Context, Entity, Task, WeakEntity, Window};

use super::{AfterClose, LibraryChanged, LibraryRequest};
use crate::{app_screen::AppScreen, companion_root::CompanionContent, CompanionWindow, RootView};

impl<H: LibraryBootstrapHost<Handle: DesktopServices>> RootView<H> {
    /// Shows `page` in the open library's Settings window, as another window
    /// does, which a test stands in for.
    #[cfg(any(test, feature = "test-utils"))]
    pub fn select_settings_page(&self, page: SettingsPage, cx: &mut gpui::App) {
        let service = self.lifecycle.service.as_ref().expect("a library is open");
        service.select_settings_page(page, cx);
    }

    /// The edition's preferences folder, which keeps each window's place.
    pub(crate) fn preferences_folder(&self) -> &Path {
        let services = self.lifecycle.services.as_ref();
        services.expect("a window opens once the library host has started").sorts.edition_config()
    }

    /// Ends what shows the library that was open, as it starts to close or another replaces
    /// it: the main window's sheets, menus and popovers, a rename that waits for the library's
    /// name, and the companion windows' pages.
    pub(super) fn library_changed(&mut self, cx: &mut Context<Self>) {
        self.rename_read = Task::ready(());
        cx.emit(LibraryChanged);
        let (window, presentations) = (self.window, self.presentations.clone());
        cx.defer(move |cx| {
            // A window that closed meanwhile has nothing open.
            drop(window.update(cx, |_, window, cx| {
                presentations.update(cx, |stack, cx| stack.withdraw_all_but_failures(window, cx))
            }));
        });
    }

    /// Closes the open library for the welcome screen, as a command of the app does, which a
    /// test stands in for.
    #[cfg(any(test, feature = "test-utils"))]
    pub fn close_library(&mut self, cx: &mut Context<Self>) {
        self.request(LibraryRequest::Close(AfterClose::Welcome), cx)
    }

    /// *Rename library…* over `window`, the main window: reads the library's name, then opens
    /// the sheet on it. A newer press replaces a read that has not answered.
    pub fn rename_library(&mut self, window: &mut Window, cx: &mut Context<Self>)
    where
        H::Handle: LibraryCalls,
    {
        let Some(service) = &self.lifecycle.service else {
            let detail = "Rename library was chosen with no library open";
            report_bug(&self.reporter, "Rename the library", detail, detail);
            let pressed = window.window_handle().window_id();
            self.alert_failure(pressed, &BridgeError::internal(detail), None, cx);
            return;
        };
        self.rename_read = service.rename_library(
            self.presentations.clone(),
            self.theme.clone(),
            self.strings.clone(),
            window,
            cx,
        );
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
            Rc::new(move |window, cx| Self::fix_open_library(&root, window, cx, run))
        };
        let root = cx.weak_entity();
        SyncFixActions {
            reset_device: Rc::new(move |cause, window, cx| {
                Self::fix_open_library(&root, window, cx, |root, library_id, cx| {
                    root.lifecycle.load_error = None;
                    let cause = match cause {
                        BridgeSyncResetCause::Replaced => ResetCause::Replaced,
                        BridgeSyncResetCause::ChangeDamaged => ResetCause::ChangeDamaged,
                    };
                    root.set_screen(AppScreen::ResetRequired { library_id, cause }, cx);
                })
            }),
            restore_from_code: fix(|root, library_id, cx| {
                root.request(LibraryRequest::Close(AfterClose::Restore(library_id)), cx)
            }),
            remove_library: fix(|root, _, cx| {
                root.request(LibraryRequest::Close(AfterClose::Welcome), cx)
            }),
        }
    }

    /// Carries out the fix pressed in `window`: brings the main window forward and calls `run`
    /// with the open library's id.
    fn fix_open_library(
        root: &WeakEntity<Self>,
        window: &mut Window,
        cx: &mut App,
        run: impl FnOnce(&mut Self, String, &mut Context<Self>),
    ) {
        let pressed = window.window_handle().window_id();
        // A released view has no library left to fix.
        drop(root.update(cx, |root, cx| {
            let service = root.lifecycle.service.as_ref();
            let Some(library_id) = service.map(|open| open.shared().library_id(cx).to_owned())
            else {
                let detail = "The Sync page offers a fix with no library open";
                report_bug(&root.reporter, "Fix what stops sync", detail, detail);
                root.alert_failure(pressed, &BridgeError::internal(detail), None, cx);
                return;
            };
            drop(root.window.update(cx, |_, window, _| window.activate_window()));
            run(root, library_id, cx)
        }));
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

    /// What the companion window of `role` shows of the open library, for `window`, whose theme
    /// `theme` is.
    pub(crate) fn companion_content(
        &mut self,
        role: CompanionWindow,
        theme: Entity<GpuiWindowTheme>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> CompanionContent
    where
        H::Handle: LibraryCalls + ImageCore,
    {
        match role {
            CompanionWindow::Settings { .. } => {
                if let Some(view) = self.settings_window(theme.clone(), window, cx) {
                    return CompanionContent::Settings(view);
                }
                let (strings, alert) = (self.strings.clone(), self.alert.clone());
                let fonts = self.bundled_fonts;
                CompanionContent::SettingsWithNoLibrary(
                    cx.new(|cx| {
                        GpuiSettingsNoLibrary::new(strings, theme, fonts, alert, window, cx)
                    }),
                )
            }
            CompanionWindow::StorageManager => {
                let root = cx.weak_entity();
                let open_settings: WindowAction = Rc::new(move |_, cx| {
                    // A released view has no Settings to show.
                    drop(root.update(cx, |root, cx| root.show_settings(cx)));
                });
                let view = self.storage_window(theme, open_settings, window, cx);
                CompanionContent::StorageManager(view)
            }
        }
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
            report_bug: Rc::new(move |bug| report_bug(&reporter, "Storage Manager", bug, bug)),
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
