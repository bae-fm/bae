//! The chosen value beside two chevrons, which opens the choices over itself.

use bae_gpui_bae_kit::{
    text_direction::TextDirection,
    theme::{
        GpuiTheme, GpuiThemeColor, GpuiThemeIcon, GpuiThemeTextStyle, ThemeRadius, ThemeSpace,
    },
};
use gpui::{
    div, prelude::FluentBuilder, px, AnyElement, App, Entity, IntoElement, ParentElement, Pixels,
    RenderOnce, Role, SharedString, StatefulInteractiveElement, Styled, Window,
};

use crate::{
    control::{symbol, Control},
    shot_elements::{shot_button, shot_text, Role as ShotRole, Semantics},
    GpuiButton, MenuEntry, MenuKind, MenuLines, MenuOpener, MenuPlacement, MenuRequest,
    Presentations,
};

pub const POP_UP_HEIGHT: Pixels = px(24.);
const MARK: Pixels = px(22.);
/// The room before the value in the filled button.
const NATIVE_INSET: Pixels = ThemeSpace::GROUP;

#[derive(IntoElement)]
pub struct GpuiPopUpButton {
    /// Its label names what the pop-up chooses.
    pub control: Control,
    pub value: SharedString,
    pub entries: MenuLines,
    /// The filled button of the Save as sheet.
    pub native: bool,
    pub width: Option<Pixels>,
    pub stack: Entity<Presentations>,
    pub theme: GpuiTheme,
}

impl RenderOnce for GpuiPopUpButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let opener = MenuOpener::of(&self.control.id, &self.stack, window, cx);
        let (entries, record) = (self.entries, opener.anchor().record());
        let inset = if self.native { NATIVE_INSET } else { px(0.) };
        let button = PopUpButtonFace {
            control: self.control,
            value: self.value,
            native: self.native,
            width: self.width,
            expanded: opener.is_open(cx),
            direction: self.stack.read(cx).direction(cx),
            theme: self.theme,
        }
        .element(
            move |window, cx| {
                let entries = entries.clone();
                opener.open(
                    |anchor, cx| {
                        let entries = entries(cx);
                        let chosen = entries.iter().position(
                            |entry| matches!(entry, MenuEntry::Item(item) if item.checked),
                        );
                        MenuRequest {
                            entries,
                            kind: MenuKind::PopUp,
                            placement: MenuPlacement::Over { anchor, inset, chosen },
                            highlighted: chosen,
                        }
                    },
                    window,
                    cx,
                );
            },
            cx,
        );
        div().relative().flex().child(button).child(record)
    }
}

/// The button of a pop-up apart from the menu it opens, for a caller that opens the menu itself.
pub struct PopUpButtonFace {
    /// Its label names what the pop-up chooses.
    pub control: Control,
    pub value: SharedString,
    /// The filled button of the Save as sheet.
    pub native: bool,
    pub width: Option<Pixels>,
    /// Whether the menu it opens is open.
    pub expanded: bool,
    pub direction: TextDirection,
    pub theme: GpuiTheme,
}

impl PopUpButtonFace {
    /// The button, which runs `press` when the person presses it.
    pub fn element(self, press: impl Fn(&mut Window, &mut App) + 'static, cx: &App) -> AnyElement {
        let face = PopUpFace {
            value: self.value.clone(),
            native: self.native,
            width: self.width,
            direction: self.direction,
            theme: self.theme,
        };
        let view = face
            .element(cx)
            .when(!self.control.enabled, |view| view.opacity(GpuiButton::disabled_opacity()));
        let view = self
            .control
            .element(view, Role::ComboBox, self.theme)
            .aria_value(self.value.clone())
            .aria_expanded(self.expanded);
        let mut semantics = Semantics::new(ShotRole::Popup, "combobox");
        semantics.label = Some(self.control.label.to_string());
        semantics.value = Some(self.value.to_string());
        semantics.enabled = self.control.enabled;
        let button = self.control.action(view, false, press);
        shot_button(button.menu(true), semantics, &self.control.focus, cx).into_any_element()
    }
}

/// The look of a pop-up button, apart from what it does.
struct PopUpFace {
    pub value: SharedString,
    pub native: bool,
    pub width: Option<Pixels>,
    pub direction: TextDirection,
    pub theme: GpuiTheme,
}

impl PopUpFace {
    fn element(&self, cx: &App) -> gpui::Div {
        let theme = self.theme;
        let primary = theme.color(GpuiThemeColor::TEXT_PRIMARY);
        let value = div().min_w_0().truncate().child(shot_text(self.value.clone(), cx));
        let mark = if self.native {
            symbol("unfold_more.svg", GpuiThemeIcon::CHIP.symbol_size(), primary).into_any_element()
        } else {
            div()
                .size(MARK)
                .flex_none()
                .rounded_full()
                .bg(theme.surfaces().control)
                .flex()
                .items_center()
                .justify_center()
                .child(symbol("unfold_more.svg", GpuiThemeIcon::BADGE.symbol_size(), primary))
                .into_any_element()
        };
        self.direction
            .row(GpuiThemeTextStyle::BODY.styled_div(true))
            .h(POP_UP_HEIGHT)
            .items_center()
            .justify_end()
            .gap(ThemeSpace::RELATED)
            .text_color(primary)
            .when(self.native, |view| {
                self.direction
                    .pad(view, NATIVE_INSET, ThemeSpace::RELATED)
                    .rounded(ThemeRadius::CONTROL)
                    .bg(theme.surfaces().control)
                    .justify_between()
            })
            .when_some(self.width, |view, width| view.w(width).justify_between())
            .child(value)
            .child(mark)
    }
}
