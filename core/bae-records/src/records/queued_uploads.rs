//! What this device's upload queue holds of the library's rows, read from
//! coven's `coven_uploads` beside them.

use super::*;
use crate::UploadProgress;

// How many of the release `:release`'s files wait in this device's upload
// queue.
#[cfg(any(test, feature = "test-utils"))]
coven::read!(
    ReleaseQueuedFileCount(release: String) { queued: i64 },
    r#"
    SELECT COUNT(*) AS queued FROM release_files AS f
    JOIN coven_uploads AS upload ON upload.file = f.file
    WHERE f.release_id = :release
"#
);

// Whether any of the release `:release`'s files waits in this device's upload
// queue.
#[cfg(any(test, feature = "test-utils"))]
coven::read!(
    ReleaseHasQueuedFile(release: String) { queued: bool },
    r#"
    SELECT EXISTS (SELECT 1 FROM release_files AS f
                   JOIN coven_uploads AS upload ON upload.file = f.file
                   WHERE f.release_id = :release) AS queued
"#
);

// Whether the release file `:file` waits in this device's upload queue.
#[cfg(any(test, feature = "test-utils"))]
coven::read!(
    ReleaseFileQueued(file: String) { queued: bool },
    r#"
    SELECT EXISTS (SELECT 1 FROM release_files AS f
                   JOIN coven_uploads AS upload ON upload.file = f.file
                   WHERE f.id = :file) AS queued
"#
);

// Each release with files this process is sending now, and how many. One row
// per upload in flight is read, each release file found by its file.
coven::fragment!(
    ReleaseSending { files: sql, release_id: sql },
    r#"
    SELECT f.release_id, COUNT(*) AS files
    FROM coven_sending AS sending
    JOIN release_files AS f ON f.file = sending.file
    GROUP BY f.release_id
"#
);

// Whether this process is sending a file now, of any kind: a release's, or a
// cover's, an artist picture's or an avatar's. `release_file_sending` says
// whether one of those it sends is a release's. One row always.
coven::fragment!(
    UploadSending complete { upload_sending: bool, release_file_sending: bool },
    r#"
    SELECT EXISTS (SELECT 1 FROM coven_sending) AS upload_sending,
           EXISTS (SELECT 1 FROM @crate::records::queued_uploads::ReleaseSending AS releases)
               AS release_file_sending
"#
);

// What holds the upload queue back, as one row: `upload_paused` says whether
// the person paused uploads, `upload_wait` names the wait
// ([`UploadQueueHeld::wait`] gives what it names) and `upload_wait_at` is the earliest
// time coven gives a file's wait to end. Each file's wait is coven's, as
// `coven_upload_phases` gives it, read once. The first that holds names the
// wait: `paused` while the person paused uploads or sync isn't running;
// nothing while a file is being sent; `offline` while coven says that the device
// can't reach storage; `metered` while a file waits for an unmetered network;
// `retrying` while a file waits for its retry or a provider's cooldown to end.
// NULL when nothing holds the queue. `upload_queued` says whether the queue
// holds a file.
coven::fragment!(
    UploadQueueHeld complete {
        upload_paused: bool,
        upload_wait: Option<String>,
        upload_wait_at: Option<i64>,
        upload_queued: bool,
    },
    r#"
    SELECT pause.paused AS upload_paused,
           CASE
               WHEN pause.paused OR phases.not_syncing THEN 'paused'
               WHEN phases.sending THEN NULL
               WHEN phases.offline THEN 'offline'
               WHEN phases.metered THEN 'metered'
               WHEN phases.wait_at IS NOT NULL THEN 'retrying'
           END AS upload_wait, phases.wait_at AS upload_wait_at,
           EXISTS (SELECT 1 FROM coven_upload_queue) AS upload_queued
    FROM coven_upload_pause AS pause,
         (SELECT MAX(wait = 'not_syncing') AS not_syncing,
                 MAX(phase = 'uploading') AS sending,
                 MAX(wait = 'offline') AS offline,
                 MAX(wait = 'metered') AS metered,
                 MIN(at) AS wait_at
          FROM coven_upload_phases) AS phases
"#
);

// Each file waiting in this device's upload queue: whether this process is
// sending it now, the record of what it waits for, and the text of the error
// behind that record when coven keeps it.
coven::fragment!(
    FileUpload complete {
        uploading_file: coven::FileId,
        sending: bool,
        pending: Option<coven::PendingRecord>,
        pending_cause: Option<String>,
    },
    r#"
    SELECT upload.file AS uploading_file, upload.sending, upload.pending,
           (SELECT kept.cause FROM coven_pending AS kept
            WHERE kept.file = upload.file AND kept.record = upload.pending) AS pending_cause
    FROM coven_uploads AS upload
"#
);

