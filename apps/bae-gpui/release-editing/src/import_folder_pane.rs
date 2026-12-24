//! What the two panes of a folder share: where their line takes the person, and their column.

use std::rc::Rc;

use bae_gpui_bae_kit::theme::ThemeSpace;
use gpui::{
    div, AnyElement, App, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, Window,
};

use crate::{ReportFileManagerError, ShowFolder};

/// What the window does with the folder that has this key.
pub(crate) type FolderKeyAction = Rc<dyn Fn(Vec<u8>, &mut Window, &mut App)>;

/// Where a folder pane's line takes the person.
#[derive(Clone)]
pub struct ImportFolderPlaces {
    /// Shows the folder with this key in the import list.
    pub show_in_queue: FolderKeyAction,
    pub show_folder: ShowFolder,
    pub report: ReportFileManagerError,
}

/// A folder pane's parts, one under another, scrolling up and down.
pub(crate) fn folder_pane(
    id: &'static str,
    parts: impl IntoIterator<Item = AnyElement>,
) -> AnyElement {
    let column = div()
        .w_full()
        .flex()
        .flex_col()
        .gap(ThemeSpace::GROUP)
        .px(ThemeSpace::SECTION)
        .pt(ThemeSpace::SECTION)
        .pb(ThemeSpace::PAGE)
        .children(parts);
    div().id(id).size_full().overflow_y_scroll().child(column).into_any_element()
}
