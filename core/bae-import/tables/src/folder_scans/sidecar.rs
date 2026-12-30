//! A folder's sidecar files as the scan stores them: the files under a folder
//! that no release read there owns (see
//! [`FolderSidecar`](bae_import_base::folder_scanner::FolderSidecar)).
//!
//! A sidecar stands on the same terms as a scan entry. It is written under the
//! scan generation that read it and pruned with the entries that generation
//! did not see. A file on disk is stored in a sidecar or in a scanned release,
//! never both: whichever of the two is written later replaces the other.
//! Whatever changes a sidecar rebuilds the groupings sitting in its folder.

use super::columns::*;
use super::fragments::Sidecars;
use super::*;
use bae_import_base::folder_scanner::{
    CandidateFile, FileRole, FileVersion, FolderSidecar, ProposedRole, ScanItem, ScannedFile,
    SidecarFiles, SkippedFile,
};
use bae_import_base::CandidateKey;

/// One sidecar file as [`Sidecars`] holds it.
#[derive(serde::Deserialize)]
struct SidecarFileRow {
    relative_path: String,
    #[serde(deserialize_with = "path_column::from_hex")]
    absolute_path: PathBuf,
    size: i64,
    modified_at_ns: i64,
    role: String,
    audio_damage: Option<String>,
    document_kind: Option<String>,
    reading: Option<String>,
}

/// The sidecar a row of [`Sidecars`] stores.
pub(super) fn sidecar_of(row: Sidecars) -> Result<FolderSidecar, DbError> {
    let folder = path_column::decode(row.sidecar_folder)?;
    let watched_folder_path = path_column::decode(row.sidecar_root)?;
    let rows: Vec<SidecarFileRow> = serde_json::from_str(&row.sidecar_files).map_err(|error| {
        DbError::unreadable_json(
            format!("the sidecar files stored for {}", coven::path_text(&folder)),
            &row.sidecar_files,
            error,
        )
    })?;
    let files = match row.state.as_str() {
        state @ ("downloading" | "release_downloading") => {
            if !rows.is_empty() {
                return Err(DbError::unreadable(
                    format!(
                        "the scan_sidecar_file rows of {}'s downloading sidecar",
                        coven::path_text(&folder)
                    ),
                    rows.len(),
                ));
            }
            if state == "downloading" {
                SidecarFiles::Downloading
            } else {
                SidecarFiles::ReleaseDownloading
            }
        }
        "valid" => SidecarFiles::Valid(
            rows.into_iter()
                .map(|row| {
                    let role =
                        match (row.role.as_str(), row.audio_damage, row.document_kind.as_deref()) {
                            ("artwork", None, None) => FileRole::Artwork,
                            ("damaged_image", None, None) => FileRole::DamagedImage,
                            ("document", None, Some(kind)) => {
                                document_role(kind, row.reading.as_deref(), &row.relative_path)?
                            }
                            ("other", None, None) => FileRole::Other,
                            (other, _, _) => {
                                return Err(DbError::unreadable("scan_sidecar_file.role", other))
                            }
                        };
                    Ok(CandidateFile {
                        file: ScannedFile::new(
                            row.absolute_path,
                            row.relative_path,
                            to_u64(row.size, "a sidecar file's size")?,
                            row.modified_at_ns,
                        ),
                        role,
                    })
                })
                .collect::<Result<_, DbError>>()?,
        ),
        "invalid" => SidecarFiles::Invalid(
            rows.into_iter()
                .map(|row| {
                    Ok(SkippedFile {
                        relative_path: row.relative_path,
                        file: FileVersion {
                            path: row.absolute_path,
                            size: to_u64(row.size, "a sidecar file's size")?,
                            modified_at_ns: row.modified_at_ns,
                        },
                        role: proposed_role_of(
                            &row.role,
                            row.audio_damage.as_deref(),
                            None,
                            row.document_kind.as_deref(),
                        )?,
                    })
                })
                .collect::<Result<_, DbError>>()?,
        ),
        other => return Err(DbError::unreadable("scan_sidecar.state", other)),
    };
    Ok(FolderSidecar { watched_folder_path, folder, files })
}

coven::read!(
    SidecarAt(folder: Vec<u8>),
    r#"
    SELECT sidecar.*
    FROM @crate::folder_scans::fragments::Sidecars AS sidecar
    WHERE sidecar.sidecar_folder = :folder
"#
);

