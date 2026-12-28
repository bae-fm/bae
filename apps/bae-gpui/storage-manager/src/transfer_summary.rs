use bae_gpui_bae_kit::{
    bridge_words::{FactList, StorageWords},
    strings::Strings,
    text,
    theme::{GpuiTheme, GpuiThemeColor, GpuiThemeTextStyle, ThemeSpace},
    BridgeTransferCount, BridgeTransferStage,
};
use bae_gpui_bae_kit_views::{
    control::Control,
    shot_elements::{shown_mark, shown_text},
    ButtonAction, ButtonKind, ButtonSize, ButtonTone, GpuiButton, GpuiDivider, WindowAction,
};
use gpui::{
    div, AnyElement, App, Div, ElementId, FocusHandle, FontWeight, IntoElement, ParentElement,
    Styled, Window,
};

/// A release's upload, pin or move to this computer in the Storage Manager's inspector: how many
/// of its files are moving, waiting and done, as core counts them, with the button that cancels
/// the transfer, and while files are moving, the transfer's readout.
pub struct GpuiTransferSummary {
    /// The Cancel button's id.
    pub id: ElementId,
    pub counts: Vec<BridgeTransferCount>,
    pub readout: Option<AnyElement>,
    pub cancel_focus: FocusHandle,
    pub on_cancel: WindowAction,
}

impl GpuiTransferSummary {
    pub fn element(self, theme: GpuiTheme, strings: &Strings, window: &Window, cx: &App) -> Div {
        let on_cancel = self.on_cancel;
        let cancel =
            GpuiButton::new(ButtonKind::Secondary, ButtonSize::Small, ButtonTone::Inherited)
                .element(
                    Control::new(
                        self.id,
                        text!(strings, Localizable, "Cancel").into_owned(),
                        &self.cancel_focus,
                    ),
                    theme,
                    ButtonAction::Press,
                    move |window, cx| on_cancel(window, cx),
                    cx,
                );
        let line = div()
            .flex()
            .items_center()
            .gap(ThemeSpace::RELATED)
            .child(counts(self.counts, theme, strings, cx).flex_1().min_w_0())
            .child(cancel);
        let body = GpuiThemeTextStyle::DETAIL
            .styled_div(true)
            .flex()
            .flex_col()
            .gap(ThemeSpace::RELATED + ThemeSpace::LINE)
            .px(ThemeSpace::EDGE)
            .py(ThemeSpace::GROUP + ThemeSpace::LINE)
            .text_color(theme.color(GpuiThemeColor::TEXT_PRIMARY))
            .child(line)
            .children(self.readout);
        div().w_full().child(body).child(GpuiDivider::horizontal().element(theme, window))
    }
}

/// A release transfer's counts on one line, as core lists them, joined by dots: the files on the
/// move in the accent, those waiting in the line's colour, those done dimmed.
fn counts(counts: Vec<BridgeTransferCount>, theme: GpuiTheme, strings: &Strings, cx: &App) -> Div {
    let secondary = theme.color(GpuiThemeColor::TEXT_SECONDARY);
    let parts = counts.into_iter().enumerate().flat_map(|(index, count)| {
        let separator = (index > 0).then(|| {
            div()
                .text_color(secondary)
                .child(shown_mark(FactList::separator(strings), cx))
                .into_any_element()
        });
        let words = shown_text(StorageWords::count(&count.label, strings).into_owned(), cx);
        let words = match count.stage {
            BridgeTransferStage::Moving => {
                div().font_weight(FontWeight::SEMIBOLD).text_color(theme.accent())
            }
            BridgeTransferStage::Waiting => div(),
            BridgeTransferStage::Done => div().text_color(secondary),
        }
        .child(words)
        .into_any_element();
        separator.into_iter().chain([words])
    });
    div().flex().flex_wrap().whitespace_nowrap().children(parts)
}
