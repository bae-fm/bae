-- The check against its pictures that a candidate's stored answer is owed:
-- identification answered the folder before reading them. The row is that
-- unread mark, with what the candidate had before the answer's pick. The check's
-- write, and a person's decision about the candidate, delete it.
CREATE TABLE IF NOT EXISTS import_candidate_picture_check (
    content_hash  TEXT PRIMARY KEY,
    -- Names one owed check: a check's write lands only while the row it ran
    -- for is stored.
    check_id      TEXT NOT NULL,
    -- The covers of the release the answer picked, in the order a fetch tries
    -- them, as a JSON array of `ArchiveCover`; NULL where the answer picked none.
    covers        TEXT CHECK (covers IS NULL OR json_valid(covers)),
    -- Whether a fetch of those covers ended, with a picture or with none. A
    -- fetch that a later write deletes before its end leaves this 0.
    cover_fetch_ended INTEGER NOT NULL CHECK (cover_fetch_ended IN (0, 1)),
    -- What the answer's run asked the catalogs and got, the releases it read
    -- and the servers and lookup choices it ran with, as one JSON value
    -- (`bae_identify::RunLookups`): the check asks none of it again.
    asked         TEXT NOT NULL CHECK (json_valid(asked)),
    -- The draft, its author and provenance, the release link and the cover's
    -- name, as one JSON value.
    earlier       TEXT NOT NULL CHECK (json_valid(earlier)),
    -- What stopped the check's last run, NULL for none: 'unreached', its folder
    -- was out of reach, until a scan of a watched folder ends or the library
    -- opens; 'failed', bae failed it, which its candidate shows as a failed
    -- identification, until the files are queued to be identified. It waits
    -- again too once no candidate shows that failure.
    stopped       TEXT CHECK (stopped IN ('unreached', 'failed')),
    -- Last: the fetched bytes of an earlier catalog cover.
    earlier_cover BLOB,
    CHECK (covers IS NOT NULL OR cover_fetch_ended = 0),
    FOREIGN KEY (content_hash) REFERENCES import_candidate_state (content_hash) ON DELETE CASCADE
) STRICT;

-- The catalog releases that the earlier link and provenance name and that the
-- answer's run read, which are stored while the check is owed
-- (`source_releases.sql`).
CREATE TABLE IF NOT EXISTS import_candidate_check_release (
    content_hash TEXT NOT NULL,
    source       TEXT NOT NULL CHECK (source IN ('musicbrainz', 'discogs')),
    release_id   TEXT NOT NULL,
    PRIMARY KEY (content_hash, source, release_id),
    FOREIGN KEY (content_hash)
        REFERENCES import_candidate_picture_check (content_hash) ON DELETE CASCADE
) STRICT;

CREATE INDEX IF NOT EXISTS import_candidate_check_release_by_release
    ON import_candidate_check_release (source, release_id);
