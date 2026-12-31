use bae_gpui_bae_kit::{
    strings::Strings,
    text,
    theme::{GpuiTheme, GpuiThemeColor, GpuiThemeIcon, ThemeSpace},
};
use bae_gpui_bae_kit_views::{
    control::{Control, ControlElement},
    ButtonAction, WindowAction,
};
use gpui::{
    div, prelude::FluentBuilder, AnyElement, App, FocusHandle, InteractiveElement, IntoElement,
    ParentElement, Role, SharedString, StatefulInteractiveElement, Styled, Window,
};

use super::CLOSE;
use crate::{GpuiIconButton, IconButtonLook, WindowFrame};

/// A lightbox with no picture to show: Close at the top, and in the middle of the dark backdrop
/// what stands for the pictures.
pub struct GpuiEmptyLightbox {
    pub id: &'static str,
    /// The words the lightbox says, which name it to a screen reader; none while it waits.
    pub label: Option<SharedString>,
    pub theme: GpuiTheme,
    /// Takes the lightbox's keys.
    pub focus: FocusHandle,
    pub close: FocusHandle,
    /// Answers Close and a click beside what the lightbox shows.
    pub dismiss: WindowAction,
}

impl GpuiEmptyLightbox {
    /// The lightbox with what `middle` draws in the colors of the stage.
    pub fn element(
        self,
        middle: impl FnOnce(GpuiTheme) -> AnyElement,
        strings: &Strings,
        window: &Window,
        cx: &App,
    ) -> AnyElement {
        let theme = self.theme.on_stage();
        let id = self.id;
        let (pressed, beside) = (self.dismiss.clone(), self.dismiss);
        let close = GpuiIconButton {
            control: Control::new(
                "lightbox-close",
                text!(strings, Localizable, "Close"),
                &self.close,
            ),
            icon: "close.svg",
            icon_size: GpuiThemeIcon::SMALL,
            help: None,
            value: None,
            look: IconButtonLook::Stage(CLOSE),
            theme,
        }
        .element(
            ButtonAction::Press,
            move |window, cx| {
                cx.stop_propagation();
                pressed(window, cx);
            },
            cx,
        );
        let view = WindowFrame::for_window(window)
            .round(div())
            .id(id)
            .debug_selector(move || id.into())
            .role(Role::Dialog)
            .when_some(self.label, |view, label| view.aria_label(label))
            .track_focus(&self.focus)
            .size_full()
            .flex()
            .flex_col()
            .pb(ThemeSpace::GROUP)
            .bg(theme.color(GpuiThemeColor::BACKDROP))
            .on_click(move |event, window, cx| {
                // GPUI makes Space and Enter on the focused lightbox a click too.
                if !event.is_keyboard() {
                    beside(window, cx);
                }
            })
            .child(div().flex().justify_end().p(ThemeSpace::GROUP).child(close))
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .flex()
                    .flex_col()
                    .items_center()
                    .justify_center()
                    .child(middle(theme)),
            );
        ControlElement::modal(view).into_any_element()
    }
}