// Each file the person imported, by where its original is, with what the
// first move that found that original missing or changed waits on; NULL while
// no move did.
coven::fragment!(
    OriginalMoveRecord complete {
        original_file: coven::FileId,
        move_record: Option<coven::PendingRecord>,
    },
    r#"
    SELECT original.file AS original_file,
           (SELECT kept.record FROM coven_pending AS kept
            WHERE kept.position = (SELECT MIN(failed.position) FROM coven_pending AS failed
                                   WHERE failed.subject_kind = 'move'
                                     AND failed.reason_kind = 'original'
                                     AND failed.original_path = original.path)) AS move_record
    FROM coven_user_files AS original
"#
);

// What each file of the release `:release` waits on because a move found its
// original missing or changed.
#[cfg(any(test, feature = "test-utils"))]
coven::read!(
    ReleaseMoveProblems(release: String) { move_record: Option<coven::PendingRecord> },
    r#"
    SELECT moved.move_record
    FROM @crate::records::file_fragments::ReleaseFileName AS file
    JOIN @crate::records::queued_uploads::OriginalMoveRecord AS moved
      ON moved.original_file = file.file
    WHERE file.release_id = :release AND moved.move_record IS NOT NULL
"#
);

/// Follow what each file of `release_id` waits on because a move found its
/// original missing or changed, for a test that waits for one.
#[cfg(any(test, feature = "test-utils"))]
pub fn subscribe_move_problems(
    store: &bae_store::Store,
    release_id: &str,
) -> coven::LiveQuery<Vec<coven::PendingRecord>, DbError> {
    store
        .subscribe(ReleaseMoveProblemsParams { release: release_id.to_string() })
        .process(|rows| Ok(rows.into_iter().filter_map(|row| row.move_record).collect()))
}

/// Follow how many of `release_id`'s files wait in this device's upload
/// queue, for a test that waits for them to leave it.
#[cfg(any(test, feature = "test-utils"))]
pub fn subscribe_queued_file_count(
    store: &bae_store::Store,
    release_id: &str,
) -> coven::LiveQuery<i64, DbError> {
    store
        .subscribe_row(ReleaseQueuedFileCountParams { release: release_id.to_string() })
        .process(|row| Ok(row.queued))
}

impl UploadQueueHeld {
    /// What holds the upload queue back; `None` when nothing does.
    pub fn wait(&self) -> Result<Option<TransferWait>, DbError> {
        self.upload_wait
            .as_deref()
            .map(|name| {
                TransferWait::named(name, self.upload_wait_at)
                    .ok_or_else(|| DbError::unreadable("the upload queue's wait", name))
            })
            .transpose()
    }
}

impl TransferWait {
    /// The wait that a read of a queue names `name`, whose retry is due at
    /// `at_ms`; `None` when `name` names no wait, or a retry has no time.
    pub fn named(name: &str, at_ms: Option<i64>) -> Option<Self> {
        Some(match name {
            "paused" => Self::Paused,
            "offline" => Self::Offline,
            "metered" => Self::Metered,
            "retrying" => Self::Retrying { at_ms: at_ms? },
            _ => return None,
        })
    }
}

/// The upload progress of a release with queued files, `waiting` of which
/// only wait and `sending` of which are being sent. A count below zero, or
/// past a `u32`, is refused.
pub fn upload_progress(waiting: i64, sending: i64) -> Result<UploadProgress, DbError> {
    let count = |value: i64| {
        u32::try_from(value)
            .map_err(|_error| DbError::unreadable("a release's upload count", value))
    };
    Ok(UploadProgress { queued: count(waiting)?, uploading: count(sending)? })
}

impl crate::release_storage::ReleaseStorage {
    /// What of the release waits in this device's upload queue; `None` when
    /// none of its files waits. A count below zero, or past a `u32`, is
    /// refused.
    pub fn upload(&self) -> Result<Option<DbReleaseUpload>, DbError> {
        release_upload(
            self.queued_count,
            (self.waiting_files, self.sending_files, self.stored_files),
            self.missing_original_file.as_deref(),
        )
    }
}

impl crate::release_storage::ReleaseBandStorage {
    /// What of the release waits in this device's upload queue, as
    /// [`ReleaseStorage::upload`](crate::release_storage::ReleaseStorage::upload)
    /// reads it.
    pub fn upload(&self) -> Result<Option<DbReleaseUpload>, DbError> {
        release_upload(
            self.queued_count,
            (self.waiting_files, self.sending_files, self.stored_files),
            self.missing_original_file.as_deref(),
        )
    }
}

