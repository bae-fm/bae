//! The transfer queues' fragments as the manager's tests read them.

// The upload queue's fragment, in a row while the queue holds a file.
#[cfg(test)]
coven::read!(
    HeldUploadQueue { paused: bool },
    r#"
    SELECT held.*, held.upload_paused AS paused
    FROM @bae_records::records::queued_uploads::UploadQueueHeld AS held
    WHERE held.upload_queued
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

// Each release's listing row with its storage row, the storage actions it
// offers and its entry in the download queue, in title order.
#[cfg(test)]
coven::read!(
    ListedReleasesRead { release_id: String, place: i64 },
    r#"
    SELECT listing.release_id AS release_id, listing.storage_order AS place,
           storage.*, actions.*, download.*
    FROM @bae_views::fragments::ReleaseListing AS listing
    CROSS JOIN @bae_records::release_storage::ReleaseStorage AS storage
            ON storage.release_id = listing.release_id
    CROSS JOIN @bae_transfers::storage_actions::ReleaseStorageActions AS actions
            ON actions.actions_release_id = listing.release_id
    LEFT JOIN @bae_transfers::download_entry::QueuedDownloadEntry AS download
           ON download.release_id = listing.release_id
    ORDER BY listing.album_title_sort_key, listing.created_at, listing.release_id
"#
);

// How many files of each release this device is sending now, from the storage
// fragment, as plain values a live query compares.
#[cfg(test)]
coven::read!(
    SendingFilesRead { release_id: String, sending_files: i64 },
    r#"
    SELECT listing.release_id AS release_id, storage.sending_files AS sending_files
    FROM @bae_views::fragments::ReleaseListing AS listing
    CROSS JOIN @bae_records::release_storage::ReleaseStorage AS storage
            ON storage.release_id = listing.release_id
    ORDER BY listing.release_id
"#
);
