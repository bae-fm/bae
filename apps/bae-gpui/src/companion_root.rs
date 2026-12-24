//! The Settings and Storage Manager windows, which open beside the main window.

use bae_gpui_bae_kit::{bridge_words::DisplayError, strings::Strings, theme::GpuiWindowTheme};
use bae_gpui_bae_kit_services::{ImageCore, LibraryBootstrapHost, LibraryCalls};
use bae_gpui_bae_kit_views::{
    focus::{CloseWindow, ToggleWindowMaximized},
    view_work_counter::ViewWorkCounter,
    Presentations,
};
use bae_gpui_services::{app_error_alert::AppErrorAlert, desktop_services::DesktopServices};
use bae_gpui_settings_window::{GpuiSettingsNoLibrary, GpuiSettingsWindow};
use bae_gpui_storage_manager::GpuiStorageWindow;
use gpui::{
    div, AnyView, App, AppContext, Context, Entity, InteractiveElement, IntoElement, ParentElement,
    Render, Styled, Subscription, WeakEntity, Window, WindowHandle,
};

use crate::{
    library_lifecycle::LibraryChanged, window_frame, CompanionPlacement, CompanionWindow, RootView,
    WindowFrameAutosave, WindowPlacementError,
};

/// `RootView`'s hold on one companion window.
pub(crate) enum CompanionSlot<H: LibraryBootstrapHost<Handle: DesktopServices>> {
    /// GPUI has yet to make the window.
    Opening,
    Open(WindowHandle<CompanionRoot<H>>),
}

/// What a companion window shows of the open library.
pub(crate) enum CompanionContent {
    Settings(Entity<GpuiSettingsWindow>),
    SettingsWithNoLibrary(Entity<GpuiSettingsNoLibrary>),
    StorageManager(Entity<GpuiStorageWindow>),
}

impl CompanionContent {
    fn view(&self) -> AnyView {
        match self {
            Self::Settings(view) => view.clone().into(),
            Self::SettingsWithNoLibrary(view) => view.clone().into(),
            Self::StorageManager(view) => view.clone().into(),
        }
    }

    /// The stack of the sheets that hold views of the library, none over no library.
    fn presentations(&self, cx: &App) -> Option<Entity<Presentations>> {
        match self {
            Self::Settings(view) => Some(view.read(cx).presentations().clone()),
            Self::SettingsWithNoLibrary(_) => None,
            Self::StorageManager(view) => Some(view.read(cx).presentations().clone()),
        }
    }
}

/// The root view of a companion window: it shows the open library and keeps the window's place.
pub(crate) struct CompanionRoot<H: LibraryBootstrapHost<Handle: DesktopServices>> {
    role: CompanionWindow,
    theme: Entity<GpuiWindowTheme>,
    content: CompanionContent,
    autosave: Entity<WindowFrameAutosave>,
    alert: Entity<AppErrorAlert>,
    strings: Entity<Strings>,
    root: WeakEntity<RootView<H>>,
    _library: Subscription,
}

/// Shows in `window`'s alert that bae could not place a window, or keep its place.
pub(crate) fn report_placement_failure(
    alert: &Entity<AppErrorAlert>,
    strings: &Entity<Strings>,
    error: &WindowPlacementError,
    window: &Window,
    cx: &mut App,
) {
    crate::diagnostics::log_failure("Place a window", error);
    let line = error.message(strings.read(cx)).into_owned();
    let detail = std::error::Error::source(error).map(ToString::to_string);
    let error = DisplayError { detail, offers_retry: false, ..DisplayError::new(line) };
    let window = window.window_handle().window_id();
    alert.update(cx, |alert, cx| alert.report(window, error, None, cx));
}

impl<H> CompanionRoot<H>
where
    H: LibraryBootstrapHost<Handle: DesktopServices + LibraryCalls + ImageCore>,
{
    fn new(
        role: CompanionWindow,
        root: &Entity<RootView<H>>,
        placement: CompanionPlacement,
        warnings: Vec<WindowPlacementError>,
        window: &mut Window,
        cx: &mut App,
    ) -> Entity<Self> {
        let theme = GpuiWindowTheme::observe(window, cx);
        let content =
            root.update(cx, |root, cx| root.companion_content(role, theme.clone(), window, cx));
        let (alert, strings) = {
            let root = root.read(cx);
            (root.alert.clone(), root.strings.clone())
        };
        // The content's `ErrorAlert` has registered the window, so the alert stays in it.
        for warning in warnings {
            report_placement_failure(&alert, &strings, &warning, window, cx);
        }
        let report = {
            let (alert, strings) = (alert.clone(), strings.clone());
            move |error, window: &mut Window, cx: &mut App| {
                report_placement_failure(&alert, &strings, &error, window, cx)
            }
        };
        let autosave = placement.observe(window, cx, report);
        let view = cx.new(|cx| Self {
            role,
            theme,
            content,
            autosave,
            alert,
            strings,
            root: root.downgrade(),
            _library: cx.subscribe_in(
                root,
                window,
                |view: &mut Self, _, _: &LibraryChanged, window, cx| {
                    view.follow_library(window, cx)
                },
            ),
        });
        let closing = view.downgrade();
        window.on_window_should_close(cx, move |window, cx| {
            // A released view has saved its place as it closed.
            drop(closing.update(cx, |view, cx| view.save_place(window, cx)));
            true
        });
        view
    }

    /// Shows the library that is open now, or that none is, in place of what the window showed.
    fn follow_library(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        // A sheet's face holds its view, which may hold its stack, so the old content's
        // sheets close before it goes.
        if let Some(stack) = self.content.presentations(cx) {
            stack.update(cx, |stack, cx| stack.withdraw_all_but_failures(window, cx));
        }
        let (role, theme) = (self.role, self.theme.clone());
        let content =
            self.root.update(cx, |root, cx| root.companion_content(role, theme, window, cx));
        match content {
            Ok(content) => {
                self.content = content;
                cx.notify();
            }
            Err(error) => {
                tracing::debug!(%error, "A library changed after the app's view closed")
            }
        }
    }

    fn save_place(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let saved = self.autosave.update(cx, |autosave, cx| autosave.flush(window, cx));
        if let Err(error) = saved {
            report_placement_failure(&self.alert, &self.strings, &error, window, cx);
        }
    }

    fn close(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.save_place(window, cx);
        window.remove_window();
    }
}

