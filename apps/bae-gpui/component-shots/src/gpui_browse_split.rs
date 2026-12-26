use bae_gpui_bae_kit::{text_direction::TextDirection, theme::ThemeSpace};
use bae_gpui_library_browse::{GpuiBrowseSplit, GpuiLibraryPage, LibraryPagePlace};
use bae_gpui_shots_harness::{BaeShotLook, Scene};
use gpui::{div, px, AnyElement, App, ParentElement, Styled, Window};

use crate::scenes::{component, preview, preview_slot, ComponentDraw};

pub(super) const SCENES: [Scene<ComponentDraw>; 1] =
    [component("gpui.component.browse-split.default", draw)];

/// The preview's slots stand for the list and the page, inset as each insets itself. The list
/// stands on the window's background.
fn draw(_: &mut Window, cx: &mut App) -> AnyElement {
    let theme = BaeShotLook::COMPONENT.theme();
    let list = div()
        .size_full()
        .bg(theme.surfaces().background)
        .px(ThemeSpace::RELATED)
        .py(ThemeSpace::INLINE)
        .child(preview_slot("List", cx));
    let page = GpuiLibraryPage {
        place: LibraryPagePlace::BesideList,
        theme,
        direction: TextDirection::LeftToRight,
    }
    .element(div().p(GpuiLibraryPage::INSET).child(preview_slot("Page", cx)));
    let split = GpuiBrowseSplit { full_width: false }.element(list, page);
    preview(div().w_full().h(px(360.)).child(split))
}
