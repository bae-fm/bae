//! What the Storage Manager reads beside its windows, counts and positions:
//! its selection, the releases between two of them, every release it lists,
//! and each transfer queue holding work.

// The releases among `selected` (a JSON array of ids) that the list under a
// filter and a search keeps, by release id, each with its album's title, what
// all of them allow, whether Cancel is the only action one of them offers, and
// whether it is the only one of them. Each is reached by its id.
coven::read!(
    writer SelectedStorageReleases(selected: String, stored: Option<i64>, search: Option<String>) {
        every_can_upload: bool,
        every_can_pin: bool,
        every_can_unpin: bool,
        every_can_move_to_this_device: bool,
        any_cancel_only: bool,
        sole: bool
    },
    r#"
    SELECT entry.release_id, album.title,
           MIN(actions.can_upload) OVER () AS every_can_upload,
           MIN(actions.can_pin) OVER () AS every_can_pin,
           MIN(actions.can_unpin) OVER () AS every_can_unpin,
           MIN(actions.can_move_to_this_device) OVER () AS every_can_move_to_this_device,
           MAX(actions.cancel_only) OVER () AS any_cancel_only,
           COUNT(*) OVER () = 1 AS sole
    FROM release_listing AS entry
    CROSS JOIN @crate::storage_actions::ReleaseStorageActions AS actions
            ON actions.actions_release_id = entry.release_id
    CROSS JOIN @bae_records::records::fragments::AlbumTitle AS album
            ON album.album_id = entry.album_id
    WHERE entry.release_id IN (SELECT picked.value FROM json_each(:selected) AS picked)
      AND (:stored IS NULL OR entry.stored = :stored)
      AND (:search IS NULL OR entry.album_id IN (
               SELECT found.album_id
               FROM @crate::album_search::AlbumsFound(pattern: :search) AS found))
    ORDER BY entry.release_id
"#
);

// The releases the list under a sort, a filter and a search shows from the
// release `from` to the release `to`, both included, in its order; the one it
// shows when it shows only one of the two, and none when it shows neither.
coven::read!(
    writer StorageBetween(
        sort: String,
        stored: Option<i64>,
        search: Option<String>,
        from: String,
        to: String,
    ) { release_id: String },
    r#"
    WITH ranked AS MATERIALIZED (
             SELECT entry.release_id,
                    ROW_NUMBER() OVER (
                        ORDER BY entry.lead, entry.lead_back, entry.album_title_sort_key,
                                 entry.created_at, entry.release_id) AS number
             FROM @crate::storage::order_fragments::StorageOrder(sort: :sort) AS entry
             WHERE (:stored IS NULL OR entry.stored = :stored)
               AND (:search IS NULL OR entry.album_id IN (
                        SELECT found.album_id
                        FROM @crate::album_search::AlbumsFound(pattern: :search) AS found))),
         ends AS (
             SELECT MIN(ranked.number) AS low, MAX(ranked.number) AS high
             FROM ranked WHERE ranked.release_id IN (:from, :to))
    SELECT ranked.release_id
    FROM ranked
    JOIN ends ON ranked.number BETWEEN ends.low AND ends.high
    ORDER BY ranked.number
"#
);

// Every release the list under a filter and a search shows.
coven::read!(
    writer StorageIds(stored: Option<i64>, search: Option<String>),
    r#"
    SELECT entry.release_id
    FROM release_listing AS entry
    WHERE (:stored IS NULL OR entry.stored = :stored)
      AND (:search IS NULL OR entry.album_id IN (
               SELECT found.album_id
               FROM @crate::album_search::AlbumsFound(pattern: :search) AS found))
"#
);

// What holds the upload queue back, in a row while the queue holds a file and
// none otherwise.
coven::read!(
    writer StorageUploadQueue,
    r#"
    SELECT held.*
    FROM @bae_records::records::queued_uploads::UploadQueueHeld AS held
    WHERE EXISTS (SELECT 1 FROM coven_upload_queue)
"#
);

// What holds the download queue back and the release it runs, in a row while
// the queue holds an entry waiting or running and none otherwise.
coven::read!(
    writer StorageDownloadQueue,
    r#"
    SELECT work.*
    FROM @bae_transfers::queue_counts::DownloadQueueWork AS work
    WHERE work.download_working
"#
);

// What holds the export and save queue back and the release it runs, in a row
// while the queue holds an entry waiting or running and none otherwise.
coven::read!(
    writer StorageOutputQueue,
    r#"
    SELECT work.*
    FROM @bae_transfers::queue_counts::OutputQueueWork AS work
    WHERE work.output_working
"#
);
