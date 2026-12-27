-- Where this device's playback is, for every surface that shows it (bae's seek
-- bars and clocks, the operating system's media controls, Media3): the playing
-- track's line and the preview's, each a position, the moment it was true and
-- whether it moves on from there at the play rate. A host table, whose row
-- coven keeps in this process's memory, and no migration makes it. One row,
-- put only as playback leaves a line it holds: a seek, another track or clip,
-- a pause or resume, a new length, the pregap ending, or a position more than
-- 50 ms off the line (a second off it for a position a receiver states). Where
-- playback is between those writes, a surface works out from the line.
-- Starting playback with the library puts it with no line. Never synced. coven
-- checks none of the table's constraints on the row bae puts: they state what
-- the row always holds.
CREATE TABLE playback_timeline (
    singleton   INTEGER PRIMARY KEY CHECK (singleton = 1),
    -- The track's line, negative through the pregap. Set together once the
    -- playing track reports a position; the length NULL also while it is
    -- unknown. at_ms is the moment the position was true, in milliseconds
    -- since the Unix epoch; seeks counts the seek bar's seeks playback has
    -- taken of the track.
    track_id    TEXT,
    position_ms INTEGER,
    duration_ms INTEGER CHECK (duration_ms >= 0),
    moving      INTEGER CHECK (moving IN (0, 1)),
    at_ms       INTEGER,
    seeks       INTEGER CHECK (seeks >= 0),
    -- The preview clip's line: the file range it auditions (its path as
    -- coven's bytes, the end NULL for the rest of the file), where it is, its
    -- length, whether it moves on, and the same moment and seek count. Set
    -- together while a preview is loaded.
    preview_path         BLOB,
    preview_start_sample INTEGER CHECK (preview_start_sample >= 0),
    preview_end_sample   INTEGER CHECK (preview_end_sample >= 0),
    preview_position_ms  INTEGER CHECK (preview_position_ms >= 0),
    preview_duration_ms  INTEGER CHECK (preview_duration_ms >= 0),
    preview_moving       INTEGER CHECK (preview_moving IN (0, 1)),
    preview_at_ms        INTEGER,
    preview_seeks        INTEGER CHECK (preview_seeks >= 0),
    CHECK ((track_id IS NULL) = (position_ms IS NULL)
        AND (track_id IS NULL) = (moving IS NULL)
        AND (track_id IS NULL) = (at_ms IS NULL)
        AND (track_id IS NULL) = (seeks IS NULL)),
    CHECK (duration_ms IS NULL OR track_id IS NOT NULL),
    CHECK ((preview_path IS NULL) = (preview_start_sample IS NULL)
        AND (preview_path IS NULL) = (preview_position_ms IS NULL)
        AND (preview_path IS NULL) = (preview_duration_ms IS NULL)
        AND (preview_path IS NULL) = (preview_moving IS NULL)
        AND (preview_path IS NULL) = (preview_at_ms IS NULL)
        AND (preview_path IS NULL) = (preview_seeks IS NULL)),
    CHECK (preview_end_sample IS NULL OR preview_path IS NOT NULL)
) STRICT;
