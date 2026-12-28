//! The picture batch: the pictures queued to upload since none was left to
//! store, which `picture_batch.sql`'s triggers keep, and whether bae is
//! sending one.

use bae_store::WriteStatements;

// Empties the batch once storage has the bytes of each of its pictures.
coven::write!(
    EmptyStoredPictureBatch(),
    r#"
    DELETE FROM picture_batch
    WHERE NOT EXISTS (SELECT 1 FROM picture_batch WHERE stored = 0)
"#
);

/// Empty the batch once none of its pictures is left to store, after the other
/// changes of a write or of another device's changes: one that removes a
/// picture's file may queue its replacement, which belongs to the same batch.
pub(crate) fn empty_stored_picture_batch(
    commit: &bae_store::CommitContext<'_>,
) -> Result<(), coven::DbError> {
    commit.run(&EmptyStoredPictureBatchParams {})?;
    Ok(())
}

// Whether this process is sending a picture of the batch that storage doesn't
// have yet. One row always.
coven::fragment!(
    PictureSending complete { picture_sending: bool },
    r#"
    SELECT EXISTS (SELECT 1 FROM coven_sending AS sending
                   JOIN picture_batch AS batch ON batch.file = sending.file
                   WHERE batch.stored = 0) AS picture_sending
"#
);

// The bytes of the batch's stored pictures and of them all: one row.
#[cfg(test)]
coven::read!(
    PictureBatchRead() { stored_bytes: i64, total_bytes: i64 },
    r#"
    SELECT COALESCE(SUM(size) FILTER (WHERE stored), 0) AS stored_bytes,
           COALESCE(SUM(size), 0) AS total_bytes
    FROM picture_batch
"#
);

impl PictureSending {
    /// Whether bae is sending a picture of the batch now.
    pub fn sending(&self) -> bool {
        self.picture_sending
    }
}

// Whether this process is sending a picture: one row.
#[cfg(test)]
coven::read!(
    PictureSendingRead() { sending: bool },
    r#"
    SELECT pictures.picture_sending AS sending
    FROM @crate::picture_batch::PictureSending AS pictures
"#
);

#[cfg(test)]
#[path = "picture_batch_tests.rs"]
mod tests;
