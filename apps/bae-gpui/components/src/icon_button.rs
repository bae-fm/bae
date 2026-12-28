use bae_gpui_bae_kit::theme::{
    GpuiTheme, GpuiThemeColor, GpuiThemeIcon, ThemeOpacity, ThemeRadius, ThemeSize, ThemeSpace,
};
use bae_gpui_bae_kit_views::{
    control::{over, symbol, Control},
    shot_elements::{Role as ShotRole, Semantics},
    ButtonAction, ButtonSize,
};
use gpui::{
    div, prelude::FluentBuilder, px, AnyElement, App, InteractiveElement, ParentElement, Pixels,
    Role, SharedString, StatefulInteractiveElement, Styled, Window, WindowControlArea,
};

#[derive(Clone, Copy)]
pub enum IconButtonLook {
    Hover {
        active: bool,
        faint: bool,
    },
    DropTarget {
        active: bool,
        targeted: bool,
    },
    Boxed {
        small: bool,
    },
    /// A push button with a glyph for its label, beside push buttons: their height, fill and
    /// corner, as wide as the glyph and its padding.
    Push,
    Overlay,
    /// A circle that wide over a picture on the lightbox's stage.
    Stage(Pixels),
    Small,
    Borderless,
    RowRemove,
    /// ⊗ beside one entry of a list, which removes it: a circled glyph in the danger color.
    RemoveEntry,
    /// A button as large as its glyph, which a line of text takes without growing. The glyph is
    /// in the secondary text color where `muted`, and otherwise in the primary one.
    Glyph {
        muted: bool,
    },
    Back,
    Close,
    /// One of the window's own buttons, which the platform hears as the part of the window at
    /// `area`. Its glyph is faint while the window is inactive.
    Caption {
        area: WindowControlArea,
        faint: bool,
    },
}

pub struct GpuiIconButton {
    pub control: Control,
    pub icon: &'static str,
    pub icon_size: GpuiThemeIcon,
    pub help: Option<SharedString>,
    /// What a screen reader reads after the button's name, and announces when it changes.
    pub value: Option<SharedString>,
    pub look: IconButtonLook,
    pub theme: GpuiTheme,
}

