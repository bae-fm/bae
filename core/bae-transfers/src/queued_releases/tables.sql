-- The queues this device works through one release at a time: downloads to
-- keep releases offline or to make them local, and exports and saves. Whether each is paused. Never
-- synced. The download queue and its pause are kept across restarts; the
-- export and save queue opens empty and running.
CREATE TABLE IF NOT EXISTS release_queues (
    queue  TEXT PRIMARY KEY CHECK (queue IN ('download', 'output')),
    paused INTEGER NOT NULL CHECK (paused IN (0, 1))
) STRICT;
INSERT OR IGNORE INTO release_queues (queue, paused) VALUES ('download', 0), ('output', 0);

-- A release queued to download, in the order queued: to keep offline (a pin),
-- or into a folder the person picked, to make it local. It names its release
-- by id alone: an entry whose release leaves the library stays listed, for it
-- to be cancelled. One entry at most downloads; how far it has got is not
-- here, since it moves with every byte.
CREATE TABLE IF NOT EXISTS download_queue (
    position   INTEGER PRIMARY KEY,
    release_id TEXT NOT NULL UNIQUE,
    -- When the person queued the release, in milliseconds since the epoch.
    created_at INTEGER NOT NULL,
    -- The number of the release's files and their total size in bytes, which
    -- the statement that queues the release reads. The row keeps both after
    -- the release and its files leave the library.
    file_count INTEGER NOT NULL CHECK (file_count >= 0),
    total_size INTEGER NOT NULL CHECK (total_size >= 0),
    -- A pin is 'waiting' while the computer that keeps the library can't read
    -- an original of its release; the entries behind it go on.
    state      TEXT NOT NULL CHECK (state IN ('queued', 'active', 'waiting', 'failed')),
    -- Why a failed entry failed: the failure's category, as
    -- `bae_diagnostics::category_column` writes it, and its causes.
    category   TEXT,
    error      TEXT,
    -- What a waiting entry waits for: what is wrong with the original, as
    -- coven's `OriginalProblem` names it, and the file's name. An active entry
    -- keeps what it waited for, so that one which is stopped or loses the
    -- computer waits again with its reason.
    original_problem TEXT CHECK (
        original_problem IN ('Missing', 'Changed', 'PermissionDenied', 'Unreadable')),
    original_file TEXT,
    -- 1 while the worker may take a waiting entry to try it again.
    try_again  INTEGER NOT NULL DEFAULT 0 CHECK (try_again IN (0, 1)),
    kind       TEXT NOT NULL CHECK (kind IN ('pin', 'move_to_this_device')),
    -- A move-to-this-device's folder, as coven's bytes for the path
    -- (`coven::path_bytes`); the release goes in a folder of its own below it.
    target_dir BLOB,
    CHECK ((state = 'failed') = (category IS NOT NULL)),
    CHECK ((state = 'failed') = (error IS NOT NULL)),
    CHECK (state <> 'waiting' OR original_problem IS NOT NULL),
    CHECK (state IN ('active', 'waiting') OR original_problem IS NULL),
    CHECK ((original_problem IS NULL) = (original_file IS NULL)),
    CHECK (state = 'waiting' OR try_again = 0),
    CHECK (state <> 'waiting' OR kind = 'pin'),
    CHECK ((kind = 'move_to_this_device') = (target_dir IS NOT NULL))
) STRICT;
CREATE UNIQUE INDEX IF NOT EXISTS download_queue_active
    ON download_queue (state) WHERE state = 'active';
-- The entries of each kind that are queued or download, which decide whether
-- the kind's batch goes on.
CREATE INDEX IF NOT EXISTS download_queue_pending
    ON download_queue (kind) WHERE state IN ('queued', 'active');
-- The entries the worker may take, in the order that it takes them.
CREATE INDEX IF NOT EXISTS download_queue_takeable
    ON download_queue (state = 'active' DESC, position)
    WHERE state IN ('active', 'queued') OR try_again;
-- The pins that wait for an original, which the worker looks for before each
-- entry.
CREATE INDEX IF NOT EXISTS download_queue_waiting
    ON download_queue (state) WHERE state = 'waiting';

-- The releases the download queue has held of each kind since that kind last
-- had none queued or downloading: what the Activity panel's Pinning and
-- Moving to this device lines count. Only membership: whether a release is done is read
-- from release_storage. Never synced.
CREATE TABLE IF NOT EXISTS download_batch (
    release_id TEXT NOT NULL,
    kind       TEXT NOT NULL CHECK (kind IN ('pin', 'move_to_this_device')),
    PRIMARY KEY (kind, release_id)
) STRICT, WITHOUT ROWID;

-- An entry queued or downloading is in its kind's batch: queued, retried, put
-- back by a pause, started, or queued again as the other kind in its place.
CREATE TRIGGER IF NOT EXISTS download_batch_queued AFTER INSERT ON download_queue
WHEN NEW.state IN ('queued', 'active') AND NOT EXISTS (
    SELECT 1 FROM download_batch WHERE release_id = NEW.release_id AND kind = NEW.kind)
BEGIN
    INSERT INTO download_batch (release_id, kind) VALUES (NEW.release_id, NEW.kind);
END;

CREATE TRIGGER IF NOT EXISTS download_batch_requeued AFTER UPDATE OF state, kind ON download_queue
WHEN NEW.state IN ('queued', 'active') AND NOT EXISTS (
    SELECT 1 FROM download_batch WHERE release_id = NEW.release_id AND kind = NEW.kind)
BEGIN
    INSERT INTO download_batch (release_id, kind) VALUES (NEW.release_id, NEW.kind);
END;

-- A kind's batch ends once none of its entries is queued or downloads: its last
-- one finished, was cancelled, failed, came to wait for an original, or was
-- queued again as the other kind.
-- The releases that left before then stay in the batch.
CREATE TRIGGER IF NOT EXISTS download_batch_left AFTER DELETE ON download_queue
WHEN NOT EXISTS (
    SELECT 1 FROM download_queue WHERE kind = OLD.kind AND state IN ('queued', 'active'))
BEGIN
    DELETE FROM download_batch WHERE kind = OLD.kind;
END;

CREATE TRIGGER IF NOT EXISTS download_batch_stopped AFTER UPDATE OF state, kind ON download_queue
WHEN (NEW.state IN ('waiting', 'failed') OR NEW.kind <> OLD.kind) AND NOT EXISTS (
    SELECT 1 FROM download_queue WHERE kind = OLD.kind AND state IN ('queued', 'active'))
BEGIN
    DELETE FROM download_batch WHERE kind = OLD.kind;
END;

-- A release queued to export or save into a folder, as `download_queue` holds
-- a download. How far it has got is not here either.
CREATE TABLE IF NOT EXISTS output_queue (
    position   INTEGER PRIMARY KEY,
    release_id TEXT NOT NULL UNIQUE,
    created_at INTEGER NOT NULL,
    -- As in `download_queue`.
    file_count INTEGER NOT NULL CHECK (file_count >= 0),
    total_size INTEGER NOT NULL CHECK (total_size >= 0),
    state      TEXT NOT NULL CHECK (state IN ('queued', 'active', 'failed')),
    -- As in `download_queue`.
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