/// The sidecar stored for `folder`.
pub(crate) fn load_sidecar(
    sql: &impl bae_store::ReadStatements,
    folder: &Path,
) -> Result<Option<FolderSidecar>, DbError> {
    let request = SidecarAtParams { folder: coven::path_bytes(folder) };
    bae_store::statement_optional(sql, &request)?.map(|row| sidecar_of(row.sidecar)).transpose()
}

coven::write!(
    StampSidecar(folder: &'p [u8], generation: i64),
    r#"UPDATE scan_sidecar SET generation = :generation WHERE folder = :folder"#
);

coven::write!(
    InsertSidecar(
        folder: &'p [u8],
        watched_folder_path: Vec<u8>,
        generation: i64,
        state: &'static str,
    ),
    r#"
    INSERT INTO scan_sidecar (folder, watched_folder_path, generation, state)
    VALUES (:folder, :watched_folder_path, :generation, :state)
"#
);

coven::write!(
    InsertSidecarFile(
        folder: &'p [u8],
        position: i64,
        relative_path: &'p str,
        absolute_path: Vec<u8>,
        size: i64,
        modified_at_ns: i64,
        role: &'static str,
        audio_damage: Option<&'static str>,
        document_kind: Option<&'static str>,
        reading: Option<String>,
    ),
    r#"
    INSERT INTO scan_sidecar_file
        (folder, position, relative_path, absolute_path, size, modified_at_ns, role,
         audio_damage, document_kind, reading)
    VALUES (:folder, :position, :relative_path, :absolute_path, :size, :modified_at_ns, :role,
        :audio_damage, :document_kind, :reading)
"#
);

/// Store `sidecar` under `generation`, replacing the scanned releases that
/// hold any of its files, and rebuild the groupings sitting in its folder or
/// taking in a replaced release. A sidecar stored exactly so only takes the
/// generation.
pub(super) fn write_sidecar(
    sql: &WriteContext<'_>,
    watched_folder_path: &Path,
    generation: i64,
    sidecar: &FolderSidecar,
) -> Result<ScanItemWrite, DbError> {
    let root = watched_folder_path;
    // The walk finds a sidecar in a folder below the watched folder it walks.
    assert!(
        sidecar.watched_folder_path.as_os_str() == watched_folder_path.as_os_str()
            && sidecar.folder != root
            && sidecar.folder.starts_with(root),
        "the sidecar of {} does not belong below watched folder {}",
        coven::path_text(&sidecar.folder),
        coven::path_text(watched_folder_path)
    );
    let folder_text = coven::path_bytes(&sidecar.folder);
    if load_sidecar(sql, &sidecar.folder)?.as_ref() == Some(sidecar) {
        sql.run(&StampSidecarParams { folder: &folder_text, generation })?;
        return Ok(ScanItemWrite::Unchanged);
    }
    // Every file the sidecar holds, with the role, damage and document kind
    // columns it is stored under. A sidecar holding a damaged track, or two files showing
    // one name, holds every one of its files as the scan read them, and they
    // replace a release holding them as the valid ones do.
    // A folder holding a track or a sheet is a release, never a sidecar.
    let files: Vec<StoredSidecarFile<'_>> = match &sidecar.files {
        SidecarFiles::Valid(files) => files
            .iter()
            .map(|entry| {
                assert!(
                    !matches!(entry.role, FileRole::Audio | FileRole::TrackSheet { .. }),
                    "{} is a sidecar file read as a track or a sheet",
                    coven::path_text(&entry.file.version.path)
                );
                let columns = role_columns(&entry.role);
                Ok(StoredSidecarFile {
                    relative_path: &entry.file.relative_path,
                    path: &entry.file.version.path,
                    size: entry.file.version.size,
                    modified_at_ns: entry.file.version.modified_at_ns,
                    role: columns.role,
                    damage: None,
                    document_kind: columns.document_kind,
                    reading: reading_column(&entry.role)?,
                })
            })
            .collect::<Result<_, DbError>>()?,
        SidecarFiles::Invalid(files) => files
            .iter()
            .map(|file| {
                let columns = proposed_role_columns(file.role);
                assert!(
                    !matches!(
                        file.role,
                        ProposedRole::Audio | ProposedRole::DeepAudio { .. } | ProposedRole::Cue
                    ),
                    "{} is a sidecar file read as a track or a sheet",
                    coven::path_text(&file.file.path)
                );
                StoredSidecarFile {
                    relative_path: &file.relative_path,
                    path: &file.file.path,
                    size: file.file.size,
                    modified_at_ns: file.file.modified_at_ns,
                    role: columns.role,
                    damage: columns.audio_damage,
                    document_kind: columns.document_kind,
                    reading: None,
                }
            })
            .collect(),
        SidecarFiles::Downloading | SidecarFiles::ReleaseDownloading => Vec::new(),
    };
    let paths = path_column::hex_list(files.iter().map(|entry| entry.path));
    let superseded_keys: Vec<CandidateKey> =
        bae_store::statement_rows(sql, &EntriesHoldingFilesParams { paths: paths.clone() })?
            .into_iter()
            .map(|entry| entry.candidate_path)
            .collect();
    for key in &superseded_keys {
        delete_entry(sql, watched_folder_path, key)?;
    }
    // A sidecar an earlier reading stored for another folder that held one
    // of these files — the folder above, before this one held audio below
    // it — is replaced the same way.
    let touched = decoded(
        bae_store::statement_rows(
            sql,
            &FolderAndSidecarsHoldingParams { folder: folder_text.clone(), paths },
        )?
        .into_iter()
        .map(|sidecar| sidecar.folder),
    )?;
    delete_sidecars_at(sql, &touched)?;
    let state = match &sidecar.files {
        SidecarFiles::Valid(_) => "valid",
        SidecarFiles::Downloading => "downloading",
        SidecarFiles::ReleaseDownloading => "release_downloading",
        SidecarFiles::Invalid(_) => "invalid",
    };
    sql.run(&InsertSidecarParams {
        folder: &folder_text,
        watched_folder_path: coven::path_bytes(watched_folder_path),
        generation,
        state,
    })?;
    for (position, entry) in files.iter().enumerate() {
        sql.run(&InsertSidecarFileParams {
            folder: &folder_text,
            position: to_i64(position as u64, "a sidecar file's position")?,
            relative_path: entry.relative_path,
            absolute_path: coven::path_bytes(entry.path),
            size: to_i64(entry.size, "a sidecar file's size")?,
            modified_at_ns: entry.modified_at_ns,
            role: entry.role,
            audio_damage: entry.damage,
            document_kind: entry.document_kind,
            reading: entry.reading.clone(),
        })?;
    }
    let regrouped = crate::release_groupings::rebuild_groupings(sql, &superseded_keys, &touched)?;
    Ok(ScanItemWrite::Stored { superseded_keys, regrouped, found: false })
}

