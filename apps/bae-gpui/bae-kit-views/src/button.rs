use bae_gpui_bae_kit::theme::{
    GpuiTheme, GpuiThemeColor, GpuiThemeIcon, GpuiThemeTextStyle, ThemeOpacity, ThemeRadius,
    ThemeSize, ThemeSpace,
};
use gpui::{
    prelude::FluentBuilder, px, AnyElement, App, InteractiveElement, ParentElement, Pixels, Role,
    SharedString, StatefulInteractiveElement, Styled, Window,
};

use crate::{
    control::{over, symbol, Control, OnReturn},
    shot_elements::{shot_button, shown_text, Role as ShotRole, Semantics},
};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ButtonKind {
    Primary,
    Secondary,
    FieldAction,
    Borderless,
    Plain,
    Icon(&'static str),
}

#[derive(Clone, Copy)]
pub enum ButtonSize {
    Small,
    Regular,
    Large,
    Alert,
}

impl ButtonSize {
    pub fn height(self) -> Pixels {
        match self {
            Self::Small => px(20.),
            Self::Regular => px(24.),
            Self::Large | Self::Alert => ThemeSize::HIT_TARGET,
        }
    }
}

#[derive(Clone, Copy)]
pub enum ButtonTone {
    Inherited,
    Destructive,
    Neutral,
    /// The ink of what stands on the selection's fill.
    OnSelection,
    Muted,
}

#[derive(Clone, Copy)]
pub enum ButtonAction {
    Press,
    Default,
    Menu { expanded: bool },
}

impl ButtonAction {
    /// What Return does with a button of this action.
    pub fn on_return(self) -> OnReturn {
        match self {
            Self::Default => OnReturn::SurfaceDefault,
            Self::Press | Self::Menu { .. } => OnReturn::PassOn,
        }
    }
}

/// A text or glyph action in the design system's button styles.
pub struct GpuiButton {
    pub kind: ButtonKind,
    pub size: ButtonSize,
    pub tone: ButtonTone,
    pub stage: bool,
    pub tinted: bool,
    pub fills_width: bool,
    /// What the button does, said under a resting pointer and to assistive technology, where its
    /// label alone does not.
    pub help: Option<SharedString>,
    /// The words the button paints where they are shorter than its name, as *+ Add* stands for
    /// *Add picture*.
    pub words: Option<SharedString>,
}

impl GpuiButton {
    /// A button that takes its own width on the window's surface, with no fill of its own and
    /// no words but its name.
    pub fn new(kind: ButtonKind, size: ButtonSize, tone: ButtonTone) -> Self {
        Self {
            kind,
            size,
            tone,
            stage: false,
            tinted: false,
            fills_width: false,
            help: None,
            words: None,
        }
    }

    pub fn disabled_opacity() -> f32 {
        ThemeOpacity::OFF
    }

    pub fn element(
        self,
        control: Control,
        theme: GpuiTheme,
        activation: ButtonAction,
        action: impl Fn(&mut Window, &mut App) + 'static,
        cx: &App,
    ) -> AnyElement {
        let theme = if self.stage { theme.on_stage() } else { theme };
        let accent = theme.accent_colors();
        let primary_text = theme.color(GpuiThemeColor::TEXT_PRIMARY);
        let secondary_text = theme.color(GpuiThemeColor::TEXT_SECONDARY);
        let transparent = gpui::transparent_black().into();
        let (fill, color) = match self.kind {
            ButtonKind::Primary => (accent.selection, theme.color(GpuiThemeColor::ON_FILL)),
            ButtonKind::Secondary | ButtonKind::FieldAction => {
                (theme.surfaces().control, primary_text)
            }
            ButtonKind::Borderless => (transparent, theme.accent()),
            ButtonKind::Plain => (transparent, primary_text),
            ButtonKind::Icon(_) => (transparent, secondary_text),
        };
        let fill = if self.tinted {
            gpui::Rgba { a: 0.12, ..primary_text }
        } else if matches!(self.size, ButtonSize::Alert)
            && matches!(self.tone, ButtonTone::Destructive)
        {
            gpui::Rgba { a: ThemeOpacity::TINT, ..theme.color(GpuiThemeColor::DANGER) }
        } else {
            fill
        };
        let color = match self.tone {
            ButtonTone::Inherited => color,
            ButtonTone::Destructive => theme.color(GpuiThemeColor::DANGER),
            ButtonTone::Neutral => primary_text,
            ButtonTone::OnSelection => theme.color(GpuiThemeColor::ON_FILL),
            ButtonTone::Muted if self.stage => theme.color(GpuiThemeColor::ON_FILL_SECONDARY),
            ButtonTone::Muted => secondary_text,
        };
        let (fill, color) = if control.enabled {
            (fill, color)
        } else {
            let opacity = Self::disabled_opacity();
            let color = if matches!(self.kind, ButtonKind::Primary) {
                // GPUI fades each paint separately. Blend the label with the
                // surface so the faded fill does not show through its ink.
                let surface = if self.stage {
                    theme.color(GpuiThemeColor::BACKDROP)
                } else {
                    theme.surfaces().elevated
                };
                over(surface, color.opacity(opacity))
            } else {
                color.opacity(opacity)
            };
            (fill.opacity(opacity), color)
        };
        // The design draws no edge around an alert's button.
        let edged = matches!(self.kind, ButtonKind::Secondary | ButtonKind::FieldAction)
            && !matches!(self.size, ButtonSize::Alert);
        let edge = theme.color(GpuiThemeColor::CONTROL_EDGE);
        let edge = if control.enabled { edge } else { edge.opacity(Self::disabled_opacity()) };
        let (padding, radius, text) = match self.size {
            ButtonSize::Small => (ThemeSpace::RELATED, ThemeRadius::BAR, GpuiThemeTextStyle::CELL),
            ButtonSize::Regular => (ThemeSpace::GROUP, ThemeRadius::CHIP, GpuiThemeTextStyle::BODY),
            ButtonSize::Large => {
                (ThemeSpace::GROUP + ThemeSpace::LINE, px(999.), GpuiThemeTextStyle::BODY)
            }
            ButtonSize::Alert => (ThemeSpace::EDGE, px(999.), GpuiThemeTextStyle::BODY),
        };
        let height = self.size.height();
        let words = self.words.unwrap_or_else(|| control.label.clone());
        let mut view = text
            .styled_div(true)
            .flex()
            .items_center()
            .justify_center()
            .text_color(color)
            .bg(fill)
            .border_1()
            .border_color(gpui::transparent_black())
            .rounded(radius);
        view = match self.kind {
            ButtonKind::Icon(path) => view.size(height).rounded_full().flex_none().child(symbol(
                path,
                GpuiThemeIcon::SMALL.symbol_size(),
                color,
            )),
            ButtonKind::FieldAction => view
                .h(ThemeSize::FIELD)
                .px(padding - px(1.))
                .rounded(ThemeRadius::FIELD)
                .child(shown_text(words, cx)),
            ButtonKind::Plain => view.child(shown_text(words, cx)),
            _ => {
                view.h(height).px(padding - px(1.)).whitespace_nowrap().child(shown_text(words, cx))
            }
        };
        view = view
            .when(self.fills_width || matches!(self.size, ButtonSize::Alert), |view| view.flex_1());
        let menu = matches!(activation, ButtonAction::Menu { .. });
        let role = if matches!(activation, ButtonAction::Default) {
            Role::DefaultButton
        } else {
            Role::Button
        };
        let mut view = control
            .element(view, role, theme)
            .when(edged, |view| view.edged(edge))
            .when(control.enabled, |view| {
                view.hover(|style| style.bg(over(fill, theme.color(GpuiThemeColor::HOVER))))
                    .active(|style| style.bg(over(fill, theme.color(GpuiThemeColor::PRESSED))))
            });
        if let ButtonAction::Menu { expanded } = activation {
            view = view.aria_expanded(expanded);
        }
        if control.enabled {
            let tip = self.help.or_else(|| {
                matches!(self.kind, ButtonKind::Icon(_)).then(|| control.label.clone())
            });
            view = view.when_some(tip, |view, tip| view.help_tag(tip, theme));
        }
        let mut semantics = Semantics::new(
            if matches!(activation, ButtonAction::Menu { .. }) {
                ShotRole::Popup
            } else {
                ShotRole::Button
            },
            "Button",
        );
        semantics.label = Some(control.label.to_string());
        semantics.enabled = control.enabled;
        shot_button(
            control.action(view, activation.on_return(), action).menu(menu),
            semantics,
            &control.focus,
            cx,
        )
    }
}
