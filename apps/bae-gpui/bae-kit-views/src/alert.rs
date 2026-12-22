use bae_gpui_bae_kit::{
    app_icon::app_icon,
    theme::{GpuiTheme, GpuiThemeColor, GpuiThemeTextStyle, ThemeRadius, ThemeSpace},
};
use gpui::{
    div, img, prelude::FluentBuilder, px, AnyElement, App, ClipboardItem, Div, FocusHandle,
    InteractiveElement, IntoElement, ParentElement, Pixels, RenderOnce, Role, SharedString,
    StatefulInteractiveElement, Styled, TextRun, Window,
};

use crate::{
    control::Control,
    shot_elements::{shot_overlay, shot_text},
    ButtonAction, ButtonKind, GpuiButton,
};

const PANEL_WIDTH: Pixels = px(260.);
const ICON_BOX: Pixels = px(66.);
const ICON_SIZE: Pixels = px(52.);

/// A centered confirmation panel and its optional diagnostics.
#[derive(IntoElement)]
pub struct GpuiAlert {
    pub theme: GpuiTheme,
    pub title: SharedString,
    pub message: SharedString,
    pub details: Option<GpuiErrorDetails>,
    pub actions: Vec<AnyElement>,
    pub bundled_fonts: bool,
    pub dimmed: bool,
}

pub struct GpuiErrorDetails {
    pub causes: SharedString,
    pub excerpt: Option<SharedString>,
    pub copy_label: SharedString,
    pub copy_focus: FocusHandle,
}

impl RenderOnce for GpuiAlert {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let icon = window.use_keyed_state("alert-icon", cx, |_, cx| app_icon(cx));
        let icon = icon.read(cx).clone();
        let theme = self.theme;
        let body = GpuiThemeTextStyle::BODY;
        let strong = GpuiThemeTextStyle::STRONG;
        let width = PANEL_WIDTH.min(window.viewport_size().width - ThemeSpace::EDGE * 2.);
        let text_width = width - (ThemeSpace::EDGE + ThemeSpace::COMPACT) * 2.;
        let centered = self.details.is_none()
            && fits_on_one_line(window, &self.title, &strong, self.bundled_fonts, text_width)
            && fits_on_one_line(window, &self.message, &body, self.bundled_fonts, text_width);
        let details = self.details.map(|details| {
            let causes = details.causes.clone();
            div()
                .id("alert-causes")
                .debug_selector(|| "alert-causes".to_owned())
                .mx(ThemeSpace::COMPACT)
                .mt(ThemeSpace::EDGE)
                .rounded(ThemeRadius::FIELD)
                .bg(theme.color(GpuiThemeColor::INSET_PANEL))
                .p(ThemeSpace::RELATED)
                .flex()
                .items_start()
                .gap(ThemeSpace::RELATED)
                .child(
                    alert_text(GpuiThemeTextStyle::MONO, self.bundled_fonts)
                        .id("alert-cause-text")
                        .text_color(theme.color(GpuiThemeColor::TEXT_SECONDARY))
                        .flex_1()
                        .min_w_0()
                        .max_h(px(108.))
                        .overflow_y_scroll()
                        .child(shot_text(details.excerpt.unwrap_or(details.causes), cx)),
                )
                .child(
                    GpuiButton { kind: ButtonKind::Icon("content_copy.svg"), ..Default::default() }
                        .element(
                            Control::new("alert-copy", details.copy_label, &details.copy_focus),
                            theme,
                            ButtonAction::Press,
                            move |_, cx| {
                                cx.write_to_clipboard(ClipboardItem::new_string(causes.to_string()))
                            },
                            cx,
                        ),
                )
        });
        div()
            .absolute()
            .inset_0()
            .occlude()
            .when(self.dimmed, |view| view.bg(theme.color(GpuiThemeColor::SCRIM)))
            .flex()
            .items_center()
            .justify_center()
            .child(shot_overlay(
                alert_text(body, self.bundled_fonts)
                    .id("alert")
                    .debug_selector(|| "alert".into())
                    .role(Role::AlertDialog)
                    .aria_label(self.title.clone())
                    .w(width)
                    .rounded(ThemeRadius::PANEL)
                    .bg(theme.surfaces().elevated)
                    .text_left()
                    .text_color(theme.color(GpuiThemeColor::TEXT_PRIMARY))
                    .px(ThemeSpace::EDGE)
                    .pt(ThemeSpace::EDGE + ThemeSpace::INLINE)
                    .pb(ThemeSpace::EDGE)
                    .flex()
                    .flex_col()
                    .child(
                        div()
                            .size(ICON_BOX)
                            .flex()
                            .items_center()
                            .justify_center()
                            .when(centered, |icon| icon.self_center())
                            .child(img(icon).size(ICON_SIZE)),
                    )
                    .child(
                        div()
                            .mt(ThemeSpace::EDGE)
                            .mx(ThemeSpace::COMPACT)
                            .flex()
                            .flex_col()
                            .gap(ThemeSpace::FIELD_INSET)
                            .when(centered, |text| text.text_center())
                            .child(
                                alert_text(strong, self.bundled_fonts)
                                    .child(shot_text(self.title, cx)),
                            )
                            .child(shot_text(self.message, cx)),
                    )
                    .children(details)
                    .child(
                        div()
                            .mt(ThemeSpace::EDGE)
                            .flex()
                            .gap(ThemeSpace::RELATED)
                            .children(self.actions),
                    ),
                cx,
            ))
    }
}

fn alert_text(style: GpuiThemeTextStyle, bundled_fonts: bool) -> Div {
    div()
        .text_size(style.size)
        .when_some(style.line_height, |view, height| view.line_height(height))
        .when(bundled_fonts, |view| view.font(style.font()))
}

fn fits_on_one_line(
    window: &Window,
    text: &SharedString,
    style: &GpuiThemeTextStyle,
    bundled_fonts: bool,
    width: Pixels,
) -> bool {
    if text.contains('\n') {
        return false;
    }
    let font = if bundled_fonts { style.font() } else { window.text_style().font() };
    let run = TextRun { len: text.len(), font, ..TextRun::default() };
    window.text_system().shape_line(text.clone(), style.size, &[run], None).width <= width
}
