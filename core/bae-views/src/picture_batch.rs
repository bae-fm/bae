//! The pictures that coven was asked to upload since it last had nothing to
//! upload, and whether bae is sending one. The Syncing changes line counts its
//! bar over their bytes.

// Each picture of the batch: its size, and whether storage has its bytes. A
// picture here is a file to upload that no release file names: a cover's files,
// a file preview, an embedded picture, a person's image, an avatar or a catalog
// cover. Storage can have a picture's bytes while it stays queued, as when its
// move waits for its other files. A picture that left the queue with its upload
// not finished, as when its cover was replaced, is in no batch.
coven::fragment!(
    BatchedPicture { file: sql, size: sql, stored: sql },
    r#"
    SELECT asked.name AS file, record.size,
           asked.finished OR COALESCE(queued.stored, 0) AS stored
    FROM coven_transfers AS asked
    JOIN coven_files AS record ON record.id = asked.name
    LEFT JOIN coven_upload_queue AS queued ON queued.file = asked.name
    WHERE asked.kind = 'upload' AND (asked.finished OR queued.file IS NOT NULL)
      AND NOT EXISTS (
          SELECT 1 FROM @bae_records::records::spread_fragments::ReleaseFileRow AS named
          WHERE named.stored_file = asked.name)
"#
);

// Whether this process is sending a picture. One row always.
coven::fragment!(
    PictureSending complete { picture_sending: bool },
    r#"
    SELECT EXISTS (
               SELECT 1 FROM coven_sending AS sending
               WHERE NOT EXISTS (
                   SELECT 1
                   FROM @bae_records::records::spread_fragments::ReleaseFileRow AS named
                   WHERE named.stored_file = sending.file)) AS picture_sending
"#
);

// The bytes of the batch's stored pictures and of them all: one row.
#[cfg(test)]
coven::read!(
    PictureBatchRead() { stored_bytes: i64, total_bytes: i64 },
    r#"
    SELECT COALESCE(SUM(batched.size) FILTER (WHERE batched.stored), 0) AS stored_bytes,
           COALESCE(SUM(batched.size), 0) AS total_bytes
    FROM @crate::picture_batch::BatchedPicture AS batched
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
