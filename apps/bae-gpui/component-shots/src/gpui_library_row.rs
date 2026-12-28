use std::rc::Rc;

use bae_gpui_bae_kit::{BridgeImageRef, BridgeLibraryImageType};
use bae_gpui_library_kit::{
    GpuiLibraryRow, LibraryRowAction, LibraryRowFace, LibraryRowPicture, LibraryRowPlace,
    LibraryRowPress, LibraryRowShown,
};
use bae_gpui_shots_harness::{component_settle, BaeShotLook, Scene};
use gpui::{
    div, point, px, AnyElement, AnyWindowHandle, App, HeadlessAppContext, ParentElement, Styled,
    Window,
};

use crate::scenes::{board_picture, component, preview, ComponentDraw};

const ARTIST: &str = "Mara Quill";
const ALBUM: &str = "Low Tide Hours";

/// Settles the scene with the pointer on its row.
pub(super) fn settle_hovered(
    cx: &mut HeadlessAppContext,
    window: AnyWindowHandle,
) -> gpui::Result<()> {
    component_settle(cx, window)?;
    cx.update_window(window, |_, window, cx| {
        // The preview centers the row vertically.
        window.simulate_mouse_move(point(px(160.), window.viewport_size().height / 2.), cx);
    })
}

pub(super) const SCENES: [Scene<ComponentDraw>; 15] = [
    component("gpui.component.library-row.search-album", |w, cx| {
        draw(album(cx), LibraryRowPlace::List, ALBUM, w, cx)
    }),
    component("gpui.component.library-row.hover", |w, cx| artist(|_| (), ARTIST, w, cx)),
    component("gpui.component.library-row.artist", |w, cx| artist(|_| (), ARTIST, w, cx)),
    component("gpui.component.library-row.selected", |w, cx| {
        artist(|row| row.selected = true, ARTIST, w, cx)
    }),
    component("gpui.component.library-row.loading", |w, cx| {
        let row = GpuiLibraryRow {
            id: "row".into(),
            face: LibraryRowFace::Loading,
            place: LibraryRowPlace::List,
        };
        drawn(row, ARTIST, w, cx)
    }),
    component("gpui.component.library-row.on-a-page-work", |w, cx| {
        work(|_| (), LibraryRowPlace::Page, w, cx)
    }),
    component("gpui.component.library-row.on-a-page-part", |w, cx| {
        work(|_| (), LibraryRowPlace::PagePart, w, cx)
    }),
    component("gpui.component.library-row.on-a-page-hover", |w, cx| {
        work(|_| (), LibraryRowPlace::Page, w, cx)
    }),
    component("gpui.component.library-row.no-picture", |w, cx| {
        artist(|row| row.picture = LibraryRowPicture::Cover(None), ARTIST, w, cx)
    }),
    component("gpui.component.library-row.on-a-page-no-picture", |w, cx| {
        work(|row| row.picture = LibraryRowPicture::Cover(None), LibraryRowPlace::Page, w, cx)
    }),
    component("gpui.component.library-row.chip-after-the-name", |w, cx| {
        artist(|row| row.chip = Some("New".into()), ARTIST, w, cx)
    }),
    component("gpui.component.library-row.ending-in-a-chevron", |w, cx| {
        let pick = LibraryRowAction::Picks(press(cx));
        artist(|row| row.action = pick, ARTIST, w, cx)
    }),
    component("gpui.component.library-row.ending-in-a-remove-button", |w, cx| {
        let remove = LibraryRowAction::Removes(press(cx));
        artist(|row| row.action = remove, ARTIST, w, cx)
    }),
    component("gpui.component.library-row.dropping", |w, cx| {
        let mut row = album(cx);
        row.dropping = true;
        draw(row, LibraryRowPlace::List, ALBUM, w, cx)
    }),
    component("gpui.component.library-row.not-in-the-library", |w, cx| {
        let mut row = album(cx);
        row.not_in_library = true;
        draw(row, LibraryRowPlace::List, ALBUM, w, cx)
    }),
];

fn press(cx: &App) -> LibraryRowPress {
    LibraryRowPress { focus: cx.focus_handle(), perform: Rc::new(|_, _| ()) }
}

/// A row at rest that opens what `title` names, with the picture `art` names.
fn shown(title: &str, subtitle: Option<&str>, art: &str, cx: &App) -> LibraryRowShown {
    let cover = BridgeImageRef {
        id: art.into(),
        version: "1".into(),
        image_type: BridgeLibraryImageType::Cover,
    };
    LibraryRowShown {
        picture: LibraryRowPicture::Cover(Some(cover)),
        title: title.to_owned().into(),
        subtitle: subtitle.map(|subtitle| subtitle.to_owned().into()),
        chip: None,
        action: LibraryRowAction::Opens(press(cx)),
        selected: false,
        dropping: false,
        not_in_library: false,
    }
}

fn album(cx: &App) -> LibraryRowShown {
    shown(ALBUM, Some("Mara Quill (1992)"), ALBUM, cx)
}

fn artist(
    change: impl FnOnce(&mut LibraryRowShown),
    art: &'static str,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let mut row = shown(ARTIST, None, art, cx);
    change(&mut row);
    draw(row, LibraryRowPlace::List, art, window, cx)
}

fn work(
    change: impl FnOnce(&mut LibraryRowShown),
    place: LibraryRowPlace,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    const ART: &str = "Blue Room Sessions";
    let mut row = shown("Low Tide Suite", Some("Ada Lindqvist"), ART, cx);
    change(&mut row);
    draw(row, place, ART, window, cx)
}

fn draw(
    row: LibraryRowShown,
    place: LibraryRowPlace,
    art: &'static str,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let row = GpuiLibraryRow { id: "row".into(), face: LibraryRowFace::Shown(row), place };
    drawn(row, art, window, cx)
}

/// The row with the boards' picture `art` in place of a loaded one.
fn drawn(row: GpuiLibraryRow, art: &'static str, window: &mut Window, cx: &mut App) -> AnyElement {
    let row = row.element(
        BaeShotLook::theme(),
        &BaeShotLook::strings(),
        |_, cover, style, window, cx| {
            let picture = cover.map(|_| board_picture(art, style.side, window, cx));
            style.face(picture, None, cx)
        },
        window,
        cx,
    );
    preview(div().w_full().flex().flex_col().child(row))
}
