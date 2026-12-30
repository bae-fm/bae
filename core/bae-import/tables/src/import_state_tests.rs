//! The folder decisions as the store keeps them, and the candidate-state
//! fixtures the import tables' tests share.

use crate::tests::*;
use crate::{AnswerPictures, NewImportCandidateVerdict};
use bae_catalogs::catalog::LookupCatalog;
use bae_catalogs::credits::ArtistCredit;
use bae_catalogs::search::MetadataResult;
use bae_identify::signals::{
    BarcodeSignal, DiscIdSignal, PaneSignals, SettledSignals, Signals, TextSignal,
};
use bae_identify::{
    DiscIdStepView, Findings, IdentifyRunView, LookupView, NarrowedOut, TerminalVerdict,
};
use bae_import_base::folder_scanner::CategorizedFiles;
use bae_import_base::watched_path::host_root;
use bae_import_base::AudioFile;
use bae_import_base::PersonAssignment;
use bae_import_base::RawPressingEdit;
use bae_import_base::RawReleaseEdit;
use bae_import_base::RawTrackEdit;
use bae_import_base::TrackPersonAssignments;
use bae_records::DbPerson;
use bae_store::test_fixtures::empty_db;
use bae_store::test_fixtures::fixed_now;
use bae_store::Store;
use bae_store::WriteStatements as _;
use bae_util::test_files::TestFolder;
use std::path::Path;
use std::path::PathBuf;

/// The candidate as a caller reads it back after a fixture stored it: no file
/// decisions edited yet, and whatever metadata revision the caller just
/// observed. Tests that deliberately submit a stale or advanced
/// `file_edit_revision` write the record out in full instead.
pub fn as_read(content_hash: &str, metadata_revision: u64) -> crate::preparations::CandidateAsRead {
    crate::preparations::CandidateAsRead {
        content_hash: content_hash.to_string(),
        file_edit_revision: 0,
        metadata_revision,
    }
}

/// The stored cover of the candidate `content_hash`, as a pick reads it
/// before it fetches its picture.
pub async fn cover_as_read(
    tables: &crate::ImportTables,
    content_hash: &str,
) -> crate::preparations::CoverAsRead {
    let read = tables
        .load_candidate_preparation(content_hash)
        .await
        .unwrap()
        .expect("the candidate has a stored preparation");
    let stored = crate::preparations::stored_of(read).expect("the candidate is not imported");
    crate::preparations::CoverAsRead::of(&stored, stored.preparation.file_edits.revision)
}

/// The stored draft and the metadata revision it stands at: what a file
/// decision that reshapes no track lays over the folder.
pub async fn current_draft(
    db: &Store,
    content_hash: &str,
) -> (u64, bae_import_base::CandidateDraft) {
    let tables = crate::ImportTables::new(db.clone());
    let preparation = tables
        .load_candidate_preparation(content_hash)
        .await
        .unwrap()
        .and_then(crate::CandidatePreparationRead::stored)
        .expect("the candidate has a stored preparation");
    (preparation.metadata_revision, preparation.metadata.draft)
}

/// The sample verdict's ledger: a disc ID read off a rip log that named its
/// release.
pub fn sample_ledger() -> IdentifyRunView {
    IdentifyRunView {
        providers: vec![LookupCatalog::MusicBrainz],
        disc_id: DiscIdStepView::Read {
            discs: vec![bae_identify::DiscIdRow {
                disc_id: "disc-1".to_string(),
                lookup: LookupView::Found {
                    count: 1,
                    groups: (bae_identify::release_group::group_results(
                        bae_identify::release_group::unranked(vec![sample_match()]),
                        None,
                    )),
                },
            }],
        },
        barcode: bae_identify::BarcodeStepView::Absent,
        catalog: bae_identify::CatalogStepView::NoneFound,
        isrc: bae_identify::IsrcStepView::Absent,
        search: bae_identify::SearchStepView::NotNeeded,
        artwork_image: None,
    }
}

