use std::rc::Rc;

use bae_gpui_bae_kit::theme::GpuiTheme;
use bae_gpui_bae_kit_views::{
    control::{Control, OnReturn},
    focus::kept_focus,
    shot_elements::{shot_button, shown_text, Role as ShotRole, Semantics},
    WindowAction,
};
use gpui::{
    div, prelude::FluentBuilder, AnyElement, App, Div, ElementId, InteractiveElement, IntoElement,
    ParentElement, RenderOnce, Rgba, Role, SharedString, Styled, Window,
};
use url::Url;

/// Opens a web page from a window, which shows a failure to open it.
pub type OpenWebPage = Rc<dyn Fn(Url, &mut Window, &mut App)>;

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
            .child(shown_text(self.text.clone(), cx));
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
        let roles = (Role::Link, ShotRole::Link, "Link");
        words_control(self, roles, window, cx)
    }
}

/// Words that act on the page they are on, drawn in the accent as a link is: a
/// reader hears them as a button.
#[derive(IntoElement)]
pub struct GpuiActionText {
    pub id: ElementId,
    pub text: SharedString,
    pub theme: GpuiTheme,
    pub act: WindowAction,
}

impl RenderOnce for GpuiActionText {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let words = div()
            .text_color(self.theme.accent())
            .hover(|style| style.underline())
            .child(shown_text(self.text.clone(), cx));
        let words = LinkControl {
            id: self.id,
            name: self.text,
            help: None,
            view: words,
            theme: self.theme,
            open: self.act,
        };
        let roles = (Role::Button, ShotRole::Button, "Button");
        words_control(words, roles, window, cx)
    }
}

/// The control of some words, which a reader and the shots hear as `roles` say.
fn words_control(
    words: LinkControl,
    (role, shot_role, element): (Role, ShotRole, &'static str),
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let LinkControl { id, name, help, view, theme, open } = words;
    let focus = kept_focus(id.clone(), window, cx);
    let control = Control::new(id, name, &focus);
    let view =
        control.element(view, role, theme).when_some(help, |view, help| view.help_tag(help, theme));
    let mut semantics = Semantics::new(shot_role, element);
    semantics.label = Some(control.label.to_string());
    shot_button(
        control.action(view, OnReturn::PassOn, move |window, cx| open(window, cx)),
        semantics,
        &control.focus,
        cx,
    )
}
