//! The upload batch: the releases with files queued to upload since none had
//! any, which `upload_batch.sql`'s triggers keep, and how many of them are
//! done.

// How many releases the batch holds, and how many of them are done (every file
// stored and none queued). The bytes the files move are not read, so a
// confirmed part reruns nothing.
coven::fragment!(
    UploadBatchCounts complete { upload_total: u32, upload_done: u32 },
    r#"
    SELECT (SELECT COUNT(*) FROM upload_batch) AS upload_total,
           (SELECT COUNT(*)
            FROM upload_batch AS batch
            CROSS JOIN @bae_records::release_storage::ReleaseStorage AS storage
                ON storage.release_id = batch.release_id
            WHERE storage.stored = 1 AND storage.queued_count = 0) AS upload_done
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

/// How many releases the upload batch holds, and how many of them are done, as
/// `(done, total)`.
#[cfg(any(test, feature = "test-utils"))]
pub fn upload_batch_on(sql: &bae_store::ReadContext<'_>) -> Result<(u32, u32), bae_store::DbError> {
    let UploadBatchReadRow { batch } = bae_store::statement_row(sql, &UploadBatchReadParams {})?;
    Ok((batch.upload_done, batch.upload_total))
}

#[cfg(test)]
#[path = "upload_batch_tests.rs"]
pub(crate) mod tests;