/// One sidecar file as its row stores it.
struct StoredSidecarFile<'a> {
    relative_path: &'a str,
    path: &'a Path,
    size: u64,
    modified_at_ns: i64,
    role: &'static str,
    damage: Option<&'static str>,
    document_kind: Option<&'static str>,
    reading: Option<String>,
}

// The sidecars of the folders `folders` names, a JSON array of their paths'
// bytes in hex.
coven::write!(
    DeleteSidecars(folders: String),
    r#"
    DELETE FROM scan_sidecar
    WHERE folder IN (SELECT unhex(wanted.value) FROM json_each(:folders) AS wanted)
"#
);

// The scanned folder entries that hold one of the files `paths` names, a JSON
// array of their paths' bytes in hex.
coven::read!(
    EntriesHoldingFiles(paths: String) { candidate_path: CandidateKey },
    r#"
    SELECT DISTINCT file.candidate_path
    FROM scan_candidate_file AS file
    JOIN scan_candidate AS candidate
      ON candidate.watched_folder_path = file.watched_folder_path
     AND candidate.path = file.candidate_path
    WHERE file.absolute_path IN (SELECT unhex(wanted.value) FROM json_each(:paths) AS wanted)
      AND candidate.source_kind = 'folder'
    ORDER BY file.candidate_path
"#
);

