//! The Settings window: the panes down the side, the chosen one beside them.

use std::rc::Rc;

use bae_gpui_bae_kit::{
    bridge_words::{StatusTone, StatusWords, SyncWords},
    strings::Strings,
    text,
    text_direction::TextDirection,
    theme::{GpuiWindowTheme, ThemeSpace},
    BridgeError, BridgeNotRunningTone, BridgeSubsonicStatus,
};
use bae_gpui_bae_kit_services::{AppService, LibraryCalls, LibrarySessionHandle, SyncStatusStore};
use bae_gpui_bae_kit_store::{DownloadStore, OutboxStore, UnansweredCount};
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
    div, px, size, App, AppContext, Context, Entity, FocusHandle, InteractiveElement, IntoElement,
    ParentElement, Pixels, Render, Size, StatefulInteractiveElement, Styled, Subscription, Window,
};

use crate::{
    paused_transfers::PausedTransfers, settings_appearance::GpuiSettingsAppearance,
    settings_sidebar::page_title, GpuiPageHeading, GpuiSettingsSidebar, PaneStatus,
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
    sync_status: SyncStatusStore,
    outbox: Entity<OutboxStore>,
    downloads: Entity<DownloadStore>,
    subsonic: Entity<SubsonicStore>,
    appearance: Entity<GpuiSettingsAppearance>,
    _error_alert: Entity<ErrorAlert>,
    _subscriptions: [Subscription; 7],
}

impl GpuiSettingsWindow {
    /// The size of the panes and their sidebar, under the caption buttons.
    pub fn content_size() -> Size<Pixels> {
        size(px(690.), px(600.))
    }

    /// The window over the open library's `stores`, with what the desktop app
    /// adds to them. `theme` is this window's, `ui` shows its errors and
    /// `report` logs a failed call and shows it.
    #[expect(clippy::too_many_arguments, reason = "each is one dependency of the window")]
    pub fn new<H: LibrarySessionHandle + LibraryCalls>(
        stores: &AppService<H>,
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
        let sync_status = stores.sync_status_store().clone();
        let outbox = stores.outbox_store().clone();
        let downloads = stores.download_store().clone();
        let appearance = cx.new(|cx| {
            GpuiSettingsAppearance::new(
                strings.clone(),
                theme.clone(),
                presentations.clone(),
                stores.config_store().config().clone(),
                stores.album_head_detail_writer(),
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
            cx.observe(sync_status.snapshot(), |_, _, cx| cx.notify()),
            cx.observe(&outbox, |_, _, cx| cx.notify()),
            cx.observe(&downloads, |_, _, cx| cx.notify()),
            cx.observe(&subsonic, |_, _, cx| cx.notify()),
        ];
        window.focus(&focus, cx);
        Self {
            focus,
            frame: GpuiWindow::new(cx),
            strings,
            theme,
            presentations,
            navigation,
            sync_status,
            outbox,
            downloads,
            subsonic,
            appearance,
            _error_alert: error_alert,
            _subscriptions: subscriptions,
        }
    }

    /// The chips the sidebar shows: a sync state that needs the person, paused
    /// transfers, and a Subsonic server that is on and not running.
    fn statuses(&self, cx: &App) -> Vec<PaneStatus> {
        let strings = self.strings.read(cx);
        let sync = self.sync_status.shown(cx).and_then(|shown| {
            let tone = shown.status_tone();
            matches!(tone, StatusTone::Warning | StatusTone::Danger).then(|| {
                let words = shown.short_status_line(strings).into_owned();
                PaneStatus {
                    page: SettingsPage::Library,
                    label: words.clone().into(),
                    spoken: words.into(),
                    tone,
                }
            })
        });
        let paused = PausedTransfers::new(
            self.outbox.read(cx).uploads_paused(),
            self.downloads.read(cx).downloads_paused(),
        )
        .map(|paused| {
            let word = text!(strings, Localizable, "Paused");
            PaneStatus {
                page: SettingsPage::Transfers,
                label: format!("{} {word}", paused.arrow()).into(),
                spoken: paused.spoken(strings),
                tone: StatusTone::Warning,
            }
        });
        let offline = match &self.subsonic.read(cx).view().status {
            BridgeSubsonicStatus::NotRunning { tone, .. } => {
                let words = text!(strings, Localizable, "Offline").into_owned();
                Some(PaneStatus {
                    page: SettingsPage::Subsonic,
                    label: words.clone().into(),
                    spoken: words.into(),
                    tone: match tone {
                        BridgeNotRunningTone::Warning => StatusTone::Warning,
                        BridgeNotRunningTone::Danger => StatusTone::Danger,
                    },
                })
            }
            BridgeSubsonicStatus::Off | BridgeSubsonicStatus::Running { .. } => None,
        };
        [sync, paused, offline].into_iter().flatten().collect()
    }
}

impl Render for GpuiSettingsWindow {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let theme = self.theme.read(cx).theme();
        let page = self.navigation.read(cx).selected_page();
        let sidebar = GpuiSettingsSidebar {
            navigation: self.navigation.clone(),
            statuses: self.statuses(cx),
            theme,
        }
        .element(&self.strings, window, cx);
        let pane = match page {
            SettingsPage::Appearance => Some(self.appearance.clone()),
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
            .child(
                // Each pane scrolls by itself, from its own top.
                div()
                    .id(("settings-pane", page as usize))
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .children(pane),
            );
        let sidebar = direction.pad(
            div().flex_none().flex().py(ThemeSpace::RELATED).child(sidebar),
            ThemeSpace::RELATED,
            px(0.),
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
