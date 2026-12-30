//! The import tables' tests, over a library store of their own.

use crate::ImportTables;
use bae_import_base::folder_scanner::{
    CandidateFile, CategorizedFiles, FileRole, FolderCandidate, ReleaseFileScope, ScannedFile,
};
use bae_store::test_fixtures::empty_db;
use bae_store::{DbError, Store};
use std::path::PathBuf;

/// The folder at `name`, a `/`-separated path below `root`, spelled the way
/// the scanner spells it on this host.
pub fn folder_below(root: &std::path::Path, name: &str) -> std::path::PathBuf {
    name.split('/').fold(std::path::PathBuf::from(root), |folder, part| folder.join(part))
}

/// A scanned folder at `name` below watched root `root` holding `files`, as the
/// scanner produces it for a folder whose file decisions nobody has edited.
pub fn candidate_with(
    root: &std::path::Path,
    name: &str,
    files: CategorizedFiles,
    scope: ReleaseFileScope,
) -> FolderCandidate {
    let path = folder_below(root, name);
    FolderCandidate {
        path: path.clone(),
        file_root: path,
        name: name.to_string(),
        files,
        watched_folder_path: std::path::PathBuf::from(root),
        scope,
        file_edit_revision: 0,
        relative_folder: bae_import_base::RelativeFolder::test(name),
        grouping: None,
    }
}

/// `candidate_with` for the folder most import fixtures want: one bound FLAC,
/// scanned recursively.
pub fn candidate(root: &std::path::Path, name: &str) -> FolderCandidate {
    candidate_with(
        root,
        name,
        CategorizedFiles {
            files: vec![CandidateFile {
                file: ScannedFile::new(
                    folder_below(root, name).join("01.flac"),
                    "01.flac".to_string(),
                    1_000,
                    1,
                )
                .with_test_flac_audio(),
                role: FileRole::Audio,
            }],
            parts: Vec::new(),
        },
        ReleaseFileScope::Recursive,
    )
}

/// The release a scan reads at `key`'s folder below the watched folder
/// `root`: one audio file, named for the folder so that each folder's files
/// hash apart.
pub fn key_candidate(
    root: &std::path::Path,
    key: &bae_import_base::CandidateKey,
) -> FolderCandidate {
    let folder = key.test_folder();
    let relative = folder.strip_prefix(root).expect("the key's folder is below the root");
    let name = relative.to_str().expect("a test's folder is UTF-8").replace('\\', "/");
    let file_name = format!("{}.flac", hex::encode(coven::path_bytes(relative)));
    candidate_with(
        root,
        &name,
        CategorizedFiles {
            files: vec![CandidateFile {
                file: ScannedFile::new(folder.join(&file_name), file_name, 1_000, 1)
                    .with_test_flac_audio(),
                role: FileRole::Audio,
            }],
            parts: Vec::new(),
        },
        ReleaseFileScope::Recursive,
    )
}

/// `key`'s release scanned under the watched folder `root`, in a pass that
/// reads again every release the last one stored: the files it is
/// identified as.
pub async fn scan_key(
    tables: &crate::ImportTables,
    root: &std::path::Path,
    key: &bae_import_base::CandidateKey,
) -> bae_import_base::CandidateFiles {
    let candidate = key_candidate(root, key);
    tables.add_watched_import_folder(root).await.unwrap();
    let kept: Vec<_> = tables
        .load_folder_scan_items(root)
        .await
        .unwrap()
        .into_iter()
        .filter(|item| item.key() != *key)
        .collect();
    let generation =
        tables.begin_folder_scan(root, bae_import_base::VolumeKind::Local).await.unwrap();
    for item in kept
        .into_iter()
        .chain([bae_import_base::folder_scanner::ScanItem::Valid(candidate.clone())])
    {
        tables.save_folder_scan_item(root, generation, &item).await.unwrap();
    }
    tables.finish_folder_scan(root, generation, None).await.unwrap();
    bae_import_base::CandidateFiles {
        content_hash: candidate.files.content_hash(),
        file_edit_revision: 0,
    }
}

/// The message of the one bug `heard` was reported, which `failed` carries
/// back from the panic that failed its write.
pub fn the_reported_bug(
    heard: &coven::task::HeardBugs,
    failed: &impl coven::task::CarriesBug,
) -> String {
    let reported = heard.take();
    assert_eq!(reported.len(), 1, "{reported:?}");
    assert_eq!(failed.bug(), Some(&reported[0]));
    reported[0].message.clone()
}

/// What a pass over the watched folder `root` reads of it as it begins.
pub async fn known_of_root(
    tables: &ImportTables,
    root: &std::path::Path,
) -> (
    bae_import_base::folder_scanner::StoredCandidateEdits,
    bae_import_base::folder_scanner::FolderReleaseDecisions,
    bae_import_base::folder_scanner::FileReads,
) {
    tables
        .load_known_of_root(
            root,
            std::sync::Arc::new(bae_import_base::file_tag_reader::LoftyFileTagReader),
            coven::FileBudget::for_test(),
            bae_import_base::left_out::unreported_inputs(),
        )
        .await
        .expect("what the store knows of the root reads")
}

