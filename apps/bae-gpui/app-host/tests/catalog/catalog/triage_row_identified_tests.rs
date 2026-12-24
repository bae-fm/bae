//! What a candidate row shows about its release. Which reading a row holds is core's answer;
//! these are about the summary the row makes from it.

use bae_gpui_bae_kit::{
    bridge_words::FolderCheckWords, BridgeAlbumLine, BridgeCreditLine, BridgeCreditedName,
    BridgeFolderCheck, BridgeMediumConflict,
};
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
    assert!(summary.draft.is_none());
}

/// Audio no CD holds, at the rate the folder's files state, when they are at hand.
fn not_cd_audio(sample_rate_hz: Option<u32>) -> BridgeFolderCheck {
    BridgeFolderCheck::MediumDisagrees {
        folder: BridgeMediumConflict::NotCdAudio { sample_rate_hz },
    }
}

#[test]
fn every_folder_check_resolves_to_its_own_sentence() {
    let cd_rip = BridgeFolderCheck::MediumDisagrees { folder: BridgeMediumConflict::CdRip };
    let strings = english();
    let lines = [BridgeFolderCheck::SourceTracksUnknown, cd_rip, not_cd_audio(Some(96_000))]
        .map(|check| check.line(&strings).unwrap());

    for line in &lines {
        assert!(!line.is_empty() && !line.starts_with("core."), "{line}");
        assert!(!line.contains(['%', '{']), "every operand is filled in: {line}");
    }
    assert_eq!(lines.iter().collect::<std::collections::HashSet<_>>().len(), lines.len());
}

/// The sentence states the rate, so there is none without it.
#[test]
fn audio_no_cd_holds_needs_its_rate_to_be_stated() {
    let strings = english();
    let stated = not_cd_audio(Some(96_000)).line(&strings).unwrap();
    assert!(stated.contains("96"), "{stated}");
    assert_eq!(not_cd_audio(None).line(&strings), None);
}
