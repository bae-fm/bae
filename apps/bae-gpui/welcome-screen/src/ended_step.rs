use bae_gpui_bae_kit::{strings::Strings, text, theme::GpuiTheme};
use bae_gpui_bae_kit_views::{
    control::Control, focus::kept_focus, ButtonAction, ButtonKind, ButtonSize, ButtonTone,
    GpuiButton, WindowAction,
};
use bae_gpui_components::{GpuiStep, GpuiStepActions};
use gpui::{App, Entity, IntoElement, SharedString, Window};

/// A request that ended without letting this device in: one step that says so over `text`, with
/// OK.
pub(crate) fn ended_step(
    title: String,
    text: String,
    ok: WindowAction,
    theme: GpuiTheme,
    strings: &Entity<Strings>,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement {
    let label = text!(strings.read(cx), Localizable, "OK").into_owned();
    let focus = kept_focus("welcome-ended-ok", window, cx);
    let actions = GpuiStepActions::element([GpuiButton::new(
        ButtonKind::Primary,
        ButtonSize::Regular,
        ButtonTone::Inherited,
    )
    .element(
        Control::new("welcome-ended-ok", label, &focus),
        theme,
        ButtonAction::Default,
        move |window, cx| ok(window, cx),
        cx,
    )]);
    GpuiStep { title: title.into(), text: Some(SharedString::from(text)), theme }
        .element("welcome-ended-title", [actions.into_any_element()])
}
