-- Each row says that a link of a candidate to the album its pressings share
-- waits on a busy MusicBrainz. Two links of one candidate can run at once, so
-- each link that starts or stops waiting, and each link that ends, writes
-- whether any of the candidate's links waits now. No link outlives the
-- process, so bae-import deletes every row when the library opens.
CREATE TABLE IF NOT EXISTS import_album_link_wait (
    candidate_key BLOB PRIMARY KEY
) STRICT;
