use std::rc::Rc;

use bae_gpui_bae_kit::{
    diagnostics::AppBug,
    strings::Strings,
    text,
    theme::{GpuiTheme, GpuiThemeColor, GpuiThemeTextStyle, ThemeSpace},
};
use bae_gpui_bae_kit_views::{
    control::Control, shot_elements::shown_text, ButtonAction, ButtonKind, ButtonSize, ButtonTone,
    GpuiButton, GpuiQrCode, Pasteboard,
};
use gpui::{
    div, prelude::FluentBuilder, AnyElement, App, IntoElement, ParentElement, SharedString, Styled,
    Window,
};

pub type ShareCode = Rc<dyn Fn(&str, &mut Window, &mut App)>;

/// A code another device scans: what to do, the QR code of `qr`, then Copy
/// code and, where the system can share, Share. Both hand out `code` as text,
/// which the QR code can differ from: a QR code can carry what a person typing
/// the code does not need. The code's text is never shown beside the QR code.
pub struct GpuiScanCode {
    pub instruction: SharedString,
    pub qr: SharedString,
    pub code: SharedString,
    /// Hands the code's text to the system's share sheet.
    pub share: Option<ShareCode>,
    /// Takes a QR payload that no symbol holds.
    pub report_bug: Rc<dyn Fn(AppBug)>,
}

impl GpuiScanCode {
    pub fn element(
        self,
        theme: GpuiTheme,
        strings: &Strings,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let focus = window.use_keyed_state("scan-code-controls", cx, |_, cx| {
            (cx.focus_handle(), cx.focus_handle())
        });
        let (copy_focus, share_focus) = focus.read(cx).clone();
        let qr = GpuiQrCode { payload: self.qr, report_bug: self.report_bug }
            .element(theme, strings, window, cx);
        let code = self.code.clone();
        let copy =
            GpuiButton::new(ButtonKind::Secondary, ButtonSize::Regular, ButtonTone::Inherited)
                .element(
                    Control::new(
                        "scan-code-copy",
                        text!(strings, Localizable, "Copy code").into_owned(),
                        &copy_focus,
                    ),
                    theme,
                    ButtonAction::Press,
                    move |_, cx| Pasteboard::copy(&code, cx),
                    cx,
                );
        let share = self.share.map(|share| {
            let code = self.code;
            GpuiButton::new(ButtonKind::Secondary, ButtonSize::Regular, ButtonTone::Inherited)
                .element(
                    Control::new(
                        "scan-code-share",
                        text!(strings, Localizable, "Share…").into_owned(),
                        &share_focus,
                    ),
                    theme,
                    ButtonAction::Press,
                    move |window, cx| share(&code, window, cx),
                    cx,
                )
        });
        GpuiThemeTextStyle::BODY
            .styled_div(true)
            .w_full()
            .flex()
            .flex_col()
            .items_center()
            .gap(ThemeSpace::EDGE)
            .py(ThemeSpace::RELATED)
            .text_center()
            .text_color(theme.color(GpuiThemeColor::TEXT_PRIMARY))
            .child(div().pb(ThemeSpace::RELATED).child(shown_text(self.instruction, cx)))
            .child(qr)
            .child(
                div()
                    .flex()
                    .justify_center()
                    .gap(ThemeSpace::RELATED)
                    .mt(-ThemeSpace::INLINE)
                    .child(copy)
                    .when_some(share, |buttons, share| buttons.child(share)),
            )
            .into_any_element()
    }
}
