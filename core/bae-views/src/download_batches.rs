//! The batches of the Pinning and Moving to this device lines: the releases
//! that coven was asked to download as each kind since it last had none of the
//! kind to download, and how many of them are done.

// Each release of a download batch, by the batch's kind: its size's bytes,
// whether the library still has it, and whether coven finished its download. A
// kind's batch is over while coven has no download of the kind queued, running
// or waiting for its next try, which two lookups say, so that a batch of failed
// downloads isn't read once for each of them. A release the library no longer has
// counts no bytes.
coven::fragment!(
    DownloadBatchRelease complete { release_id: sql, kind: sql, bytes: sql, held: sql, done: sql },
    r#"
    SELECT asked.name AS release_id, asked.kind, COALESCE(storage.total_size, 0) AS bytes,
           storage.release_id IS NOT NULL AS held, asked.finished AS done
    FROM coven_transfers AS asked
    LEFT JOIN @bae_records::release_storage::ReleaseStorage AS storage
        ON storage.release_id = asked.name
    WHERE asked.kind IN ('pin', 'move')
      AND (EXISTS (SELECT 1 FROM coven_downloads AS going
                   WHERE going.kind = asked.kind AND going.state IN ('queued', 'retrying'))
           OR EXISTS (SELECT 1 FROM coven_running_download AS active
                      JOIN coven_downloads AS running ON running.name = active.name
                      WHERE running.kind = asked.kind))
"#
);

// How many releases the batch of `:kind` has, and how many of them are done.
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

/// How many releases the batch of `kind` has, and how many of them are done,
/// as `(done, total)`.
#[cfg(any(test, feature = "test-utils"))]
pub fn download_batch_on(
    sql: &bae_store::ReadContext<'_>,
    kind: coven::DownloadKind,
) -> Result<(u32, u32), bae_store::DbError> {
    let params = DownloadBatchReadParams { kind: kind.name().to_string() };
    let DownloadBatchReadRow { batch } = bae_store::statement_row(sql, &params)?;
    Ok((batch.batch_done, batch.batch_total))
}
