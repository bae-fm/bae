use bae_gpui_bae_kit_views::{
    control::Control, ButtonAction, ButtonKind, ButtonSize, ButtonTone, GpuiButton, GpuiHelpTag,
};
use bae_gpui_shots_harness::{BaeShotLook, Scene};
use gpui::{div, px, relative, AnyElement, App, IntoElement, ParentElement, Styled};

use crate::scenes::{component, preview, ComponentDraw};

pub(super) const SCENES: [Scene<ComponentDraw>; 2] = [
    component("gpui.component.help-tag.showing", |_, cx| help(Some("On Ana’s Mac"), cx)),
    component("gpui.component.help-tag.hidden", |_, cx| help(None, cx)),
];

#[expect(
    clippy::disallowed_methods,
    reason = "the preview places its parts from the left, as its board does"
)]
fn help(text: Option<&'static str>, cx: &App) -> AnyElement {
    let theme = BaeShotLook::COMPONENT.theme();
    let button = GpuiButton::new(ButtonKind::Secondary, ButtonSize::Regular, ButtonTone::Inherited)
        .element(
            Control::new("away", "Not on this device", &cx.focus_handle()).enabled(false),
            theme,
            ButtonAction::Press,
            |_, _| {},
            cx,
        );
    let tag = text.map(|text| {
        div()
            .absolute()
            .left(px(10.))
            .top(relative(1.))
            .mt(px(6.))
            .child(GpuiHelpTag { text: text.into(), theme })
    });
    let room = if text.is_some() { px(28.) } else { px(0.) };
    preview(div().pb(room).child(div().relative().flex().child(button).children(tag)))
        .into_any_element()
}
