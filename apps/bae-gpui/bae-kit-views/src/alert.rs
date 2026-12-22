use bae_gpui_bae_kit::{
    app_icon::app_icon,
    theme::{GpuiTheme, GpuiThemeColor, GpuiThemeTextStyle, ThemeRadius, ThemeSpace},
};
use gpui::{
    div, img, point, prelude::FluentBuilder, px, AnyElement, App, BoxShadow, DevicePixels,
    InteractiveElement, IntoElement, ObjectFit, ParentElement, Pixels, RenderOnce, Role,
    SharedString, StatefulInteractiveElement, Styled, StyledImage, TextRun, Window,
};

use crate::{
    error_details::keep_line_endings_together,
    shot_elements::{observed, shot_overlay, shot_text, Role as ShotRole, Semantics},
    GpuiErrorDetails,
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

impl RenderOnce for GpuiAlert {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let scale = window.scale_factor();
        let side = (f32::from(ICON_SIZE) * scale).ceil() as i32;
        let icon = window.use_keyed_state(("alert-icon", side as u32), cx, |_, cx| {
            app_icon(DevicePixels(side), cx)
        });
        let icon = icon.read(cx).clone();
        let icon_size = icon.size(0).map(|side| px(side.0 as f32 / scale));
        let theme = self.theme;
        let body = GpuiThemeTextStyle::BODY;
        let strong = GpuiThemeTextStyle::STRONG;
        let width = PANEL_WIDTH.min(window.viewport_size().width - ThemeSpace::EDGE * 2.);
        let text_width = width - (ThemeSpace::EDGE + ThemeSpace::COMPACT) * 2.;
        let centered = self.details.is_none()
            && fits_on_one_line(window, &self.title, &strong, self.bundled_fonts, text_width)
            && fits_on_one_line(window, &self.message, &body, self.bundled_fonts, text_width);
        let title = keep_line_endings_together(&self.title);
        let details = self.details.map(|details| {
            div()
                .mx(ThemeSpace::COMPACT)
                .mt(ThemeSpace::EDGE + ThemeSpace::LINE)
                .child(details.element(theme, self.bundled_fonts, cx))
        });
        let mut panel_semantics = Semantics::new(ShotRole::Other, "alertdialog");
        panel_semantics.label = Some("alert".into());
        let mut icon_semantics = Semantics::new(ShotRole::Image, "image");
        icon_semantics.label = Some("alert".into());
        let icon = div()
            .size(ICON_BOX)
            .mt(-ThemeSpace::HAIRLINE)
            .mx(ThemeSpace::ROW)
            .flex()
            .items_center()
            .justify_center()
            .when(centered, |icon| icon.self_center())
            .child(img(icon).w(icon_size.width).h(icon_size.height).object_fit(ObjectFit::Fill));
        let panel = body
            .styled_div(self.bundled_fonts)
            .id("alert")
            .debug_selector(|| "alert".into())
            .role(Role::AlertDialog)
            .aria_label(self.title.clone())
            .w(width)
            .rounded(ThemeRadius::PANEL)
            .bg(theme.surfaces().elevated)
            .shadow(vec![BoxShadow {
                color: theme.color(GpuiThemeColor::SHADOW).into(),
                offset: point(px(0.), px(10.)),
                blur_radius: px(30.),
                spread_radius: px(0.),
                inset: false,
            }])
            .text_left()
            .text_color(theme.color(GpuiThemeColor::TEXT_PRIMARY))
            .px(ThemeSpace::EDGE)
            .pt(ThemeSpace::EDGE + ThemeSpace::INLINE)
            .pb(ThemeSpace::EDGE)
            .flex()
            .flex_col()
            .child(observed(icon, icon_semantics, cx))
            .child(
                div()
                    .mt(ThemeSpace::EDGE - ThemeSpace::HAIRLINE)
                    .mx(ThemeSpace::COMPACT)
                    .flex()
                    .flex_col()
                    .gap(ThemeSpace::FIELD_INSET)
                    .when(centered, |text| text.text_center())
                    .child(strong.styled_div(self.bundled_fonts).child(shot_text(title, cx)))
                    .child(shot_text(self.message, cx)),
            )
            .children(details)
            .child(
                div().mt(ThemeSpace::EDGE).flex().gap(ThemeSpace::RELATED).children(self.actions),
            );
        div()
            .absolute()
            .inset_0()
            .occlude()
            .when(self.dimmed, |view| view.bg(theme.color(GpuiThemeColor::SCRIM)))
            .flex()
            .items_center()
            .justify_center()
            .child(shot_overlay(observed(panel, panel_semantics, cx), cx))
    }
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
