-- Each row says that one link of a candidate to the album its pressings share
-- waits on a busy MusicBrainz, keyed by the id the link gave itself; two links
-- of one candidate can run at once. The link writes the row while MusicBrainz
-- turns everyone away and keeps one of its release reads waiting, and deletes
-- it once MusicBrainz answers or the link ends. No link outlives the process,
-- so bae-import deletes every row when the library opens.
CREATE TABLE IF NOT EXISTS import_album_link_wait (
    link_id       TEXT PRIMARY KEY,
    candidate_key BLOB NOT NULL
) STRICT;

CREATE INDEX IF NOT EXISTS import_album_link_wait_candidate
    ON import_album_link_wait (candidate_key);
