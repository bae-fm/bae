use std::rc::Rc;

use bae_gpui_bae_kit::{
    bridge_words::LocalizedFailure, strings::Strings, theme::GpuiTheme, BridgeError,
};
use bae_gpui_bae_kit_services::PaginatedList;
use bae_gpui_bae_kit_views::{LibraryReadFailure, Presentations, WindowAction};
use gpui::{div, AnyElement, App, Entity, FocusHandle, IntoElement, ParentElement, Styled};

/// The focus of the two buttons a notice of a failed read has.
pub struct ReadFailureFocus {
    pub retry: FocusHandle,
    pub details: FocusHandle,
}

/// The notice of `list`'s first read that failed with `error`, in the place of the view that
/// shows the list. *Retry* reads the list again.
pub fn list_read_failure<Row, Extra, Sections, Mark>(
    id: &'static str,
    list: &Entity<PaginatedList<Row, String, Extra, Sections, Mark>>,
    error: &BridgeError,
    focus: &ReadFailureFocus,
    stack: &Entity<Presentations>,
    strings: &Entity<Strings>,
    theme: GpuiTheme,
    cx: &App,
) -> AnyElement
where
    Row: 'static,
    Extra: 'static,
    Sections: 'static,
    Mark: Clone + PartialEq + 'static,
{
    let notice = error.display_error(strings.read(cx)).map(|error| {
        let list = list.clone();
        let retry: WindowAction = Rc::new(move |_, cx| list.update(cx, |list, cx| list.retry(cx)));
        LibraryReadFailure {
            id,
            error: &error,
            retry: Some((retry, &focus.retry)),
            details_focus: focus.details.clone(),
        }
        .element(stack, strings, theme, cx)
    });
    div().size_full().flex().flex_col().justify_center().children(notice).into_any_element()
}
