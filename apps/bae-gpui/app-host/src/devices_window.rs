//! A Settings window on Your devices, over a fake library.

use std::{rc::Rc, sync::Arc};

use bae_gpui_bae_kit::{
    bridge_words::BridgeErrorDetails,
    strings::Strings,
    text,
    theme::{GpuiTheme, GpuiWindowTheme},
    RecordingBugReporter,
};
use bae_gpui_bae_kit::{diagnostics::BugReports, unless_released::UpdateUnlessReleased};
use bae_gpui_bae_kit_services::{
    Library, LibrarySessionHandle, MembershipStore, PreparedLibrary, SyncStatusStore,
};
use bae_gpui_bae_kit_store::UnansweredCount;
use bae_gpui_bae_kit_views::{
    focus, shot_elements, view_work_counter::ViewWorkCounter, Presentations,
};
use bae_gpui_components::{ErrorAlert, GpuiWindow, WindowFrame};
use bae_gpui_fake_core::{fake_config, FakeAppHandle, FakeBridgeHost, FakeLibrary};
use bae_gpui_services::{
    app_error_alert::AppErrorAlert,
    settings_navigation::{SettingsNavigation, SettingsPage},
    ui_store::UiStore,
};
use bae_gpui_settings_window::{
    GpuiPageHeading, GpuiSettingsDevices, GpuiSettingsLayout, GpuiSettingsSidebar, PageBack,
    SettingsPaneParts,
};
use gpui::{
    AppContext, Context, Entity, FocusHandle, IntoElement, ParentElement, Render, SharedString,
    StyleRefinement, Styled, Window,
};

/// What the window draws its page with.
pub struct DevicesLook {
    pub theme: GpuiTheme,
    pub strings: Strings,
}

/// Your devices in the Settings window, under its heading, which the page of People and devices
/// draws over it: Back closes the page.
pub struct DevicesWindow {
    focus: FocusHandle,
    frame: GpuiWindow,
    strings: Entity<Strings>,
    theme: Entity<GpuiWindowTheme>,
    navigation: Entity<SettingsNavigation>,
    presentations: Entity<Presentations>,
    /// Where the window's alerts and failed commands go.
    pub ui: Entity<UiStore>,
    back: FocusHandle,
    pub page: Option<Entity<GpuiSettingsDevices<FakeAppHandle>>>,
    _error_alert: Entity<ErrorAlert>,
}

impl DevicesWindow {
    /// The window over `handle`'s open library, whose commands `unanswered` counts.
    pub fn new(
        handle: Arc<FakeAppHandle>,
        unanswered: UnansweredCount,
        look: DevicesLook,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let focus = cx.focus_handle();
        let strings = look.strings.into_entity(cx);
        let theme = GpuiWindowTheme::fixed(look.theme, cx);
        let presentations = cx.new(|cx| {
            Presentations::new(focus.clone(), theme.clone(), strings.clone(), true, window, cx)
        });
        let alert = cx.new(AppErrorAlert::new);
        let error_alert = cx.new(|cx| {
            ErrorAlert::new(alert.clone(), presentations.clone(), strings.clone(), window, cx)
        });
        let ui = cx.new(|cx| UiStore::new(alert, cx));
        let reporter = BugReports::new(Arc::new(RecordingBugReporter::default()));
        let membership = cx.new(|cx| {
            let mut membership = MembershipStore::new(
                handle.membership_reads(),
                &unanswered,
                reporter.clone(),
                |error| error.log_failure("Read the people"),
                cx,
            );
            membership.start(cx);
            membership
        });
        let parts = SettingsPaneParts::new(
            strings.clone(),
            theme.clone(),
            presentations.clone(),
            cx.new(|_| fake_config("library-1")),
            unanswered,
            ui.clone(),
            Rc::new(|operation, error, _| panic!("{operation}: {error}")),
        );
        let library = Rc::new(Library::new(handle, reporter));
        let page = cx.new(|cx| {
            GpuiSettingsDevices::new(parts, membership, SyncStatusStore::new(cx), library, cx)
        });
        let navigation = cx.new(|_| {
            let mut navigation = SettingsNavigation::default();
            navigation.select(SettingsPage::Library);
            navigation
        });
        Self {
            focus,
            frame: GpuiWindow::after_content(cx),
            strings,
            theme,
            navigation,
            presentations,
            ui,
            back: cx.focus_handle(),
            page: Some(page),
            _error_alert: error_alert,
        }
    }

    fn close_page(&mut self, cx: &mut Context<Self>) {
        self.page = None;
        cx.notify();
    }
}

/// The open library that the window shows: what the fake core answers from, and its handle.
pub struct OpenDevices {
    pub library: Arc<FakeLibrary>,
    pub handle: Arc<FakeAppHandle>,
}

impl OpenDevices {
    /// Opens `library` on the computer of `host`.
    pub fn open(host: &FakeBridgeHost, library: FakeLibrary) -> Self {
        let library = Arc::new(library);
        let handle = host.prepared(library.clone()).open(false).expect("the library opens");
        Self { library, handle }
    }
}

impl Render for DevicesWindow {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let theme = self.theme.read(cx).theme();
        let weak = cx.weak_entity();
        let words = self.strings.read(cx);
        let people: SharedString =
            text!(words, Localizable, "People and devices").into_owned().into();
        let devices: SharedString = text!(words, Localizable, "Your devices").into_owned().into();
        let back = self.page.is_some().then(|| PageBack {
            destination: people.clone(),
            focus: self.back.clone(),
            back: Rc::new(move |_, cx| {
                // A released window has closed.
                weak.update_unless_released(cx, |window, cx| window.close_page(cx));
            }),
        });
        let title = if back.is_some() { devices } else { people };
        let heading = GpuiPageHeading { title, back };
        let navigation = self.navigation.clone();
        let sidebar = GpuiSettingsSidebar {
            navigation,
            pages: SettingsPage::ORDER.to_vec(),
            statuses: Vec::new(),
            theme,
        };
        // The page renders only for its own changes, as it does under People and devices.
        let pane = self
            .page
            .clone()
            .map(|page| page.cached(StyleRefinement::default().size_full()).into_any_element());
        let sidebar = sidebar.element(&self.strings, window, cx);
        let strings = self.strings.read(cx);
        let body = GpuiSettingsLayout { sidebar, heading: Some(heading), pane }
            .element(theme, strings, cx);
        let frame = self.frame.frame(WindowFrame::for_window(window), body, theme, strings, cx);
        // Drawn last, so that a menu or an alert covers the window.
        let frame = frame.child(self.presentations.clone());
        let root = focus::window_root(frame, &self.focus).size_full();
        let root = ViewWorkCounter::root(root, cx);
        shot_elements::shot_root(root, cx)
    }
}
