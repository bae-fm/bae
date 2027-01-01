//! The Settings and Storage Manager windows, which open beside the main window.

use bae_gpui_bae_kit::unless_released::{UpdateUnlessClosed, UpdateUnlessReleased};
use bae_gpui_bae_kit::{strings::Strings, theme::GpuiWindowTheme};
use bae_gpui_bae_kit_services::{ImageCore, LibraryBootstrapHost, LibraryCalls};
use bae_gpui_bae_kit_views::{
    focus::{CloseWindow, SetWindowMaximized},
    view_work_counter::ViewWorkCounter,
    Presentations,
};
use bae_gpui_services::{app_error_alert::AppErrorAlert, desktop_services::DesktopServices};
use bae_gpui_settings_window::{GpuiSettingsNoLibrary, GpuiSettingsWindow};
use bae_gpui_storage_manager::GpuiStorageWindow;
use gpui::{
    div, AnyView, App, AppContext, Context, Entity, InteractiveElement, IntoElement, ParentElement,
    Render, Styled, Subscription, Task, WeakEntity, Window, WindowHandle,
};

use crate::{
    library_lifecycle::LibraryChanged,
    window_frame::{self, report_placement_failure},
    CompanionPlacement, CompanionWindow, RootView, WindowFrameAutosave, WindowPlacementError,
};

/// `RootView`'s hold on one companion window.
pub(crate) enum CompanionSlot<H: LibraryBootstrapHost<Handle: DesktopServices>> {
    /// GPUI has yet to open the window. Dropping the task ends the request.
    Opening {
        _open: Task<()>,
    },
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
    _main_window: Subscription,
    _activation: Subscription,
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
            // bae quits with its main window, so this window closes as that window's view goes.
            _main_window: cx.observe_release_in(root, window, |view: &mut Self, _, window, cx| {
                view.close(window, cx)
            }),
            _activation: cx.observe_window_activation(window, |view: &mut Self, window, cx| {
                if window.is_window_active() {
                    // A released root has closed the app.
                    view.root.update_unless_released(cx, |root, _| root.came_to_front());
                }
            }),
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
            closing.update_unless_released(cx, |view, cx| view.save_place(window, cx));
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
            .on_action(|action: &SetWindowMaximized, window, cx| {
                window_frame::set_maximized(window, action.maximized, cx)
            })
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
            Some(CompanionSlot::Opening { .. }) => {}
            Some(CompanionSlot::Open(window)) => {
                let window = *window;
                // The window that asks may be the one that is updating now.
                cx.defer(move |cx| {
                    // A window that closed meanwhile has nothing to bring to the front.
                    window.update_unless_closed(cx, |window, _| window.activate_window());
                });
            }
            None => {
                let main = self.window;
                // The task runs after the update that asks, which may be the main window's.
                let open = cx.spawn(async move |root, cx| {
                    let asked = main.update(cx, |_, window, cx| {
                        root.update(cx, |root, cx| root.open_companion(role, window, cx))
                    });
                    // The app quits with its main window, so a window that is gone ends this.
                    let opening = match asked.and_then(|asked| asked) {
                        Ok(Some(opening)) => opening,
                        // The alert says why the window did not open.
                        Ok(None) => return,
                        Err(error) => {
                            tracing::debug!(%error, "A window was asked for after the app's view closed");
                            return;
                        }
                    };
                    let opened = opening.await;
                    let kept = main.update(cx, |_, window, cx| {
                        root.update(cx, |root, cx| match opened {
                            Ok(opened) => {
                                root.set_companion(role, Some(CompanionSlot::Open(opened)))
                            }
                            Err(error) => {
                                let error =
                                    WindowPlacementError::Desktop(std::io::Error::other(error));
                                root.companion_failed(role, &error, window, cx);
                            }
                        })
                    });
                    if let Err(error) = kept.and_then(|kept| kept) {
                        tracing::debug!(%error, "A window opened after the app's view closed");
                    }
                });
                self.set_companion(role, Some(CompanionSlot::Opening { _open: open }));
            }
        }
    }

    /// Asks GPUI for the companion window `role`, placed beside `primary`. `None` when bae
    /// cannot place it, which the alert then says.
    fn open_companion(
        &mut self,
        role: CompanionWindow,
        primary: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<Task<gpui::Result<WindowHandle<CompanionRoot<H>>>>> {
        let directory = self.preferences_folder().to_owned();
        let prepared =
            CompanionPlacement::prepare(role, &directory, Some(primary), self.strings.read(cx), cx);
        let (options, placement, warnings) = match prepared {
            Ok(prepared) => prepared,
            Err(error) => {
                self.companion_failed(role, &error, primary, cx);
                return None;
            }
        };
        let root = cx.entity();
        Some(window_frame::open(cx, options, move |window, cx| {
            let view = CompanionRoot::new(role, &root, placement, warnings, window, cx);
            root.update(cx, |_, cx| {
                cx.observe_release(&view, move |root, _, _| root.set_companion(role, None))
                    .detach();
            });
            view
        }))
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
