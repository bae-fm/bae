//! The releases of the download queue's batches, one batch for each kind of
//! entry, and how many of each batch's releases are done.

// Each release of a download batch, by the batch's kind: its size's bytes,
// whether the library still holds it, and whether the kind's work on it is
// done. It is done once no entry of the kind for it is in the queue and its
// storage row says so: a pin once every file is pinned, a move to this device
// once the release is no longer stored in the cloud. A release the library no
// longer holds has no storage row, so it counts no bytes and is never done.
coven::fragment!(
    DownloadBatchRelease complete { release_id: sql, kind: sql, bytes: sql, held: sql, done: sql },
    r#"
    SELECT member.release_id, member.kind,
           COALESCE(storage.total_size, 0) AS bytes,
           storage.release_id IS NOT NULL AS held,
           COALESCE(CASE member.kind WHEN 'pin' THEN storage.pinned
                                     ELSE storage.stored = 0 END, 0)
               AND NOT EXISTS (
                   SELECT 1
                   FROM @bae_transfers::download_entry::QueuedDownloadEntry AS queued
                   WHERE queued.release_id = member.release_id
                       AND queued.kind = member.kind) AS done
    FROM @bae_transfers::download_batch::DownloadBatchMember AS member
    LEFT JOIN @bae_records::release_storage::ReleaseStorage AS storage
        ON storage.release_id = member.release_id
"#
);

// How many releases the batch of `:kind` holds, and how many of them are done.
coven::fragment!(
    DownloadBatchCounts complete (kind: String) { batch_total: u32, batch_done: u32 },
    r#"
    SELECT COUNT(*) AS batch_total,
           COUNT(*) FILTER (WHERE batched.done) AS batch_done
    FROM @crate::download_batches::DownloadBatchRelease AS batched
    WHERE batched.kind = :kind
"#
);

// The counts of the batch of `:kind`: one row.
#[cfg(any(test, feature = "test-utils"))]
coven::read!(
    DownloadBatchRead(kind: String),
    r#"
    SELECT batch.* FROM @crate::download_batches::DownloadBatchCounts(kind: :kind) AS batch
"#
);

/// How many releases the batch of `kind` holds, and how many of them are done,
/// as `(done, total)`.
#[cfg(any(test, feature = "test-utils"))]
pub fn download_batch_on(
    sql: &bae_store::ReadContext<'_>,
    kind: bae_transfers::DownloadKind,
) -> Result<(u32, u32), bae_store::DbError> {
    let params = DownloadBatchReadParams { kind: kind.key().to_string() };
    let DownloadBatchReadRow { batch } = bae_store::statement_row(sql, &params)?;
    Ok((batch.batch_done, batch.batch_total))
}
