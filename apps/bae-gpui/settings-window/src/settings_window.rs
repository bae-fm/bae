//! The Settings window: the panes down the side, the chosen one beside them.

use std::rc::Rc;

use bae_gpui_bae_kit::{
    strings::Strings,
    text_direction::TextDirection,
    theme::{GpuiWindowTheme, ThemeSpace},
    BridgeError,
};
use bae_gpui_bae_kit_services::{AppService, Library, LibraryCalls, LibrarySessionHandle};
use bae_gpui_bae_kit_store::UnansweredCount;
use bae_gpui_bae_kit_views::{
    focus::{self, CloseWindow},
    shot_elements,
    view_work_counter::ViewWorkCounter,
    Presentations,
};
use bae_gpui_components::{ErrorAlert, GpuiWindow, WindowFrame};
use bae_gpui_services::{
    app_error_alert::AppErrorAlert,
    settings_navigation::{SettingsNavigation, SettingsPage},
    subsonic_store::SubsonicStore,
    ui_store::UiStore,
};
use gpui::{
    div, px, size, AnyView, App, AppContext, Context, Entity, FocusHandle, InteractiveElement,
    IntoElement, ParentElement, Pixels, Render, Size, StyleRefinement, Styled, Subscription,
    Window,
};

use crate::{
    settings_appearance::GpuiSettingsAppearance, settings_sidebar::page_title,
    settings_sidebar_view::SettingsSidebarView, GpuiPageHeading,
};

/// Logs a failed call and shows it in the window's alert.
pub type ReportFailure = Rc<dyn Fn(&'static str, &BridgeError, &mut App)>;

pub struct GpuiSettingsWindow {
    focus: FocusHandle,
    frame: GpuiWindow,
    strings: Entity<Strings>,
    theme: Entity<GpuiWindowTheme>,
    presentations: Entity<Presentations>,
    navigation: Entity<SettingsNavigation>,
    sidebar: Entity<SettingsSidebarView>,
    appearance: AnyView,
    _error_alert: Entity<ErrorAlert>,
    _subscriptions: [Subscription; 3],
}

impl GpuiSettingsWindow {
    /// The size of the panes and their sidebar, under the caption buttons.
    pub fn content_size() -> Size<Pixels> {
        size(px(690.), px(600.))
    }

    /// The window over the open `library` and its `stores`, with what the
    /// desktop app adds to them. `theme` is this window's, `ui` shows its errors and
    /// `report` logs a failed call and shows it.
    #[expect(clippy::too_many_arguments, reason = "each is one dependency of the window")]
    pub fn new<H: LibrarySessionHandle + LibraryCalls>(
        stores: &AppService<H>,
        library: Rc<Library<H>>,
        strings: Entity<Strings>,
        theme: Entity<GpuiWindowTheme>,
        bundled_fonts: bool,
        alert: Entity<AppErrorAlert>,
        ui: Entity<UiStore>,
        report: ReportFailure,
        unanswered: UnansweredCount,
        navigation: Entity<SettingsNavigation>,
        subsonic: Entity<SubsonicStore>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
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
        let sidebar = cx.new(|cx| {
            SettingsSidebarView::new(
                stores,
                strings.clone(),
                theme.clone(),
                navigation.clone(),
                subsonic,
                cx,
            )
        });
        let appearance = cx.new(|cx| {
            GpuiSettingsAppearance::new(
                strings.clone(),
                theme.clone(),
                presentations.clone(),
                stores.config_store().config().clone(),
                library,
                unanswered,
                ui,
                report,
                cx,
            )
        });
        let subscriptions = [
            cx.observe(&strings, |_, _, cx| cx.notify()),
            cx.observe(&theme, |_, _, cx| cx.notify()),
            cx.observe(&navigation, |_, _, cx| cx.notify()),
        ];
        window.focus(&focus, cx);
        Self {
            focus,
            frame: GpuiWindow::after_content(cx),
            strings,
            theme,
            presentations,
            navigation,
            sidebar,
            appearance: appearance.into(),
            _error_alert: error_alert,
            _subscriptions: subscriptions,
        }
    }
}

impl Render for GpuiSettingsWindow {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let theme = self.theme.read(cx).theme();
        let page = self.navigation.read(cx).selected_page();
        let pane = match page {
            SettingsPage::Appearance => Some(
                self.appearance
                    .clone()
                    .cached(StyleRefinement::default().w_full().flex_1().min_h_0()),
            ),
            SettingsPage::Library
            | SettingsPage::Playback
            | SettingsPage::Transfers
            | SettingsPage::Storage
            | SettingsPage::Import
            | SettingsPage::SaveAs
            | SettingsPage::Subsonic
            | SettingsPage::Automation
            | SettingsPage::About => None,
        };
        let strings = self.strings.read(cx);
        let direction = TextDirection::translated(strings);
        let heading = GpuiPageHeading { title: page_title(page, strings), back: None }
            .element(theme, strings, cx);
        let main = div()
            .flex_1()
            .min_w_0()
            .flex()
            .flex_col()
            .px(ThemeSpace::EDGE + ThemeSpace::INLINE)
            .py(ThemeSpace::EDGE + ThemeSpace::LINE)
            .child(heading)
            .children(pane);
        let sidebar = AnyView::from(self.sidebar.clone()).cached(
            StyleRefinement::default().flex_none().w(SettingsSidebarView::width()).h_full(),
        );
        let body = direction.row(div()).flex_1().min_h_0().child(sidebar).child(main);
        let frame =
            self.frame.frame(WindowFrame::for_window(window), body, None, theme, strings, cx);
        // Drawn last, so that a menu or an alert covers the window.
        let frame = frame.child(self.presentations.clone());
        let root = focus::window_root(frame, &self.focus)
            .on_action(|_: &CloseWindow, window, _| window.remove_window());
        let root = ViewWorkCounter::root(root, cx);
        shot_elements::shot_root(root, cx)
    }
}
