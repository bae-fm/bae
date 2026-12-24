//! The album head's release lines and its artists, as `MacAlbumHeaderLinesTests` states them.

use std::rc::Rc;

use bae_gpui_album_page::{head_artists, release_lines};
use bae_gpui_bae_kit::{
    theme::{GpuiThemeColor, GpuiThemeTextStyle},
    BridgeAlbumHeadDetail, BridgeCreditJoin, BridgeCreditLine, BridgeCreditedName,
    BridgeEditionLabel, BridgeFactTerm, BridgePersonLink,
};
use bae_gpui_bae_kit_store::ReleaseDetail;
use bae_gpui_bae_kit_views::view_work_counter::ViewWorkCounter;
use bae_gpui_fake_core::fake_album_page;
use gpui::{AppContext, Context, Hsla, IntoElement, ParentElement, Render, Window};

use crate::{painted_scene::Painter, stage, test_strings::english};

/// A release with an edition line and a copy line.
fn release() -> ReleaseDetail {
    let mut release = fake_album_page("album", "release").release;
    release.edition_terms = vec![BridgeFactTerm::Labels {
        labels: vec![BridgeEditionLabel {
            name: Some("Harbor Records".into()),
            catalog_numbers: vec!["HR-1042".into()],
        }],
    }];
    release.media_terms = vec![BridgeFactTerm::Year { year: 1992 }];
    release
}

struct Artists(BridgeCreditLine);

impl Render for Artists {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        GpuiThemeTextStyle::HEADING.styled_div(true).child(head_artists(
            &self.0,
            Rc::new(|_, _, _| {}),
            stage::theme(),
            &english(),
        ))
    }
}

#[test]
fn artist_connectors_use_primary_color() {
    let artist = |id: &str, name: &str, join| BridgeCreditedName {
        name: name.into(),
        join,
        link: Some(BridgePersonLink::Artist { id: id.into() }),
    };
    let join = Some(BridgeCreditJoin::Unrecognized { text: " with ".into() });
    let artists = BridgeCreditLine {
        names: vec![artist("a", "Artist A", join), artist("b", "Artist B", None)],
    };
    let painted = Painter::new().paint(|_, cx| cx.new(|_| Artists(artists)));

    let primary = Hsla::from(stage::theme().color(GpuiThemeColor::TEXT_PRIMARY));
    let accent = Hsla::from(stage::theme().accent());
    let drawn = |color| painted.sprites.iter().filter(|sprite| sprite.color == color).count();
    // The connector's four letters, and the two names' fourteen.
    assert_eq!((drawn(primary), drawn(accent)), (4, 14));
    assert_eq!(painted.sprites.len(), 18);
}

#[test]
fn less_shows_none() {
    assert!(release_lines(&release(), BridgeAlbumHeadDetail::Less, &english()).is_empty());
}

#[test]
fn more_shows_edition_then_copy() {
    assert_eq!(
        release_lines(&release(), BridgeAlbumHeadDetail::More, &english()),
        ["Harbor Records HR-1042", "1992"]
    );
}

#[test]
fn more_leaves_out_an_empty_line() {
    let mut release = release();
    release.edition_terms = Vec::new();
    assert_eq!(release_lines(&release, BridgeAlbumHeadDetail::More, &english()), ["1992"]);
}
