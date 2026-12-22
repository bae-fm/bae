use bae_gpui_bae_kit::theme::GpuiTheme;
use bae_gpui_bae_kit_views::{
    control::Control,
    shot_elements::{shot_button, shot_text, Role as ShotRole, Semantics},
    WindowAction,
};
use gpui::{
    div, prelude::FluentBuilder, AnyElement, App, ElementId, InteractiveElement, IntoElement,
    ParentElement, RenderOnce, Rgba, Role, SharedString, Styled, Window,
};

/// Words that open a page: in the color of the text around them, or in `tint`,
/// and underlined under the pointer.
#[derive(IntoElement)]
pub struct GpuiLinkText {
    pub id: ElementId,
    pub text: SharedString,
    pub tint: Option<Rgba>,
    pub theme: GpuiTheme,
    pub open: WindowAction,
}

impl RenderOnce for GpuiLinkText {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let words = div()
            .when_some(self.tint, |link, tint| link.text_color(tint))
            .hover(|style| style.underline())
            .child(shot_text(self.text.clone(), cx));
        link(self.id, self.text, words, self.theme, self.open, window, cx)
    }
}

/// The control of one link: a reader hears `name` as a link.
pub(super) fn link(
    id: ElementId,
    name: SharedString,
    view: gpui::Div,
    theme: GpuiTheme,
    open: WindowAction,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let focus = window.use_keyed_state(id.clone(), cx, |_, cx| cx.focus_handle());
    let control = Control::new(id, name, focus.read(cx));
    let view = control.element(view, Role::Link, theme);
    let mut semantics = Semantics::new(ShotRole::Link, "Link");
    semantics.label = Some(control.label.to_string());
    shot_button(
        control.action(view, false, move |window, cx| open(window, cx)),
        semantics,
        &control.focus,
        cx,
    )
}
