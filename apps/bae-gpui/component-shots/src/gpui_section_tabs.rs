use bae_gpui::GpuiSectionTabs;
use bae_gpui_bae_kit::theme::GpuiWindowTheme;
use bae_gpui_services::{
    app_error_alert::AppErrorAlert,
    ui_store::{MainSection, UiStore},
};
use bae_gpui_shots_harness::{BaeShotLook, Scene};
use gpui::{AnyElement, App, AppContext, Entity, IntoElement, Window};

use crate::scenes::{component, preview, ComponentDraw};

pub(super) const SCENES: [Scene<ComponentDraw>; 2] = [
    component("gpui.component.section-tabs.library", |window, cx| {
        draw(MainSection::Library, window, cx)
    }),
    component("gpui.component.section-tabs.import", |window, cx| {
        draw(MainSection::Importing, window, cx)
    }),
];

fn draw(section: MainSection, window: &mut Window, cx: &mut App) -> AnyElement {
    let tabs: Entity<Entity<GpuiSectionTabs>> =
        window.use_keyed_state("section-tabs", cx, |_, cx| {
            let look = BaeShotLook::COMPONENT;
            let theme = GpuiWindowTheme::fixed(look.theme(), cx);
            let strings = cx.new(|_| look.strings());
            let alert = cx.new(AppErrorAlert::new);
            let ui = cx.new(|cx| UiStore::new(alert, cx));
            ui.update(cx, |ui, cx| ui.switch_section(section, cx));
            cx.new(|cx| GpuiSectionTabs::new(ui, theme, strings, cx))
        });
    preview(tabs.read(cx).clone()).into_any_element()
}
