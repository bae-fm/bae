use std::rc::Rc;

use bae_gpui_bae_kit::{
    app_icon::app_icon,
    theme::{GpuiTheme, GpuiThemeColor, GpuiThemeTextStyle, ThemeRadius, ThemeSpace},
};
use gpui::{
    div, img, prelude::FluentBuilder, px, AnyElement, App, DevicePixels, InteractiveElement,
    IntoElement, KeyDownEvent, ObjectFit, ParentElement, Pixels, RenderOnce, Role, SharedString,
    StatefulInteractiveElement, Styled, StyledImage, Window,
};

use crate::{
    control::{Control, ControlElement},
    error_details::keep_line_endings_together,
    modal_overlay::{face_shadow, modal_overlay},
    shaped_width,
    shot_elements::{observed, shown_text, Role as ShotRole, Semantics},
    ButtonAction, ButtonKind, ButtonSize, ButtonTone, GpuiButton, GpuiErrorDetails, GpuiSpinner,
};

const PANEL_WIDTH: Pixels = px(260.);
const ICON_BOX: Pixels = px(66.);
const ICON_SIZE: Pixels = px(52.);
/// How much more of a shortfall of height the box of causes takes than the message does.
const CAUSES_SHRINK: f32 = 1000.;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum AlertButtonRole {
    Action,
    Cancel,
    Destructive,
}

type AlertPress = Rc<dyn Fn(&mut Window, &mut App)>;

/// One response to the alert, with its keyboard role and enabled state.
pub struct GpuiAlertButton {
    control: Control,
    role: AlertButtonRole,
    press: AlertPress,
}

impl GpuiAlertButton {
    pub fn new(
        control: Control,
        role: AlertButtonRole,
        press: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        Self { control, role, press: Rc::new(press) }
    }

    fn element(self, first: bool, theme: GpuiTheme, cx: &App) -> AnyElement {
        let destructive = self.role == AlertButtonRole::Destructive;
        let primary = first && self.role == AlertButtonRole::Action;
        let kind = if primary { ButtonKind::Primary } else { ButtonKind::Secondary };
        let tone = if destructive { ButtonTone::Destructive } else { ButtonTone::Inherited };
        let activation = if first && !destructive && self.control.enabled {
            ButtonAction::Default
        } else {
            ButtonAction::Press
        };
        GpuiButton { kind, tone, size: ButtonSize::Alert, ..Default::default() }.element(
            self.control,
            theme,
            activation,
            move |window, cx| (self.press)(window, cx),
            cx,
        )
    }
}