pub fn sample_match() -> MetadataResult {
    MetadataResult {
        source: LookupCatalog::MusicBrainz,
        release_id: "rel-1".to_string(),
        title: "Album".to_string(),
        artist: Some(bae_types::credits::CreditLine::of_name("Artist")),
        year: Some(1999),
        labels: vec![bae_types::pressing::ReleaseLabel::of(Some("Label"), Some("CAT-1"))],
        area: Some(bae_types::pressing::area("US")),
        status: None,
        packaging: None,
        discogs_details: Vec::new(),
        barcodes: Vec::new(),
        media: bae_types::pressing::StatedMedia::PerMedium(vec![Some(
            bae_types::pressing::Medium::Cd,
        )]),
        links: Vec::new(),
        cover_art: None,
        source_group_id: Some("group-1".to_string()),
        album_links: bae_catalogs::album_links::AlbumLinks::NotAsked,
        source_tracks: Some(bae_catalogs::search::SourceTracks::Listed { count: 2 }),
        document_failure: None,
        // No catalog release of it is stored, so a stored verdict reads none.
        album_first_year: None,
        track_titles: Vec::new(),
        notes: Vec::new(),
    }
}

pub fn sample_verdict() -> TerminalVerdict {
    TerminalVerdict::Found {
        findings: sample_findings(),
        track_count: 11,
        ledger: Some(sample_ledger()),
    }
}

/// The sample release as `source`'s record `release_id`.
pub(crate) fn release_on(
    source: bae_catalogs::catalog::LookupCatalog,
    release_id: &str,
) -> MetadataResult {
    MetadataResult {
        source,
        release_id: release_id.to_string(),
        source_group_id: Some(format!("group-{release_id}")),
        ..sample_match()
    }
}

/// A failed run's verdict whose ledger holds a cell of each kind: found, no
/// match, failed and not asked, with values left out, catalog numbers offered
/// and ISRCs. Its lookups found a release the run offers from each catalog, one
/// that agreement set aside, and one listed in neither.
pub fn every_cell_verdict() -> TerminalVerdict {
    use bae_catalogs::LookupFailure;
    use bae_identify::{
        BarcodeStepView, CatalogCandidateView, CatalogStepView, DiscIdRow, IsrcStepView,
        NotAskedReason, ProviderCell, SearchStepView, SignalValueRow,
    };

    let offered = release_on(LookupCatalog::MusicBrainz, "rel-offered");
    let catalogued = release_on(LookupCatalog::Discogs, "42");
    let set_aside = release_on(LookupCatalog::MusicBrainz, "rel-set-aside");
    let ruled_out = MetadataResult {
        source_tracks: Some(bae_catalogs::search::SourceTracks::Listed { count: 9 }),
        ..release_on(LookupCatalog::MusicBrainz, "rel-ruled-out")
    };
    let found = |releases: &[&MetadataResult]| {
        LookupView::answered(&releases.iter().map(|release| (*release).clone()).collect())
    };
    let left_out = LookupView::NotAsked { reason: NotAskedReason::LeftOut };
    let cell = |source, lookup| ProviderCell { source, lookup };
    let ledger = IdentifyRunView {
        providers: vec![LookupCatalog::MusicBrainz, LookupCatalog::Discogs],
        disc_id: DiscIdStepView::Read {
            discs: vec![
                DiscIdRow { disc_id: "disc-1".to_string(), lookup: found(&[&offered, &set_aside]) },
                DiscIdRow {
                    disc_id: "disc-2".to_string(),
                    lookup: LookupView::Failed { failure: LookupFailure::Timeout },
                },
            ],
        },
        barcode: BarcodeStepView::Rows {
            scanning: false,
            rows: vec![
                SignalValueRow {
                    value: "012345678905".to_string(),
                    excluded: false,
                    cells: vec![
                        cell(LookupCatalog::MusicBrainz, found(&[&ruled_out, &offered])),
                        cell(
                            LookupCatalog::Discogs,
                            LookupView::Failed {
                                failure: LookupFailure::Provider { status: Some(503) },
                            },
                        ),
                    ],
                },
                SignalValueRow {
                    value: "5051961234567".to_string(),
                    excluded: true,
                    cells: vec![
                        cell(LookupCatalog::MusicBrainz, left_out.clone()),
                        cell(LookupCatalog::Discogs, left_out.clone()),
                    ],
                },
            ],
        },
        catalog: CatalogStepView::Numbers {
            scanning: false,
            rows: vec![
                SignalValueRow {
                    value: "CAT-1".to_string(),
                    excluded: false,
                    cells: vec![
                        cell(LookupCatalog::MusicBrainz, LookupView::NoMatch),
                        cell(LookupCatalog::Discogs, found(&[&catalogued])),
                    ],
                },
                SignalValueRow {
                    value: "CAT-2".to_string(),
                    excluded: true,
                    cells: vec![
                        cell(LookupCatalog::MusicBrainz, left_out.clone()),
                        cell(LookupCatalog::Discogs, left_out),
                    ],
                },
            ],
            candidates: vec![
                CatalogCandidateView { value: "CAT-9".to_string() },
                CatalogCandidateView { value: "CAT-10".to_string() },
            ],
            candidate_count: 2,
        },
        isrc: IsrcStepView::Read {
            shown: "USAAA0000001".to_string(),
            more_count: 2,
            isrcs: vec![
                "USAAA0000001".to_string(),
                "USAAA0000002".to_string(),
                "USAAA0000003".to_string(),
            ],
            lookup: LookupView::NotAsked { reason: NotAskedReason::NoCatalog },
        },
        search: SearchStepView::NotNeeded,
        artwork_image: None,
    };
    TerminalVerdict::Failed {
        failures: vec![bae_identify::IdentifyFailure::DiscId(LookupFailure::Timeout)],
        findings: Findings {
            matches: vec![offered.clone(), catalogued.clone()],
            pressings: vec![0, 1],
            narrowed_out: NarrowedOut { matches: vec![set_aside.clone()], pressings: vec![0] },
            medium_conflict: None,
            named_notes: Vec::new(),
        },
        track_count: 11,
        ledger: Some(ledger),
    }
}

