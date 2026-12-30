-- The check against its pictures that a candidate's stored answer is owed:
-- identification answered the folder before reading them. The row is that
-- unread mark, with what the candidate had before the answer's pick. The check's
-- write, and a person's decision about the candidate, delete it.
CREATE TABLE IF NOT EXISTS import_candidate_picture_check (
    content_hash  TEXT PRIMARY KEY,
    -- Names one owed check: a check's write lands only while the row it ran
    -- for is stored.
    check_id      TEXT NOT NULL,
    -- Whether the answer picked one release.
    picked        INTEGER NOT NULL CHECK (picked IN (0, 1)),
    -- The covers of the picked release in the order a fetch tries them, as a
    -- JSON array of `CoverEntry`; empty where the answer picked none.
    covers        TEXT NOT NULL CHECK (json_valid(covers)),
    -- The draft, its author and provenance, the release link and the cover's
    -- name, as one JSON value.
    earlier       TEXT NOT NULL CHECK (json_valid(earlier)),
    -- Last: the fetched bytes of an earlier catalog cover.
    earlier_cover BLOB,
    FOREIGN KEY (content_hash) REFERENCES import_candidate_state (content_hash) ON DELETE CASCADE
) STRICT;

-- The catalog releases the earlier link and provenance name, which are stored
-- while the earlier state is (`source_releases.sql`).
CREATE TABLE IF NOT EXISTS import_candidate_earlier_release (
    content_hash TEXT NOT NULL,
    source       TEXT NOT NULL CHECK (source IN ('musicbrainz', 'discogs')),
    release_id   TEXT NOT NULL,
    PRIMARY KEY (content_hash, source, release_id),
    FOREIGN KEY (content_hash)
        REFERENCES import_candidate_picture_check (content_hash) ON DELETE CASCADE
) STRICT;

CREATE INDEX IF NOT EXISTS import_candidate_earlier_release_by_release
    ON import_candidate_earlier_release (source, release_id);
