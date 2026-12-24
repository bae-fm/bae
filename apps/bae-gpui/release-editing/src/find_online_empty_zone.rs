//! A section with nothing to list.

use bae_gpui_bae_kit::theme::{GpuiThemeTextStyle, ThemeSpace};
use gpui::{div, AnyElement, InteractiveElement, IntoElement, ParentElement, Styled};

/// In the middle, what happened and the one thing to do about it, stacked.
pub(crate) struct FindOnlineEmptyZone;

impl FindOnlineEmptyZone {
    pub(crate) fn element(content: impl IntoIterator<Item = AnyElement>) -> AnyElement {
        GpuiThemeTextStyle::BODY
            .styled_div(true)
            .debug_selector(|| "find-online-empty-zone".into())
            .w_full()
            .flex()
            .flex_col()
            .items_center()
            .gap(ThemeSpace::RELATED)
            .px(ThemeSpace::EDGE)
            .py(ThemeSpace::SECTION)
            .children(content)
            .into_any_element()
    }

    /// A line of the zone's words, centred.
    pub(crate) fn words(words: impl IntoElement) -> AnyElement {
        div().text_center().child(words).into_any_element()
    }
}