pub fn sample_findings() -> Findings {
    Findings {
        matches: vec![sample_match()],
        pressings: vec![0],
        narrowed_out: NarrowedOut::default(),
        medium_conflict: None,
        named_notes: vec![bae_identify::NamedNote {
            release: bae_catalogs::records::LookupRef::new(LookupCatalog::MusicBrainz, "rel-1"),
            note: "Pressed By Plant Name".to_string(),
        }],
    }
}

/// `signals`, none of them still scanning, as a verdict's write takes them.
pub(crate) fn settled(signals: Signals) -> SettledSignals {
    SettledSignals::of(signals).expect("no signal is still scanning")
}

/// `signals` with `text_pool` as the candidate's text.
#[cfg(test)]
pub(crate) fn with_text_pool(
    signals: SettledSignals,
    text_pool: Vec<bae_identify::signals::TextLine>,
) -> SettledSignals {
    settled(Signals { text_pool, ..signals.into_signals() })
}

/// Settled signals with nothing found.
pub fn sample_signals() -> SettledSignals {
    settled(bae_identify::signals::Signals {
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
    })
}

/// The row with a draft picking `release_id`, as a run that settled on it
/// writes.
pub fn concluding(
    mut row: NewImportCandidateVerdict,
    release_id: &str,
) -> NewImportCandidateVerdict {
    row.pick = Some(crate::VerdictPick {
        link: release_link(release_id),
        metadata: bae_import_base::CandidateMetadataDraft {
            draft: candidate_draft("", ""),
            provenance: Some(release_pick(release_id)),
            cover: None,
        },
        covers: Vec::new(),
    });
    row
}

pub fn new_candidate_row(
    content_hash: &str,
    folder_path: &Path,
    verdict: &TerminalVerdict,
) -> NewImportCandidateVerdict {
    NewImportCandidateVerdict {
        content_hash: content_hash.to_string(),
        file_edit_revision: 0,
        candidate_key: bae_import_base::CandidateKey::folder(folder_path),
        verdict: verdict.clone(),
        signals: sample_signals(),
        pick: None,
        releases: Vec::new(),
        pictures: AnswerPictures::Read,
    }
}

