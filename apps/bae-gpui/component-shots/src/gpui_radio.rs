use bae_gpui_bae_kit::text_direction::TextDirection;
use bae_gpui_bae_kit_views::choice_group::{Choice, ChoiceGroup};
use bae_gpui_components::GpuiRadio;
use bae_gpui_shots_harness::{BaeShotLook, Scene};
use gpui::{div, px, AnyElement, App, Styled, Window};

use crate::scenes::{component, preview, ComponentDraw};

pub(super) const SCENES: [Scene<ComponentDraw>; 3] = [
    component("gpui.component.radio.checked", |window, cx| {
        draw(true, Some("A shared folder in your Dropbox"), window, cx)
    }),
    component("gpui.component.radio.unchecked", |window, cx| {
        draw(false, Some("A shared folder in your Dropbox"), window, cx)
    }),
    component("gpui.component.radio.no-note", |window, cx| draw(true, None, window, cx)),
];

fn draw(checked: bool, note: Option<&str>, window: &mut Window, cx: &mut App) -> AnyElement {
    let theme = BaeShotLook::COMPONENT.theme();
    let direction = TextDirection::LeftToRight;
    preview(
        ChoiceGroup {
            id: "storage-provider".into(),
            label: "Storage provider".into(),
            selected: checked.then(|| "dropbox".into()),
            enabled: true,
            direction,
            theme,
        }
        .element(
            div().w_full().flex().flex_col(),
            vec![Choice::new("dropbox", "Dropbox")],
            |_, option, selected| {
                GpuiRadio::row(&option.label, note, selected, direction, theme)
                    .px(px(11.))
                    .py(px(9.))
            },
            |_, _, _| {},
            window,
            cx,
        ),
    )
}
