use std::rc::Rc;

use bae_gpui_bae_kit::{BridgeStandingCredit, BridgeTrackArtistDisplay};
use bae_gpui_release_editing::{
    AlbumArtistFieldLook, AlbumArtistFieldWidth, AlbumArtistPlaceholder, GpuiAlbumArtistField,
};
use bae_gpui_shots_harness::Scene;
use gpui::{div, px, AnyElement, App, AppContext, ParentElement, Styled, Window};

use crate::{
    gpui_people_picker::services,
    gpui_presentations::stack,
    scenes::{component, preview, ComponentDraw},
};
use bae_gpui_fixtures::people_picker::{field, standing_credit};

/// What the field of one row of the preview shows.
#[derive(Clone, Copy)]
enum Shows {
    /// Credits of the field's own, each with whether it adds a person.
    Own(&'static [(&'static str, bool)]),
    AlbumArtist,
    Nothing,
}

const VALUE: AlbumArtistFieldLook = AlbumArtistFieldLook {
    placeholder: AlbumArtistPlaceholder::AlbumArtist,
    width: AlbumArtistFieldWidth::Value,
    secondary: false,
};

/// A track row's field.
const COLUMN: AlbumArtistFieldLook = AlbumArtistFieldLook {
    placeholder: AlbumArtistPlaceholder::Artist,
    width: AlbumArtistFieldWidth::Column,
    secondary: false,
};

const LIBRARY: Shows = Shows::Own(&[("Mara Quill", false)]);

pub(super) const SCENES: [Scene<ComponentDraw>; 9] = [
    component("gpui.component.album-artist-field.library-artist", |w, cx| {
        draw(LIBRARY, VALUE, true, w, cx)
    }),
    component("gpui.component.album-artist-field.new-artist", |w, cx| {
        draw(Shows::Own(&[("Mara Quill", true)]), VALUE, true, w, cx)
    }),
    component("gpui.component.album-artist-field.new-artists", |w, cx| {
        draw(Shows::Own(&[("Mara Quill", false), ("Juno Vale", true)]), VALUE, true, w, cx)
    }),
    component("gpui.component.album-artist-field.no-artist", |w, cx| {
        draw(Shows::Nothing, VALUE, true, w, cx)
    }),
    component("gpui.component.album-artist-field.secondary", |w, cx| {
        draw(LIBRARY, AlbumArtistFieldLook { secondary: true, ..VALUE }, true, w, cx)
    }),
    component("gpui.component.album-artist-field.column", |w, cx| {
        draw(LIBRARY, COLUMN, true, w, cx)
    }),
    component("gpui.component.album-artist-field.inherited", |w, cx| {
        draw(Shows::AlbumArtist, COLUMN, true, w, cx)
    }),
    component("gpui.component.album-artist-field.column-with-no-artist", |w, cx| {
        draw(Shows::Nothing, COLUMN, true, w, cx)
    }),
    component("gpui.component.album-artist-field.turned-off", |w, cx| {
        draw(LIBRARY, VALUE, false, w, cx)
    }),
];

fn draw(
    shows: Shows,
    look: AlbumArtistFieldLook,
    enabled: bool,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let stack = stack(window, cx);
    let artist_field = window.use_keyed_state("album-artist-field", cx, |window, cx| {
        let shown = match shows {
            Shows::Own(credits) => {
                let credits: Vec<BridgeStandingCredit> =
                    credits.iter().map(|(name, new)| standing_credit(name, *new, None)).collect();
                BridgeTrackArtistDisplay::Own { field: field(credits) }
            }
            Shows::AlbumArtist => BridgeTrackArtistDisplay::AlbumArtist,
            Shows::Nothing => BridgeTrackArtistDisplay::Empty,
        };
        let services = services(None, &[], window, cx);
        cx.new(|cx| {
            let field =
                GpuiAlbumArtistField::new(shown, look, services, stack, Rc::new(|_, _, _| ()), cx);
            if enabled {
                field
            } else {
                field.disabled()
            }
        })
    });
    // A track's column is 240 wide in the preview.
    let cell = match look.width {
        AlbumArtistFieldWidth::Column => div().w(px(240.)).flex().flex_col(),
        AlbumArtistFieldWidth::Value => div().flex(),
    };
    preview(cell.child(artist_field.read(cx).clone()))
}
