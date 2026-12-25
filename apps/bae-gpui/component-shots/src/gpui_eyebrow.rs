use bae_gpui_bae_kit::theme::ThemeSpace;
use bae_gpui_bae_kit_views::GpuiEyebrow;
use bae_gpui_shots_harness::{BaeShotLook, Scene};
use gpui::{div, ParentElement, Styled};

use crate::scenes::{component, preview, ComponentDraw};

#[expect(
    clippy::disallowed_methods,
    reason = "the preview places its parts from the left, as its board does"
)]
pub(super) const SCENES: [Scene<ComponentDraw>; 1] =
    [component("gpui.component.eyebrow.default", |_, cx| {
        preview(
            div()
                .pl(ThemeSpace::EDGE)
                .child(GpuiEyebrow("Side A".into()).element(BaeShotLook::COMPONENT.theme(), cx)),
        )
    })];
