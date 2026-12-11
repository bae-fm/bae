//! The transfer queues' fragments as the manager's tests read them.

// The upload queue's fragment, in a row while the queue holds a file.
#[cfg(test)]
coven::read!(
    HeldUploadQueue,
    r#"
    SELECT held.*
    FROM @bae_records::records::queued_uploads::UploadQueueHeld AS held
    WHERE EXISTS (SELECT 1 FROM coven_upload_queue)
"#
);

// The download queue's fragment, in a row while the queue holds an entry
// waiting or running.
#[cfg(test)]
coven::read!(
    WorkingDownloadQueue,
    r#"
    SELECT work.*
    FROM @bae_transfers::queue_counts::DownloadQueueWork AS work
    WHERE work.download_working
"#
);

// The export and save queue's fragment, in a row while the queue holds an
// entry waiting or running.
#[cfg(test)]
coven::read!(
    WorkingOutputQueue,
    r#"
    SELECT work.*
    FROM @bae_transfers::queue_counts::OutputQueueWork AS work
    WHERE work.output_working
"#
);
