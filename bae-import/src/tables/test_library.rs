//! The test library a test of import's tables writes through: a database with
//! one watched folder, its scan begun, and helpers that make each write a test
//! needs as the import makes it. The scans, the preparations and the standings
//! it writes are in this module's files.

use super::*;
use crate::folder_scanner::{FolderCandidate, ScanItem};
use crate::tables::folder_scans::{ScanItemSeed, ScanItemToWrite};
use crate::tables::tests::*;
use crate::FolderReleaseDecisionKey;
use bae_catalogs::catalog::LookupCatalog;
use bae_catalogs::search::{MetadataResult, SourceTracks};
use bae_identify::TerminalVerdict;
use bae_store::test_fixtures::empty_db;

#[path = "test_library/preparations.rs"]
mod preparations;
#[path = "test_library/scans.rs"]
mod scans;
#[path = "test_library/standing.rs"]
mod standing;
pub(crate) use preparations::*;
pub(crate) use standing::*;

/// One step a test writes: a call into the import's own writes, run when the
/// write it belongs to runs.
pub(crate) type Step = std::pin::Pin<Box<dyn std::future::Future<Output = ()> + Send>>;

/// What a test writes, through the writes the import makes: each step in
/// order, and nothing until [`Library::write`] runs it.
#[must_use = "a write does nothing until it runs"]
pub(crate) struct Write(pub(crate) Vec<Step>);

impl Write {
    fn step(step: impl std::future::Future<Output = ()> + Send + 'static) -> Self {
        Self(vec![Box::pin(step)])
    }

    /// The write that writes nothing.
    pub(crate) fn nothing() -> Self {
        Self(Vec::new())
    }
}

impl std::ops::Add for Write {
    type Output = Write;

    fn add(mut self, then: Write) -> Write {
        self.0.extend(then.0);
        self
    }
}

impl std::iter::Sum for Write {
    fn sum<I: Iterator<Item = Write>>(writes: I) -> Write {
        writes.fold(Write::nothing(), |all, write| all + write)
    }
}

/// A database with one watched folder, its scan begun, and helpers that make
/// each write a test needs as the import makes it.
pub(crate) struct Library {
    pub(crate) db: bae_store::Store,
    pub(crate) _tmp: Option<bae_util::test_files::TestFolder>,
    pub(crate) root: std::path::PathBuf,
}

impl Library {
    pub(crate) async fn new() -> Self {
        let (db, tmp) = empty_db(crate::TEST_SCHEMA).await;
        let mut library = Self::on(db).await;
        library._tmp = Some(tmp);
        library
    }

    /// The library over `db`, a device's store, its watched folder added and
    /// its scan begun.
    pub(crate) async fn on(db: bae_store::Store) -> Self {
        let root = crate::watched_path::host_root("/music");
        let tables = ImportTables::new(db.clone());
        tables.add_watched_import_folder(&root).await.unwrap();
        tables.begin_folder_scan(&root, crate::VolumeKind::Local).await.unwrap();
        Self { db, _tmp: None, root }
    }

    /// The library's records, which an import writes its releases into.
    pub(crate) fn records(&self) -> bae_records::Records {
        bae_records::test_fixtures::test_records(&self.db)
    }

    pub(crate) fn tables(&self) -> ImportTables {
        ImportTables::new(self.db.clone())
    }

    fn preparations(&self) -> crate::tables::ImportTables {
        crate::tables::ImportTables::new(self.db.clone())
    }

    /// The folder at `display_path` below the watched folder.
    pub(crate) fn path(&self, display_path: &str) -> std::path::PathBuf {
        folder_below(&self.root, display_path)
    }

    /// The key of the release scanned at `display_path`.
    pub(crate) fn key(&self, display_path: &str) -> crate::CandidateKey {
        crate::CandidateKey::folder(&self.path(display_path))
    }

    /// The release the scan reads at the folder `relative` below the watched
    /// folder: one audio file, named for the folder so that each folder's
    /// files hash apart.
    pub(crate) fn candidate_at(&self, relative: &std::path::Path) -> FolderCandidate {
        self.candidate_in(&self.root, relative)
    }

