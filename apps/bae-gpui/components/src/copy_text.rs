use bae_gpui_bae_kit::{
    strings::Strings,
    text,
    text_direction::TextDirection,
    theme::{GpuiTheme, GpuiThemeColor, GpuiThemeIcon, ThemeSpace},
};
use bae_gpui_bae_kit_views::{
    control::{symbol, Control, OnReturn},
    shot_elements::{shot_button, shown_text, Role as ShotRole, Semantics},
};
use gpui::{
    div, px, AnyElement, App, ElementId, FocusHandle, InteractiveElement, IntoElement,
    ParentElement, Role, SharedString, Styled, Window,
};

use crate::SelectableText;

const GROUP: &str = "copy-text";
const BUTTON_GROUP: &str = "copy-text-button";

/// One selectable line with a named Copy button after the text and its optional label.
pub struct GpuiCopyText {
    pub id: ElementId,
    pub text: SharedString,
    pub after: Option<SharedString>,
    pub focus: FocusHandle,
}

impl GpuiCopyText {
    pub fn element(
        self,
        theme: GpuiTheme,
        strings: &Strings,
        copy: impl Fn(&str, &mut App) + 'static,
        cx: &App,
    ) -> AnyElement {
        let label = text!(strings, Localizable, "Copy").into_owned();
        let control = Control::new(self.id.clone(), label, &self.focus);
        let foreground = theme.color(GpuiThemeColor::TEXT_SECONDARY);
        let button = control
            .element(
                div()
                    .size(px(16.))
                    .flex_none()
                    .flex()
                    .items_center()
                    .justify_center()
                    .opacity(0.)
                    .group_hover(GROUP, |button| button.opacity(1.))
                    .group(BUTTON_GROUP)
                    .child(
                        symbol("content_copy.svg", GpuiThemeIcon::SMALL.symbol_size(), foreground)
                            .group_hover(BUTTON_GROUP, |glyph| {
                                glyph.text_color(theme.color(GpuiThemeColor::TEXT_PRIMARY))
                            }),
                    ),
                Role::Button,
                theme,
            )
            .focus(|button| button.opacity(1.));
        let mut semantics = Semantics::new(ShotRole::Button, "Button");
        semantics.label = Some(control.label.to_string());
        let address = self.text.clone();
        let button = shot_button(
            control.action(button, OnReturn::PressItself, move |_: &mut Window, cx| {
                copy(&address, cx)
            }),
            semantics,
            &control.focus,
            cx,
        );
        TextDirection::translated(strings)
            .row(div())
            .id(self.id)
            .group(GROUP)
            .flex_none()
            .whitespace_nowrap()
            .items_center()
            .gap(ThemeSpace::INLINE)
            .text_color(foreground)
            .child(SelectableText {
                id: "copy-address".into(),
                text: self.text,
                cut: None,
                single_line: true,
                theme,
            })
            .children(self.after.map(|text| shown_text(text, cx)))
            .child(button)
            .into_any_element()
    }
}