/// `empty_db` plus a watched-folder root that exists on disk.
pub async fn watched_root() -> (Store, bae_util::test_files::TestFolder, std::path::PathBuf) {
    watched_root_over(crate::TEST_SCHEMA).await
}

/// [`watched_root`] over a library opened on `schema`, for the tests of a
/// crate that adds tables above these.
pub async fn watched_root_over(
    schema: &'static bae_store::Schema,
) -> (Store, bae_util::test_files::TestFolder, std::path::PathBuf) {
    let (db, tmp) = empty_db(schema).await;
    let root = tmp.path().join("watched");
    tmp.create_folder(&root);
    (db, tmp, root)
}

/// A folder of plain track files, each `(relative_path, size)`.
pub(crate) fn track_files_candidate(files: &[(&str, u64)]) -> CategorizedFiles {
    CategorizedFiles {
        files: files
            .iter()
            .map(|(name, size)| CandidateFile {
                file: ScannedFile::new(PathBuf::from(*name), name.to_string(), *size, 1)
                    .with_test_flac_audio(),
                role: FileRole::Audio,
            })
            .collect(),
        parts: Vec::new(),
    }
}

pub(crate) fn scanned_candidate(
    root: &std::path::Path,
    name: &str,
) -> bae_import_base::folder_scanner::ScanItem {
    scanned_candidate_with_scope(
        root,
        name,
        bae_import_base::folder_scanner::ReleaseFileScope::Direct,
    )
}

pub(crate) fn scanned_candidate_with_scope(
    root: &std::path::Path,
    name: &str,
    scope: bae_import_base::folder_scanner::ReleaseFileScope,
) -> bae_import_base::folder_scanner::ScanItem {
    bae_import_base::folder_scanner::ScanItem::Valid(candidate_with(
        root,
        name,
        track_files_candidate(&[("01.flac", 123)]),
        scope,
    ))
}

pub fn scan_candidate(
    root: &std::path::Path,
    name: &str,
) -> bae_import_base::folder_scanner::ScanItem {
    bae_import_base::folder_scanner::ScanItem::Valid(candidate(root, name))
}

impl ImportTables {
    /// The stored release `release` names, as import surfaces read it, or
    /// `None` when no row names it, through
    /// [`ImportTables::load_source_releases`].
    pub async fn source_release(
        &self,
        release: &bae_catalogs::records::LookupRef,
    ) -> Result<Option<bae_catalogs::source_release::SourceRelease>, DbError> {
        Ok(self.load_source_releases(&[release]).await?.pop().expect("one release has one entry"))
    }
}

/// `db` under a clock `days` after the fixtures' pinned instant.
pub fn days_later(db: &Store, days: i64) -> Store {
    db.under_clock_for_test(std::sync::Arc::new(coven::FixedClock::new(
        (bae_store::test_fixtures::fixed_now() + time::Duration::days(days)).into(),
    )))
}

/// The first scan of `root`, which finds the folders A, B and C with their
/// dates: A created at 100, B added to its directory at 200, C undated.
pub async fn scan_dated_a_b_c(db: &Store, root: &std::path::Path) {
    use bae_import_base::folder_scanner::{FolderDate, ScanItem};
    let tables = ImportTables::new(db.clone());
    tables.add_watched_import_folder(root).await.unwrap();
    let generation =
        tables.begin_folder_scan(root, bae_import_base::VolumeKind::Local).await.unwrap();
    for (name, date) in [
        ("A", Some(FolderDate::Created(100))),
        ("B", Some(FolderDate::AddedToDirectory(200))),
        ("C", None),
    ] {
        tables
            .save_folder_scan_items(
                root,
                generation,
                vec![crate::FolderEntryToWrite::Release(crate::ScanItemToWrite {
                    item: ScanItem::Valid(candidate(root, name)),
                    seed: crate::ScanItemSeed::Untagged,
                    folder_date: date,
                })],
            )
            .await
            .unwrap();
    }
}

/// The rescan of `root` a day after [`scan_dated_a_b_c`], with no filesystem
/// date: each folder gets a tentative write and then a rewrite with new
/// files, and both keep the dates. Returns the store under that day's clock.
pub async fn rescan_a_b_c_a_day_later(db: &Store, root: &std::path::Path) -> Store {
    use bae_import_base::folder_scanner::ScanItem;
    let later_db = days_later(db, 1);
    let later = ImportTables::new(later_db.clone());
    let generation =
        later.begin_folder_scan(root, bae_import_base::VolumeKind::Local).await.unwrap();
    for name in ["A", "B", "C"] {
        let original = candidate(root, name);
        later
            .save_folder_scan_item(root, generation, &ScanItem::Discovered(original.clone()))
            .await
            .unwrap();
        let mut changed = original;
        changed.files.files[0].file.version.size += 1;
        later.save_folder_scan_item(root, generation, &ScanItem::Valid(changed)).await.unwrap();
    }
    later.finish_folder_scan(root, generation, None).await.unwrap();
    later_db
}
