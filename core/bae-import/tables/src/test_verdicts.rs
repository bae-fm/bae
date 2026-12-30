//! Verdicts a test stores on a scanned candidate without running
//! identification, for the tests of this crate and the crates above it.

use crate::{AnswerPictures, ImportTables, NewImportCandidateVerdict};
use bae_import_base::folder_scanner::FolderCandidate;

/// Store on `candidate` the verdict of a run that found one MusicBrainz
/// release, `release_id` of the release group `group_id`, and picked none.
pub async fn store_found_verdict(
    tables: &ImportTables,
    candidate: &FolderCandidate,
    release_id: &str,
    group_id: &str,
) {
    store_found_releases(tables, candidate, vec![found_release(release_id, group_id)]).await;
}

/// The MusicBrainz release `release_id` of the release group `group_id`, as a
/// lookup finds it.
pub fn found_release(release_id: &str, group_id: &str) -> bae_catalogs::search::MetadataResult {
    bae_catalogs::search::MetadataResult {
        source: bae_catalogs::catalog::LookupCatalog::MusicBrainz,
        release_id: release_id.to_string(),
        title: "Album".to_string(),
        artist: Some(bae_types::credits::CreditLine::of_name("Artist")),
        year: None,
        labels: Vec::new(),
        area: None,
        status: None,
        packaging: None,
        discogs_details: Vec::new(),
        barcodes: Vec::new(),
        media: bae_types::pressing::StatedMedia::Undescribed,
        links: Vec::new(),
        cover_art: None,
        source_group_id: Some(group_id.to_string()),
        album_links: bae_catalogs::album_links::AlbumLinks::NotAsked,
        source_tracks: None,
        document_failure: None,
        album_first_year: None,
        track_titles: Vec::new(),
        notes: Vec::new(),
    }
}

/// [`found_release`], released in `year`.
pub fn found_release_of_year(
    release_id: &str,
    group_id: &str,
    year: i32,
) -> bae_catalogs::search::MetadataResult {
    bae_catalogs::search::MetadataResult { year: Some(year), ..found_release(release_id, group_id) }
}

/// Store on `candidate` the verdict of a run that found each of `matches` as a
/// pressing row of its own, and picked none.
pub async fn store_found_releases(
    tables: &ImportTables,
    candidate: &FolderCandidate,
    matches: Vec<bae_catalogs::search::MetadataResult>,
) {
    let pressings = (0..matches.len() as u32).collect();
    let verdict = bae_identify::TerminalVerdict::Found {
        findings: bae_identify::Findings {
            matches,
            pressings,
            narrowed_out: bae_identify::NarrowedOut::default(),
            medium_conflict: None,
            named_notes: Vec::new(),
        },
        track_count: candidate.files.track_count(),
        ledger: None,
    };
    let stored = tables
        .store_verdict(
            &NewImportCandidateVerdict {
                content_hash: candidate.files.content_hash(),
                file_edit_revision: candidate.file_edit_revision,
                candidate_key: candidate.key(),
                verdict,
                signals: bae_identify::signals::SettledSignals::of(
                    bae_identify::signals::Signals {
                        pane: bae_identify::signals::PaneSignals {
                            origin: bae_catalogs::AudioOrigin::default(),
                            disc_id: bae_identify::signals::DiscIdSignal::Absent,
                            barcode: bae_identify::signals::BarcodeSignal::Absent,
                            text: bae_identify::signals::TextSignal::Settled {
                                catalogs: Vec::new(),
                                free_text: Vec::new(),
                            },
                            isrcs: Vec::new(),
                            track_titles: Vec::new(),
                        },
                        text_pool: Vec::new(),
                    },
                )
                .expect("no signal is still scanning"),
                pick: None,
                releases: Vec::new(),
                pictures: AnswerPictures::Read,
            },
            &coven::UuidIds,
        )
        .await
        .expect("the verdict's write runs");
    assert!(stored, "the verdict lands on the scanned candidate");
}

/// The MusicBrainz release `release_id` as a fetch of its documents reads it.
pub fn fetched_release(release_id: &str) -> bae_catalogs::source_release::SourceRelease {
    bae_catalogs::payloads::ReleasePayloads::for_test(
        bae_catalogs::records::LookupRef::new(
            bae_catalogs::catalog::LookupCatalog::MusicBrainz,
            release_id,
        ),
        serde_json::json!({
            "id": release_id,
            "title": "Album",
            "artist-credit": [{ "name": "Artist" }],
            "media": [],
            "cover-art-archive": { "front": false, "darkened": false }
        })
        .to_string(),
        Vec::new(),
    )
    .extract()
    .unwrap()
}
