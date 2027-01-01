//! Where each file of a release stands in the release's download, while the
//! download queue pins the release or moves it to this device.

/// Where a file of a release stands in the release's download.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FileDownloadStage {
    Waiting,
    Downloading,
    Done,
}

impl rusqlite::types::FromSql for FileDownloadStage {
    fn column_result(value: rusqlite::types::ValueRef<'_>) -> rusqlite::types::FromSqlResult<Self> {
        match value.as_str()? {
            "waiting" => Ok(Self::Waiting),
            "downloading" => Ok(Self::Downloading),
            "done" => Ok(Self::Done),
            other => Err(rusqlite::types::FromSqlError::Other(
                format!("{other:?} is no download stage").into(),
            )),
        }
    }
}

// Each file of a release whose download waits its turn or runs: the entry's
// kind, and where the file stands. A pin checks coven's pinned and downloading files.
// A move checks the copies coven has placed and the one it is downloading into
// the chosen folder.
coven::fragment!(
    ReleaseFileDownload complete {
        download_kind: crate::DownloadKind,
        download_stage: FileDownloadStage,
        download_file_id: sql,
        download_release_id: sql,
    },
    r#"
    SELECT file.file_id AS download_file_id, file.release_id AS download_release_id,
           queued.kind AS download_kind,
           CASE queued.kind
               WHEN 'pin' THEN CASE
                   WHEN pin.file IS NOT NULL THEN 'done'
                   WHEN downloading.file IS NOT NULL THEN 'downloading'
                   ELSE 'waiting' END
               WHEN 'move_to_this_device' THEN CASE
                   WHEN queued.state = 'queued' THEN 'waiting'
                   WHEN placed.file IS NOT NULL THEN 'done'
                   WHEN copying.file IS NOT NULL THEN 'downloading'
                   ELSE 'waiting' END
           END AS download_stage
    FROM @bae_records::records::spread_fragments::ReleaseFileRow AS file
    JOIN @crate::download_entry::QueuedDownloadEntry AS queued
      ON queued.release_id = file.release_id AND queued.state IN ('queued', 'active')
    LEFT JOIN coven_pins AS pin ON queued.kind = 'pin' AND pin.file = file.stored_file
    LEFT JOIN coven_downloading AS downloading
           ON queued.kind = 'pin' AND downloading.file = file.stored_file
    LEFT JOIN coven_device_only_placed AS placed
           ON queued.kind = 'move_to_this_device' AND placed.file = file.stored_file
    LEFT JOIN coven_device_only_downloading AS copying
           ON queued.kind = 'move_to_this_device' AND copying.file = file.stored_file
"#
);

// Each file of the release `release` while its download waits its turn or runs.
#[cfg(any(test, feature = "test-utils"))]
coven::read!(
    FileDownloadsOfRelease(release: String) {
        file_id: String,
        kind: crate::DownloadKind,
        stage: FileDownloadStage,
    },
    r#"
    SELECT download.download_file_id AS file_id, download.download_kind AS kind,
           download.download_stage AS stage
    FROM @crate::file_downloads::ReleaseFileDownload AS download
    WHERE download.download_release_id = :release
"#
);

/// Each file of a release that the download queue pins or moves, by its id,
/// with what the download does and where the file stands in it.
#[cfg(any(test, feature = "test-utils"))]
pub type FileDownloads =
    std::collections::BTreeMap<String, (crate::DownloadKind, FileDownloadStage)>;

/// Follow where each file of `release_id` stands in its download, for a test
/// that waits on it.
#[cfg(any(test, feature = "test-utils"))]
pub fn subscribe_file_downloads(
    store: &bae_store::Store,
    release_id: &str,
) -> coven::LiveQuery<FileDownloads, bae_store::DbError> {
    store.subscribe(FileDownloadsOfReleaseParams { release: release_id.to_string() }).process(
        |rows| Ok(rows.into_iter().map(|row| (row.file_id, (row.kind, row.stage))).collect()),
    )
}
