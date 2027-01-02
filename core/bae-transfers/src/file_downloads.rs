//! Where each file of a release stands in the release's download, while coven
//! pins the release or moves it to this device.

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

// Each file of a release whose download waits its turn or runs: the download's
// kind, and where the file stands. A pin's file is done once coven has pinned
// it or has it whole for the write that pins the release's files together, and a
// move's once coven has placed its copy in the chosen folder.
coven::fragment!(
    ReleaseFileDownload complete {
        download_kind: coven::DownloadKind,
        download_stage: FileDownloadStage,
        download_file_id: sql,
        download_release_id: sql,
    },
    r#"
    SELECT file.file_id AS download_file_id, file.release_id AS download_release_id,
           queued.kind AS download_kind,
           CASE WHEN pin.file IS NOT NULL OR whole.file IS NOT NULL OR placed.file IS NOT NULL
                THEN 'done'
                WHEN downloading.file IS NOT NULL THEN 'downloading'
                ELSE 'waiting'
           END AS download_stage
    FROM @bae_records::records::spread_fragments::ReleaseFileRow AS file
    JOIN @crate::download_entry::QueuedDownloadEntry AS queued
      ON queued.release_id = file.release_id
         AND (queued.running OR queued.state IN ('queued', 'retrying'))
    LEFT JOIN coven_pins AS pin ON queued.kind = 'pin' AND pin.file = file.stored_file
    LEFT JOIN coven_pin_downloaded AS whole
           ON queued.kind = 'pin' AND whole.file = file.stored_file
    LEFT JOIN coven_device_only_placed AS placed
           ON queued.kind = 'move' AND placed.file = file.stored_file
    LEFT JOIN coven_downloading AS downloading ON downloading.file = file.stored_file
"#
);

// Each file of the release `release` while its download waits its turn or runs.
#[cfg(any(test, feature = "test-utils"))]
coven::read!(
    FileDownloadsOfRelease(release: String) {
        file_id: String,
        kind: coven::DownloadKind,
        stage: FileDownloadStage,
    },
    r#"
    SELECT download.download_file_id AS file_id, download.download_kind AS kind,
           download.download_stage AS stage
    FROM @crate::file_downloads::ReleaseFileDownload AS download
    WHERE download.download_release_id = :release
"#
);

/// Each file of a release that coven pins or moves, by its id,
/// with what the download does and where the file stands in it.
#[cfg(any(test, feature = "test-utils"))]
pub type FileDownloads =
    std::collections::BTreeMap<String, (coven::DownloadKind, FileDownloadStage)>;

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
