-- The volume and mute this device's playback resumes at: one row, which
-- playback writes as either changes. What playback uses now is in
-- `playback_now`. Starting playback with the library resets the row to full
-- and unmuted unless it resumes what it played. Never synced.
CREATE TABLE IF NOT EXISTS playback_level (
    singleton INTEGER PRIMARY KEY CHECK (singleton = 1),
    volume    REAL NOT NULL CHECK (volume BETWEEN 0 AND 1),
    is_muted  INTEGER NOT NULL CHECK (is_muted IN (0, 1))
) STRICT;

INSERT OR IGNORE INTO playback_level (singleton, volume, is_muted) VALUES (1, 1.0, 0);
