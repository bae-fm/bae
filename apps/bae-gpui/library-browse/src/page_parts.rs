//! What the person page and the work page build alike: their library rows, and the
//! heading over the page following their scroll.

use std::rc::Rc;

use bae_gpui_bae_kit::unless_released::UpdateUnlessReleased;
use bae_gpui_bae_kit::BridgePictureTurn;
use bae_gpui_bae_kit_services::ImageCore;
use bae_gpui_library_kit::{GpuiLibraryRow, LibraryRowFace, LibraryRowPlace, LibraryRowPress};
use gpui::{AnyElement, App, Context, ElementId, ListState, Window};

use crate::LibraryPageServices;

/// What pressing the row `id` does, with the focus the row keeps while frames draw it.
pub(crate) fn row_press<T: 'static>(
    id: &ElementId,
    window: &mut Window,
    cx: &mut Context<T>,
    perform: impl Fn(&mut Window, &mut App) + 'static,
) -> LibraryRowPress {
    let focus = window.use_keyed_state(id.clone(), cx, |_, cx| cx.focus_handle());
    LibraryRowPress { perform: Rc::new(perform), focus: focus.read(cx).clone() }
}

impl<S, H: ImageCore> LibraryPageServices<S, H> {
    /// A row of a page's list, with its picture read.
    pub(crate) fn library_row(
        &self,
        id: ElementId,
        face: LibraryRowFace,
        place: LibraryRowPlace,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let theme = self.pictures.theme().read(cx).theme();
        let strings = self.pictures.strings().clone();
        let images = self.pictures.images().clone();
        let row = GpuiLibraryRow { id, face, place };
        strings.update(cx, |strings, cx| {
            row.load(BridgePictureTurn::Visible, &images, theme, strings, window, cx)
        })
    }
}

/// Call `moved` once each scroll of `list` has ended.
pub(crate) fn follow_scroll<P: 'static>(
    list: &ListState,
    cx: &mut Context<P>,
    moved: fn(&mut P, &mut Context<P>),
) {
    let page = cx.weak_entity();
    list.set_scroll_handler(move |_, window, cx| {
        let page = page.clone();
        // The list is in the middle of its scroll, which it has to finish before it says
        // where it is.
        window.defer(cx, move |_, cx| {
            page.update_unless_released(cx, moved);
        });
    });
}
