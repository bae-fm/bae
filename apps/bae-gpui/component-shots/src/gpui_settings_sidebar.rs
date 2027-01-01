use bae_gpui_bae_kit::{
    bridge_words::StatusTone,
    theme::{GpuiThemeColor, ThemeSpace},
};
use bae_gpui_services::settings_navigation::{SettingsNavigation, SettingsPage};
use bae_gpui_settings_window::{GpuiSettingsSidebar, PaneStatus};
use bae_gpui_shots_harness::{BaeShotLook, Scene};
use gpui::{div, AnyElement, App, AppContext, IntoElement, ParentElement, Styled, Window};

use crate::scenes::{component, preview, ComponentDraw};

pub(super) const SCENES: [Scene<ComponentDraw>; 4] = [
    component("gpui.component.settings-sidebar.open-pane", |window, cx| {
        draw(SettingsPage::Library, None, window, cx)
    }),
    component("gpui.component.settings-sidebar.with-a-status", |window, cx| {
        draw(SettingsPage::Library, Some(StatusTone::Warning), window, cx)
    }),
    component("gpui.component.settings-sidebar.status-on-another-pane", |window, cx| {
        draw(SettingsPage::Appearance, Some(StatusTone::Warning), window, cx)
    }),
    component("gpui.component.settings-sidebar.status-tone-danger", |window, cx| {
        draw(SettingsPage::Library, Some(StatusTone::Danger), window, cx)
    }),
];

/// The sidebar on the Settings window's background, which shows around its
/// panel, with Library flagged Offline in `status`'s tone.
#[expect(
    clippy::disallowed_methods,
    reason = "the preview places its parts from the left, as its board does"
)]
fn draw(
    selected: SettingsPage,
    status: Option<StatusTone>,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let theme = BaeShotLook::theme();
    let strings = cx.new(|_| BaeShotLook::strings());
    let navigation = cx.new(|_| {
        let mut navigation = SettingsNavigation::default();
        navigation.select(selected);
        navigation
    });
    let statuses = status
        .map(|tone| PaneStatus {
            page: SettingsPage::Library,
            label: "Offline".into(),
            spoken: "Offline".into(),
            tone,
        })
        .into_iter()
        .collect();
    let sidebar =
        GpuiSettingsSidebar { navigation, pages: SettingsPage::ORDER.to_vec(), statuses, theme }
            .element(&strings, window, cx);
    preview(
        div()
            .flex()
            .py(ThemeSpace::RELATED)
            .pl(ThemeSpace::RELATED)
            .bg(theme.surfaces().background)
            .text_color(theme.color(GpuiThemeColor::TEXT_PRIMARY))
            .child(sidebar),
    )
    .into_any_element()
}
