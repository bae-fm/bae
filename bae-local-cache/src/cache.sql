-- The local cache's table. Part of the schema coven applies as host
-- migration 1.

-- One row per file or folder in the local cache's folders on this device,
-- of two kinds that this device makes or downloads and never syncs: the
-- tiles of one picture a viewer zoomed (a folder) and the answer for one
-- catalog image address (a file). The cache writes a file or folder
-- before its row, and deletes a row before its file or folder, so every row
-- names a file or folder that is there. Settings → Storage adds `bytes` to
-- its Cache figure, and each kind has its own budget, which evicts that
-- kind's least recently used rows first. Never synced.
CREATE TABLE IF NOT EXISTS cached_entry (
    -- What the entry is: a picture's tile folder or a catalog image's file.
    kind TEXT NOT NULL CHECK (kind IN ('tiles', 'image')),
    -- The name in the kind's folder: the SHA-256 of what names the picture's
    -- bytes (tiles) or of the image's address (image). A tile folder and a
    -- catalog image can share a name.
    name TEXT NOT NULL,
    -- The bytes of the folder's files, or the file's size.
    bytes INTEGER NOT NULL CHECK (bytes >= 0),
    -- The entry's place in its kind's order, higher for a later one. A tile
    -- folder's follows the cuts and the viewers that open it: the cut that
    -- keeps a folder and each viewer that opens it set it to one past the
    -- highest. A catalog image's follows the reads and writes: the write that
    -- keeps a file and each read that finds it set it to one past the highest.
    used INTEGER NOT NULL,
    -- A tile folder's picture's size upright, in pixels, which its levels
    -- follow from; none for a catalog image.
    width INTEGER,
    height INTEGER,
    -- How a tile folder's tiles are encoded: PNG for a picture with
    -- transparency; none for a catalog image.
    format TEXT,
    PRIMARY KEY (kind, name),
    UNIQUE (kind, used),
    CHECK (
        (kind = 'tiles' AND width IS NOT NULL AND width > 0 AND height IS NOT NULL AND height > 0
            AND format IN ('jpeg', 'png'))
        OR (kind = 'image' AND width IS NULL AND height IS NULL AND format IS NULL)
    )
) STRICT;
