//! The menu bar of a window, over what the app has open.

use std::rc::Rc;

use bae_gpui_bae_kit_services::{LibraryBootstrapHost, LibraryCalls};
use bae_gpui_bae_kit_views::Presentations;
use bae_gpui_services::desktop_services::DesktopServices;
use gpui::{App, Entity, Window};

use crate::{
    diagnostics::log_failure,
    menu_bar::{GpuiMenuBarContainer, MenuBarParts},
    menu_handlers::MenuHandlers,
    open_library_menu::OpenLibraryMenu,
    RootView,
};

impl<H: LibraryBootstrapHost<Handle: DesktopServices>> RootView<H> {
    /// A menu bar for `window`, whose menus open over `presentations`, with the commands of the
    /// library that is open now and the app's `handlers`. `None` until the library host has
    /// started.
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
        let listing = services.library_listing.clone();
        let refresh = {
            let (listing, host) = (listing.clone(), services.host.clone());
            let unanswered = services.wiring.unanswered().clone();
            Rc::new(move |cx: &mut App| {
                let read = listing
                    .update(cx, |listing, cx| listing.refresh(host.clone(), &unanswered, cx));
                cx.spawn(async move |_| {
                    if let Some(Err(error)) = read.await {
                        log_failure("Find the device's libraries", &error);
                    }
                })
                .detach();
            })
        };
        let parts = MenuBarParts::new(
            self.lifecycle
                .service
                .as_ref()
                .map(|service| service.library_commands(self.strings.clone(), cx)),
            handlers,
            OpenLibraryMenu::new(listing),
            refresh,
            presentations,
            self.strings.clone(),
            self.theme.clone(),
        );
        Some(GpuiMenuBarContainer::new(parts, window, cx))
    }
}
