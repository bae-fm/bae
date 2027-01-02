//! What a test reads or breaks in the folder-scan tables: a scan's snapshots
//! and damage planted in the library file.

use super::read::RowSources;
use super::*;
use std::path::Path;

/// Every watched root with its status and every stored entry under it.
/// Only tests read whole snapshots; production reads entries by key.
#[derive(Debug, Clone)]
pub struct DbFolderScanSnapshot {
    pub watched_folder_path: std::path::PathBuf,
    pub generation: u64,
    pub status: bae_import_base::StoredScanOutcome,
    pub items: Vec<bae_import_base::folder_scanner::ScanItem>,
}

impl ImportTables {
    /// Each watched folder's scan as a test reads it whole: its generation,
    /// status and every stored entry.
    pub async fn load_folder_scan_snapshots(&self) -> Result<Vec<DbFolderScanSnapshot>, DbError> {
        self.store
            .read(move |sql| load_folder_scan_snapshots_on(&sql))
            .process(|process| process())
            .await
    }
}

fn load_folder_scan_snapshots_on(
    sql: &ReadContext<'_>,
) -> Result<impl FnOnce() -> Result<Vec<DbFolderScanSnapshot>, DbError> + Send + 'static, DbError> {
    let roots: Vec<_> = bae_store::statement_rows(sql, &test_reads::EveryRootParams {})?
        .into_iter()
        .map(|root| {
            Ok((
                path_column::decode(root.watched_folder_path)?,
                root.generation,
                root.status,
                root.detail,
                root.category,
                root.unwatched_directory,
                root.unwatched_cause,
            ))
        })
        .collect::<Result<_, DbError>>()?;

    let mut snapshots = Vec::with_capacity(roots.len());
    for (watched_folder_path, generation, status, detail, category, directory, cause) in roots {
        let generation = to_u64(generation, "folder_scan_roots.generation")?;
        let directory = directory.map(path_column::decode).transpose()?;
        let status = progress::stored_outcome(
            &watched_folder_path,
            status,
            detail,
            category,
            directory.zip(cause),
        )?;
        let items = load_folder_scan_items_on(sql, &watched_folder_path, RowSources::Any)?;
        snapshots.push((watched_folder_path, generation, status, items));
    }
    Ok(move || {
        snapshots
            .into_iter()
            .map(|(watched_folder_path, generation, status, items)| {
                Ok(DbFolderScanSnapshot {
                    watched_folder_path,
                    generation,
                    status,
                    items: items()?,
                })
            })
            .collect()
    })
}

impl ImportTables {
    /// Plant damage for a test: the table of the directories each walk read
    /// is gone from the library under `directory`, so every read of what
    /// the last scan saw fails.
    pub async fn lose_scan_directories_for_test(directory: &Path) {
        let directory = directory.to_path_buf();
        bae_util::test_spawn::on_blocking_pool(move || {
            bae_store::test_fixtures::planted_damage::plant_in_library_file(
                &directory,
                "folder_scan_directory",
                "DROP TABLE folder_scan_directory;",
            )
        })
        .await;
    }

    /// Plant damage for a test: the table of the parts each scanned release
    /// holds is gone from the library under `directory`, so every read of a
    /// stored release fails.
    pub async fn lose_scan_candidate_parts_for_test(directory: &Path) {
        let directory = directory.to_path_buf();
        bae_util::test_spawn::on_blocking_pool(move || {
            bae_store::test_fixtures::planted_damage::plant_in_library_file(
                &directory,
                "scan_candidate_part",
                "DROP TABLE scan_candidate_part;",
            )
        })
        .await;
    }

    /// Plant damage for a test: the audio of the scanned release in the folder
    /// `name`, in the library under `directory`, is stored as text, so every
    /// read of that release fails.
    pub async fn damage_scan_candidate_for_test(directory: &Path, name: &str) {
        let directory = directory.to_path_buf();
        let damage = format!(
            "PRAGMA ignore_check_constraints = ON; \
             UPDATE scan_candidate_file SET audio_content_type = 'text/plain' \
             WHERE role = 'audio' AND CAST(candidate_path AS TEXT) LIKE '%{name}';"
        );
        bae_util::test_spawn::on_blocking_pool(move || {
            bae_store::test_fixtures::planted_damage::plant_in_library_file(
                &directory,
                "scan_candidate_file",
                &damage,
            )
        })
        .await;
    }

