//! The writes that ask coven to download releases: to pin them, or to bring
//! them back to this device. Each release is one download of coven's, named by
//! the release's id.

use bae_diagnostics::{error_kind, ErrorFields, TypedError};
use bae_store::{statement_rows, DbError, WriteContext};
#[cfg(desktop)]
use bae_types::release_storage::ReleaseStorageAction;

use crate::storage_moves::release_files_on;

/// Why bae asks coven for no download of a release that the person asked for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum DownloadRefusal {
    /// The release has no files.
    #[error("the release has no files")]
    NoFiles,
    /// The release has no folder name, so a move can't name the folder its
    /// files go into.
    #[cfg(desktop)]
    #[error("the release has no source folder name, so bae can't name its folder")]
    NoSourceFolder,
}

impl TypedError for DownloadRefusal {
    fn record(&self, fields: &mut ErrorFields) {
        #[cfg(desktop)]
        fields.kind(error_kind!(self, DownloadRefusal { NoFiles, NoSourceFolder }));
        #[cfg(not(desktop))]
        fields.kind(error_kind!(self, DownloadRefusal { NoFiles }));
    }
}

/// What one write that asked coven for downloads did.
#[derive(Debug, Default)]
pub(crate) struct DownloadsAsked {
    /// Each release that coven has a download of now.
    pub asked: Vec<String>,
    /// Each release asked for that the library no longer has, in the order
    /// asked.
    pub missing: Vec<String>,
    /// Each release that bae asked coven for no download of, with why.
    pub refused: Vec<(String, DownloadRefusal)>,
}

// Each release of the JSON array `releases`, in the array's order: whether the
// library has it, and whether this device keeps its files whole.
coven::read!(
    ReleasesToPin(releases: String) { release: String, held: bool, pinned: bool },
    r#"
    SELECT asked.value AS release, storage.release_id IS NOT NULL AS held,
           COALESCE(storage.pinned, 0) AS pinned
    FROM json_each(:releases) AS asked
    LEFT JOIN @bae_records::release_storage::ReleaseStorage AS storage
           ON storage.release_id = asked.value
    WHERE asked.value IS NOT NULL
    ORDER BY asked.key
"#
);

/// Ask coven to pin each release of `release_ids`, in order. One that this
/// device pins whole already stays as it is, and so does one that coven is
/// pinning. One whose download failed or waits becomes a new pin in its place.
pub(crate) fn ask_pins_on(
    sql: &WriteContext<'_>,
    release_ids: &[String],
) -> Result<DownloadsAsked, DbError> {
    let releases = serde_json::Value::from(release_ids.to_vec()).to_string();
    let mut done = DownloadsAsked::default();
    for row in statement_rows(sql, &ReleasesToPinParams { releases })? {
        if !row.held {
            done.missing.push(row.release);
        } else if !row.pinned {
            let files = release_files_on(sql, &row.release)?;
            if files.is_empty() {
                done.refused.push((row.release, DownloadRefusal::NoFiles));
            } else {
                sql.pin(&row.release, &files)?;
                done.asked.push(row.release);
            }
        }
    }
    Ok(done)
}

/// Ask coven to pin each release of `release_ids`, in order, with `file` in the
/// place of the release's files, in the write of a test that sets up a library
/// with downloads and no file of its own for each release.
#[cfg(any(test, feature = "test-utils"))]
pub fn queue_pins_of_file_on(
    sql: &WriteContext<'_>,
    release_ids: &[String],
    file: coven::FileId,
) -> Result<(), DbError> {
    for release_id in release_ids {
        sql.pin(release_id, &[file])?;
    }
    Ok(())
}

// The release `:release`'s files, in the order its file list shows them, which
// is the order coven copies them in, each with its name and the name of the
// release's folder.
#[cfg(desktop)]
coven::read!(
    FilesToMove(release: String) { file: coven::FileId },
    r#"
    SELECT filed.source_folder_name, stored.stored_file AS file, stored.original_filename
    FROM @bae_records::records::release_fragments::Release AS filed
    JOIN @bae_records::records::spread_fragments::ReleaseFileRow AS stored
      ON stored.release_id = filed.release_id
    WHERE filed.release_id = :release
    ORDER BY stored.original_filename COLLATE natural_order, stored.file_id
"#
);

/// Ask coven to bring each release of `release_ids` that still offers Move to
/// This Device back to this device, in order, each into a folder of its own
/// below `folder`.
#[cfg(desktop)]
pub(crate) fn ask_moves_on(
    sql: &WriteContext<'_>,
    release_ids: &[String],
    folder: &std::path::Path,
) -> Result<DownloadsAsked, DbError> {
    let mut done = DownloadsAsked::default();
    let offering = crate::storage_actions::offering_on(
        sql,
        release_ids,
        ReleaseStorageAction::MoveToThisDevice,
    )?;
    for release_id in offering {
        match local_copy_paths_on(sql, &release_id)? {
            Ok(files) => {
                sql.make_device_only(&release_id, folder, files)?;
                done.asked.push(release_id);
            }
            Err(refusal) => done.refused.push((release_id, refusal)),
        }
    }
    Ok(done)
}

/// Each file of `release_id` with the path below the person's folder that its
/// copy goes to: the release's folder, then the file's names. Covers keep
/// their coven files: they are bae's own, and every device shows them.
///
/// `original_filename` and `source_folder_name` are synced columns another
/// device may have written, so each path is its names, and coven writes each
/// name through the rule it uses for its own copies (see
/// [`bae_records::stored_name`]): every name is one name inside the person's
/// folder.
#[cfg(desktop)]
fn local_copy_paths_on(
    sql: &WriteContext<'_>,
    release_id: &str,
) -> Result<Result<Vec<(coven::FileId, coven::RelativePath)>, DownloadRefusal>, DbError> {
    let files = statement_rows(sql, &FilesToMoveParams { release: release_id.to_string() })?;
    if files.is_empty() {
        return Ok(Err(DownloadRefusal::NoFiles));
    }
    let paths = files.into_iter().map(|row| {
        let folder = row.source_folder_name.ok_or(DownloadRefusal::NoSourceFolder)?;
        Ok((row.file, bae_records::stored_name::copy_path(&folder, &row.original_filename)))
    });
    Ok(paths.collect())
}