/// Store MusicBrainz release `release_id` as the setup of a write that names
/// it, which then finds it stored.
pub async fn fetched(db: &Store, release_id: &str) {
    let tables = crate::ImportTables::new(db.clone());
    tables.save_source_release(&crate::test_verdicts::fetched_release(release_id)).await.unwrap();
}

pub fn release_link(release_id: &str) -> bae_identify::PressingLink {
    bae_identify::PressingLink {
        record: bae_catalogs::records::LookupRef::new(
            bae_catalogs::catalog::LookupCatalog::MusicBrainz,
            release_id.to_string(),
        ),
        partners: vec![],
    }
}

pub fn release_pick(release_id: &str) -> bae_import_base::MetadataProvenance {
    bae_import_base::MetadataProvenance::ExternalRelease {
        record: bae_catalogs::records::LookupRef::new(
            bae_catalogs::catalog::LookupCatalog::MusicBrainz,
            release_id.to_string(),
        ),
    }
}

pub fn pane_candidate() -> CategorizedFiles {
    track_files_candidate(&[("01 Track.flac", 111), ("CDImage.flac", 222)])
}

pub(crate) fn pane_candidate_path() -> PathBuf {
    host_root("/music").join("Album")
}

pub fn pane_candidate_key() -> bae_import_base::CandidateKey {
    bae_import_base::CandidateKey::folder(&pane_candidate_path())
}

pub(crate) fn settled_signals() -> SettledSignals {
    settled(Signals {
        pane: PaneSignals {
            origin: bae_catalogs::AudioOrigin::default(),
            disc_id: DiscIdSignal::Absent,
            barcode: BarcodeSignal::Absent,
            text: TextSignal::Settled { catalogs: Vec::new(), free_text: Vec::new() },
            isrcs: Vec::new(),
            track_titles: Vec::new(),
        },
        text_pool: Vec::new(),
    })
}

/// Store a verdict for `hash` carrying `signals`, and say whether it landed.
pub async fn store_verdict_with_signals(db: &Store, hash: &str, signals: SettledSignals) -> bool {
    crate::ImportTables::new(db.clone())
        .store_verdict(
            &NewImportCandidateVerdict {
                content_hash: hash.to_string(),
                file_edit_revision: 0,
                candidate_key: pane_candidate_key(),
                verdict: sample_verdict(),
                signals,
                pick: None,
                releases: Vec::new(),
                pictures: AnswerPictures::Read,
            },
            &coven::UuidIds,
        )
        .await
        .unwrap()
}

/// A credit to `name` that names no catalog's artist.
pub fn credit_named(name: &str) -> PersonAssignment {
    PersonAssignment::Credit {
        credit: ArtistCredit {
            credited_as: None,
            name: name.to_string(),
            sort_name: None,
            musicbrainz_artist_id: None,
            discogs_artist_id: None,
        },
    }
}

pub fn existing_person() -> DbPerson {
    DbPerson {
        id: bae_util::test_ids::test_uuid("library-artist"),
        name: "Library Artist".to_string(),
        sort_name: Some("Artist, Library".to_string()),
        discogs_artist_id: Some("discogs-library".to_string()),
        musicbrainz_artist_id: Some("mb-library".to_string()),
        created_at: fixed_now(),
    }
}

/// The candidate the pane controls address, as a scan of `root` reads it:
/// one track and a `cover.jpg` beside it.
pub(crate) fn pane_candidate_item(root: &Path) -> bae_import_base::folder_scanner::ScanItem {
    let mut item = scanned_candidate(root, "Album");
    let bae_import_base::folder_scanner::ScanItem::Valid(candidate) = &mut item else {
        unreachable!("the fixture creates a valid candidate")
    };
    candidate.files.files.push(bae_import_base::folder_scanner::CandidateFile {
        file: bae_import_base::folder_scanner::ScannedFile::new(
            PathBuf::from("cover.jpg"),
            "cover.jpg".to_string(),
            456,
            1,
        ),
        role: bae_import_base::folder_scanner::FileRole::Artwork,
    });
    item
}

