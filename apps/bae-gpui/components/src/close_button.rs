use bae_gpui_bae_kit::{
    strings::Strings,
    text,
    theme::{GpuiTheme, GpuiThemeIcon},
};
use bae_gpui_bae_kit_views::{control::Control, ButtonAction};
use gpui::{AnyElement, App, ElementId, FocusHandle, Window};

use crate::{GpuiIconButton, IconButtonLook};

pub struct GpuiCloseButton;

impl GpuiCloseButton {
    pub fn element(
        id: impl Into<ElementId>,
        focus: &FocusHandle,
        theme: GpuiTheme,
        strings: &Strings,
        close: impl Fn(&mut Window, &mut App) + 'static,
        cx: &App,
    ) -> AnyElement {
        GpuiIconButton {
            control: Control::new(id, text!(strings, Localizable, "Close"), focus),
            icon: "close.svg",
            icon_size: GpuiThemeIcon::MEDIUM,
            help: None,
            value: None,
            look: IconButtonLook::Close,
            theme,
        }
        .element(ButtonAction::Press, close, cx)
    }
}