/// A centered confirmation panel and its optional diagnostics. The panel stays inside the
/// window. When the window leaves too little height, the box of causes gives up height first,
/// down to one line, and then the message does. Both scroll.
#[derive(IntoElement)]
pub struct GpuiAlert {
    pub theme: GpuiTheme,
    pub title: SharedString,
    pub message: Option<SharedString>,
    /// A spinner under the words, for what the app is still doing.
    pub spinner: bool,
    pub details: Option<GpuiErrorDetails>,
    pub suppression: Option<AnyElement>,
    /// List the default first and Cancel last.
    pub actions: Vec<GpuiAlertButton>,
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
        let width =
            PANEL_WIDTH.min(window.viewport_size().width - ThemeSpace::EDGE * 2.).max(px(0.));
        let max_height = (window.viewport_size().height - ThemeSpace::EDGE * 2.).max(px(0.));
        let text_width = width - (ThemeSpace::EDGE + ThemeSpace::COMPACT) * 2.;
        let centered = self.details.is_none()
            && self.suppression.is_none()
            && fits_on_one_line(window, &self.title, &strong, self.bundled_fonts, text_width)
            && self.message.as_ref().is_none_or(|message| {
                fits_on_one_line(window, message, &body, self.bundled_fonts, text_width)
            });
        let title = keep_line_endings_together(&self.title);
        // The row makes the box of causes as wide as its words, as the board's is.
        let details = self.details.map(|details| {
            let mut row = div()
                .flex()
                .min_h(GpuiErrorDetails::least_height())
                .mx(ThemeSpace::COMPACT)
                .mt(ThemeSpace::EDGE)
                .child(div().min_w_0().flex().flex_col().child(details.element(
                    theme,
                    self.bundled_fonts,
                    cx,
                )));
            row.style().flex_shrink = Some(CAUSES_SHRINK);
            row
        });
        let suppression = self
            .suppression
            .map(|checkbox| div().mx(ThemeSpace::COMPACT).mt(ThemeSpace::EDGE).child(checkbox));
        let cancel = self
            .actions
            .iter()
            .find(|button| button.role == AlertButtonRole::Cancel && button.control.enabled)
            .map(|button| button.press.clone());
        let actions = action_group(self.actions, width - ThemeSpace::EDGE * 2., theme, window, cx);
        let mut panel_semantics = Semantics::new(ShotRole::Other, "alertdialog");
        panel_semantics.label = Some("alert".into());
        let mut icon_semantics = Semantics::new(ShotRole::Image, "image");
        icon_semantics.label = Some("alert".into());
        let icon = div()
            .size(ICON_BOX)
            .flex_shrink_0()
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
            .when_some(self.message.clone(), |panel, message| panel.aria_description(message))
            .w(width)
            .max_h(max_height)
            .rounded(ThemeRadius::PANEL)
            .bg(theme.surfaces().elevated)
            .shadow(face_shadow(theme))
            .text_align(window.text_start())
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
                    .min_h_0()
                    .flex()
                    .flex_col()
                    .gap(ThemeSpace::FIELD_INSET)
                    .when(centered, |text| text.text_center())
                    .child(strong.styled_div(self.bundled_fonts).child(shown_text(title, cx)))
                    .children(self.message.map(|message| {
                        div()
                            .id("alert-message")
                            .debug_selector(|| "alert-message".into())
                            .min_h_0()
                            .overflow_y_scroll()
                            .child(
                                div()
                                    .debug_selector(|| "alert-message-text".into())
                                    .child(shown_text(message, cx)),
                            )
                    }))
                    .when(self.spinner, |text| {
                        text.child(
                            div()
                                .flex()
                                .when(centered, |row| row.justify_center())
                                .child(GpuiSpinner::unread(theme)),
                        )
                    }),
            )
            .children(details)
            .children(suppression)
            .child(actions)
            .on_key_down(move |event: &KeyDownEvent, window, cx| {
                if event.keystroke.key == "escape" && !event.keystroke.modifiers.modified() {
                    if let Some(cancel) = &cancel {
                        cancel(window, cx);
                        cx.stop_propagation();
                    }
                }
            });
        let panel = ControlElement::modal(panel).observed(panel_semantics, cx);
        modal_overlay(panel, theme, self.dimmed, window)
    }
}

fn action_group(
    actions: Vec<GpuiAlertButton>,
    width: Pixels,
    theme: GpuiTheme,
    window: &Window,
    cx: &App,
) -> impl IntoElement {
    let side_by_side = actions.len() == 2
        && actions.iter().all(|button| {
            fits_on_one_line(
                window,
                &button.control.label,
                &GpuiThemeTextStyle::BODY,
                true,
                (width - ThemeSpace::RELATED) / 2. - ThemeSpace::EDGE * 2.,
            )
        });
    let mut buttons = actions
        .into_iter()
        .enumerate()
        .map(|(index, button)| button.element(index == 0, theme, cx))
        .collect::<Vec<_>>();
    let group = div().mt(ThemeSpace::EDGE).flex();
    if side_by_side {
        buttons.reverse();
        group.gap(ThemeSpace::RELATED).children(buttons)
    } else {
        group
            .flex_col()
            .gap(ThemeSpace::COMPACT)
            .children(buttons.into_iter().map(|button| div().flex().child(button)))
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
    shaped_width(text.clone(), font, style.size, window) <= width
}
