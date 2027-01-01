//! The Storage Manager window: its toolbar, the release list and its footer, and the
//! inspector beside them while it is shown.

mod library_content;

use std::{path::PathBuf, rc::Rc, sync::Arc, time::SystemTime};

use bae_gpui_bae_kit::{diagnostics::AppBug, unless_released::UpdateUnlessReleased};
use bae_gpui_bae_kit::{
    strings::Strings,
    text,
    text_direction::TextDirection,
    theme::{GpuiThemeColor, GpuiWindowTheme, ThemeSpace},
    BridgeConfig, BridgeError, BridgeSavePreset, BridgeStorageFilter, LibraryHome,
};
use bae_gpui_bae_kit_services::{
    DeviceTimeZone, Downloads, ImageCore, ImageStore, ReleaseEditor, StorageManagerStore,
    StorageReads, Sync,
};
use bae_gpui_bae_kit_store::{DownloadStore, OutboxStore, UnansweredCount};
use bae_gpui_bae_kit_views::{
    focus, shot_elements, view_work_counter::ViewWorkCounter, Presentations, WindowAction,
};
use bae_gpui_components::{ErrorAlert, GpuiContentUnavailable, GpuiWindow, WindowFrame};
use bae_gpui_services::{
    app_error_alert::AppErrorAlert,
    file_manager::ShowInFileManager,
    output_store::OutputStore,
    outputs::{OutputCalls, Outputs},
    settings_navigation::SettingsNavigation,
    ui_store::UiStore,
};
use gpui::{
    div, prelude::FluentBuilder, px, size, App, AppContext, Context, Div, Entity, FocusHandle,
    InteractiveElement, IntoElement, ParentElement, Pixels, Render, Size, Styled, Subscription,
    Window,
};

use self::library_content::LibraryContent;
use crate::{
    ChooseFolder, GpuiStorageToolbar, StorageBarLook, StorageToolbarHandlers, StorageToolbarState,
};

/// What the Storage Manager window has from the app, with or without an open library.
pub struct StorageWindowApp {
    pub strings: Entity<Strings>,
    /// The window's own.
    pub theme: Entity<GpuiWindowTheme>,
    pub bundled_fonts: bool,
    /// The app's one alert, which this window shows errors on while it is the one used last.
    pub alert: Entity<AppErrorAlert>,
    pub report_bug: Rc<dyn Fn(AppBug)>,
}

/// What the window reads and calls of the open library.
pub struct StorageWindowLibrary<E, S, D, C: OutputCalls> {
    /// The reads of one showing of the inspector.
    pub inspector_reads: Box<dyn Fn() -> StorageReads>,
    pub release_editor: Arc<E>,
    pub sync: Arc<S>,
    pub downloads: Arc<D>,
    /// The library's, which every window shares, so that a format added in one is the choice
    /// of each open Save as panel.
    pub outputs: Entity<Outputs<C>>,
    /// Where the library is kept, which the window's words name.
    pub home: Entity<LibraryHome>,
    pub config: Entity<BridgeConfig>,
    pub last_save_preset: Entity<BridgeSavePreset>,
    /// The device's, in which dates and times are worded.
    pub time_zone: Entity<DeviceTimeZone>,
    pub outbox: Entity<OutboxStore>,
    pub download_store: Entity<DownloadStore>,
    pub output_store: Entity<OutputStore>,
    pub ui: Entity<UiStore>,
    pub settings: Entity<SettingsNavigation>,
    /// Shows Settings.
    pub open_settings: WindowAction,
    pub choose_folder: ChooseFolder,
    pub show_in_file_manager: ShowInFileManager,
    /// The edition's preferences folder, which keeps the output folder and the table's columns.
    pub preferences: PathBuf,
    /// The moment a queued entry's time is worded against.
    pub clock: Rc<dyn Fn() -> SystemTime>,
}

