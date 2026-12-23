//! The shuffle control of the transport and the queue's heading.

use std::rc::Rc;

use bae_gpui_bae_kit::{
    strings::Strings,
    text,
    theme::{GpuiTheme, GpuiThemeIcon},
};
use bae_gpui_bae_kit_views::{control::Control, ButtonAction};
use bae_gpui_components::{GpuiIconButton, IconButtonLook};
use gpui::{AnyElement, App, FocusHandle, SharedString, Window};

/// Sets shuffle on or off.
pub type SetShuffle = Rc<dyn Fn(bool, &mut Window, &mut App)>;

pub struct GpuiShuffleButton<'a> {
    pub focus: &'a FocusHandle,
    pub on: bool,
    pub icon_size: GpuiThemeIcon,
    pub theme: GpuiTheme,
}

impl GpuiShuffleButton<'_> {
    /// `set` takes the mode a press asks for.
    pub fn element(
        self,
        strings: &Strings,
        set: impl Fn(bool, &mut Window, &mut App) + 'static,
        cx: &App,
    ) -> AnyElement {
        let Self { focus, on, icon_size, theme } = self;
        let name: SharedString = if on {
            text!(strings, Localizable, "Turn off shuffle").into()
        } else {
            text!(strings, Localizable, "Shuffle").into()
        };
        GpuiIconButton {
            control: Control::new("shuffle", name, focus),
            icon: "shuffle.svg",
            icon_size,
            help: None,
            value: None,
            look: IconButtonLook::Hover { active: on, faint: false },
            theme,
        }
        .element(ButtonAction::Press, move |window, cx| set(!on, window, cx), cx)
    }
}
