use std::rc::Rc;

use bae_gpui_bae_kit::{bridge_words::StatusTone, theme::GpuiThemeColor};
use bae_gpui_components::{GpuiWindow, WindowFrame};
use bae_gpui_services::settings_navigation::{SettingsNavigation, SettingsPage};
use bae_gpui_settings_window::{
    GpuiPageHeading, GpuiSettingsLayout, GpuiSettingsSidebar, GpuiSettingsWindow, PageBack,
    PaneStatus,
};
use bae_gpui_shots_harness::{BaeShotLook, Scene};
use gpui::{div, AnyElement, App, AppContext, IntoElement, ParentElement, Styled, Tiling, Window};

use crate::scenes::{component, preview_slot, ComponentDraw};

#[derive(Clone, Copy)]
enum State {
    Pane,
    PageInPane,
    Status(StatusTone),
}

pub(super) const SCENES: [Scene<ComponentDraw>; 5] = [
    component("gpui.component.settings-window.a-pane", |w, cx| draw(State::Pane, w, cx)),
    component("gpui.component.settings-window.a-page-in-a-pane", |w, cx| {
        draw(State::PageInPane, w, cx)
    }),
    component("gpui.component.settings-window.a-pane-with-a-status", |w, cx| {
        draw(State::Status(StatusTone::Warning), w, cx)
    }),
    // The desktop draws the shadow of a window in front, outside the window, so
    // the window itself draws as any other does.
    component("gpui.component.settings-window.in-front", |w, cx| draw(State::Pane, w, cx)),
    component("gpui.component.settings-window.a-pane-with-a-danger-status", |w, cx| {
        draw(State::Status(StatusTone::Danger), w, cx)
    }),
];

/// The Settings window on the Library pane, or a page inside it, with a stand-in
/// for the pane's content.
fn draw(state: State, window: &mut Window, cx: &mut App) -> AnyElement {
    let theme = BaeShotLook::theme();
    let strings = cx.new(|_| BaeShotLook::strings());
    let navigation = cx.new(|_| {
        let mut navigation = SettingsNavigation::default();
        navigation.select(SettingsPage::Library);
        navigation
    });
    let statuses = match state {
        State::Status(tone) => vec![PaneStatus {
            page: SettingsPage::Library,
            label: "Offline".into(),
            spoken: "Offline".into(),
            tone,
        }],
        State::Pane | State::PageInPane => Vec::new(),
    };
    let sidebar =
        GpuiSettingsSidebar { navigation, pages: SettingsPage::ORDER.to_vec(), statuses, theme }
            .element(&strings, window, cx);
    let heading = match state {
        State::PageInPane => GpuiPageHeading {
            title: "Sync".into(),
            back: Some(PageBack {
                destination: "Library".into(),
                focus: cx.focus_handle(),
                back: Rc::new(|_, _| {}),
            }),
        },
        State::Pane | State::Status(_) => GpuiPageHeading { title: "Library".into(), back: None },
    };
    let pane = Some(preview_slot("Content", cx));
    let strings = BaeShotLook::strings();
    let body =
        GpuiSettingsLayout { sidebar, heading: Some(heading), pane }.element(theme, &strings, cx);
    let frame = GpuiWindow::after_content(cx).frame(
        WindowFrame::Client {
            maximized: false,
            tiling: Tiling::default(),
            resizable: true,
            minimizable: true,
        },
        body,
        theme,
        &strings,
        cx,
    );
    // No background goes behind the window, so its corners show the window's
    // own shape.
    let size = GpuiSettingsWindow::content_size();
    div()
        .w(size.width)
        .h(size.height)
        .text_color(theme.color(GpuiThemeColor::TEXT_PRIMARY))
        .child(frame)
        .into_any_element()
}