pub struct GpuiStorageWindow {
    focus: FocusHandle,
    frame: GpuiWindow,
    strings: Entity<Strings>,
    theme: Entity<GpuiWindowTheme>,
    report_bug: Rc<dyn Fn(AppBug)>,
    presentations: Entity<Presentations>,
    toolbar: Entity<GpuiStorageToolbar>,
    /// None while no library is open.
    library: Option<LibraryContent>,
    _error_alert: Entity<ErrorAlert>,
    _subscriptions: [Subscription; 3],
}

impl GpuiStorageWindow {
    /// The size the window starts at.
    pub fn content_size() -> Size<Pixels> {
        size(px(1100.), px(660.))
    }

    /// The window with no library open.
    pub fn new(app: StorageWindowApp, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let StorageWindowApp { strings, theme, bundled_fonts, alert, report_bug } = app;
        let focus = cx.focus_handle();
        let presentations = cx.new(|cx| {
            Presentations::new(
                focus.clone(),
                theme.clone(),
                strings.clone(),
                bundled_fonts,
                window,
                cx,
            )
        });
        let error_alert =
            cx.new(|cx| ErrorAlert::new(alert, presentations.clone(), strings.clone(), window, cx));
        let look = StorageBarLook {
            strings: strings.clone(),
            theme: theme.clone(),
            report_bug: report_bug.clone(),
        };
        let handlers = Rc::new(toolbar_handlers(cx));
        let toolbar = cx.new(|cx| {
            GpuiStorageToolbar::new(StorageToolbarState::Unavailable, handlers, look, window, cx)
        });
        let subscriptions = [
            cx.observe(&strings, |_, _, cx| cx.notify()),
            cx.observe(&theme, |_, _, cx| cx.notify()),
            cx.observe(&toolbar, |_, _, cx| cx.notify()),
        ];
        cx.on_release(|window, cx| {
            if let Some(library) = &window.library {
                library.close(cx);
            }
        })
        .detach();
        window.focus(&focus, cx);
        Self {
            focus,
            frame: GpuiWindow::after_content(cx),
            strings,
            theme,
            report_bug,
            presentations,
            toolbar,
            library: None,
            _error_alert: error_alert,
            _subscriptions: subscriptions,
        }
    }

    /// The stack that shows the window's sheets, menus and alerts.
    pub fn presentations(&self) -> &Entity<Presentations> {
        &self.presentations
    }

    /// Show the open library: its whole list by album title, with the inspector closed. The
    /// window gives `manager` the list's request, and ends its reads as it closes. `images` reads
    /// the library's pictures and `unanswered` counts the commands the window sends core.
    pub fn open_library<E, S, D, C, H>(
        &mut self,
        manager: Entity<StorageManagerStore>,
        images: ImageStore<H>,
        unanswered: UnansweredCount,
        library: StorageWindowLibrary<E, S, D, C>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) where
        E: ReleaseEditor,
        S: Sync,
        D: Downloads,
        C: OutputCalls,
        H: ImageCore,
    {
        let parts = library_content::WindowParts {
            strings: self.strings.clone(),
            theme: self.theme.clone(),
            report_bug: self.report_bug.clone(),
            presentations: self.presentations.clone(),
        };
        self.library =
            Some(LibraryContent::new(manager, images, unanswered, library, parts, window, cx));
        self.show_toolbar(window, cx);
        cx.notify();
    }

    /// Name the library's home as it is now. The computer that keeps the library has no filter to
    /// choose another storage with, so the window shows each release.
    fn home_changed(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(library) = &mut self.library {
            if library.is_kept_here(cx) {
                library.choose_filter(BridgeStorageFilter::All, cx);
            }
            self.show_toolbar(window, cx);
        }
    }

    fn show_toolbar(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let state = match &self.library {
            Some(library) => library.toolbar_state(cx),
            None => StorageToolbarState::Unavailable,
        };
        self.toolbar.update(cx, |toolbar, cx| toolbar.show(state, window, cx));
    }

    /// Draw again when the list's pane shows something else.
    fn list_changed(&mut self, cx: &mut Context<Self>) {
        if self.library.as_mut().is_some_and(|library| library.list_changed(cx)) {
            cx.notify();
        }
    }

