use bae_gpui_bae_kit::{
    strings::Strings,
    text,
    text_direction::TextDirection,
    theme::{GpuiTheme, GpuiThemeIcon},
};
use bae_gpui_bae_kit_views::{control::Control, ButtonAction};
use gpui::{AnyElement, App, ElementId, FocusHandle, Window};

use crate::{GpuiIconButton, IconButtonLook};

pub struct GpuiBackButton;

impl GpuiBackButton {
    pub fn element(
        id: impl Into<ElementId>,
        destination: Option<&str>,
        focus: &FocusHandle,
        theme: GpuiTheme,
        strings: &Strings,
        back: impl Fn(&mut Window, &mut App) + 'static,
        cx: &App,
    ) -> AnyElement {
        let label = match destination {
            Some(name) => text!(strings, Localizable, "Back to %@", name),
            None => text!(strings, Localizable, "Back"),
        };
        GpuiIconButton {
            control: Control::new(id, label, focus),
            icon: TextDirection::translated(strings).back_symbol(),
            icon_size: GpuiThemeIcon::SMALL,
            help: None,
            value: None,
            look: IconButtonLook::Back,
            theme,
        }
        .element(ButtonAction::Press, back, cx)
    }
}
