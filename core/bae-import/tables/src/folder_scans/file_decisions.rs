//! The folder-scan rows a file decision settles: every release a scan stored
//! reading the decided files, and their file rows rewritten to the decided
//! shape, stamped with the decision's revision.

use super::*;
use bae_import_base::candidate_standing::PreparationRefusal;
use std::collections::HashMap;

coven::write!(
    SetFileEditRevision(
        watched_folder_path: Vec<u8>,
        path: &'p bae_import_base::CandidateKey,
        file_edit_revision: i64,
    ),
    r#"
    UPDATE scan_candidate SET file_edit_revision = :file_edit_revision
    WHERE watched_folder_path = :watched_folder_path AND path = :path
"#
);

coven::read!(
    ScannedReadings(content_hash: String) { path: CandidateKey },
    r#"
    SELECT candidate.watched_folder_path, candidate.path, candidate.source_kind,
           candidate.file_edit_revision
    FROM scan_candidate AS candidate
    WHERE candidate.content_hash = :content_hash
    ORDER BY candidate.watched_folder_path, candidate.path
"#
);

/// Give every scanned release reading `content_hash` its files from
/// `settled_by_key`, stamped `next_revision`, and return their keys in key
/// order. Refused as [`PreparationRefusal::Changed`] unless the scan still
/// holds exactly the releases `settled_by_key` names reading those files,
/// each at `expected_revision`.
pub(crate) fn settle_candidate_files(
    sql: &WriteContext<'_>,
    content_hash: &str,
    expected_revision: i64,
    next_revision: i64,
    settled_by_key: &HashMap<CandidateKey, bae_import_base::folder_scanner::CategorizedFiles>,
) -> Result<Vec<CandidateKey>, bae_import_base::ImportError> {
    let scanned = bae_store::statement_rows(
        sql,
        &ScannedReadingsParams { content_hash: content_hash.to_owned() },
    )?;
    let mut settled = Vec::with_capacity(scanned.len());
    for scanned in scanned {
        let watched_folder_path = path_column::decode(scanned.watched_folder_path)?;
        let (path, source_kind) = (scanned.path, scanned.source_kind);
        if scanned.file_edit_revision != expected_revision {
            return Err(PreparationRefusal::Changed(path).into());
        }
        match source_kind.as_str() {
            "folder" | "grouping" => {
                // A release that came reading these files since the save
                // was prepared.
                let Some(files) = settled_by_key.get(&path) else {
                    return Err(PreparationRefusal::Changed(path).into());
                };
                // Deleting the file rows deletes the file-tag reading with
                // them; the files themselves did not change, so it is put
                // back as it was, at the revision it was taken at.
                let reading = tag_snapshot::load_file_tag_snapshot(sql, &path)?;
                let root = coven::path_bytes(&watched_folder_path);
                sql.run(&write::DeleteEntryFilesParams { watched_folder_path: &root, key: &path })?;
                sql.run(&write::DeleteEntryUnitsParams { watched_folder_path: &root, key: &path })?;
                insert_candidate_files(sql, &watched_folder_path, &path, files)?;
                if let Some(reading) = reading {
                    tag_snapshot::replace_candidate_file_tag_snapshot(
                        sql,
                        &watched_folder_path,
                        &path,
                        &reading,
                    )?;
                }
            }
            other => return Err(DbError::unreadable("scan_candidate.source_kind", other).into()),
        }
        sql.run(&SetFileEditRevisionParams {
            watched_folder_path: coven::path_bytes(&watched_folder_path),
            path: &path,
            file_edit_revision: next_revision,
        })?;
        settled.push(path);
    }
    // A release the save was prepared with that left, or reads other files
    // now.
    if let Some(gone) = settled_by_key.keys().filter(|key| !settled.contains(key)).min() {
        return Err(PreparationRefusal::Changed(gone.clone()).into());
    }
    Ok(settled)
}

coven::read!(
    ReleasesReadingFiles(content_hash: String, file_edit_revision: i64),
    r#"
    SELECT release.*
    FROM @crate::folder_scans::fragments::ScanItems(keys: (
        SELECT reading.path AS candidate_key
        FROM scan_candidate AS reading
        WHERE reading.content_hash = :content_hash
            AND reading.file_edit_revision = :file_edit_revision
            AND reading.kind IN ('tentative', 'valid'))) AS release
    ORDER BY release.watched_folder_path, release.path
"#
);

impl ImportTables {
    /// Every release a scan stored reading the files `content_hash` names at
    /// file decision revision `file_edit_revision`, under whichever root, with
    /// those files in key order: what a file decision settles together.
    pub async fn load_releases_reading(
        &self,
        content_hash: &str,
        file_edit_revision: u64,
    ) -> Result<Vec<(CandidateKey, bae_import_base::folder_scanner::CategorizedFiles)>, DbError>
    {
        let request = ReleasesReadingFilesParams {
            content_hash: content_hash.to_string(),
            file_edit_revision: to_i64(file_edit_revision, "a file decision revision")?,
        };
        self.store
            .read(move |sql| {
                bae_store::statement_rows(&sql, &request)?
                    .into_iter()
                    .map(|row| read::CandidateRow::of(row.release))
                    .collect::<Result<Vec<_>, _>>()
            })
            .process(|rows| {
                rows.into_iter()
                    .map(|row| match row.item()? {
                        read::StoredScanItem {
                            key,
                            item: ScanItem::Discovered(candidate) | ScanItem::Valid(candidate),
                            ..
                        } => Ok((key, candidate.files)),
                        read::StoredScanItem { key, item: ScanItem::Invalid(_), .. } => {
                            Err(DbError::unreadable(
                                format!("scan_candidate.kind of {key}, a release with files"),
                                "invalid",
                            ))
                        }
                    })
                    .collect()
            })
            .await
    }
}
