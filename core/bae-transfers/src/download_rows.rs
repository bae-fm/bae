//! The library's downloads as a list shows them, in the order asked: coven's
//! rows, each beside how much of its release there is.

// Each download, with its place in the order asked. `file_count` and
// `total_size` are the release's as the person asked for it, which coven
// keeps, so a row still shows both after the library removes the release.
// Each is a lookup of one download by its name, which SQLite types as one that
// may find none ([`files_figure`]).
coven::fragment!(
    DownloadQueueRow { position: sql, release_id: sql, file_count: sql, total_size: sql },
    r#"
    SELECT asked.position, asked.name AS release_id,
           (SELECT phases.files FROM coven_download_phases AS phases
            WHERE phases.name = asked.name) AS file_count,
           (SELECT phases.size FROM coven_download_phases AS phases
            WHERE phases.name = asked.name) AS total_size
    FROM coven_downloads AS asked
"#
);

/// The file count or the total size in bytes of a download's row, which coven
/// has for each download.
pub fn files_figure(release_id: &str, figure: Option<u64>) -> Result<u64, bae_store::DbError> {
    figure.ok_or_else(|| {
        bae_store::DbError::unreadable(
            format!("the files of the download of release {release_id}"),
            figure,
        )
    })
}

// The place of each download, for a read that counts them or picks the ones
// that a list shows.
coven::fragment!(
    DownloadQueuePlace { position: sql, release_id: sql },
    r#"
    SELECT asked.position, asked.name AS release_id FROM coven_downloads AS asked
"#
);

// Each download as its row shows it, in the order asked, for a test.
#[cfg(any(test, feature = "test-utils"))]
coven::read!(
    EveryDownload { release_id: String, file_count: Option<u64>, total_size: Option<u64> },
    r#"
    SELECT listed.release_id, listed.file_count, listed.total_size, entry.*
    FROM @crate::download_rows::DownloadQueueRow AS listed
    JOIN @crate::download_entry::QueuedDownloadEntry AS entry
      ON entry.release_id = listed.release_id
    ORDER BY listed.position
"#
);

/// A download of the library's, as a test reads it.
#[cfg(any(test, feature = "test-utils"))]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListedDownload {
    pub release_id: String,
    pub file_count: u64,
    pub total_size: u64,
    pub kind: coven::DownloadKind,
    pub step: crate::DownloadStep,
}

/// Follow every download of the library, in the order asked, for a test that
/// waits on them.
#[cfg(any(test, feature = "test-utils"))]
pub fn subscribe_downloads(
    store: &bae_store::Store,
) -> coven::LiveQuery<Vec<ListedDownload>, bae_store::DbError> {
    store.subscribe(EveryDownloadParams {}).process(|rows| {
        rows.into_iter()
            .map(|row| {
                let crate::DownloadEntry { kind, step } = row.entry.entry()?;
                let file_count = files_figure(&row.release_id, row.file_count)?;
                let total_size = files_figure(&row.release_id, row.total_size)?;
                Ok(ListedDownload {
                    release_id: row.release_id,
                    file_count,
                    total_size,
                    kind,
                    step,
                })
            })
            .collect()
    })
}