/// [`pane_candidate_item`] stored by a scan of `/music`.
pub async fn stored_pane_candidate(db: &Store) -> (CategorizedFiles, String) {
    let tables = crate::ImportTables::new(db.clone());
    let root = host_root("/music");
    let item = pane_candidate_item(&root);
    let bae_import_base::folder_scanner::ScanItem::Valid(candidate) = &item else {
        unreachable!("the fixture creates a valid candidate")
    };
    let files = candidate.files.clone();
    let hash = files.content_hash();
    tables.add_watched_import_folder(&root).await.unwrap();
    let generation =
        tables.begin_folder_scan(&root, bae_import_base::VolumeKind::Local).await.unwrap();
    tables
        .save_folder_scan_item(&root, generation, &item)
        .await
        .unwrap()
        .expect("the current scan accepts the candidate");
    (files, hash)
}

pub async fn store_candidate_state(
    db: &Store,
    files: &CategorizedFiles,
    folder_path: &Path,
) -> String {
    let tables = crate::ImportTables::new(db.clone());
    let root = folder_path.parent().expect("the candidate fixture has a watched root");
    let name = folder_path
        .file_name()
        .expect("the candidate fixture has a folder name")
        .to_str()
        .expect("the candidate fixture's folder name is text");
    let item = bae_import_base::folder_scanner::ScanItem::Valid(candidate_with(
        root,
        name,
        files.clone(),
        bae_import_base::folder_scanner::ReleaseFileScope::Direct,
    ));
    let hash = files.content_hash();
    tables.add_watched_import_folder(root).await.unwrap();
    let generation =
        tables.begin_folder_scan(root, bae_import_base::VolumeKind::Local).await.unwrap();
    tables
        .save_folder_scan_item(root, generation, &item)
        .await
        .unwrap()
        .expect("the current scan accepts the candidate");
    hash
}

/// `metadata_draft` as a candidate stores it.
pub fn candidate_draft(title: &str, artist: &str) -> bae_import_base::CandidateDraft {
    bae_import_base::pane::draft_of_edit(metadata_draft(title, artist))
}

/// A draft titled `title` whose release and track name roles, and whose track
/// performs a part of a work.
pub fn draft_with_roles_and_works(title: &str) -> bae_import_base::CandidateDraft {
    let credit = |name: &str, discogs: Option<&str>| bae_catalogs::credits::ArtistCredit {
        credited_as: Some(format!("{name} Printed")),
        name: name.to_string(),
        sort_name: None,
        musicbrainz_artist_id: None,
        discogs_artist_id: discogs.map(str::to_string),
    };
    let mut draft = candidate_draft(title, "Artist Name");
    draft.tracks[0].stated_length_ms = Some(181_000);
    draft.tracks[0].roles = vec![bae_catalogs::credits::CreditedRole {
        artist: credit("Role Artist", Some("role-artist")),
        source: bae_catalogs::catalog::Catalog::Discogs,
        role: bae_types::credit_role::CreditedAs::of(
            bae_types::credit_role::CreditRoleKind::Writer,
        ),
    }];
    draft.tracks[0].works = vec!["mb-work-child".to_string()];
    draft.release_roles = vec![bae_catalogs::credits::CreditedRole {
        artist: credit("Release Composer", None),
        source: bae_catalogs::catalog::Catalog::Discogs,
        role: bae_types::credit_role::CreditedAs {
            role: bae_types::credit_role::CreditRole::Performer(Some(
                bae_types::credit_role::part::Part::Words("bass guitar".to_string()),
            )),
            qualifiers: vec![bae_types::credit_role::RoleQualifier::Kind(
                bae_types::credit_role::QualifierKind::Guest,
            )],
        },
    }];
    draft.works = bae_catalogs::works::WorkGraph {
        works: vec![
            bae_catalogs::works::GraphWork {
                musicbrainz_work_id: "mb-work-child".to_string(),
                title: "Movement".to_string(),
                disambiguation: None,
                work_type: Some("Song".to_string()),
                credits: vec![bae_catalogs::works::WorkCredit {
                    artist: credit("Composer Name", None),
                    role: bae_types::credit_role::CreditedAs {
                        role: bae_types::credit_role::CreditRole::Kind(
                            bae_types::credit_role::CreditRoleKind::Arranger,
                        ),
                        qualifiers: vec![bae_types::credit_role::RoleQualifier::Stated(
                            "lead vocals".to_string(),
                        )],
                    },
                }],
            },
            bae_catalogs::works::GraphWork {
                musicbrainz_work_id: "mb-work-parent".to_string(),
                title: "Suite".to_string(),
                disambiguation: Some("whole".to_string()),
                work_type: None,
                credits: Vec::new(),
            },
        ],
        parts: vec![bae_catalogs::works::WorkPart {
            parent: "mb-work-parent".to_string(),
            child: "mb-work-child".to_string(),
        }],
    };
    draft
}

