-- Each row says that a release editor's save waits on a busy MusicBrainz,
-- keyed by the id the library's handle gave the save. The save writes the row
-- while MusicBrainz turns everyone away and keeps one of its people lookups
-- waiting, and deletes it once MusicBrainz answers or the save stops waiting.
-- No save outlives the process, so bae-import deletes every row when the
-- library opens.
CREATE TABLE IF NOT EXISTS import_release_save_wait (
    save_id TEXT PRIMARY KEY
) STRICT;
