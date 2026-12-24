//! The open library's main window, which the app keeps beside the library's services.

use std::{rc::Rc, sync::Arc};

use bae_gpui_album_tracks::ChooseSaveFile;
use bae_gpui_bae_kit_services::LibraryBootstrapHost;
use bae_gpui_bae_kit_views::WindowAction;
use bae_gpui_picture_gallery::PictureDialog;
use bae_gpui_services::{desktop_services::DesktopServices, file_panels::FilePanel};
use bae_gpui_storage_manager::ChooseFolder;
use gpui::{App, Context, WeakEntity, Window};

use crate::{
    app_screen::AppScreen,
    gpui_main_window::{GpuiMainWindow, MainWindowHost},
    menu_command::MenuCommand,
    RootView,
};

impl<H: LibraryBootstrapHost<Handle: DesktopServices>> RootView<H> {
    /// Makes the open library's main window as its screen shows.
    pub(super) fn follow_main_window(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !matches!(self.screen, AppScreen::Home) || self.main_window.is_some() {
            return;
        }
        let (Some(services), Some(service)) = (&self.lifecycle.services, &self.lifecycle.service)
        else {
            return;
        };
        let root = cx.weak_entity();
        let choose_file: ChooseSaveFile = {
            let root = root.clone();
            Rc::new(move |folder, name, answer, _, cx| {
                let panel = FilePanel::save(folder, name);
                let asked =
                    root.update(cx, |root, cx| root.open_library_file_panel(panel, answer, cx));
                asked.ok().flatten()
            })
        };
        let choose_folder: ChooseFolder = {
            let root = root.clone();
            Rc::new(move |panel, answer, _, cx| {
                let asked =
                    root.update(cx, |root, cx| root.open_library_file_panel(panel, answer, cx));
                asked.ok().flatten()
            })
        };
        let picture_root = root.clone();
        let choose_picture: PictureDialog = Rc::new(move |chosen, _, cx| {
            let panel = FilePanel::image(None);
            let asked =
                picture_root.update(cx, |root, cx| root.open_library_file_panel(panel, chosen, cx));
            // A closed library asks for no picture.
            asked.ok().flatten().unwrap_or(Ok(()))
        });
        let open_settings = root_window_action(&root, RootView::show_settings);
        let open_storage_manager = root_window_action(&root, RootView::show_storage_manager);
        let host = MainWindowHost {
            strings: self.strings.clone(),
            theme: self.theme.clone(),
            presentations: self.presentations.clone(),
            root_focus: self.focus.clone(),
            text_reader: Arc::new(self.artwork_analyzer.clone()),
            launch: services.launch_problems.clone(),
            load_error: self.lifecycle.load_error.clone(),
            read_names: services.computer.network_names.clone(),
            open_settings: open_settings.clone(),
            open_storage_manager: open_storage_manager.clone(),
            choose_file,
            choose_folder,
            choose_picture,
            now: services.computer.now.clone(),
        };
        let main = service.main_window(host, window, cx);
        let handlers = GpuiMainWindow::menu_handlers(&main)
            .on(MenuCommand::Settings, move |window, cx| open_settings(window, cx))
            .on(MenuCommand::StorageManager, move |window, cx| open_storage_manager(window, cx))
            .on(MenuCommand::RenameLibrary, move |window, cx| {
                // A released view has no library to rename.
                drop(root.update(cx, |root, cx| root.rename_library(window, cx)));
            });
        if let Some(bar) = self.menu_bar(handlers, self.presentations.clone(), window, cx) {
            main.update(cx, |main, _| main.set_menu_bar(bar));
        }
        self.main_window = Some(main);
        cx.notify();
    }

    /// The main window of the open library, which a test watches be released.
    #[cfg(any(test, feature = "test-utils"))]
    pub fn main_window_view(&self) -> Option<gpui::AnyWeakView> {
        self.main_window.as_ref().map(|main| gpui::AnyView::from(main.clone()).downgrade())
    }
}

/// The action that runs `open` on the app's view, as a part of the main window asks.
fn root_window_action<H: LibraryBootstrapHost<Handle: DesktopServices>>(
    root: &WeakEntity<RootView<H>>,
    open: fn(&mut RootView<H>, &mut Context<RootView<H>>),
) -> WindowAction {
    let root = root.clone();
    Rc::new(move |_: &mut Window, cx: &mut App| {
        // A released view has no window to show.
        drop(root.update(cx, open));
    })
}
