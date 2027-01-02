-- Whether the person paused the export and save queue, which opens empty and
-- running. Never synced.
CREATE TABLE IF NOT EXISTS output_queue_pause (
    id     INTEGER PRIMARY KEY CHECK (id = 1),
    paused INTEGER NOT NULL CHECK (paused IN (0, 1))
) STRICT;
INSERT OR IGNORE INTO output_queue_pause (id, paused) VALUES (1, 0);

-- A release queued to export or save into a folder, in the order queued. It
-- names its release by id alone: an entry whose release leaves the library
-- stays listed, for it to be cancelled. One entry at most is written at a
-- time; how far it has got is not here, since it moves too often. Never
-- synced.
CREATE TABLE IF NOT EXISTS output_queue (
    position   INTEGER PRIMARY KEY,
    release_id TEXT NOT NULL UNIQUE,
    -- When the person queued the release, in milliseconds since the epoch.
    created_at INTEGER NOT NULL,
    -- The number of the release's files and their total size in bytes, which
    -- the statement that queues the release reads. The row keeps both after
    -- the release and its files leave the library.
    file_count INTEGER NOT NULL CHECK (file_count >= 0),
    total_size INTEGER NOT NULL CHECK (total_size >= 0),
    state      TEXT NOT NULL CHECK (state IN ('queued', 'active', 'failed')),
    -- Why a failed entry failed: the failure's category, as
    -- `bae_diagnostics::category_column` writes it, and its causes.
    category   TEXT,
    error      TEXT,
    -- coven's bytes for the folder's path (`coven::path_bytes`).
    target_dir BLOB NOT NULL,
    kind       TEXT NOT NULL CHECK (kind IN ('export', 'save')),
    -- A save's preset, its filename and folder name patterns and its extras,
    -- captured
    -- whole as JSON when it was queued, so a later edit to any changes nothing
    -- already queued.
    preset          TEXT,
    filename_pattern TEXT,
    folder_pattern   TEXT,
    extras          TEXT,
    CHECK ((state = 'failed') = (category IS NOT NULL)),
    CHECK ((state = 'failed') = (error IS NOT NULL)),
    CHECK ((kind = 'save') = (preset IS NOT NULL)),
    CHECK ((kind = 'save') = (filename_pattern IS NOT NULL)),
    CHECK ((kind = 'save') = (folder_pattern IS NOT NULL)),
    CHECK ((kind = 'save') = (extras IS NOT NULL))
) STRICT;
CREATE UNIQUE INDEX IF NOT EXISTS output_queue_active
    ON output_queue (state) WHERE state = 'active';