    /// Plant damage for a test: a second watched folder, in the library under
    /// `directory`, stores the scanned release in the folder `name` under its
    /// key, which no scan does: watched folders never overlap.
    pub async fn store_scan_candidate_twice_for_test(directory: &Path, name: &str) {
        let directory = directory.to_path_buf();
        let damage = format!(
            "PRAGMA foreign_keys = OFF; \
             CREATE TEMP TABLE copied AS SELECT * FROM scan_candidate \
             WHERE CAST(path AS TEXT) LIKE '%{name}'; \
             UPDATE copied SET watched_folder_path = CAST('/elsewhere' AS BLOB); \
             INSERT INTO scan_candidate SELECT * FROM copied;"
        );
        bae_util::test_spawn::on_blocking_pool(move || {
            bae_store::test_fixtures::planted_damage::plant_in_library_file(
                &directory,
                "scan_candidate",
                &damage,
            )
        })
        .await;
    }

    /// Plant damage for a test: each file named `name` a sidecar in the
    /// library under `directory` holds is stored as the file named `as_name`
    /// beside it. A sidecar and a scanned release holding one file replace
    /// each other in every write, so where a release holds `as_name` the store
    /// says two things about that file.
    pub async fn store_sidecar_file_as_for_test(directory: &Path, name: &str, as_name: &str) {
        let directory = directory.to_path_buf();
        let damage = format!(
            "UPDATE scan_sidecar_file SET \
             absolute_path = CAST(REPLACE(CAST(absolute_path AS TEXT), '{name}', '{as_name}') AS BLOB), \
             relative_path = REPLACE(relative_path, '{name}', '{as_name}') \
             WHERE relative_path LIKE '%{name}';"
        );
        bae_util::test_spawn::on_blocking_pool(move || {
            bae_store::test_fixtures::planted_damage::plant_in_library_file(
                &directory,
                "scan_sidecar_file",
                &damage,
            )
        })
        .await;
    }

    /// Plant damage for a test: the library under `directory` loses the bytes
    /// of each picture its stored tag readings embed, and their tracks still
    /// name them.
    pub async fn lose_embedded_pictures_for_test(directory: &Path) {
        let directory = directory.to_path_buf();
        bae_util::test_spawn::on_blocking_pool(move || {
            bae_store::test_fixtures::planted_damage::plant_in_library_file(
                &directory,
                "scan_candidate_embedded_picture",
                "PRAGMA foreign_keys = OFF; DELETE FROM scan_candidate_embedded_picture;",
            )
        })
        .await;
    }

    /// Plant damage for a test: every scan that would open a watched folder's
    /// first generation, in the library under `directory`, fails as a
    /// statement nothing should refuse.
    pub async fn fail_first_scan_begins_for_test(directory: &Path) {
        let directory = directory.to_path_buf();
        bae_util::test_spawn::on_blocking_pool(move || {
            bae_store::test_fixtures::planted_damage::plant_in_library_file(
                &directory,
                "folder_scan_roots",
                "CREATE TRIGGER fail_first_scan_begins BEFORE INSERT ON folder_scan_roots \
                 BEGIN SELECT RAISE(ABORT, 'the scan could not begin'); END;",
            )
        })
        .await;
    }

    /// Plant damage for a test: every write that stores a scan as failed, in
    /// the library under `directory`, fails as a statement nothing should
    /// refuse.
    pub async fn fail_failed_scan_writes_for_test(directory: &Path) {
        let directory = directory.to_path_buf();
        bae_util::test_spawn::on_blocking_pool(move || {
            bae_store::test_fixtures::planted_damage::plant_in_library_file(
                &directory,
                "folder_scan_roots",
                "CREATE TRIGGER fail_failed_scan_writes BEFORE UPDATE ON folder_scan_roots \
                 WHEN NEW.status = 'failed' \
                 BEGIN SELECT RAISE(ABORT, 'the failed scan was refused'); END;",
            )
        })
        .await;
    }

    /// Plant damage for a test: every write of a scanned release, in the
    /// library under `directory`, fails as a statement nothing should refuse.
    pub async fn fail_scan_item_writes_for_test(directory: &Path) {
        let directory = directory.to_path_buf();
        bae_util::test_spawn::on_blocking_pool(move || {
            bae_store::test_fixtures::planted_damage::plant_in_library_file(
                &directory,
                "scan_candidate",
                "CREATE TRIGGER fail_scan_item_writes BEFORE INSERT ON scan_candidate \
                 BEGIN SELECT RAISE(ABORT, 'the release could not be stored'); END;",
            )
        })
        .await;
    }
}
