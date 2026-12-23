//! The notice that Discogs is not among the sources Find online can ask.

use std::rc::Rc;

use bae_gpui_bae_kit::{
    bridge_catalog_name,
    bridge_words::StatusTone,
    strings::Strings,
    text,
    theme::{GpuiTheme, ThemeSpace},
    BridgeCatalog, BridgeConfig,
};
use bae_gpui_bae_kit_views::{
    control::Control, GpuiNotice, NoticeAction, NoticeDismiss, NoticeHeading, NoticeLook,
    NoticeRow, WindowAction,
};
use bae_gpui_services::{
    settings_navigation::{SettingsNavigation, SettingsPage},
    ui_store::UiStore,
};
use gpui::{div, AnyElement, App, Entity, FocusHandle, IntoElement, ParentElement, Styled};

/// Shown above both sections, since neither asked Discogs.
pub struct FindOnlineDiscogsBar<'a> {
    pub open_focus: &'a FocusHandle,
    pub dismiss_focus: &'a FocusHandle,
}

impl FindOnlineDiscogsBar<'_> {
    /// Whether the bar shows: while Discogs can't be asked, until the person puts it away.
    pub fn shows(config: &BridgeConfig, ui: &UiStore) -> bool {
        !config.discogs_usable && !ui.discogs_notice_dismissed()
    }

    /// The bar, whose Open settings selects the Import pane in `navigation` before
    /// `open_settings` shows the window.
    pub fn element(
        self,
        navigation: Entity<SettingsNavigation>,
        ui: Entity<UiStore>,
        theme: GpuiTheme,
        strings: &Strings,
        open_settings: WindowAction,
        cx: &App,
    ) -> AnyElement {
        let discogs = bridge_catalog_name(BridgeCatalog::Discogs);
        let title = text!(strings, Localizable, "Add %@ to find more pressings", discogs);
        let advice = text!(
            strings,
            Localizable,
            "Many regional releases, reissues and vinyl pressings are only on %@. Tokens are free: create one in your %@ account settings.",
            discogs,
            discogs
        );
        let dismiss = NoticeDismiss {
            focus: self.dismiss_focus.clone(),
            press: Rc::new(move |_, cx| ui.update(cx, |ui, cx| ui.dismiss_discogs_notice(cx))),
        };
        let mut notice = GpuiNotice::new(
            "find-online-discogs-bar",
            NoticeHeading::Titled {
                title: title.into_owned().into(),
                advice: Some(advice.into_owned().into()),
                listed: Vec::new(),
            },
            StatusTone::Info,
            NoticeLook::Filled(NoticeRow { dismiss: Some(dismiss), ..Default::default() }),
        );
        let label = text!(strings, Localizable, "Open settings").into_owned();
        notice.action = Some(NoticeAction::new(
            Control::new("open-discogs-settings", label, self.open_focus),
            move |window, cx| {
                navigation.update(cx, |navigation, cx| {
                    navigation.select(SettingsPage::Import);
                    cx.notify();
                });
                open_settings(window, cx);
            },
        ));
        div()
            .flex_none()
            .p(ThemeSpace::GROUP)
            .child(notice.element(theme, strings, cx))
            .into_any_element()
    }
}
