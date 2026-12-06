//! The rows that bae-library builds each Activity transfer line's bar from: the share of the
//! line's batch whose bytes are done, and each file or release that bae is
//! uploading or downloading now with its share of the batch. Each line's bar
//! has its own read. How far a file or release has got changes with every
//! byte and is in no table: a watcher in bae-library adds it to its line's
//! rows and sends the line's bar.

use bae_store::DbError;
use bae_transfers::DownloadKind;

/// A transfer line's bar as the tables give it: the share of its batch's
/// bytes done, and each file or release that bae is transferring now with its
/// own share, under the key its transfer's progress uses.
#[derive(Debug, Clone, PartialEq)]
pub struct BatchBar<Key> {
    /// The share of the batch's bytes done, from 0 to 1. The share of a batch
    /// with no bytes is 0.
    pub done: f64,
    /// Each file or release that bae is uploading or downloading now.
    pub moving: Vec<MovingShare<Key>>,
}

/// A file or release that bae is transferring now, and its share of its
/// batch's bytes.
#[derive(Debug, Clone, PartialEq, serde::Deserialize)]
pub struct MovingShare<Key> {
    pub key: Key,
    /// Its size divided by the batch's size, from 0 to 1.
    pub share: f64,
}

// The Uploading line's bar: the share of its releases' bytes that bae has
// stored, and each release file this process is sending now with its size's
// share of the batch, in file order. A release the library no longer holds
// counts none of its bytes, and a cover's or a picture's file belongs to no
// release of the batch.
coven::fragment!(
    UploadBar {
        upload_done: f64,
        upload_moving: json<Vec<crate::activity_bars::MovingShare<coven::FileId>>>,
    },
    r#"
    SELECT COALESCE(CAST(bytes.done AS REAL) / NULLIF(bytes.total, 0), 0.0) AS upload_done,
           (SELECT json_group_array(json_object(
                       'key', sending.file,
                       'share', CAST(coven.size AS REAL) / bytes.total)
                       ORDER BY sending.file)
            FROM coven_sending AS sending
            JOIN @bae_records::records::spread_fragments::ReleaseFileRow AS file
                ON file.stored_file = sending.file
            JOIN upload_batch AS batch ON batch.release_id = file.release_id
            JOIN coven_files AS coven ON coven.id = sending.file
            WHERE bytes.total > 0) AS upload_moving
    FROM (SELECT SUM(storage.total_size) AS total, SUM(storage.bytes_stored) AS done
          FROM upload_batch AS batch
          CROSS JOIN @bae_records::release_storage::ReleaseStorage AS storage
              ON storage.release_id = batch.release_id) AS bytes
"#
);

// The bar of the download line of `:kind`: the share of its batch's bytes in
// done releases, and the release downloading as the kind now with its size's
// share of the batch.
coven::fragment!(
    DownloadBar(kind: String) {
        done_share: f64,
        moving: json<Vec<crate::activity_bars::MovingShare<String>>>,
    },
    r#"
    SELECT COALESCE(CAST(bytes.done AS REAL) / NULLIF(bytes.total, 0), 0.0) AS done_share,
           (SELECT json_group_array(json_object(
                       'key', batched.release_id,
                       'share', CAST(batched.bytes AS REAL) / bytes.total)
                       ORDER BY batched.release_id)
            FROM @crate::download_batches::DownloadBatchRelease AS batched
            JOIN @bae_transfers::download_entry::QueuedDownloadEntry AS queued
                ON queued.release_id = batched.release_id
                    AND queued.kind = batched.kind AND queued.state = 'active'
            WHERE batched.kind = :kind AND batched.held AND bytes.total > 0) AS moving
    FROM (SELECT SUM(sized.bytes) AS total,
                 COALESCE(SUM(sized.bytes) FILTER (WHERE sized.done), 0) AS done
          FROM @crate::download_batches::DownloadBatchRelease AS sized
          WHERE sized.kind = :kind) AS bytes
"#
);

// The Uploading line's bar: one row.
coven::read!(
    writer UploadBarRead(),
    r#"
    SELECT bar.* FROM @crate::activity_bars::UploadBar AS bar
"#
);

// The bar of the download line of `:kind`: one row.
coven::read!(
    writer DownloadBarRead(kind: String),
    r#"
    SELECT bar.* FROM @crate::activity_bars::DownloadBar(kind: :kind) AS bar
"#
);

/// The Uploading line's bar from its row.
fn upload_bar_of(UploadBarReadRow { bar }: UploadBarReadRow) -> BatchBar<coven::FileId> {
    BatchBar { done: bar.upload_done, moving: bar.upload_moving }
}

/// The bar of the download line of `kind` from its row.
fn download_bar_of(DownloadBarReadRow { bar }: DownloadBarReadRow) -> BatchBar<String> {
    bar.into_bar()
}

fn download_bar_read(kind: DownloadKind) -> DownloadBarReadParams {
    DownloadBarReadParams { kind: kind.key().to_string() }
}

/// The Uploading line's bar as the tables give it.
#[cfg(any(test, feature = "test-utils"))]
pub fn upload_bar_on(sql: &bae_store::ReadContext<'_>) -> Result<BatchBar<coven::FileId>, DbError> {
    Ok(upload_bar_of(bae_store::statement_row(sql, &UploadBarReadParams {})?))
}

/// The bar of the download line of `kind` as the tables give it.
#[cfg(any(test, feature = "test-utils"))]
pub fn download_bar_on(
    sql: &bae_store::ReadContext<'_>,
    kind: DownloadKind,
) -> Result<BatchBar<String>, DbError> {
    Ok(download_bar_of(bae_store::statement_row(sql, &download_bar_read(kind))?))
}

/// Follow the Uploading line's bar.
pub fn subscribe_upload_bar(
    store: &bae_store::Store,
) -> coven::LiveQuery<BatchBar<coven::FileId>, DbError> {
    store.subscribe_row(UploadBarReadParams {}).process(|row| Ok(upload_bar_of(row)))
}

/// Follow the bar of the download line of `kind`.
pub fn subscribe_download_bar(
    store: &bae_store::Store,
    kind: DownloadKind,
) -> coven::LiveQuery<BatchBar<String>, DbError> {
    store.subscribe_row(download_bar_read(kind)).process(|row| Ok(download_bar_of(row)))
}

impl DownloadBar {
    fn into_bar(self) -> BatchBar<String> {
        BatchBar { done: self.done_share, moving: self.moving }
    }
}

#[cfg(test)]
#[path = "activity_bars_tests.rs"]
mod tests;