    /// The release the scan reads at the folder `relative` below the watched
    /// folder `root`.
    fn candidate_in(&self, root: &std::path::Path, relative: &std::path::Path) -> FolderCandidate {
        let path =
            crate::watched_path::folder_below(root, &crate::RelativeFolder::of(relative).unwrap());
        let file_name = format!("{}.flac", hex::encode(coven::path_bytes(relative)));
        FolderCandidate {
            path: path.clone(),
            file_root: path.clone(),
            name: coven::path_text(std::path::Path::new(path.file_name().unwrap())),
            files: crate::folder_scanner::CategorizedFiles {
                files: vec![crate::folder_scanner::CandidateFile {
                    file: crate::folder_scanner::ScannedFile::new(
                        path.join(&file_name),
                        file_name,
                        1_000,
                        1,
                    )
                    .with_test_flac_audio(),
                    role: crate::folder_scanner::FileRole::Audio,
                }],
                parts: Vec::new(),
            },
            watched_folder_path: root.to_path_buf(),
            scope: crate::folder_scanner::ReleaseFileScope::Direct,
            file_edit_revision: 0,
            relative_folder: crate::RelativeFolder::of(relative).unwrap(),
            grouping: None,
        }
    }

    /// The release the scan reads at `display_path`.
    pub(crate) fn candidate(&self, display_path: &str) -> FolderCandidate {
        self.candidate_at(std::path::Path::new(display_path))
    }

    /// The release the scan reads at `display_path`, as a pass that read its
    /// file decisions at `revision` stores it.
    pub(crate) fn scan_revised(&self, display_path: &str, revision: u64) -> Write {
        let candidate =
            FolderCandidate { file_edit_revision: revision, ..self.candidate(display_path) };
        self.store(crate::folder_scanner::ScanItem::Valid(candidate), None)
    }

    /// The hash of the files of the release at `display_path`.
    pub(crate) fn hash(&self, display_path: &str) -> String {
        self.candidate(display_path).files.content_hash()
    }

    /// The folder at `relative` as the scan reads it when it fails
    /// validation: one empty track, and what its tags call it, if anything.
    pub(crate) fn invalid_at(
        &self,
        relative: &std::path::Path,
        tags: Option<crate::folder_scanner::SkippedTags>,
    ) -> crate::folder_scanner::InvalidCandidate {
        let candidate = self.candidate_at(relative);
        crate::folder_scanner::InvalidCandidate {
            files: vec![crate::folder_scanner::SkippedFile::empty_track(
                &candidate.path,
                "01.flac",
            )],
            path: candidate.path,
            name: candidate.name,
            watched_folder_path: candidate.watched_folder_path,
            relative_folder: candidate.relative_folder,
            grouping: None,
            tags,
        }
    }

    /// Run `write` alone, and return the SQLite steps its app writes ran,
    /// their triggers' included: what a test of those triggers' cost
    /// measures.
    pub(crate) async fn write_steps(&self, write: Write) -> usize {
        let counter = self.db.track_work_for_test().await.unwrap();
        for step in write.0 {
            step.await;
        }
        counter.take().app_write_steps
    }

    /// The group at `name` under the watched folder.
    pub(crate) fn group_key(&self, name: &str) -> FolderReleaseDecisionKey {
        FolderReleaseDecisionKey {
            watched_folder_path: self.root.clone(),
            relative_folder: crate::RelativeFolder::test(name),
        }
    }

    /// Run `write`'s steps in order.
    pub(crate) async fn write(&self, write: Write) {
        for step in write.0 {
            step.await;
        }
    }
}

/// The candidate releases of `display_paths`, each scanned, which stores its
/// state with a blank draft.
pub(crate) fn scanned_with_states(lib: &Library, display_paths: &[&str]) -> Write {
    display_paths.iter().map(|display_path| lib.scan(display_path)).sum()
}

/// The releases a fit of eleven tracks lists.
pub(crate) const FITS: (Option<&str>, Option<i64>) = (Some("listed"), Some(11));

/// One scanned candidate under a fresh watched root.
pub(crate) async fn scanned(db: &Store, root: &std::path::Path, name: &str) -> FolderCandidate {
    let tables = crate::tables::ImportTables::new(db.clone());
    tables.add_watched_import_folder(root).await.unwrap();
    let generation = tables.begin_folder_scan(root, crate::VolumeKind::Local).await.unwrap();
    let candidate = candidate(root, name);
    tables
        .save_folder_scan_item(root, generation, &ScanItem::Valid(candidate.clone()))
        .await
        .unwrap();
    tables.finish_folder_scan(root, generation, None).await.unwrap();
    candidate
}

