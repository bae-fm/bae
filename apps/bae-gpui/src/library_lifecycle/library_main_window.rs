//! The open library's main window, which the library's service keeps.

use std::{rc::Rc, sync::Arc};

use bae_gpui_bae_kit::unless_released::UpdateUnlessReleased;
use bae_gpui_bae_kit_services::LibraryBootstrapHost;
use bae_gpui_bae_kit_views::WindowAction;
use bae_gpui_services::desktop_services::DesktopServices;
use gpui::{App, Context, Div, WeakEntity, Window};

use super::panel_openers;
use crate::{
    app_screen::AppScreen,
    app_service::DrawnMainWindow,
    gpui_main_window::{GpuiMainWindow, MainWindowHost},
    menu_bar::GpuiMenuBarContainer,
    RootView,
};

impl<H: LibraryBootstrapHost<Handle: DesktopServices>> RootView<H> {
    /// Makes the open library's main window as its screen shows.
    pub(super) fn follow_main_window(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !matches!(self.screen, AppScreen::Home) || self.main_window().is_some() {
            return;
        }
        let (Some(services), Some(service)) = (&self.lifecycle.services, &self.lifecycle.service)
        else {
            return;
        };
        let root = cx.weak_entity();
        let choose_file = panel_openers::save_panel(root.clone());
        let choose_folder = panel_openers::folder_panel(root.clone());
        let choose_picture = panel_openers::picture_dialog(root.clone());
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
            open_settings,
            open_storage_manager,
            choose_file,
            choose_folder,
            choose_picture,
            import_file_panels: panel_openers::import_file_panels(root.clone()),
            now: services.computer.now.clone(),
        };
        let main = service.main_window(host, window, cx);
        let handlers = Self::app_menu_handlers(GpuiMainWindow::menu_handlers(&main), cx);
        let handlers = Self::library_menu_handlers(handlers, cx);
        let library = Some(service.library_commands(self.strings.clone(), cx));
        let presentations = self.presentations.clone();
        let bar = self.menu_bar_over(services, library, handlers, presentations, window, cx);
        let reload_libraries = services.library_reload();
        main.update(cx, |main, cx| main.set_menu_bar(bar.clone(), cx));
        let menu_keys = Box::new(move |root: Div, window: &Window| {
            GpuiMenuBarContainer::listen(&bar, root, window)
        });
        let service = self.lifecycle.service.as_mut().expect("the window is over the open library");
        // The list says which library is open and what it is called, and that is now this one.
        service.follow_listed_name(reload_libraries, cx);
        service.keep_main_window(DrawnMainWindow { view: main.into(), menu_keys });
        cx.notify();
    }

    /// The open library's main window, once its home has shown.
    pub(crate) fn main_window(&self) -> Option<&DrawnMainWindow> {
        self.lifecycle.service.as_ref()?.drawn_main_window()
    }

    /// The main window of the open library, which a test watches be released.
    #[cfg(any(test, feature = "test-utils"))]
    pub fn main_window_view(&self) -> Option<gpui::AnyWeakView> {
        self.main_window().map(|main| main.view.downgrade())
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
        root.update_unless_released(cx, open);
    })
}