/// The upload of a release with `queued` files in the upload queue, from its
/// storage row's counts of waiting, sending and stored files and the file
/// whose original is missing.
fn release_upload(
    queued: i64,
    (waiting, sending, stored): (i64, i64, i64),
    missing_original: Option<&str>,
) -> Result<Option<DbReleaseUpload>, DbError> {
    if queued == 0 {
        return Ok(None);
    }
    let UploadProgress { queued: waiting, uploading: sending } = upload_progress(waiting, sending)?;
    let stored = u32::try_from(stored)
        .map_err(|_error| DbError::unreadable("a release's upload count", stored))?;
    let missing = if sending > 0 { None } else { missing_original.map(str::to_owned) };
    Ok(Some(DbReleaseUpload { waiting, sending, stored, missing }))
}

// What this process is sending now, as one row: each file in flight, a
// cover's or a picture's among them, with the release and size of a release's
// file; each release with files in flight, found by its files from them, with
// the bytes of its files stored of its whole size; and whether the person
// paused uploads. One row per upload in flight is read.
coven::read!(
    SendingUploads {
        files: json<Vec<crate::models::DbSendingFile>>,
        releases: json<Vec<crate::models::DbSendingRelease>>,
        paused: bool
    },
    r#"
    SELECT (SELECT json_group_array(json_object(
                       'file', sending.file, 'release_id', f.release_id,
                       'file_size', CASE WHEN f.id IS NOT NULL THEN stored.size END))
            FROM coven_sending AS sending
            LEFT JOIN release_files AS f ON f.file = sending.file
            LEFT JOIN coven_files AS stored ON stored.id = sending.file) AS files,
           (SELECT json_group_array(json_object(
                       'release_id', storage.release_id,
                       'bytes_stored', storage.bytes_stored,
                       'bytes_total', storage.total_size))
            FROM @crate::release_storage::ReleaseStorage AS storage
            WHERE storage.release_id IN (
                SELECT f.release_id
                FROM coven_sending AS sending
                JOIN release_files AS f ON f.file = sending.file)) AS releases,
           pause.paused AS paused
    FROM coven_upload_pause AS pause
"#
);

/// What this process is sending now, as [`SendingUploads`] reads it.
fn sending_uploads_of(row: SendingUploadsRow) -> Result<DbSendingUploads, DbError> {
    Ok(DbSendingUploads { files: row.files, releases: row.releases, paused: row.paused })
}

impl Records {
    /// How many of the release's files still wait to upload from this device.
    #[cfg(any(test, feature = "test-utils"))]
    pub async fn count_pending_uploads_for_release(
        &self,
        release_id: &str,
    ) -> Result<i64, DbError> {
        let statement = ReleaseQueuedFileCountParams { release: release_id.to_string() };
        Ok(self.store.read_row(statement).await?.queued)
    }

    /// Whether any of the release's files still waits to upload from this
    /// device.
    #[cfg(any(test, feature = "test-utils"))]
    pub async fn has_pending_uploads_for_release(&self, release_id: &str) -> Result<bool, DbError> {
        let statement = ReleaseHasQueuedFileParams { release: release_id.to_string() };
        Ok(self.store.read_row(statement).await?.queued)
    }

    /// [`Self::has_pending_uploads_for_release`], live: it reruns as the
    /// release's files enter and leave the upload queue.
    #[cfg(any(test, feature = "test-utils"))]
    pub fn subscribe_has_pending_uploads_for_release(
        &self,
        release_id: &str,
    ) -> coven::LiveQuery<bool, DbError> {
        let statement = ReleaseHasQueuedFileParams { release: release_id.to_string() };
        self.store.subscribe_row(statement).process(|row| Ok(row.queued))
    }

    /// The files this process is sending now and the releases they belong
    /// to with the bytes of each stored, live: it reruns as files start and
    /// stop being sent or the person pauses uploads. How far each file has
    /// got is coven's upload watch.
    pub fn subscribe_sending_uploads(&self) -> coven::LiveQuery<DbSendingUploads, DbError> {
        self.store.subscribe_row(SendingUploadsParams {}).process(sending_uploads_of)
    }

    /// Whether a release file's coven file still waits to upload from this
    /// device.
    #[cfg(any(test, feature = "test-utils"))]
    pub async fn has_pending_cloud_upload(&self, file_id: &str) -> Result<bool, DbError> {
        let statement = ReleaseFileQueuedParams { file: file_id.to_string() };
        Ok(self.store.read_row(statement).await?.queued)
    }
}

#[cfg(test)]
#[path = "queued_uploads_tests.rs"]
mod tests;