pub(crate) fn verdict(
    release_id: &str,
    ledger: Option<bae_identify::IdentifyRunView>,
) -> TerminalVerdict {
    TerminalVerdict::Found {
        findings: bae_identify::Findings {
            matches: vec![MetadataResult {
                source: LookupCatalog::MusicBrainz,
                release_id: release_id.to_string(),
                title: "Verdict Album".to_string(),
                artist: Some(bae_types::credits::CreditLine::of_name("Verdict Artist")),
                year: Some(1999),
                labels: Vec::new(),
                area: None,
                status: None,
                packaging: None,
                discogs_details: Vec::new(),
                barcodes: Vec::new(),
                media: bae_types::pressing::StatedMedia::Undescribed,
                links: Vec::new(),
                cover_art: None,
                source_group_id: Some("group-1".to_string()),
                album_links: bae_catalogs::album_links::AlbumLinks::NotAsked,
                source_tracks: Some(SourceTracks::Listed { count: 1 }),
                document_failure: None,
                album_first_year: None,
                track_titles: Vec::new(),
                notes: Vec::new(),
            }],
            pressings: vec![0],
            narrowed_out: bae_identify::NarrowedOut::default(),
            medium_conflict: None,
            named_notes: Vec::new(),
        },
        track_count: 1,
        ledger,
    }
}

pub(crate) async fn save_verdict(db: &Store, candidate: &FolderCandidate, release_id: &str) {
    save_verdict_with_ledger(db, candidate, release_id, None).await;
}

/// Store a verdict with its recorded ledger and settled signals.
pub(crate) async fn save_verdict_with_ledger(
    db: &Store,
    candidate: &FolderCandidate,
    release_id: &str,
    ledger: Option<bae_identify::IdentifyRunView>,
) {
    store_verdict(db, candidate, verdict(release_id, ledger)).await;
}

/// Store `verdict` with settled signals and no pick.
pub(crate) async fn store_verdict(
    db: &Store,
    candidate: &FolderCandidate,
    verdict: TerminalVerdict,
) {
    assert!(crate::tables::ImportTables::new(db.clone())
        .store_verdict(&NewImportCandidateVerdict {
            content_hash: candidate.files.content_hash(),
            file_edit_revision: 0,
            candidate_key: candidate.key(),
            verdict,
            signals: bae_identify::signals::Signals {
                pane: bae_identify::signals::PaneSignals {
                    origin: bae_catalogs::AudioOrigin::default(),
                    disc_id: bae_identify::signals::DiscIdSignal::Absent,
                    barcode: bae_identify::signals::BarcodeSignal::Absent,
                    text: bae_identify::signals::TextSignal::Settled {
                        catalogs: Vec::new(),
                        free_text: Vec::new(),
                    },
                    isrcs: Vec::new(),
                    track_titles: Vec::new()
                },
                text_pool: Vec::new()
            },
            pick: None,
            releases: Vec::new(),
        })
        .await
        .unwrap());
}

pub(crate) fn musicbrainz_release(release_id: &str, title: &str) -> serde_json::Value {
    serde_json::json!({
        "id": release_id,
        "title": title,
        "artist-credit": [{ "name": "Picked Artist", "artist": { "id": "artist-1", "name": "Picked Artist" } }],
        "cover-art-archive": { "count": 0, "artwork": false, "front": false, "back": false, "darkened": false },
        "media": [{ "position": 1, "tracks": [
            { "id": "track-1", "position": 1, "number": "1", "title": "Track One",
              "recording": { "id": "rec-1", "title": "Track One" } }
        ] }],
    })
}

/// Store `name`'s candidate under `root` as one finished scan of it, and
/// return it.
pub(crate) async fn scan_finished(
    db: &Store,
    root: &std::path::Path,
    name: &str,
) -> crate::folder_scanner::FolderCandidate {
    let tables = crate::tables::ImportTables::new(db.clone());
    let item = scan_candidate(root, name);
    let crate::folder_scanner::ScanItem::Valid(candidate) = &item else {
        unreachable!("the fixture builds a valid candidate");
    };
    let candidate = candidate.clone();
    let generation = tables
        .begin_folder_scan(std::path::Path::new(root), crate::VolumeKind::Local)
        .await
        .unwrap();
    tables.save_folder_scan_item(std::path::Path::new(root), generation, &item).await.unwrap();
    tables.finish_folder_scan(std::path::Path::new(root), generation, None).await.unwrap();
    candidate
}
