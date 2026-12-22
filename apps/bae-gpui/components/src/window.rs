use bae_gpui_bae_kit::{
    strings::Strings,
    text,
    theme::{GpuiTheme, GpuiThemeColor, GpuiThemeIcon, ThemeRadius, ThemeSize, ThemeSpace},
};
use bae_gpui_bae_kit_views::shot_elements::{observed, Role, Semantics};
use gpui::{
    div, svg, App, Div, InteractiveElement, IntoElement, ParentElement, SharedString,
    StatefulInteractiveElement, Styled, Window,
};

/// The app-drawn frame for a window without the library toolbar.
pub struct GpuiWindow;

impl GpuiWindow {
    pub fn frame(theme: GpuiTheme, strings: &Strings, cx: &App) -> Div {
        let chrome = div()
            .flex()
            .flex_shrink_0()
            .self_end()
            .mx(ThemeSpace::EDGE - ThemeSpace::HAIRLINE)
            .my(ThemeSpace::RELATED - ThemeSpace::HAIRLINE)
            .gap(ThemeSpace::INLINE)
            .child(caption(
                Caption::Minimize,
                text!(strings, Localizable, "Minimize").as_ref(),
                theme,
                cx,
            ))
            .child(caption(
                Caption::Maximize,
                text!(strings, Core, "ui.gpui.window.maximize").as_ref(),
                theme,
                cx,
            ))
            .child(caption(
                Caption::Close,
                text!(strings, Localizable, "Close").as_ref(),
                theme,
                cx,
            ));

        div()
            .size_full()
            .flex()
            .flex_col()
            .overflow_hidden()
            .rounded(ThemeRadius::WINDOW)
            .border(ThemeSpace::HAIRLINE)
            .border_color(theme.color(GpuiThemeColor::HAIRLINE))
            .bg(theme.surfaces().background)
            .child(chrome)
    }
}

#[derive(Clone, Copy)]
enum Caption {
    Minimize,
    Maximize,
    Close,
}

impl Caption {
    fn symbol(self) -> &'static str {
        match self {
            Self::Minimize => "remove.svg",
            Self::Maximize => "crop_square.svg",
            Self::Close => "close.svg",
        }
    }

    fn activate(self, window: &mut Window) {
        match self {
            Self::Minimize => window.minimize_window(),
            Self::Maximize => window.zoom_window(),
            Self::Close => window.remove_window(),
        }
    }
}

fn caption(action: Caption, label: &str, theme: GpuiTheme, cx: &App) -> impl IntoElement {
    let symbol = action.symbol();
    let button = div()
        .id(symbol)
        .group(symbol)
        .role(gpui::Role::Button)
        .aria_label(SharedString::from(label.to_owned()))
        .size(ThemeSize::HIT_TARGET)
        .flex_shrink_0()
        .flex()
        .items_center()
        .justify_center()
        .rounded(ThemeRadius::CONTROL)
        .hover(move |style| style.bg(theme.color(GpuiThemeColor::HOVER)))
        .on_click(move |_, window, _| action.activate(window))
        .child(
            svg()
                .path(symbol)
                .size(GpuiThemeIcon::MEDIUM.symbol_size())
                .text_color(theme.color(GpuiThemeColor::TEXT_SECONDARY))
                .group_hover(symbol, |style| {
                    style.text_color(theme.color(GpuiThemeColor::TEXT_PRIMARY))
                }),
        );

    let mut semantics = Semantics::new(Role::Button, "Button");
    semantics.label = Some(label.to_owned());
    observed(button, semantics, cx)
}
