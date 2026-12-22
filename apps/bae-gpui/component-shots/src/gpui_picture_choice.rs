use bae_gpui_bae_kit::{
    text,
    text_direction::TextDirection,
    theme::{GpuiThemeColor, GpuiThemeTextStyle, ThemeRadius},
};
use bae_gpui_bae_kit_views::choice_group::{Choice, ChoiceGroup};
use bae_gpui_components::GpuiPictureChoice;
use bae_gpui_shots_harness::{BaeShotLook, Scene};
use gpui::{px, AnyElement, App, IntoElement, ParentElement, Styled, Window};

use crate::scenes::{component, preview, ComponentDraw};

pub(super) const SCENES: [Scene<ComponentDraw>; 2] = [
    component("gpui.component.picture-choice.second-chosen", |window, cx| draw("more", window, cx)),
    component("gpui.component.picture-choice.first-chosen", |window, cx| draw("less", window, cx)),
];

fn draw(selected: &'static str, window: &mut Window, cx: &mut App) -> AnyElement {
    let look = BaeShotLook::COMPONENT;
    let theme = look.theme();
    let strings = look.strings();
    preview(
        GpuiPictureChoice {
            group: ChoiceGroup {
                id: "detail".into(),
                label: text!(strings, Localizable, "Detail").into(),
                selected: Some(selected.into()),
                enabled: true,
                direction: TextDirection::translated(&strings),
                theme,
            },
            choices: vec![Choice::new("less", "Less"), Choice::new("more", "More")],
        }
        .element(
            |_| {
                GpuiThemeTextStyle::BODY
                    .styled_div(true)
                    .w(px(69.))
                    .h(px(42.))
                    .rounded(ThemeRadius::CARD)
                    .border_1()
                    .border_dashed()
                    .border_color(theme.color(GpuiThemeColor::HAIRLINE_STRONG))
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_color(theme.color(GpuiThemeColor::TEXT_SECONDARY))
                    .child("Picture")
                    .into_any_element()
            },
            |_, _, _| {},
            window,
            cx,
        ),
    )
}
