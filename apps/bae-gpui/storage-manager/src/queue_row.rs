use bae_gpui_bae_kit::{
    text_direction::TextDirection,
    theme::{GpuiTheme, GpuiThemeColor, GpuiThemeIcon, GpuiThemeTextStyle, ThemeSize, ThemeSpace},
};
use bae_gpui_bae_kit_views::{
    control::{symbol, Control},
    shot_elements::shown_text,
    ButtonAction, GpuiItem, WindowAction,
};
use bae_gpui_components::{GpuiIconButton, IconButtonLook};
use gpui::{
    div, AnyElement, App, Div, ElementId, FocusHandle, FontWeight, IntoElement, ParentElement,
    SharedString, Styled,
};

/// The layout shared by the download, export and failed rows of the inspector: the content with
/// its enqueue time and cancel button, then what sits under the row.
pub struct QueueRow {
    /// The row's symbol, which a screen reader skips.
    pub icon: &'static str,
    pub content: Vec<AnyElement>,
    /// When the entry was queued, in words.
    pub queued: Option<SharedString>,
    pub cancel: AnyElement,
    /// What sits under the row at its edge, such as a failure's notice.
    pub below: Option<AnyElement>,
}

impl QueueRow {
    /// The round cross button that cancels a row's entry or closes a file's details, named for
    /// what it does.
    pub fn cancel_button(
        id: impl Into<ElementId>,
        label: SharedString,
        focus: &FocusHandle,
        theme: GpuiTheme,
        cancel: WindowAction,
        cx: &App,
    ) -> AnyElement {
        let button = GpuiIconButton {
            control: Control::new(id, label, focus),
            icon: "cancel.svg",
            icon_size: GpuiThemeIcon::MEDIUM,
            help: None,
            value: None,
            look: IconButtonLook::Small,
            theme,
        }
        .element(ButtonAction::Press, move |window, cx| cancel(window, cx), cx);
        // The button reaches past its line, so the glyph sits at the row's edge and the line
        // stays as high as its words.
        div().my(-ThemeSpace::LINE).mx(-ThemeSpace::ROW).child(button).into_any_element()
    }

    pub fn element(self, theme: GpuiTheme, direction: TextDirection, cx: &App) -> Div {
        let lead = GpuiThemeIcon { size: ThemeSize::LEAD, weight: FontWeight::NORMAL };
        let icon =
            symbol(self.icon, lead.symbol_size(), theme.color(GpuiThemeColor::TEXT_SECONDARY));
        let queued = self.queued.map(|queued| {
            GpuiThemeTextStyle::FINE.styled_div(true).flex_none().child(shown_text(queued, cx))
        });
        let trail = direction
            .row(div())
            .items_center()
            .gap(ThemeSpace::RELATED)
            .children(queued)
            .child(self.cancel)
            .into_any_element();
        let content =
            div().w_full().min_w_0().flex().flex_col().gap(ThemeSpace::LINE).children(self.content);
        let item = GpuiItem {
            lead: Some(icon.into_any_element()),
            trail: Some(trail),
            ..GpuiItem::new(content.into_any_element())
        }
        .element(theme, direction);
        div()
            .w_full()
            .flex()
            .flex_col()
            .gap(ThemeSpace::COMPACT)
            .px(ThemeSpace::EDGE)
            .py(ThemeSpace::RELATED)
            .child(item)
            .children(self.below)
    }
}

/// One line of a queue row's words, cut at its end.
pub(crate) fn row_line(words: impl Into<SharedString>, cx: &App) -> Div {
    div()
        .w_full()
        .min_w_0()
        .overflow_hidden()
        .whitespace_nowrap()
        .text_ellipsis()
        .child(shown_text(words.into(), cx))
}