pub fn metadata_draft(title: &str, artist: &str) -> RawReleaseEdit {
    RawReleaseEdit {
        album_title: title.to_string(),
        album_person_assignments: if artist.is_empty() {
            Vec::new()
        } else {
            vec![bae_import_base::Credited::plain(credit_named(artist))]
        },
        album_year: String::new(),
        pressing: RawPressingEdit {
            year: String::new(),
            labels: Vec::new(),
            facts: Default::default(),
            barcodes: Vec::new(),
        },
        tracks: vec![RawTrackEdit {
            id: "candidate-track-0".to_string(),
            title: "Track title".to_string(),
            person_assignments: TrackPersonAssignments::AlbumPeople,
            file: Some(AudioFile::Standalone { file_id: "01 Track.flac".into() }),
        }],
    }
}

/// A twelve-track sheet written against a WAV, the FLAC it was encoded to,
/// and the rip log.
pub fn walkthrough_folder() -> TestFolder {
    let tmp = TestFolder::new();
    let fixtures = bae_import_base::test_fixtures::fixtures_dir();
    tmp.copy_fixture(
        bae_audio::test_fixtures::cue_flac_dir().join("Test Album.flac"),
        tmp.path().join("cd.flac"),
    );
    tmp.copy_fixture(fixtures.join("logs/test_album.log"), tmp.path().join("rip.log"));
    let mut cue =
        String::from("PERFORMER \"Test Artist\"\nTITLE \"Album\"\nFILE \"cd.wav\" WAVE\n");
    for track in 1..=12 {
        cue.push_str(&format!(
            "  TRACK {track:02} AUDIO\n    TITLE \"Track {track:02}\"\n    INDEX 01 00:{:02}:00\n",
            track - 1,
        ));
    }
    tmp.write("cd.cue", cue);
    tmp
}

/// Store `verdict` for a fresh candidate and read it back, with the
/// listing of each match row in position order.
#[cfg(test)]
pub async fn stored_and_read(verdict: &TerminalVerdict) -> (TerminalVerdict, Vec<String>) {
    let (db, hash, _tmp) = stored_verdict(verdict).await;
    let tables = crate::ImportTables::new(db.clone());
    let loaded = tables.load_import_candidate_states().await.unwrap();
    let read =
        loaded[&hash].identify.as_ref().expect("a stored verdict reads back").verdict.clone();
    let listings = db
        .read(move |sql| {
            Ok(bae_store::statement_rows(
                &sql,
                &super::import_state::test_reads::VerdictMatchesParams { content_hash: hash },
            )?
            .into_iter()
            .map(|found| format!("{} {}", found.release_id, found.listing))
            .collect())
        })
        .await
        .unwrap();
    (read, listings)
}

/// A library holding one candidate's `verdict`, as the verdict write stores
/// it: the library, the candidate's content hash and the directory the
/// library lives in.
pub async fn stored_verdict(
    verdict: &TerminalVerdict,
) -> (Store, String, bae_util::test_files::TestFolder) {
    let (db, tmp) = empty_db(crate::TEST_SCHEMA).await;
    let candidate =
        track_files_candidate(&[("01 Track.flac", 123_456), ("02 Track.flac", 234_567)]);
    let hash = candidate.content_hash();
    let row = new_candidate_row(&hash, &host_root("/music/Some Album"), verdict);
    store_candidate_state(&db, &candidate, &row.candidate_key.test_folder()).await;
    crate::ImportTables::new(db.clone()).store_verdict(&row, &coven::UuidIds).await.unwrap();
    (db, hash, tmp)
}

