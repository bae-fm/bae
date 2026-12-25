use bae_gpui_bae_kit::theme::ThemeSpace;
use bae_gpui_components::GpuiBackButton;
use bae_gpui_shots_harness::{BaeShotLook, Scene};
use gpui::{div, ParentElement, Styled};

use crate::scenes::{component, preview, ComponentDraw};

#[expect(
    clippy::disallowed_methods,
    reason = "the preview places its parts from the left, as its board does"
)]
pub(super) const SCENES: [Scene<ComponentDraw>; 1] =
    [component("gpui.component.back-button.default", |_, cx| {
        let look = BaeShotLook::COMPONENT;
        preview(div().pl(ThemeSpace::EDGE).child(GpuiBackButton::element(
            "back",
            Some("Playlists"),
            &cx.focus_handle(),
            look.theme(),
            &look.strings(),
            |_, _| {},
            cx,
        )))
    })];
