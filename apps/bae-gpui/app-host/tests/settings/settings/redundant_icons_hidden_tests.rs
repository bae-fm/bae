//! A glyph that only repeats a label is not an element of its own to a screen reader.

use bae_gpui_app_host::component_window::ComponentWindow;
use bae_gpui_bae_kit::theme::GpuiTheme;
use bae_gpui_bae_kit_views::view_work_counter::ViewWorkCounter;
use bae_gpui_components::GpuiCloseButton;
use bae_gpui_fixtures::settings::import as fixture;
use gpui::{
    div, Context, FocusHandle, IntoElement, ParentElement, Render, TestAppContext, Window,
    WindowAppearance,
};

use super::mac_settings_import_tests::open_import;
use crate::test_strings::english;

/// A close button alone in a window.
struct CloseButtonAlone {
    focus: FocusHandle,
}

impl Render for CloseButtonAlone {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let theme = GpuiTheme::resolve(Default::default(), WindowAppearance::Light);
        let button =
            GpuiCloseButton::element("close", &self.focus, theme, &english(), |_, _| {}, cx);
        ViewWorkCounter::root(div().child(button), cx)
    }
}

#[gpui::test]
async fn grip(_cx: &mut TestAppContext) {
    let mut settings = open_import(fixture::mirrored_library()).await;
    let button = settings.node("Button", "Move bae mirror, MusicBrainz");
    assert!(button["children"].is_null(), "the grip's glyph is listed: {button}");
    settings.finish();
}

#[gpui::test]
async fn close_button(_cx: &mut TestAppContext) {
    let mut alone =
        ComponentWindow::open(|_, cx| CloseButtonAlone { focus: cx.focus_handle() }).await;
    alone.input.activate_accessibility();
    alone.app.settle().expect("the button is read");

    let button = alone.input.accessible_node("Button", "Close");
    assert!(button["children"].is_null(), "the close button's glyph is listed: {button}");
    alone.input.visual.update(|window, _| window.remove_window());
    alone.app.finish();
}