    fn choose_filter(
        &mut self,
        filter: BridgeStorageFilter,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Some(library) = &mut self.library {
            library.choose_filter(filter, cx);
            self.show_toolbar(window, cx);
        }
    }

    fn search(&mut self, search: String, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(library) = &mut self.library {
            library.search(search, cx);
            self.show_toolbar(window, cx);
        }
    }

    fn show_inspector(&mut self, shown: bool, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(library) = &mut self.library {
            library.show_inspector(shown, window, cx);
            self.show_toolbar(window, cx);
            cx.notify();
        }
    }

    /// The filter control chose a segment that names no filter: the filter stays as it was.
    fn report_unknown_segment(
        &mut self,
        segment: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let bug = AppBug::with_local_detail(
            "The storage filter control chose a segment that names no filter",
            format!("{segment:?}"),
        );
        let category = bae_gpui_bae_kit::BridgeErrorCategory::Internal;
        let error = BridgeError::diagnostic(category, &bug);
        (self.report_bug)(bug);
        if let Some(library) = &self.library {
            library.show_error(&error, window, cx);
        }
    }

    fn body(&self, cx: &App) -> Div {
        let theme = self.theme.read(cx).theme();
        let strings = self.strings.read(cx);
        let direction = TextDirection::translated(strings);
        let Some(library) = &self.library else {
            let description = text!(strings, Core, "ui.gpui.storage.no_library").into_owned();
            return GpuiContentUnavailable::no_library_loaded(
                description.into(),
                strings,
                theme,
                cx,
            );
        };
        let list =
            div().flex_1().min_w(px(440.)).min_h_0().flex().flex_col().children(library.list(
                self.theme.read(cx).theme(),
                self.strings.read(cx),
                cx,
            ));
        let inspector = library.inspector().map(|inspector| {
            div()
                .id("storage-inspector-pane")
                .debug_selector(|| "storage-inspector-pane".into())
                // The pane is 440 wide beside its divider, as the Mac's is.
                .w(px(440.) + ThemeSpace::HAIRLINE)
                .flex_none()
                .h_full()
                .flex()
                .flex_col()
                .map(|pane| direction.border_leading(pane))
                .border_color(theme.color(GpuiThemeColor::HAIRLINE))
                .child(inspector)
        });
        div().flex().flex_1().min_h_0().child(list).children(inspector)
    }
}

/// What the toolbar's controls ask of the window.
fn toolbar_handlers(cx: &mut Context<GpuiStorageWindow>) -> StorageToolbarHandlers {
    let view = cx.weak_entity();
    let (filters, searches, inspectors, segments) =
        (view.clone(), view.clone(), view.clone(), view);
    StorageToolbarHandlers {
        choose_filter: Box::new(move |filter, window, cx| {
            filters.update_unless_released(cx, |view, cx| view.choose_filter(filter, window, cx));
        }),
        search: Box::new(move |search, window, cx| {
            searches.update_unless_released(cx, |view, cx| view.search(search, window, cx));
        }),
        show_inspector: Box::new(move |shown, window, cx| {
            inspectors
                .update_unless_released(cx, |view, cx| view.show_inspector(shown, window, cx));
        }),
        unknown_segment: Box::new(move |segment, window, cx| {
            let report = |view: &mut GpuiStorageWindow, cx: &mut Context<GpuiStorageWindow>| {
                view.report_unknown_segment(segment, window, cx)
            };
            segments.update_unless_released(cx, report);
        }),
    }
}

impl Render for GpuiStorageWindow {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let body = self.body(cx);
        let toolbar = self.toolbar.update(cx, |toolbar, cx| toolbar.toolbar(window, cx));
        let theme = self.theme.read(cx).theme();
        let strings = self.strings.read(cx);
        let frame = self.frame.titled_frame(
            WindowFrame::for_window(window),
            body,
            toolbar,
            theme,
            strings,
            cx,
        );
        // Drawn last, so that a menu or an alert covers the window.
        let frame = frame.child(self.presentations.clone());
        let root = focus::window_root(frame, &self.focus);
        let root = ViewWorkCounter::root(root, cx);
        shot_elements::shot_root(root, cx)
    }
}
