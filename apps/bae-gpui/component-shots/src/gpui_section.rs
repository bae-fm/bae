use bae_gpui_bae_kit::theme::ThemeSpace;
use bae_gpui_bae_kit_views::GpuiSection;
use bae_gpui_shots_harness::{BaeShotLook, Scene};
use gpui::{div, ParentElement, Styled};

use crate::scenes::{component, preview, preview_slot, ComponentDraw};

pub(super) const SCENES: [Scene<ComponentDraw>; 1] =
    [component("gpui.component.section.default", |_, cx| {
        let theme = BaeShotLook::COMPONENT.theme();
        let section = GpuiSection {
            eyebrow: None,
            title: Some("People".into()),
            content: preview_slot("The section’s content", cx),
            footer: None,
        };
        preview(
            div()
                .size_full()
                .pt(ThemeSpace::EDGE + ThemeSpace::GROUP + ThemeSpace::LINE)
                .px(ThemeSpace::EDGE)
                .child(section.element(theme, cx)),
        )
    })];