/// Damage the candidate `content_hash`'s draft as no write leaves it: it
/// says nobody wrote it while it is read from a source, so reading the
/// candidate fails as a damaged row.
pub async fn disown_the_draft(db: &Store, content_hash: &str) {
    let content_hash = content_hash.to_string();
    db.call(move |sql| {
        sql.run(&super::pane_rows::DisownDraftParams { content_hash: &content_hash })?;
        Ok(())
    })
    .await
    .unwrap();
}

/// Damage the candidate `content_hash`'s ledger as no write leaves it: its
/// ISRC rows are gone while its ISRC step says it read some.
pub async fn lose_the_isrc_rows(db: &Store, content_hash: &str) {
    let content_hash = content_hash.to_string();
    db.call(move |sql| {
        sql.run(&super::ledger_rows::LoseIsrcRowsParams { content_hash: &content_hash })?;
        Ok(())
    })
    .await
    .unwrap();
}

/// Delete every text line of the signals of the candidate `content_hash`.
pub async fn delete_text_lines(db: &Store, content_hash: &str) {
    let content_hash = content_hash.to_string();
    db.call(move |sql| {
        sql.run(&super::signal_rows::LoseTextLinesParams { content_hash: &content_hash })?;
        Ok(())
    })
    .await
    .unwrap();
}

/// Delete every catalog number of the signals of the candidate
/// `content_hash`.
pub async fn delete_catalog_numbers(db: &Store, content_hash: &str) {
    let content_hash = content_hash.to_string();
    db.call(move |sql| {
        sql.run(&super::signal_rows::LoseCatalogNumbersParams { content_hash: &content_hash })?;
        Ok(())
    })
    .await
    .unwrap();
}

/// Write the one not-asked cell of the candidate `content_hash`'s ledger as
/// `answer`, which a write the store refuses fails whole.
pub async fn set_the_not_asked_cell(
    db: &Store,
    content_hash: &str,
    answer: &'static str,
    reason: Option<&'static str>,
    asked_by: Option<i64>,
) -> Result<usize, bae_store::DbError> {
    let content_hash = content_hash.to_string();
    db.call(move |sql| {
        Ok(sql.run(&super::ledger_rows::RewriteNotAskedCellParams {
            answer,
            not_asked_reason: reason,
            asked_by,
            content_hash: &content_hash,
        })?)
    })
    .await
}

/// The import pane's controls over one candidate: its writers as the handle
/// calls them, for the candidate the scan lists at `key`, each
/// composed against the candidate as it stands when the control is used.
pub struct PaneControls {
    preparations: crate::ImportTables,
    tables: crate::ImportTables,
    key: bae_import_base::CandidateKey,
}

impl PaneControls {
    pub(crate) fn new(db: &Store, key: &bae_import_base::CandidateKey) -> Self {
        Self {
            preparations: crate::ImportTables::new(db.clone()),
            tables: crate::ImportTables::new(db.clone()),
            key: key.clone(),
        }
    }

    /// The controls over the scanned candidate `candidate`.
    pub fn of(db: &Store, candidate: &bae_import_base::folder_scanner::FolderCandidate) -> Self {
        Self::new(db, &candidate.key())
    }

    /// The controls over [`stored_pane_candidate`]'s candidate.
    pub fn of_pane_candidate(db: &Store) -> Self {
        Self::new(db, &pane_candidate_key())
    }

    /// The candidate `content_hash` as the pane reads it now.
    async fn read(&self, content_hash: &str) -> crate::preparations::CandidateAsRead {
        let state = self
            .tables
            .load_import_candidate_state(content_hash)
            .await
            .unwrap()
            .expect("the pane is drawn over a stored candidate");
        crate::preparations::CandidateAsRead {
            content_hash: content_hash.to_string(),
            file_edit_revision: state.file_edits.revision,
            metadata_revision: state.metadata_revision,
        }
    }

