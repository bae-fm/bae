//! The Uploading line's batch: the releases whose files coven was asked to
//! upload since it last had nothing to upload, and how many of them are done.

// Each release of the batch, and whether coven has uploaded each of its files
// that it was asked to. The batch is over once no file of a release is queued,
// also while a picture still is. A release that left the library leaves the
// batch, since its files name no release any more.
coven::fragment!(
    UploadBatchRelease { release_id: sql, done: sql },
    r#"
    SELECT file.release_id, MIN(asked.finished) AS done
    FROM coven_transfers AS asked
    JOIN @bae_records::records::spread_fragments::ReleaseFileRow AS file
      ON file.stored_file = asked.name
    WHERE asked.kind = 'upload'
      AND EXISTS (
          SELECT 1
          FROM coven_upload_queue AS queued
          JOIN @bae_records::records::spread_fragments::ReleaseFileRow AS waiting
            ON waiting.stored_file = queued.file)
    GROUP BY file.release_id
"#
);

// How many releases the batch has, and how many of them are done. The bytes the
// files move are not read, so a confirmed part reruns nothing.
coven::fragment!(
    UploadBatchCounts complete { upload_total: u32, upload_done: u32 },
    r#"
    SELECT COUNT(*) AS upload_total, COUNT(*) FILTER (WHERE batched.done) AS upload_done
    FROM @crate::upload_batch::UploadBatchRelease AS batched
"#
);

// The batch's counts: one row.
#[cfg(any(test, feature = "test-utils"))]
coven::read!(
    UploadBatchRead(),
    r#"
    SELECT batch.* FROM @crate::upload_batch::UploadBatchCounts AS batch
"#
);

/// How many releases the upload batch has, and how many of them are done, as
/// `(done, total)`.
#[cfg(any(test, feature = "test-utils"))]
pub fn upload_batch_on(sql: &bae_store::ReadContext<'_>) -> Result<(u32, u32), bae_store::DbError> {
    let UploadBatchReadRow { batch } = bae_store::statement_row(sql, &UploadBatchReadParams {})?;
    Ok((batch.upload_done, batch.upload_total))
}

#[cfg(test)]
#[path = "upload_batch_tests.rs"]
pub(crate) mod tests;
