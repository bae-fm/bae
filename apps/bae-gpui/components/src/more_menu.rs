//! A row's or a header's ⋯ button, with its actions in its menu.

use bae_gpui_bae_kit::theme::{GpuiTheme, GpuiThemeIcon};
use bae_gpui_bae_kit_views::{
    control::Control, ButtonAction, MenuKind, MenuLines, MenuOpener, MenuPlacement, MenuRequest,
    Presentations,
};
use gpui::{
    div, prelude::FluentBuilder, App, Entity, IntoElement, ParentElement, RenderOnce, Styled,
    Window,
};

use crate::{GpuiIconButton, IconButtonLook};

#[derive(Clone, Copy)]
pub enum MoreMenuLook {
    Plain,
    /// Filled as a push button, for a page's header.
    Boxed,
    /// A push button among push buttons, with their height.
    Push,
    /// A round button on a dark fill, for a place on a cover.
    Overlay,
}

#[derive(IntoElement)]
pub struct GpuiMoreMenu {
    pub control: Control,
    pub look: MoreMenuLook,
    /// Draw nothing, while the button keeps its place, unless it has keyboard
    /// focus or its menu is open. A list shows a row's button on hover.
    pub concealed: bool,
    pub entries: MenuLines,
    pub stack: Entity<Presentations>,
    pub theme: GpuiTheme,
}

impl RenderOnce for GpuiMoreMenu {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let opener = MenuOpener::of(&self.control.id, &self.stack, window, cx);
        let expanded = opener.is_open(cx);
        let hidden = self.concealed && !expanded && !self.control.focus.is_focused(window);
        let look = match self.look {
            MoreMenuLook::Plain => IconButtonLook::Hover { active: false, faint: false },
            MoreMenuLook::Boxed => IconButtonLook::Boxed { small: false },
            MoreMenuLook::Push => IconButtonLook::Push,
            MoreMenuLook::Overlay => IconButtonLook::Overlay,
        };
        let (entries, record) = (self.entries, opener.anchor().record());
        let button = GpuiIconButton {
            control: self.control,
            icon: "more_horiz.svg",
            icon_size: GpuiThemeIcon::MEDIUM,
            help: None,
            value: None,
            look,
            theme: self.theme,
        }
        .element(
            ButtonAction::Menu { expanded },
            move |window, cx| {
                let entries = entries.clone();
                opener.press(
                    |button, cx| MenuRequest {
                        entries: entries(cx),
                        kind: MenuKind::Menu,
                        placement: MenuPlacement::UnderTrailing(button),
                        highlighted: None,
                    },
                    window,
                    cx,
                );
            },
            cx,
        );
        div().relative().flex().when(hidden, |view| view.opacity(0.)).child(button).child(record)
    }
}
