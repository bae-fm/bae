//! The writes that move releases' files: to the cloud, each release in a
//! write of its own, and out of the pinned cache, a whole selection in one
//! write.

use bae_diagnostics::{error_kind, ErrorFields, TypedError};
use bae_store::statement_rows;
use bae_store::DbError;
use bae_store::Store;
use bae_store::WriteContext;
use bae_store::WriteError;
use bae_types::release_storage::ReleaseStorageAction;

use crate::storage_actions::offering_on;

// The coven files of a release's files, in their ids' order.
coven::read!(
    FilesOfRelease(release: String) { file: coven::FileId },
    r#"
    SELECT stored.stored_file AS file
    FROM @bae_records::records::spread_fragments::ReleaseFileRow AS stored
    WHERE stored.release_id = :release
    ORDER BY stored.file_id
"#
);

/// Why [`move_release_to_cloud`] or coven refused the write that moves a
/// release's files to the cloud. The refused write changes nothing.
#[derive(Debug, thiserror::Error)]
pub enum StorageMoveRefusal {
    /// The release holds no files.
    #[error("the release has no files")]
    NoFiles,
    /// coven refused to move a file of the release, and its error says why:
    /// the file is on another device only, it is in the cloud already, it is
    /// in a move already (one still moving, or a failed one that the person
    /// cancels to move the file again), or this device has no record of it.
    #[error("coven refused to move a file of the release: {0}")]
    Coven(Box<coven::DbError>),
}

impl TypedError for StorageMoveRefusal {
    fn record(&self, fields: &mut ErrorFields) {
        fields.kind(error_kind!(self, StorageMoveRefusal { NoFiles, Coven }));
        match self {
            Self::Coven(error) => error.record(fields),
            Self::NoFiles => {}
        }
    }
}

/// Why a write that moves a release's files to the cloud did not commit.
pub type StorageMoveError = WriteError<StorageMoveRefusal>;

/// [`move_release_on`] in one write, for a release the person confirmed:
/// `None` when the release no longer offers Upload, and the write then changes
/// nothing.
pub(crate) async fn move_offered_release_to_cloud(
    store: &Store,
    release_id: String,
) -> Result<Option<u32>, StorageMoveError> {
    store
        .write(move |sql| {
            let asked = std::slice::from_ref(&release_id);
            if offering_on(&sql, asked, ReleaseStorageAction::Upload)?.is_empty() {
                return Ok(None);
            }
            move_release_on(&sql, &release_id).map(Some)
        })
        .await
}

/// [`move_release_on`] in one write, whether or not the release offers Upload,
/// for a test that queues uploads: with no storage set up they wait, as they do
/// after the person disconnects storage.
#[cfg(any(test, feature = "test-utils"))]
pub async fn move_release_to_cloud(
    store: &Store,
    release_id: String,
) -> Result<u32, StorageMoveError> {
    store.write(move |sql| move_release_on(&sql, &release_id)).await
}

/// Move every file of `release_id` to the cloud, as one move, and return how
/// many files it moved. coven reads no original now, since each upload checks
/// the bytes it sends against the hashes the import's read recorded, and
/// switches the release's files to the cloud together once all are stored,
/// changing no row. coven refuses the move when any file can't move, and the
/// write then changes nothing.
fn move_release_on(sql: &WriteContext<'_>, release_id: &str) -> Result<u32, StorageMoveError> {
    let files = release_files_on(sql, release_id)?;
    if files.is_empty() {
        return Err(WriteError::Refused(StorageMoveRefusal::NoFiles));
    }
    let count = u32::try_from(files.len()).expect("a release's files fit a u32");
    sql.move_to_cloud(files.into_iter().map(coven::MoveFile::User).collect()).map_err(|error| {
        match error {
            coven::DbError::FileAbsent { .. }
            | coven::DbError::NotThisDevice { .. }
            | coven::DbError::NotDeviceOnlyHere { .. }
            | coven::DbError::FileInMove { .. } => {
                WriteError::Refused(StorageMoveRefusal::Coven(Box::new(error)))
            }
            error => error.into(),
        }
    })?;
    Ok(count)
}

/// Unpin every file of `release_id`, as [`unpin_releases`] does for a
/// release. coven has nothing to remove for a file on one device only.
pub(crate) fn unpin_files_on(sql: &WriteContext<'_>, release_id: &str) -> Result<(), DbError> {
    sql.unpin(&release_files_on(sql, release_id)?)?;
    Ok(())
}

/// The coven files of `release_id`'s files, in their ids' order.
fn release_files_on(
    sql: &WriteContext<'_>,
    release_id: &str,
) -> Result<Vec<coven::FileId>, DbError> {
    let statement = FilesOfReleaseParams { release: release_id.to_string() };
    Ok(statement_rows(sql, &statement)?.into_iter().map(|row| row.file).collect())
}

/// Unpin the files of each release of `release_ids` that still offers Unpin,
/// in one write, and return each with how many files it holds, in the
/// selection's order: coven removes each file's copies from this device in
/// that write, the pinned whole copy and any cached chunks alike, and the
/// partial download a pin left. Nothing else is evicted, whatever room the
/// budget has, and coven has nothing to remove for a file on one device only.
/// No transition is shown on the way.
pub async fn unpin_releases(
    store: &Store,
    release_ids: Vec<String>,
) -> Result<Vec<(String, u32)>, DbError> {
    store
        .write(move |sql| {
            let mut unpinned = Vec::new();
            for release_id in offering_on(&sql, &release_ids, ReleaseStorageAction::Unpin)? {
                let files = release_files_on(&sql, &release_id)?;
                let count = u32::try_from(files.len()).expect("a release's files fit a u32");
                sql.unpin(&files)?;
                unpinned.push((release_id, count));
            }
            Ok(unpinned)
        })
        .await
}
