use bae_gpui_album_grid::GpuiLibraryHeading;
use bae_gpui_bae_kit::text_direction::TextDirection;
use bae_gpui_components::GpuiBackButton;
use bae_gpui_library_browse::{GpuiLibraryPage, LibraryPagePlace};
use bae_gpui_shots_harness::{BaeShotLook, Scene};
use gpui::{div, px, AnyElement, App, ParentElement, Styled, Window};

use crate::scenes::{component, preview, preview_slot, ComponentDraw};

pub(super) const SCENES: [Scene<ComponentDraw>; 2] = [
    component("gpui.component.library-page.opened-in-place", |window, cx| {
        draw(LibraryPagePlace::InPlace, window, cx)
    }),
    component("gpui.component.library-page.beside-a-list", |window, cx| {
        draw(LibraryPagePlace::BesideList, window, cx)
    }),
];

fn draw(place: LibraryPagePlace, _: &mut Window, cx: &mut App) -> AnyElement {
    let look = BaeShotLook::COMPONENT;
    let theme = look.theme();
    let strings = look.strings();
    let page = GpuiLibraryPage { place, theme, direction: TextDirection::LeftToRight }
        .element(div().p(GpuiLibraryPage::INSET).child(preview_slot("The page", cx)));
    let frame = div().w_full().h(px(360.)).flex();
    let board = match place {
        LibraryPagePlace::InPlace => {
            let back = GpuiBackButton::element(
                "back",
                Some("Low Tide Hours"),
                &cx.focus_handle(),
                theme,
                &strings,
                |_, _| {},
                cx,
            );
            frame.flex_col().child(GpuiLibraryHeading::Back(back).element(theme)).child(page)
        }
        LibraryPagePlace::BesideList => frame
            .child(div().w(px(320.)).flex_none().child(preview_slot("The list", cx)))
            .child(page),
    };
    preview(board)
}
