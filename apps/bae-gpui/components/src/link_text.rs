use bae_gpui_bae_kit::theme::GpuiTheme;
use bae_gpui_bae_kit_views::{
    control::{help_tip, Control},
    shot_elements::{shot_button, shot_text, Role as ShotRole, Semantics},
    WindowAction,
};
use gpui::{
    div, prelude::FluentBuilder, AnyElement, App, Div, ElementId, InteractiveElement, IntoElement,
    ParentElement, RenderOnce, Rgba, Role, SharedString, StatefulInteractiveElement, Styled,
    Window,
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
        let link = LinkControl {
            id: self.id,
            name: self.text,
            help: None,
            view: words,
            theme: self.theme,
            open: self.open,
        };
        link.element(window, cx)
    }
}

/// The control of one link around `view`: a reader hears `name` as a link.
pub struct LinkControl {
    pub id: ElementId,
    pub name: SharedString,
    /// What opening the link does, which shows under the pointer and a reader hears too.
    pub help: Option<SharedString>,
    pub view: Div,
    pub theme: GpuiTheme,
    pub open: WindowAction,
}

impl LinkControl {
    pub fn element(self, window: &mut Window, cx: &mut App) -> AnyElement {
        let Self { id, name, help, view, theme, open } = self;
        let focus = window.use_keyed_state(id.clone(), cx, |_, cx| cx.focus_handle());
        let control = Control::new(id, name, focus.read(cx));
        let view = control.element(view, Role::Link, theme).when_some(help, |view, help| {
            view.aria_description(help.clone()).tooltip(help_tip(help, theme))
        });
        let mut semantics = Semantics::new(ShotRole::Link, "Link");
        semantics.label = Some(control.label.to_string());
        shot_button(
            control.action(view, false, move |window, cx| open(window, cx)),
            semantics,
            &control.focus,
            cx,
        )
    }
}
