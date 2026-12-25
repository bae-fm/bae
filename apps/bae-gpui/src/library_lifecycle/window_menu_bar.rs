//! The menu bar of a window, over what the app has open.

use std::{rc::Rc, sync::Arc};

use bae_gpui_bae_kit::unless_released::UpdateUnlessReleased;
use bae_gpui_bae_kit_services::{LibraryBootstrapHost, LibraryCalls};
use bae_gpui_bae_kit_views::Presentations;
#[cfg(any(test, feature = "test-utils"))]
use bae_gpui_services::app_error_alert::AppErrorAlert;
use bae_gpui_services::desktop_services::DesktopServices;
use bae_gpui_welcome_screen::AddLibrary;
use gpui::{App, Context, Entity, WeakEntity, Window};

use super::HostServices;
use crate::{
    app_screen::AppScreen,
    diagnostics::log_failure,
    library_commands::LibraryCommands,
    menu_bar::{GpuiMenuBarContainer, MenuBarParts},
    menu_command::MenuCommand,
    menu_handlers::MenuHandlers,
    open_library_menu::OpenLibraryMenu,
    RootView,
};

impl<H: LibraryBootstrapHost<Handle: DesktopServices>> RootView<H> {
    /// The app's error alert, which a test shows in the window it puts the menu bar in.
    #[cfg(any(test, feature = "test-utils"))]
    pub fn error_alert(&self) -> Entity<AppErrorAlert> {
        self.alert.clone()
    }

    /// Adds to `handlers` the commands that the app carries out whether or not a library is open.
    pub(super) fn app_menu_handlers(handlers: MenuHandlers, cx: &Context<Self>) -> MenuHandlers {
        let root = cx.weak_entity();
        let handlers =
            on_root(handlers, &root, MenuCommand::Settings, |root, _, cx| root.show_settings(cx));
        let mut handlers = on_root(handlers, &root, MenuCommand::Quit, |root, window, cx| {
            root.close_main_window(window, cx)
        });
        for (command, adding) in [
            (MenuCommand::NewLibrary, AddLibrary::Choices),
            (MenuCommand::ScanCode, AddLibrary::ScanCode),
            (MenuCommand::EnterCode, AddLibrary::EnterCode),
        ] {
            let (asked, run) = (root.clone(), root.clone());
            handlers = handlers.on_while(
                command,
                move |cx| {
                    asked.upgrade().is_some_and(|root| root.read(cx).can_add_library(adding, cx))
                },
                move |window, cx| {
                    // A released view has no window to add a library in.
                    run.update_unless_released(cx, |root, cx| root.add_library(adding, window, cx));
                },
            );
        }
        handlers.open_library(move |id, _, cx| {
            // A released view has no library to switch from.
            root.update_unless_released(cx, |root, cx| {
                root.switch_library(id, cx).expect("a menu shows once the library host has started")
            });
        })
    }

    /// Adds to `handlers` the commands on the open library that the app carries out.
    pub(super) fn library_menu_handlers(handlers: MenuHandlers, cx: &Context<Self>) -> MenuHandlers
    where
        H::Handle: LibraryCalls,
    {
        let root = cx.weak_entity();
        let handlers = on_root(handlers, &root, MenuCommand::StorageManager, |root, _, cx| {
            root.show_storage_manager(cx)
        });
        let handlers = on_root(handlers, &root, MenuCommand::RenameLibrary, |root, window, cx| {
            root.rename_library(window, cx)
        });
        let handlers = on_root(handlers, &root, MenuCommand::CloseLibrary, |root, _, cx| {
            root.close_library(cx)
        });
        let handlers =
            on_root(handlers, &root, MenuCommand::OpenLibraryFolder, |root, window, cx| {
                root.open_library_folder(window, cx)
            });
        on_root(handlers, &root, MenuCommand::About, |root, _, cx| root.show_about(cx))
    }

