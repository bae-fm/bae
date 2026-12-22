use bae_gpui_bae_kit::theme::{GpuiThemeColor, GpuiThemeTextStyle, ThemeSpace};
use bae_gpui_bae_kit_views::{shot_elements::shot_text, GpuiSection};
use bae_gpui_shots_harness::{BaeShotLook, Scene};
use gpui::{div, IntoElement, ParentElement, Styled};

use crate::scenes::{component, preview, preview_slot, ComponentDraw};

pub(super) const SCENES: [Scene<ComponentDraw>; 1] =
    [component("gpui.component.section.default", |_, cx| {
        let theme = BaeShotLook::COMPONENT.theme();
        let title = GpuiThemeTextStyle::STRONG
            .styled_div(true)
            .px(ThemeSpace::INLINE)
            .text_color(theme.color(GpuiThemeColor::TEXT_SECONDARY))
            .child(shot_text("People", cx));
        let section = GpuiSection {
            eyebrow: None,
            header: Some(title.into_any_element()),
            content: preview_slot("The section’s content", cx),
            footer: None,
        };
        preview(
            div()
                .size_full()
                .pt(ThemeSpace::EDGE + ThemeSpace::GROUP + ThemeSpace::LINE)
                .px(ThemeSpace::EDGE)
                .child(section.element()),
        )
    })];
