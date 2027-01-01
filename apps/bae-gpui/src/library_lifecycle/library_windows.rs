use std::{
    path::{Path, PathBuf},
    rc::Rc,
};

use bae_gpui_bae_kit::{
    diagnostics::AppBug,
    unless_released::{UpdateUnlessClosed, UpdateUnlessReleased},
};
use bae_gpui_bae_kit::{theme::GpuiWindowTheme, BridgeError, BridgeScreen};
use bae_gpui_bae_kit_services::{ImageCore, LibraryBootstrapHost, LibraryCalls};
use bae_gpui_bae_kit_views::WindowAction;
use bae_gpui_services::{desktop_services::DesktopServices, settings_navigation::SettingsPage};
use bae_gpui_settings_window::{
    ChoosePicture, GpuiSettingsNoLibrary, GpuiSettingsWindow, SyncFixActions, SyncPageApp,
};
use bae_gpui_storage_manager::{GpuiStorageWindow, StorageWindowApp};
use bae_gpui_welcome_screen::{ResetCause, ResetPrompt, ResetReason};
use gpui::{App, AppContext, Context, Entity, Task, WeakEntity, Window, WindowId};

use super::{panel_openers, AfterClose, LibraryChanged, LibraryRequest};
#[cfg(any(target_os = "linux", target_os = "windows"))]
use crate::updates::{AppUpdates, NoticeLook};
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
        // The sheets close with the library, and the welcome of one of them with it.
        self.add_library = None;
        cx.emit(LibraryChanged);
        let (window, presentations) = (self.window, self.presentations.clone());
        cx.defer(move |cx| {
            // A window that closed meanwhile has nothing open.
            window.update_unless_closed(cx, |window, cx| {
                presentations.update(cx, |stack, cx| stack.withdraw_all_but_failures(window, cx))
            });
        });
    }

    /// *Close library*: closes the open library for the welcome screen.
    pub fn close_library(&mut self, cx: &mut Context<Self>) {
        self.request(LibraryRequest::Close(AfterClose::Welcome), cx)
    }

    /// *About bae*: Settings on its About page.
    pub(super) fn show_about(&mut self, cx: &mut Context<Self>) {
        let Some(service) = &self.lifecycle.service else {
            let detail = "About bae was chosen with no library open";
            let window = self.window.window_id();
            self.report_impossible_command("Show About bae", detail, window, cx);
            return;
        };
        service.select_settings_page(SettingsPage::About, cx);
        self.show_settings(cx);
    }

    /// *Open library folder*: opens the library's folder in the desktop's file manager, and says
    /// in `window`, the main window, why it did not open. A newer press replaces one that the
    /// file manager has not answered.
    pub(super) fn open_library_folder(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let (Some(services), Some(service)) = (&self.lifecycle.services, &self.lifecycle.service)
        else {
            let detail = "Open library folder was chosen with no library open";
            let pressed = window.window_handle().window_id();
            self.report_impossible_command("Open the library's folder", detail, pressed, cx);
            return;
        };
        let folder = PathBuf::from(&service.shared().config_store().config().read(cx).library_path);
        let (ui, strings) = (service.ui_store(), self.strings.clone());
        services.folders.update(cx, |folders, cx| folders.open(folder, ui, strings, window, cx));
    }

    /// Reports a command or a fix that ran in a state that rules it out, and says so in the
    /// window it was pressed in.
    pub(super) fn report_impossible_command(
        &mut self,
        operation: &'static str,
        bug: impl Into<AppBug>,
        pressed: WindowId,
        cx: &mut Context<Self>,
    ) {
        let bug = bug.into();
        let error = BridgeError::internal(&bug);
        self.reporter.bug_reports().report(operation, bug);
        self.alert_failure(pressed, &error, None, cx);
    }

    /// *Rename library…* over `window`, the main window: reads the library's name, then opens
    /// the sheet on it. A newer press replaces a read that has not answered.
    pub fn rename_library(&mut self, window: &mut Window, cx: &mut Context<Self>)
    where
        H::Handle: LibraryCalls,
    {
        let Some(service) = &self.lifecycle.service else {
            let detail = "Rename library was chosen with no library open";
            let pressed = window.window_handle().window_id();
            self.report_impossible_command("Rename the library", detail, pressed, cx);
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
        // The picker is the app window's, which keeps it across library changes.
        let choose_picture = panel_openers::settings_picture_panel(cx.weak_entity());
        self.settings_window_choosing(theme, choose_picture, window, cx)
    }

    /// The command of the update controls, none where the app has no update check.
    pub(crate) fn update_action(&self) -> Option<WindowAction> {
        #[cfg(any(target_os = "linux", target_os = "windows"))]
        {
            let look = NoticeLook {
                strings: self.strings.clone(),
                bundled_fonts: self.bundled_fonts,
                alert: self.alert.clone(),
            };
            self.updates.clone().map(|updates| AppUpdates::command(updates, look))
        }
        #[cfg(not(any(target_os = "linux", target_os = "windows")))]
        None
    }

    /// What the Sync page's fixes do to the open library, which the main window shows.
    fn sync_fix_actions(&self, cx: &Context<Self>) -> SyncFixActions {
        let root = || cx.weak_entity();
        let (resetting, restoring, removing) = (root(), root(), root());
        SyncFixActions {
            check_for_updates: self.update_action(),
            reset_device: Rc::new(move |cause, from, window, cx| {
                Self::fix_open_library(&resetting, window, cx, |root, library_id, cx| {
                    root.set_load_error(None, cx);
                    let reason = ResetReason::Offered(ResetCause::Sync(cause));
                    let prompt = ResetPrompt { from, reason };
                    root.set_screen(AppScreen::ResetRequired { library_id, prompt }, cx);
                })
            }),
            restore_from_code: Rc::new(move |warning, window, cx| {
                Self::fix_open_library(&restoring, window, cx, |root, library_id, cx| {
                    let restore = AfterClose::Restore { library_id, warning };
                    root.request(LibraryRequest::Close(restore), cx)
                })
            }),
            remove_library: Rc::new(move |window, cx| {
                Self::fix_open_library(&removing, window, cx, |root, _, cx| {
                    root.request(LibraryRequest::Close(AfterClose::Welcome), cx)
                })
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
        root.update_unless_released(cx, |root, cx| {
            let service = root.lifecycle.service.as_ref();
            let Some(library_id) = service.map(|open| open.shared().library_id(cx).to_owned())
            else {
                let detail = "The Sync page offers a fix with no library open";
                root.report_impossible_command("Fix what stops sync", detail, pressed, cx);
                return;
            };
            root.window.update_unless_closed(cx, |window, _| window.activate_window());
            run(root, library_id, cx)
        });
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
            SyncPageApp {
                actions: self.sync_fix_actions(cx),
                now: services.computer.now.clone(),
                open_windows_security: services.computer.open_windows_security.clone(),
            },
            theme,
            self.alert.clone(),
            self.bundled_fonts,
            services.build,
            services.computer.network_names.clone(),
            choose_picture,
            services.computer.open_folder.clone(),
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
                    root.update_unless_released(cx, |root, cx| root.show_settings(cx));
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
        let reporter = self.reporter.bug_reports();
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
        let choose_folder = panel_openers::folder_panel(cx.weak_entity());
        service.open_in_storage_window(&view, open_settings, choose_folder, window, cx);
        view
    }
}
