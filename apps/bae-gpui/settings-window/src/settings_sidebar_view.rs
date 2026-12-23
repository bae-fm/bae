//! The Settings window's pane list with its status chips, which reads the stores
//! the chips show.

use bae_gpui_bae_kit::{
    bridge_words::{StatusTone, StatusWords, SyncWords},
    strings::Strings,
    text,
    text_direction::TextDirection,
    theme::{GpuiWindowTheme, ThemeSpace},
    BridgeNotRunningTone, BridgeSubsonicStatus,
};
use bae_gpui_bae_kit_services::{AppService, LibrarySessionHandle, SyncStatusStore};
use bae_gpui_bae_kit_store::{DownloadStore, OutboxStore};
use bae_gpui_bae_kit_views::view_work_counter::ViewWorkCounter;
use bae_gpui_services::{
    settings_navigation::{SettingsNavigation, SettingsPage},
    subsonic_store::SubsonicStore,
};
use gpui::{
    div, px, App, Context, Entity, IntoElement, ParentElement, Pixels, Render, Styled,
    Subscription, Window,
};

use crate::{paused_transfers::PausedTransfers, GpuiSettingsSidebar, PaneStatus};

pub(crate) struct SettingsSidebarView {
    strings: Entity<Strings>,
    theme: Entity<GpuiWindowTheme>,
    navigation: Entity<SettingsNavigation>,
    sync_status: SyncStatusStore,
    outbox: Entity<OutboxStore>,
    downloads: Entity<DownloadStore>,
    subsonic: Entity<SubsonicStore>,
    _subscriptions: [Subscription; 7],
}

impl SettingsSidebarView {
    /// The width the list takes beside the pane.
    pub(crate) fn width() -> Pixels {
        GpuiSettingsSidebar::width() + ThemeSpace::RELATED
    }

    pub(crate) fn new<H: LibrarySessionHandle>(
        stores: &AppService<H>,
        strings: Entity<Strings>,
        theme: Entity<GpuiWindowTheme>,
        navigation: Entity<SettingsNavigation>,
        subsonic: Entity<SubsonicStore>,
        cx: &mut Context<Self>,
    ) -> Self {
        let sync_status = stores.sync_status_store().clone();
        let outbox = stores.outbox_store().clone();
        let downloads = stores.download_store().clone();
        let subscriptions = [
            cx.observe(&strings, |_, _, cx| cx.notify()),
            cx.observe(&theme, |_, _, cx| cx.notify()),
            cx.observe(&navigation, |_, _, cx| cx.notify()),
            cx.observe(sync_status.snapshot(), |_, _, cx| cx.notify()),
            cx.observe(&outbox, |_, _, cx| cx.notify()),
            cx.observe(&downloads, |_, _, cx| cx.notify()),
            cx.observe(&subsonic, |_, _, cx| cx.notify()),
        ];
        Self {
            strings,
            theme,
            navigation,
            sync_status,
            outbox,
            downloads,
            subsonic,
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

impl Render for SettingsSidebarView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let sidebar = GpuiSettingsSidebar {
            navigation: self.navigation.clone(),
            statuses: self.statuses(cx),
            theme: self.theme.read(cx).theme(),
        }
        .element(&self.strings, window, cx);
        TextDirection::translated(self.strings.read(cx)).pad(
            div().size_full().flex().py(ThemeSpace::RELATED).child(sidebar),
            ThemeSpace::RELATED,
            px(0.),
        )
    }
}
