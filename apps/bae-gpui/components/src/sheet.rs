use bae_gpui_bae_kit::theme::{
    GpuiTheme, GpuiThemeColor, GpuiThemeTextStyle, ThemeRadius, ThemeSpace,
};
use bae_gpui_bae_kit_views::shot_elements::{
    observed, shot_overlay, shot_text, Role as ShotRole, Semantics,
};
use gpui::{
    div, point, prelude::FluentBuilder, px, AnyElement, App, BoxShadow, InteractiveElement,
    IntoElement, ParentElement, Pixels, RenderOnce, Role, SharedString, StatefulInteractiveElement,
    Styled, Window,
};

pub struct SheetHeading {
    pub title: SharedString,
    pub message: Option<SharedString>,
}

pub enum SheetLayout {
    Content(Option<SheetHeading>),
    Fixed { height: Pixels, name: Option<SharedString> },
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
            .text_left()
            .shadow(vec![BoxShadow {
                color: theme.color(GpuiThemeColor::SHADOW).into(),
                offset: point(px(0.), px(16.)),
                blur_radius: px(36.),
                spread_radius: px(-4.),
                inset: false,
            }]);
        let (panel, name) = match self.layout {
            SheetLayout::Content(heading) => {
                let (title, message) =
                    heading.map_or((None, None), |heading| (Some(heading.title), heading.message));
                let panel = panel
                    .gap(ThemeSpace::RELATED + ThemeSpace::LINE)
                    .px(ThemeSpace::EDGE)
                    .pt(if title.is_some() {
                        ThemeSpace::EDGE + ThemeSpace::LINE
                    } else {
                        ThemeSpace::GROUP
                    })
                    .pb(ThemeSpace::EDGE)
                    .children(title.as_ref().map(|title| {
                        GpuiThemeTextStyle::STRONG
                            .styled_div(true)
                            .pb(ThemeSpace::LINE)
                            .child(shot_text(title.clone(), cx))
                    }))
                    .children(message.map(|message| {
                        div()
                            .text_color(theme.color(GpuiThemeColor::TEXT_SECONDARY))
                            .child(shot_text(message, cx))
                    }));
                (panel, title)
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
        shot_overlay(observed(panel, semantics, cx), cx)
    }
}
