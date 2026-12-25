//! The title row of the Find online page.

use bae_gpui_bae_kit::{
    strings::Strings,
    text,
    text_direction::TextDirection,
    theme::{GpuiTheme, GpuiThemeColor, GpuiThemeIcon, GpuiThemeTextStyle, ThemeSpace},
};
use bae_gpui_bae_kit_views::{
    control::{symbol, Control, OnReturn},
    shot_elements::shown_text,
    WindowAction,
};
use gpui::{div, px, AnyElement, App, FocusHandle, IntoElement, ParentElement, Role, Styled};

/// The way out of the Find online page, on a surface that has no other.
pub struct FindOnlineBack<'a> {
    pub focus: &'a FocusHandle,
    pub press: WindowAction,
}

/// The Identify title row: the way back, and the page's name centered.
pub struct FindOnlineHeader;

impl FindOnlineHeader {
    pub fn element(
        back: Option<FindOnlineBack>,
        theme: GpuiTheme,
        strings: &Strings,
        cx: &App,
    ) -> AnyElement {
        let direction = TextDirection::translated(strings);
        let title = text!(strings, Localizable, "Identify");
        let back = back.map(|back| {
            let label = text!(strings, Localizable, "Back");
            let control = Control::new("find-online-back", label, back.focus);
            let view = control.element(
                GpuiThemeTextStyle::BODY
                    .styled_div(true)
                    .flex()
                    .items_center()
                    .gap(ThemeSpace::INLINE)
                    .text_color(theme.accent())
                    .child(symbol(
                        direction.back_symbol(),
                        GpuiThemeIcon::SMALL.symbol_size(),
                        theme.accent(),
                    ))
                    .child(shown_text(control.label.clone(), cx)),
                Role::Button,
                theme,
            );
            let press = back.press;
            control.pressed_button(view, OnReturn::PassOn, move |window, cx| press(window, cx), cx)
        });
        div()
            .relative()
            .w_full()
            .h(px(42.))
            .child(
                div()
                    .flex()
                    .relative()
                    .h_full()
                    .items_center()
                    .px(ThemeSpace::GROUP)
                    .children(back),
            )
            .child(
                GpuiThemeTextStyle::STRONG
                    .styled_div(true)
                    .absolute()
                    .inset_0()
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_color(theme.color(GpuiThemeColor::TEXT_PRIMARY))
                    .child(shown_text(title.into_owned(), cx)),
            )
            .into_any_element()
    }
}
