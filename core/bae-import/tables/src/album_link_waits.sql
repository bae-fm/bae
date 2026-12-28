-- Each row says that linking a candidate to the album its pressings share
-- waits on a busy MusicBrainz. The link writes the row while MusicBrainz turns
-- everyone away and keeps one of its release reads waiting, and deletes it
-- once MusicBrainz answers or the link ends. No link outlives the process, so
-- bae-import deletes every row when the library opens.
CREATE TABLE IF NOT EXISTS import_album_link_wait (
    candidate_key BLOB PRIMARY KEY
) STRICT;
