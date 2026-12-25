//! *New library…*, *Scan code…* and *Enter code…*: the welcome screen runs them, in the main
//! window with no library open and in a sheet over the open library's window.

use bae_gpui_bae_kit::unless_released::UpdateUnlessClosed;
use bae_gpui_bae_kit::{strings::Strings, text, theme::GpuiWindowTheme};
use bae_gpui_bae_kit_services::LibraryBootstrapHost;
use bae_gpui_bae_kit_views::{EntitySheet, WindowAction};
use bae_gpui_components::{GpuiSheet, SheetLayout};
use bae_gpui_services::desktop_services::DesktopServices;
use bae_gpui_welcome_screen::{welcome_element, AddLibrary, GpuiWelcome, WelcomeEvent};
use gpui::{
    div, AnyElement, App, Context, Entity, FocusHandle, InteractiveElement, IntoElement,
    ParentElement, Styled, Subscription, Window,
};

use crate::{app_screen::AppScreen, main_window::WelcomeWindow, RootView};

/// The welcome screen in a sheet over the open library's window.
pub(crate) struct AddLibrarySheet<H: LibraryBootstrapHost> {
    sheet: EntitySheet,
    _events: Subscription,
    _welcome: Entity<GpuiWelcome<H>>,
}

impl<H: LibraryBootstrapHost<Handle: DesktopServices>> RootView<H> {
    /// Whether the command that shows `adding` can be used now.
    pub(super) fn can_add_library(&self, adding: AddLibrary, cx: &App) -> bool {
        // A library is on its way or closing.
        if matches!(self.screen, AppScreen::Loading(_)) {
            return false;
        }
        match (&self.lifecycle.service, &self.welcome) {
            // The sheet goes over the library's main window.
            (Some(_), _) => matches!(self.screen, AppScreen::Home),
            // The welcome screen shows its choices already, and a step it shows goes on.
            (None, Some((welcome, _))) => {
                adding != AddLibrary::Choices && welcome.read(cx).offers_choices()
            }
            (None, None) => true,
        }
    }

    /// Shows `adding` in `window`, the main window.
    pub(super) fn add_library(
        &mut self,
        adding: AddLibrary,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.lifecycle.service.is_some() {
            self.open_add_library(adding, window, cx);
            return;
        }
        if self.welcome.is_none() {
            self.leave_for_welcome(cx);
        }
        let Some((welcome, _)) = &self.welcome else {
            let detail = "A command that adds a library ran with no welcome screen to show it";
            let pressed = window.window_handle().window_id();
            self.report_impossible_command("Add a library", detail, pressed, cx);
            return;
        };
        welcome.update(cx, |welcome, cx| welcome.show_adding(adding, window, cx));
    }

    fn open_add_library(
        &mut self,
        adding: AddLibrary,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let service = self.lifecycle.service.as_ref().expect("a sheet opens over a library");
        let open_library = service.shared().library_id(cx).to_owned();
        let (welcome, _) = self
            .make_welcome(None, Some(open_library.clone()), cx)
            .expect("a library is open, so the library host has started");
        let events = cx.subscribe(&welcome, move |root, _, event, cx| match event {
            WelcomeEvent::Left => root.close_add_library(cx),
            // The open library's own row, which the sheet is over already.
            WelcomeEvent::Open(id) if *id == open_library => root.close_add_library(cx),
            event => root.welcome_asked(event, cx),
        });
        welcome.update(cx, |welcome, cx| welcome.show_adding(adding, window, cx));
        let focus = cx.focus_handle();
        let (theme, strings) = (self.theme.clone(), self.strings.clone());
        let face = {
            let focus = focus.clone();
            move |_: &GpuiWelcome<H>,
                  welcome: &Entity<GpuiWelcome<H>>,
                  _: &WindowAction,
                  covered,
                  _: &Window,
                  cx: &App| {
                add_library_face(welcome, &focus, &theme, &strings, covered, cx)
            }
        };
        let sheet = EntitySheet::open_in_window(
            &self.presentations,
            &welcome,
            focus,
            face,
            GpuiWelcome::leave,
            window,
            cx,
        );
        self.add_library = Some(AddLibrarySheet { sheet, _events: events, _welcome: welcome });
    }

    /// Closes the sheet that adds a library, when one is open.
    pub(super) fn close_add_library(&mut self, cx: &mut Context<Self>) {
        let Some(open) = self.add_library.take() else { return };
        let window = self.window;
        cx.defer(move |cx| {
            // A window that closed meanwhile has no sheet.
            window.update_unless_closed(cx, |window, cx| open.sheet.withdraw(window, cx));
        });
    }
}

fn add_library_face<H: LibraryBootstrapHost>(
    welcome: &Entity<GpuiWelcome<H>>,
    focus: &FocusHandle,
    theme: &Entity<GpuiWindowTheme>,
    strings: &Entity<Strings>,
    covered: bool,
    cx: &App,
) -> AnyElement {
    let name = text!(strings.read(cx), Localizable, "Add library…").into_owned();
    GpuiSheet {
        width: WelcomeWindow::SIZE.width,
        layout: SheetLayout::Fixed { height: WelcomeWindow::SIZE.height, name: Some(name.into()) },
        content: div()
            .size_full()
            .track_focus(focus)
            .child(welcome_element(welcome, cx))
            .into_any_element(),
        footer: None,
        theme: theme.read(cx).theme(),
        dimmed: covered,
    }
    .into_any_element()
}
