use bae_gpui_bae_kit::theme::ThemeSpace;
use bae_gpui_bae_kit_views::GpuiDivider;
use bae_gpui_shots_harness::{BaeShotLook, Scene};
use gpui::{div, ParentElement, Styled};

use crate::scenes::{component, preview, ComponentDraw};

pub(super) const SCENES: [Scene<ComponentDraw>; 1] =
    [component("gpui.component.divider.default", |window, _| {
        preview(
            div()
                .size_full()
                .p(ThemeSpace::EDGE)
                .child(GpuiDivider::horizontal().element(BaeShotLook::COMPONENT.theme(), window)),
        )
    })];
