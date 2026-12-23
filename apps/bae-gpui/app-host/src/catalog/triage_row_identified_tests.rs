//! What a candidate row shows about its release. Which reading a row holds is core's answer;
//! these are about the summary the row makes from it.

use bae_gpui_bae_kit::{BridgeAlbumLine, BridgeCreditLine, BridgeCreditedName};
use bae_gpui_release_editing::ImportReleaseSummary;

use crate::test_strings::english;

fn row_summary(title: &str) -> ImportReleaseSummary {
    let artist = BridgeCreditedName { name: "Artist Name".into(), join: None, link: None };
    let album = BridgeAlbumLine::TitleAndPeople {
        title: title.into(),
        artist_line: BridgeCreditLine { names: vec![artist] },
    };
    ImportReleaseSummary::from_album(&album, &english())
}

#[test]
fn prefilled_row_summarizes_its_draft() {
    let summary = row_summary("Album Title Twelve");
    assert_eq!(summary.title.as_deref(), Some("Album Title Twelve"));
    assert_eq!(summary.artist.as_deref(), Some("Artist Name"));
}

/// The summary names the album and its artist, and nothing about where they came from.
#[test]
fn a_row_read_from_a_record_summarizes_its_draft() {
    let summary = row_summary("Album Title Fifteen");
    assert_eq!(summary.title.as_deref(), Some("Album Title Fifteen"));
    assert_eq!(summary.artist.as_deref(), Some("Artist Name"));
    assert!(summary.pressing.is_none() && summary.source_audio.is_none());
}
