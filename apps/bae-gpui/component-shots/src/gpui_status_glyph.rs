use crate::scenes::{component, preview, ComponentDraw};
use bae_gpui_bae_kit::{bridge_words::StatusTone, theme::GpuiThemeIcon};
use bae_gpui_bae_kit_views::StatusGlyph;
use bae_gpui_shots_harness::{BaeShotLook, Scene};
use gpui::{div, px, AnyElement, App, FontWeight, ParentElement, Styled};

pub(super) const SCENES: [Scene<ComponentDraw>; 4] = [
    component("gpui.component.status-glyph.macos", |_, cx| draw(FontWeight::MEDIUM, false, cx)),
    component("gpui.component.status-glyph.regular", |_, cx| draw(FontWeight::NORMAL, false, cx)),
    component("gpui.component.status-glyph.semibold", |_, cx| {
        draw(FontWeight::SEMIBOLD, false, cx)
    }),
    component("gpui.component.status-glyph.muted", |_, cx| draw(FontWeight::MEDIUM, true, cx)),
];

fn draw(weight: FontWeight, muted: bool, cx: &App) -> AnyElement {
    let theme = BaeShotLook::COMPONENT.theme();
    let tones = [StatusTone::Info, StatusTone::Success, StatusTone::Warning, StatusTone::Danger];
    preview(div().flex().items_center().gap(px(16.)).children(tones.into_iter().filter_map(
        |tone| {
            StatusGlyph {
                tone,
                icon: GpuiThemeIcon { weight, ..GpuiThemeIcon::LARGE },
                muted,
                label: None,
            }
            .element(theme, cx)
        },
    )))
}