impl<H> Render for CompanionRoot<H>
where
    H: LibraryBootstrapHost<Handle: DesktopServices + LibraryCalls + ImageCore>,
{
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        div()
            .size_full()
            .on_action(cx.listener(|view, _: &CloseWindow, window, cx| view.close(window, cx)))
            .on_action(|_: &ToggleWindowMaximized, window, _| window_frame::toggle_maximize(window))
            .child(self.content.view())
    }
}

impl<H> RootView<H>
where
    H: LibraryBootstrapHost<Handle: DesktopServices + LibraryCalls + ImageCore>,
{
    /// Opens the Settings window, or brings the open one to the front.
    pub fn show_settings(&mut self, cx: &mut Context<Self>) {
        let content_size = GpuiSettingsWindow::content_size();
        self.show_companion(CompanionWindow::Settings { content_size }, cx);
    }

    /// Opens the Storage Manager window, or brings the open one to the front.
    pub fn show_storage_manager(&mut self, cx: &mut Context<Self>) {
        self.show_companion(CompanionWindow::StorageManager, cx);
    }

    fn set_companion(&mut self, role: CompanionWindow, slot: Option<CompanionSlot<H>>) {
        match role {
            CompanionWindow::Settings { .. } => self.settings_companion = slot,
            CompanionWindow::StorageManager => self.storage_companion = slot,
        }
    }

    fn show_companion(&mut self, role: CompanionWindow, cx: &mut Context<Self>) {
        let slot = match role {
            CompanionWindow::Settings { .. } => &self.settings_companion,
            CompanionWindow::StorageManager => &self.storage_companion,
        };
        match slot {
            Some(CompanionSlot::Opening) => {}
            Some(CompanionSlot::Open(window)) => {
                let window = *window;
                // The window that asks may be the one that is updating now.
                cx.defer(move |cx| {
                    // A window that closed meanwhile has nothing to bring to the front.
                    drop(window.update(cx, |_, window, _| window.activate_window()));
                });
            }
            None => {
                self.set_companion(role, Some(CompanionSlot::Opening));
                let (main, root) = (self.window, cx.weak_entity());
                // The main window may be the one that is updating now.
                cx.defer(move |cx| {
                    let opening = main.update(cx, |_, window, cx| {
                        root.update(cx, |root, cx| root.open_companion(role, window, cx))
                    });
                    // The app quits with its main window, so a window that is gone ends this.
                    if let Err(error) = opening.and_then(|opening| opening) {
                        tracing::debug!(%error, "A window was asked for after the app's view closed");
                    }
                });
            }
        }
    }

    /// Asks GPUI for the companion window `role`, placed beside `primary`, and keeps it once
    /// it opens.
    fn open_companion(
        &mut self,
        role: CompanionWindow,
        primary: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let directory = self.preferences_folder().to_owned();
        let prepared =
            CompanionPlacement::prepare(role, &directory, Some(primary), self.strings.read(cx), cx);
        let (options, placement, warnings) = match prepared {
            Ok(prepared) => prepared,
            Err(error) => return self.companion_failed(role, &error, primary, cx),
        };
        let root = cx.entity();
        let opening = cx.open_window(options, move |window, cx| {
            let view = CompanionRoot::new(role, &root, placement, warnings, window, cx);
            root.update(cx, |_, cx| {
                cx.observe_release(&view, move |root, _, _| root.set_companion(role, None))
                    .detach();
            });
            view
        });
        let main = self.window;
        cx.spawn(async move |root, cx| {
            let opened = opening.await;
            let kept = main.update(cx, |_, window, cx| {
                root.update(cx, |root, cx| match opened {
                    Ok(opened) => root.set_companion(role, Some(CompanionSlot::Open(opened))),
                    Err(error) => {
                        let error = WindowPlacementError::Desktop(std::io::Error::other(error));
                        root.companion_failed(role, &error, window, cx);
                    }
                })
            });
            if let Err(error) = kept.and_then(|kept| kept) {
                tracing::debug!(%error, "A window opened after the app's view closed");
            }
        })
        .detach();
    }

    /// Forgets the companion window `role`, which did not open, and says why in `primary`.
    fn companion_failed(
        &mut self,
        role: CompanionWindow,
        error: &WindowPlacementError,
        primary: &Window,
        cx: &mut Context<Self>,
    ) {
        self.set_companion(role, None);
        report_placement_failure(&self.alert, &self.strings, error, primary, cx);
    }
}
