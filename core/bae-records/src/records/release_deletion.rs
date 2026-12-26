use super::*;
use bae_diagnostics::kind_only_error;

/// What a deletion deletes: one release, or every release of an album.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Deleted {
    Release(String),
    Album(String),
}

impl std::fmt::Display for Deleted {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Release(id) => write!(f, "release {id}"),
            Self::Album(id) => write!(f, "album {id}"),
        }
    }
}

/// Why a deletion was refused. Nothing of it landed; the person may ask for
/// it again.
#[derive(Debug, thiserror::Error)]
pub enum DeletionRefusal {
    /// What the deletion deletes changed between its plan and its write: a
    /// release moved, came or went, or its files or cover changed.
    #[error("the delete plan for {0} changed after planning")]
    PlanChanged(Deleted),
}

kind_only_error!(DeletionRefusal { PlanChanged });

/// Why a deletion did not commit.
pub type DeletionError = WriteError<DeletionRefusal>;

/// The rows a deletion was planned against. Rechecking inside the write refuses
/// a deletion when the release moved or its files changed meanwhile. Each coven
/// file the deleted rows referenced goes with its last reference.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReleaseDeletion {
    release_id: String,
    album_id: String,
    /// File ids and the coven files they reference, in the release's file
    /// order.
    files: Vec<(String, coven::FileId)>,
    /// The cover's coven file, when the release has a cover.
    cover: Option<coven::FileId>,
}

impl ReleaseDeletion {
    pub fn release_id(&self) -> &str {
        &self.release_id
    }

    pub fn album_id(&self) -> &str {
        &self.album_id
    }

    pub(super) fn plan_on<Q: bae_store::ReadStatements>(
        sql: &Q,
        release_id: &str,
    ) -> Result<Option<Self>, DbError> {
        let Some(release) = super::release_with_files::release_with_files_on(sql, release_id)?
        else {
            return Ok(None);
        };
        Ok(Some(Self {
            release_id: release_id.to_string(),
            album_id: release.album_id,
            files: release.files.into_iter().map(|file| (file.id, file.file)).collect(),
            cover: release.cover_file,
        }))
    }

    pub(super) fn apply_on(&self, sql: &WriteContext<'_>) -> Result<(), DeletionError> {
        let current = Self::plan_on(sql, &self.release_id)?;
        if current.as_ref() != Some(self) {
            return Err(WriteError::Refused(DeletionRefusal::PlanChanged(Deleted::Release(
                self.release_id.clone(),
            ))));
        }
        Ok(())
    }
}

/// Why deleting what a person asked to delete failed: what they named is not
/// in the library, or the deletion did not commit.
#[derive(Debug, thiserror::Error)]
pub enum RequestedDeletionError {
    /// The album is not in the library: it was deleted, here or on another
    /// device, or holds no release, before the deletion read it.
    #[error("album {album_id} is not in the library")]
    AlbumMissing { album_id: String },
    /// The release is not in the library: it was deleted, here or on another
    /// device, before the deletion read it.
    #[error("release {release_id} is not in the library")]
    ReleaseMissing { release_id: String },
    /// The store could not read what the deletion plans against.
    #[error(transparent)]
    Database(#[from] DbError),
    /// The deletion's write was refused or failed.
    #[error(transparent)]
    Deletion(DeletionError),
}

impl Records {
    /// Delete an album: every release it holds goes, with what each owns, in
    /// one transaction, as [`Self::delete_requested_release`] deletes one.
    /// Each coven file of theirs goes with its last reference, and the album
    /// goes with its last release. An album holding no release is not in the
    /// library, and deleting it is refused.
    ///
    /// The queue's rows leave in the delete's own transaction, and the player,
    /// following the tracks it holds, moves off a deleted one.
    pub async fn delete_requested_album(
        &self,
        album_id: &str,
    ) -> Result<(), RequestedDeletionError> {
        let releases = self.get_releases_for_album(album_id).await?;
        if releases.is_empty() {
            return Err(RequestedDeletionError::AlbumMissing { album_id: album_id.to_string() });
        }
        let mut deletions = Vec::new();
        for release in &releases {
            // Each plan names the rows and coven files it was read against;
            // the write refuses a release that changed since.
            let deletion = self.plan_release_deletion(&release.id).await?.ok_or_else(|| {
                RequestedDeletionError::ReleaseMissing { release_id: release.id.clone() }
            })?;
            deletions.push(deletion);
        }
        self.delete_album_with_cleanup(album_id, deletions)
            .await
            .map_err(RequestedDeletionError::Deletion)
    }

    /// Delete a release and its data. The rows go in one transaction, taking
    /// the album with them if this was its last release. Coven owns retention
    /// of files still referenced by committed uploads or shared history. True
    /// when the album went.
    pub async fn delete_requested_release(
        &self,
        release_id: &str,
    ) -> Result<bool, RequestedDeletionError> {
        let deletion = self.plan_release_deletion(release_id).await?.ok_or_else(|| {
            RequestedDeletionError::ReleaseMissing { release_id: release_id.to_string() }
        })?;
        self.delete_release_with_cleanup(deletion).await.map_err(RequestedDeletionError::Deletion)
    }
}