impl GpuiIconButton {
    pub fn element(
        self,
        activation: ButtonAction,
        action: impl Fn(&mut Window, &mut App) + 'static,
        cx: &App,
    ) -> AnyElement {
        let Self { control, icon, icon_size, help, value, look, theme } = self;
        let active = matches!(
            look,
            IconButtonLook::Hover { active: true, .. }
                | IconButtonLook::DropTarget { active: true, .. }
        );
        let targeted = matches!(look, IconButtonLook::DropTarget { targeted: true, .. });
        let overlay = matches!(look, IconButtonLook::Overlay);
        let stage = matches!(look, IconButtonLook::Stage(_));
        let rounded =
            overlay || stage || matches!(look, IconButtonLook::Back | IconButtonLook::Close);
        let transparent = gpui::transparent_black();
        let hover = theme.color(GpuiThemeColor::HOVER);
        let pressed = theme.color(GpuiThemeColor::PRESSED);
        let primary = theme.color(GpuiThemeColor::TEXT_PRIMARY);
        let secondary = theme.color(GpuiThemeColor::TEXT_SECONDARY);
        let accent = theme.accent_colors();
        // Cancel's and Info's glyphs are drawn in circles, which fill more of their boxes.
        let glyph_side = if matches!(icon, "cancel.svg" | "info.svg") {
            icon_size.circle_symbol_size()
        } else {
            icon_size.symbol_size()
        };
        let (side, fill, color) = match look {
            IconButtonLook::Hover { active: true, .. }
            | IconButtonLook::DropTarget { active: true, targeted: false } => {
                (ThemeSize::HIT_TARGET, theme.accent().opacity(ThemeOpacity::TINT), theme.accent())
            }
            IconButtonLook::DropTarget { targeted: true, .. } => {
                (ThemeSize::HIT_TARGET, accent.fill, accent.on_fill)
            }
            IconButtonLook::Hover { faint: true, .. }
            | IconButtonLook::Caption { faint: true, .. } => (
                ThemeSize::HIT_TARGET,
                transparent.into(),
                theme.color(GpuiThemeColor::TEXT_TERTIARY),
            ),
            IconButtonLook::Small => (ButtonSize::Small.height(), transparent.into(), secondary),
            IconButtonLook::RemoveEntry => (
                ButtonSize::Small.height(),
                transparent.into(),
                theme.color(GpuiThemeColor::DANGER),
            ),
            IconButtonLook::Boxed { small } => (
                if small { ButtonSize::Small.height() } else { ThemeSize::HIT_TARGET },
                theme.surfaces().control,
                primary,
            ),
            IconButtonLook::Push => {
                (ButtonSize::Regular.height(), theme.surfaces().control, primary)
            }
            IconButtonLook::Overlay => (
                ThemeSize::HIT_TARGET,
                theme.color(GpuiThemeColor::SCRIM),
                theme.color(GpuiThemeColor::ON_FILL),
            ),
            IconButtonLook::Stage(side) => (
                side,
                theme.color(GpuiThemeColor::SCRIM),
                theme.color(GpuiThemeColor::ON_FILL_SECONDARY),
            ),
            IconButtonLook::Back => {
                (ButtonSize::Regular.height(), theme.surfaces().control, primary)
            }
            IconButtonLook::Close => (ThemeSize::HIT_TARGET, hover, secondary),
            IconButtonLook::Glyph { muted } => {
                (glyph_side, transparent.into(), if muted { secondary } else { primary })
            }
            IconButtonLook::Borderless | IconButtonLook::RowRemove => {
                (ButtonSize::Regular.height(), transparent.into(), secondary)
            }
            _ => (ThemeSize::HIT_TARGET, transparent.into(), secondary),
        };
        let hover = if matches!(look, IconButtonLook::Boxed { .. } | IconButtonLook::Push) {
            primary.opacity(0.15)
        } else {
            hover
        };
        let changes_on_hover = control.enabled && !active && !targeted && !overlay && !stage;
        // A glyph in the danger color keeps it under the pointer.
        let removes_entry = matches!(look, IconButtonLook::RemoveEntry);
        let glyph = symbol(icon, glyph_side, color)
            .when(changes_on_hover && !removes_entry, |glyph| {
                glyph.group_hover("icon-button", |style| style.text_color(primary))
            });
        let view = div()
            .size(side)
            .flex_none()
            .flex()
            .items_center()
            .justify_center()
            .when(targeted, |view| view.size(side + ThemeSpace::COMPACT))
            .rounded(if rounded { px(999.) } else { ThemeRadius::CONTROL })
            .when(matches!(look, IconButtonLook::Push), |view| {
                view.w_auto().px(ThemeSpace::GROUP - px(1.)).rounded(ThemeRadius::CHIP)
            })
            .border_1()
            .border_color(transparent)
            // A row's Remove is as large as its glyph, with space on either side.
            .when(matches!(look, IconButtonLook::RowRemove), |view| {
                view.size_auto().border_0().px(ThemeSpace::INLINE)
            })
            .bg(fill)
            .when(!control.enabled, |view| view.opacity(ThemeOpacity::OFF))
            .child(glyph);
        let menu = matches!(activation, ButtonAction::Menu { .. });
        let role = Role::Button;
        let edged = matches!(
            look,
            IconButtonLook::Boxed { .. } | IconButtonLook::Push | IconButtonLook::Back
        );
        let mut view = control
            .element(view, role, theme)
            .when(edged, |view| view.edged(theme.color(GpuiThemeColor::CONTROL_EDGE)))
            .when(changes_on_hover, |view| {
                view.group("icon-button").hover(|style| style.bg(over(fill, hover)))
            })
            .when(control.enabled, |view| view.active(|style| style.bg(over(fill, pressed))));
        if let ButtonAction::Menu { expanded } = activation {
            view = view.aria_expanded(expanded);
        }
        if let Some(value) = &value {
            view = view.aria_value(value.clone());
        }
        if control.enabled {
            view = view.help_tag(help.unwrap_or_else(|| control.label.clone()), theme);
        }
        let mut semantics =
            Semantics::new(if menu { ShotRole::Popup } else { ShotRole::Button }, "Button");
        semantics.enabled = control.enabled;
        semantics.label = Some(control.label.to_string());
        semantics.value = value.map(|value| value.to_string());
        let button = match look {
            IconButtonLook::Caption { area, .. } if cfg!(target_os = "windows") => {
                control.native_caption_action(view, area, action)
            }
            _ => control.action(view, activation.on_return(), action),
        };
        button.menu(menu).observed(semantics, cx)
    }
}
