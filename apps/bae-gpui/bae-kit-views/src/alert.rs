use bae_gpui_bae_kit::{
    app_icon::app_icon,
    theme::{
        GpuiTheme, GpuiThemeColor, GpuiThemeIcon, GpuiThemeTextStyle, ThemeRadius, ThemeSpace,
    },
};
use gpui::{
    div, img, point, prelude::FluentBuilder, px, AnyElement, App, BoxShadow, ClipboardItem,
    DevicePixels, FocusHandle, InteractiveElement, IntoElement, ParentElement, Pixels, RenderOnce,
    Role, SharedString, StatefulInteractiveElement, Styled, TextRun, Window,
};

use crate::{
    control::{help_tip, symbol, Control},
    shot_elements::{observed, shot_button, shot_overlay, shot_text, Role as ShotRole, Semantics},
};

const PANEL_WIDTH: Pixels = px(260.);
const ICON_BOX: Pixels = px(66.);
const ICON_SIZE: Pixels = px(52.);
const CAUSES_GROUP: &str = "alert-causes";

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

impl GpuiErrorDetails {
    pub fn element(self, theme: GpuiTheme, bundled_fonts: bool, cx: &App) -> impl IntoElement {
        let excerpt = self.excerpt.as_ref().unwrap_or(&self.causes);
        let excerpt = keep_cause_endings_together(excerpt);
        let copy = Control::new("alert-copy", self.copy_label, &self.copy_focus);
        let mut semantics = Semantics::new(ShotRole::Button, "Button");
        semantics.label = Some(copy.label.to_string());
        let side = GpuiThemeIcon::SMALL.symbol_size();
        let button = copy
            .element(
                div()
                    .size(side)
                    .opacity(0.)
                    .group_hover(CAUSES_GROUP, |button| button.opacity(1.))
                    .child(symbol(
                        "content_copy.svg",
                        side,
                        theme.color(GpuiThemeColor::TEXT_SECONDARY),
                    )),
                Role::Button,
                theme,
            )
            .focus(|button| button.opacity(1.))
            .tooltip(help_tip(copy.label.clone(), theme));
        let button = shot_button(
            copy.action(button, false, move |_, cx| {
                cx.write_to_clipboard(ClipboardItem::new_string(self.causes.to_string()))
            }),
            semantics,
            &copy.focus,
            cx,
        );
        div()
            .id(CAUSES_GROUP)
            .debug_selector(|| CAUSES_GROUP.into())
            .group(CAUSES_GROUP)
            .rounded(ThemeRadius::FIELD)
            .bg(theme.surfaces().background)
            .relative()
            .py(ThemeSpace::RELATED)
            .pl(ThemeSpace::RELATED + ThemeSpace::LINE)
            .pr(ThemeSpace::SECTION + ThemeSpace::COMPACT)
            .child(
                GpuiThemeTextStyle::MONO
                    .styled_div(bundled_fonts)
                    .id("alert-cause-text")
                    .text_color(theme.color(GpuiThemeColor::TEXT_SECONDARY))
                    .min_w_0()
                    .max_h(px(108.))
                    .overflow_y_scroll()
                    .child(shot_text(excerpt, cx)),
            )
            .child(
                div().absolute().top(ThemeSpace::RELATED).right(ThemeSpace::RELATED).child(button),
            )
    }
}

impl RenderOnce for GpuiAlert {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let side = (f32::from(ICON_SIZE) * window.scale_factor()).ceil() as i32;
        let icon = window.use_keyed_state(("alert-icon", side as u32), cx, |_, cx| {
            app_icon(DevicePixels(side), cx)
        });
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
            .child(img(icon).size(ICON_SIZE));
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
                    .child(strong.styled_div(self.bundled_fonts).child(shot_text(self.title, cx)))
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

/// Keep the last two words of each displayed cause together.
fn keep_cause_endings_together(causes: &str) -> String {
    causes
        .split('\n')
        .map(|line| {
            let end = line.trim_end_matches([' ', '\t']).len();
            let Some(space) = line[..end].rfind(' ') else { return line.to_owned() };
            if !line[..space].ends_with(|ch: char| !ch.is_whitespace()) {
                return line.to_owned();
            }
            format!("{}\u{a0}{}", &line[..space], &line[space + 1..])
        })
        .collect::<Vec<_>>()
        .join("\n")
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
