use crate::scenes::{component, preview, ComponentDraw};
use bae_gpui_bae_kit::{bridge_words::StatusTone, theme::GpuiThemeIcon};
use bae_gpui_bae_kit_views::StatusGlyph;
use bae_gpui_shots_harness::{BaeShotLook, Scene};
use gpui::{div, px, size, AnyElement, App, FontWeight, ParentElement, Pixels, Size, Styled};

pub(super) const SCENES: [Scene<ComponentDraw>; 5] = [
    component("gpui.component.status-glyph.macos", |_, cx| {
        draw(FontWeight::MEDIUM, None, false, cx)
    }),
    component("gpui.component.status-glyph.regular", |_, cx| {
        draw(FontWeight::NORMAL, None, false, cx)
    }),
    component("gpui.component.status-glyph.semibold", |_, cx| {
        draw(FontWeight::SEMIBOLD, None, false, cx)
    }),
    component("gpui.component.status-glyph.framed", |_, cx| {
        draw(FontWeight::MEDIUM, Some(size(px(24.), px(24.))), false, cx)
    }),
    component("gpui.component.status-glyph.muted", |_, cx| {
        draw(FontWeight::MEDIUM, None, true, cx)
    }),
];

fn draw(weight: FontWeight, frame: Option<Size<Pixels>>, muted: bool, cx: &App) -> AnyElement {
    let theme = BaeShotLook::COMPONENT.theme();
    let tones = [StatusTone::Info, StatusTone::Success, StatusTone::Warning, StatusTone::Danger];
    preview(div().flex().items_center().gap(px(16.)).children(tones.into_iter().filter_map(
        |tone| {
            StatusGlyph {
                tone,
                icon: GpuiThemeIcon { weight, ..GpuiThemeIcon::LARGE },
                frame,
                muted,
                label: None,
            }
            .element(theme, cx)
        },
    )))
}
