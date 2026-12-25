use bae_gpui_bae_kit::theme::{
    GpuiTheme, GpuiThemeColor, GpuiThemeTextStyle, ThemeRadius, ThemeSpace,
};
use bae_gpui_bae_kit_views::{
    control::ControlElement,
    face_shadow,
    shot_elements::{shown_text, Role as ShotRole, Semantics},
};
use gpui::{
    div, prelude::FluentBuilder, px, AnyElement, App, Div, InteractiveElement, IntoElement,
    ParentElement, Pixels, RenderOnce, Role, SharedString, Stateful, StatefulInteractiveElement,
    Styled, Window,
};

pub struct SheetHeading {
    pub title: SharedString,
    pub message: Option<SharedString>,
}

impl SheetHeading {
    /// The heading of a sheet: its title and, under it, its message.
    pub fn element(&self, theme: GpuiTheme, cx: &App) -> Div {
        div()
            .flex()
            .flex_col()
            .gap(ThemeSpace::RELATED + ThemeSpace::LINE)
            .child(
                GpuiThemeTextStyle::STRONG
                    .styled_div(true)
                    .pb(ThemeSpace::LINE)
                    .child(shown_text(self.title.clone(), cx)),
            )
            .children(self.message.clone().map(|message| {
                div()
                    .text_color(theme.color(GpuiThemeColor::TEXT_SECONDARY))
                    .child(shown_text(message, cx))
            }))
    }
}

pub enum SheetLayout {
    Content(Option<SheetHeading>),
    /// Content that draws its own [`SheetHeading`], in the padding of a titled sheet, under the
    /// name `name`.
    Headed {
        name: SharedString,
    },
    Fixed {
        height: Pixels,
        name: Option<SharedString>,
    },
}

/// The opaque face for a task presented inside the current window.
#[derive(IntoElement)]
pub struct GpuiSheet {
    pub width: Pixels,
    pub layout: SheetLayout,
    pub content: AnyElement,
    pub footer: Option<AnyElement>,
    pub theme: GpuiTheme,
    pub dimmed: bool,
}

impl RenderOnce for GpuiSheet {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = self.theme;
        let panel = GpuiThemeTextStyle::BODY
            .styled_div(true)
            .id("sheet")
            .debug_selector(|| "sheet".into())
            .role(Role::Dialog)
            .relative()
            .w(self.width)
            .max_w_full()
            .flex()
            .flex_col()
            .rounded(ThemeRadius::PANEL)
            .bg(theme.surfaces().elevated)
            .text_color(theme.color(GpuiThemeColor::TEXT_PRIMARY))
            .text_align(window.text_start())
            .shadow(face_shadow(theme));
        let titled = |panel: Stateful<Div>, top: Pixels| {
            panel
                .gap(ThemeSpace::RELATED + ThemeSpace::LINE)
                .px(ThemeSpace::EDGE)
                .pt(top)
                .pb(ThemeSpace::EDGE)
        };
        let (panel, name) = match self.layout {
            SheetLayout::Content(heading) => {
                let top = if heading.is_some() {
                    ThemeSpace::EDGE + ThemeSpace::LINE
                } else {
                    ThemeSpace::GROUP
                };
                let shown = heading.as_ref().map(|heading| heading.element(theme, cx));
                (titled(panel, top).children(shown), heading.map(|heading| heading.title))
            }
            SheetLayout::Headed { name } => {
                (titled(panel, ThemeSpace::EDGE + ThemeSpace::LINE), Some(name))
            }
            SheetLayout::Fixed { height, name } => {
                let margin = ThemeSpace::EDGE * 2. + ThemeSpace::RELATED;
                let max_height = (window.viewport_size().height - margin).max(px(0.));
                (panel.h(height.min(max_height)).overflow_hidden(), name)
            }
        };
        let mut semantics = Semantics::new(ShotRole::Other, "dialog");
        semantics.label = name.as_ref().map(ToString::to_string);
        let panel = panel
            .when_some(name, |panel, name| panel.aria_label(name))
            .child(self.content)
            .children(self.footer)
            .when(self.dimmed, |panel| {
                panel.child(
                    div()
                        .absolute()
                        .inset_0()
                        .rounded(ThemeRadius::PANEL)
                        .bg(theme.color(GpuiThemeColor::SCRIM)),
                )
            });
        ControlElement::modal(panel).observed(semantics, cx)
    }
}
