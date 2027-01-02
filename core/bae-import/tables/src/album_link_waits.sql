-- Each row says that one link of a candidate to the album its pressings share
-- waits on a busy MusicBrainz. Two links of one candidate can run at once. Each
-- writes its own row while it waits and deletes it, so the candidate waits while
-- it has a row. No link outlives the process, so bae-import deletes every row
-- when the library opens.
CREATE TABLE IF NOT EXISTS import_album_link_wait (
    candidate_key BLOB NOT NULL,
    -- The number of the work that the link's release reads are.
    link_work     INTEGER NOT NULL,
    PRIMARY KEY (candidate_key, link_work)
) STRICT, WITHOUT ROWID;
