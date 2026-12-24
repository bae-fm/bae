//! A found folder as each of its reads answers it, and the track rows of its draft.

use bae_gpui_bae_kit::{
    BridgeCandidateCards, BridgeCandidateDraftSummary, BridgeCandidateImages,
    BridgeCandidateRuntimeSnapshot, BridgeCandidateTracks, BridgeDurationClock, BridgeFileAudition,
    BridgeFileVersion, BridgeIdentifyState, BridgeImportCandidateHead, BridgeMappingImage,
    BridgeMetadataPresentation, BridgePreviewTarget, BridgeRawTrackEdit, BridgeSearchCards,
    BridgeSearchHead, BridgeSearchSources, BridgeShownIdentifyState, BridgeTrackArtistDisplay,
    BridgeTrackAudition, BridgeTrackPersonAssignments, BridgeTrackSide, BridgeTrackSource,
    BridgeTrackTableRow, BridgeTrackTableRun, BridgeTrackTableSide,
};
use bae_gpui_fake_core::{FakeCandidateSearch, FakeImportCandidateQueries};
use bae_gpui_fixtures::pressings;

use crate::import_fixtures::{candidate_head, candidate_summary};

/// The two folders the tests select between.
pub const FIRST: &[u8] = b"first";
pub const SECOND: &[u8] = b"second";

/// The folder's one picture file.
pub fn picture_of(key: &[u8]) -> BridgeFileVersion {
    BridgeFileVersion { path: key.to_vec(), size: 1, modified_at_ns: 0 }
}

/// One folder as each of its reads answers it.
pub struct Reads {
    pub head: BridgeImportCandidateHead,
    pub summary: Option<BridgeCandidateDraftSummary>,
    pub tracks: Option<BridgeCandidateTracks>,
    pub images: Option<BridgeCandidateImages>,
    /// Whether the pane opens on Find online, which then reads the folder's matches.
    pub finds: bool,
}

impl Reads {
    /// A draft of two tracks beside one picture, whose pane opens where `opens_on` says.
    pub fn draft(key: &[u8], title: &str, opens_on: BridgeMetadataPresentation) -> Self {
        let picture = BridgeMappingImage {
            file_id: "cover.jpg".into(),
            name: "cover.jpg".into(),
            file: picture_of(key),
        };
        Self {
            finds: matches!(opens_on, BridgeMetadataPresentation::FindOnline),
            head: candidate_head(key, "audio", opens_on),
            summary: Some(candidate_summary(title, "1987")),
            tracks: Some(BridgeCandidateTracks {
                sides: one_side(vec![track_row(1), track_row(2)]),
            }),
            // A pane that opens on Find online shows no picture.
            images: (!matches!(opens_on, BridgeMetadataPresentation::FindOnline))
                .then(|| BridgeCandidateImages { images: vec![picture] }),
        }
    }

    /// Answers each of the folder's reads through `candidates` but the one of its left out
    /// audio.
    pub fn answer_all_but_left_out(self, candidates: &FakeImportCandidateQueries) {
        let key = self.head.candidate.candidate_key.clone();
        candidates.head.answer(key.clone(), Some(self.head));
        candidates.summary.answer(key.clone(), self.summary);
        candidates.album_artists.answer(key.clone(), None);
        candidates.tracks.answer(key.clone(), self.tracks);
        candidates.files.answer(key.clone(), None);
        candidates.images.answer(key.clone(), self.images);
        candidates.filed_album.answer(key, None);
    }
}

/// Owes what Find online reads of the folder once it opens: one album of two pressings.
pub fn owe_identify(identify: &FakeCandidateSearch) {
    let second = pressings::Listed { id: "hr-1043", catalog: "HR-1043", ..pressings::cd() };
    let rows = vec![pressings::pressing(pressings::cd()), pressings::pressing(second)];
    let groups = vec![pressings::low_tide_hours(&["Low Tide Hours"], rows)];
    let state = BridgeIdentifyState::Found {
        run: None,
        track_count: 2,
        narrowed_out_count: 0,
        folder_check: None,
        offers_shared_album: false,
    };
    identify.owe_runtime(BridgeCandidateRuntimeSnapshot {
        identify_state: BridgeShownIdentifyState::State { state },
        has_groups: true,
    });
    identify.owe_cards(BridgeCandidateCards { groups });
    identify.owe_search_head(BridgeSearchHead { typed: None, signals: None });
    identify.owe_search_sources(BridgeSearchSources { sources: Vec::new() });
    identify.owe_search_cards(BridgeSearchCards { groups: Vec::new() });
}

/// Track `number` of a release, on a file of its own that a folder's row plays.
pub fn track_row(number: u32) -> BridgeTrackTableRow {
    let file = format!("track-{number}.flac");
    BridgeTrackTableRow {
        track: BridgeRawTrackEdit {
            id: format!("track-{number}"),
            title: format!("Track Title {number}"),
            person_assignments: BridgeTrackPersonAssignments::AlbumPeople,
            file: None,
        },
        source: BridgeTrackSource::File { name: file.clone() },
        audition: preview(&file, false),
        position: number.to_string(),
        length: BridgeDurationClock { negative: false, hours: None, minutes: 3, seconds: 0 },
        listed_length: None,
        artist: BridgeTrackArtistDisplay::AlbumArtist,
        artist_editable: true,
    }
}

pub fn preview(file: &str, previewing: bool) -> BridgeTrackAudition {
    let target = BridgePreviewTarget {
        path: file.as_bytes().to_vec(),
        name: file.into(),
        start_sample: 0,
        end_sample: None,
    };
    BridgeTrackAudition::Preview { audition: BridgeFileAudition { target, previewing } }
}

/// The rows as the tracks of a release with one side.
pub fn one_side(rows: Vec<BridgeTrackTableRow>) -> Vec<BridgeTrackTableSide> {
    let runs = rows.into_iter().map(|row| BridgeTrackTableRun::Track { row }).collect();
    vec![BridgeTrackTableSide { side: BridgeTrackSide::Flat, runs }]
}