// `folder`, and the folders whose sidecar holds one of the files `paths`
// names.
coven::read!(
    FolderAndSidecarsHolding(folder: Vec<u8>, paths: String) { folder: Vec<u8> },
    r#"
    SELECT :folder AS folder
    UNION
    SELECT sidecar.folder
    FROM scan_sidecar_file AS sidecar
    WHERE sidecar.absolute_path IN (SELECT unhex(wanted.value) FROM json_each(:paths) AS wanted)
    ORDER BY 1
"#
);

// The folders whose sidecar holds one of the files `paths` names.
coven::read!(
    SidecarsHolding(paths: String),
    r#"
    SELECT DISTINCT sidecar.folder
    FROM scan_sidecar_file AS sidecar
    WHERE sidecar.absolute_path IN (SELECT unhex(wanted.value) FROM json_each(:paths) AS wanted)
    ORDER BY sidecar.folder
"#
);

// The sidecars under the root `root` that the scan `generation` did not
// write.
coven::read!(
    OtherGenerationSidecars(root: Vec<u8>, generation: i64),
    r#"
    SELECT sidecar.folder
    FROM scan_sidecar AS sidecar
    WHERE sidecar.watched_folder_path = :root AND sidecar.generation != :generation
    ORDER BY sidecar.folder
"#
);

// The sidecars at or below `folder` under the root `root` that the scan
// `generation` did not write.
coven::read!(
    OtherGenerationSidecarsUnder(
        folder: Vec<u8>,
        below_first: Vec<u8>,
        below_past: Vec<u8>,
        root: Vec<u8>,
        generation: i64,
    ),
    r#"
    SELECT sidecar.folder
    FROM scan_sidecar AS sidecar
    WHERE sidecar.folder >= :folder AND sidecar.folder < :below_past
          AND (sidecar.folder = :folder OR sidecar.folder >= :below_first)
      AND sidecar.watched_folder_path = :root AND sidecar.generation != :generation
    ORDER BY sidecar.folder
"#
);

/// The paths stored folder columns record.
fn decoded(folders: impl IntoIterator<Item = Vec<u8>>) -> Result<Vec<PathBuf>, DbError> {
    folders.into_iter().map(path_column::decode).collect()
}

/// Delete the sidecars stored for `folders`.
fn delete_sidecars_at(sql: &WriteContext<'_>, folders: &[PathBuf]) -> Result<(), DbError> {
    sql.run(&DeleteSidecarsParams {
        folders: path_column::hex_list(folders.iter().map(PathBuf::as_path)),
    })?;
    Ok(())
}

/// Delete every sidecar holding one of `item`'s files, now that a scanned
/// release holds them, and say which folders lost theirs.
pub(super) fn delete_sidecars_holding(
    sql: &WriteContext<'_>,
    item: &ScanItem,
) -> Result<Vec<PathBuf>, DbError> {
    let ScanItem::Valid(candidate) = item else {
        return Ok(Vec::new());
    };
    let paths = path_column::hex_list(
        candidate.files.files.iter().map(|entry| entry.file.version.path.as_path()),
    );
    let held = decoded(
        bae_store::statement_rows(sql, &SidecarsHoldingParams { paths })?
            .into_iter()
            .map(|sidecar| sidecar.folder),
    )?;
    delete_sidecars_at(sql, &held)?;
    Ok(held)
}

/// Delete every sidecar under `watched_folder_path` — at or below `under`,
/// when given — that `generation` did not write, and say which folders lost
/// theirs.
pub(super) fn prune_sidecars(
    sql: &WriteContext<'_>,
    watched_folder_path: &Path,
    generation: i64,
    under: Option<&Path>,
) -> Result<Vec<PathBuf>, DbError> {
    let root = coven::path_bytes(watched_folder_path);
    let pruned = decoded(match under {
        None => {
            bae_store::statement_rows(sql, &OtherGenerationSidecarsParams { root, generation })?
                .into_iter()
                .map(|sidecar| sidecar.folder)
                .collect::<Vec<_>>()
        }
        Some(under) => {
            let (below_first, below_past) = bae_import_base::watched_path::paths_below(under);
            bae_store::statement_rows(
                sql,
                &OtherGenerationSidecarsUnderParams {
                    folder: coven::path_bytes(under),
                    below_first,
                    below_past,
                    root,
                    generation,
                },
            )?
            .into_iter()
            .map(|sidecar| sidecar.folder)
            .collect()
        }
    })?;
    delete_sidecars_at(sql, &pruned)?;
    Ok(pruned)
}