    /// The menu bar that a test puts in a window of its own, built as the main window's is. `None`
    /// until the library host has started.
    #[cfg(any(test, feature = "test-utils"))]
    pub fn menu_bar(
        &self,
        handlers: MenuHandlers,
        presentations: Entity<Presentations>,
        window: &mut Window,
        cx: &mut App,
    ) -> Option<Entity<GpuiMenuBarContainer<H::Handle>>>
    where
        H::Handle: LibraryCalls,
    {
        let services = self.lifecycle.services.as_ref()?;
        let library = self
            .lifecycle
            .service
            .as_ref()
            .map(|service| service.library_commands(self.strings.clone(), cx));
        Some(self.menu_bar_over(services, library, handlers, presentations, window, cx))
    }

    /// A menu bar for `window`, whose menus open over `presentations`, with the commands of
    /// `library` and the app's `handlers`.
    pub(super) fn menu_bar_over(
        &self,
        services: &HostServices<H>,
        library: Option<LibraryCommands<H::Handle>>,
        handlers: MenuHandlers,
        presentations: Entity<Presentations>,
        window: &mut Window,
        cx: &mut App,
    ) -> Entity<GpuiMenuBarContainer<H::Handle>>
    where
        H::Handle: LibraryCalls,
    {
        let handlers = match self.update_action() {
            Some(check) => {
                handlers.on(MenuCommand::CheckForUpdates, move |window, cx| check(window, cx))
            }
            None => handlers,
        };
        let parts = MenuBarParts::new(
            library,
            handlers,
            OpenLibraryMenu::new(services.library_listing.clone()),
            services.restore.clone(),
            self.alert.clone(),
            services.library_reload(),
            presentations,
            self.strings.clone(),
            self.theme.clone(),
            Arc::new(self.reporter.clone()),
        );
        GpuiMenuBarContainer::new(parts, window, cx)
    }

    /// Whether the screen that shows has no library, so the setup screens' menu bar is its bar.
    pub(crate) fn shows_setup_bar(&self) -> bool {
        // The open library's main window, which has its own bar, is about to show on Home.
        !matches!(self.screen, AppScreen::Home if self.lifecycle.service.is_some())
    }

    /// Makes the menu bar of the screens that show no library, once the library host has started.
    /// A menu bar shows in the window from then on, so the list of libraries stays shown.
    pub(super) fn follow_setup_bar(&mut self, window: &mut Window, cx: &mut Context<Self>)
    where
        H::Handle: LibraryCalls,
    {
        if self.setup_bar.is_some() {
            return;
        }
        let Some(services) = &self.lifecycle.services else { return };
        let (host, removals) = (services.host.clone(), services.library_removals.clone());
        let unanswered = services.wiring.unanswered().clone();
        services
            .library_listing
            .update(cx, |listing, cx| listing.show(host, &removals, &unanswered, cx));
        let handlers = Self::app_menu_handlers(MenuHandlers::default(), cx);
        let presentations = self.presentations.clone();
        let bar = self.menu_bar_over(services, None, handlers, presentations, window, cx);
        self.setup_bar = Some(bar);
        cx.notify();
    }
}

impl<H: LibraryBootstrapHost<Handle: DesktopServices>> HostServices<H> {
    /// Reads the list of libraries again, for a menu that shows it.
    pub(super) fn library_reload(&self) -> Rc<dyn Fn(&mut App)> {
        let listing = self.library_listing.clone();
        let host = self.host.clone();
        let unanswered = self.wiring.unanswered().clone();
        Rc::new(move |cx: &mut App| {
            let read =
                listing.update(cx, |listing, cx| listing.reload(host.clone(), &unanswered, cx));
            cx.spawn(async move |_| {
                if let Some(error) = read.await {
                    log_failure("Find the device's libraries", &error);
                }
            })
            .detach();
        })
    }
}

/// Adds to `handlers` one for `command` that runs `act` on the app's view.
fn on_root<H: LibraryBootstrapHost<Handle: DesktopServices>>(
    handlers: MenuHandlers,
    root: &WeakEntity<RootView<H>>,
    command: MenuCommand,
    act: fn(&mut RootView<H>, &mut Window, &mut Context<RootView<H>>),
) -> MenuHandlers {
    let root = root.clone();
    handlers.on(command, move |window, cx| {
        // A released view has nothing left to act on.
        root.update_unless_released(cx, |root, cx| act(root, window, cx));
    })
}
