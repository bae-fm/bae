use bae_gpui_bae_kit::theme::ThemeSpace;
use bae_gpui_components::GpuiSearchSection;
use bae_gpui_shots_harness::{BaeShotLook, Scene};
use gpui::{div, ParentElement, Styled};

use crate::scenes::{component, preview, ComponentDraw};

pub(super) const SCENES: [Scene<ComponentDraw>; 1] =
    [component("gpui.component.search-section.default", |_, cx| {
        preview(
            div()
                .w_full()
                .px(ThemeSpace::EDGE)
                .child(GpuiSearchSection("Albums".into()).element(BaeShotLook::theme(), cx)),
        )
    })];