    /// Type `value` into the album field `field`.
    pub async fn type_field(
        &self,
        content_hash: &str,
        field: bae_import_base::CandidateEditField,
        value: &str,
    ) -> Result<u64, bae_import_base::ImportError> {
        self.set_field(
            content_hash,
            bae_import_base::DraftFieldEdit::Text { field, value: value.to_string() },
        )
        .await
    }

    /// Type or choose one album field.
    pub(crate) async fn set_field(
        &self,
        content_hash: &str,
        edit: bae_import_base::DraftFieldEdit,
    ) -> Result<u64, bae_import_base::ImportError> {
        let read = self.read(content_hash).await;
        self.preparations
            .set_field_prepared(
                &self.key,
                content_hash,
                read.file_edit_revision,
                edit,
                std::sync::Arc::new(coven::SequentialIds::new()),
            )
            .await
    }

    /// Choose `cover` as the candidate's cover.
    pub async fn choose_cover(
        &self,
        content_hash: &str,
        cover: &bae_import_base::cover_art::PreparedCover,
    ) -> Result<u64, bae_import_base::ImportError> {
        let read = cover_as_read(&self.tables, content_hash).await;
        let (revision, _) = self.preparations.set_prepared_cover(&self.key, &read, cover).await?;
        Ok(revision)
    }

    /// Set the album's artists to `assignments`.
    pub async fn set_album_people(
        &self,
        content_hash: &str,
        assignments: &[bae_import_base::Credited],
    ) -> Result<u64, bae_import_base::ImportError> {
        let read = self.read(content_hash).await;
        self.preparations.set_album_people_prepared(&self.key, &read, assignments).await
    }

    /// Type `title` into the mapping table's row `id`, which plays `file`.
    pub async fn type_track_title(
        &self,
        content_hash: &str,
        id: &str,
        file: &AudioFile,
        title: &str,
    ) -> Result<u64, bae_import_base::ImportError> {
        let read = self.read(content_hash).await;
        self.preparations
            .change_track_prepared(
                &self.key,
                content_hash,
                read.file_edit_revision,
                id,
                Some(file),
                bae_import_base::TrackChange::Title(title.to_string()),
            )
            .await
    }

    /// Give the mapping table's row `id` the artists `artists`.
    pub async fn set_track_people(
        &self,
        content_hash: &str,
        id: &str,
        artists: TrackPersonAssignments,
    ) -> Result<u64, bae_import_base::ImportError> {
        let read = self.read(content_hash).await;
        self.preparations
            .set_track_people_prepared(&self.key, &read, &[id.to_string()], &artists)
            .await
    }
}

/// The file-tag reading a scan stores for the pane's candidate, which says
/// each of its audio files' tags do not parse, so the finalize's guard finds
/// the reading the import was queued with.
pub(crate) async fn stored_reading(
    db: &Store,
    candidate_key: &bae_import_base::CandidateKey,
) -> bae_import_base::file_tag_snapshot::FileTagSnapshot {
    let tables = crate::ImportTables::new(db.clone());
    let stored = tables
        .load_candidate_file_tag_snapshot(candidate_key)
        .await
        .unwrap()
        .expect("the scan stored the candidate");
    let snapshot = bae_import_base::file_tag_snapshot::FileTagSnapshot {
        files: stored
            .entry
            .candidate
            .files
            .files
            .iter()
            .filter(|file| file.role == bae_import_base::folder_scanner::FileRole::Audio)
            .map(|file| bae_import_base::file_tag_snapshot::FileTagFact {
                observation: bae_import_base::file_tag_snapshot::FileObservation {
                    relative_path: file.file.relative_path.clone(),
                    size: file.file.version.size,
                    modified_at_ns: file.file.version.modified_at_ns,
                },
                tags: bae_import_base::file_tag_snapshot::TagReading::Unparseable(
                    "test".to_string(),
                ),
                pictures: Vec::new(),
            })
            .collect(),
        pictures: Vec::new(),
    };
    let root = &stored.entry.candidate.watched_folder_path;
    assert!(tables
        .replace_candidate_file_tag_snapshot(root, candidate_key, &snapshot)
        .await
        .unwrap());
    snapshot
}
