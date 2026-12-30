-- The cover of the pressing identification picked, while the candidate's draft
-- does not have it: still to fetch, or failed. The verdict's write stores the
-- row beside the draft, and the fetch writes the picture into the draft only
-- while the row it started from (`fetch_id`) is still stored. A person's
-- decision about the candidate, a skip, a removal and an import each delete the
-- row in their own write. A later run of identification keeps it, and stops
-- its fetch from starting an import. Without an error the cover is to fetch,
-- which a library that opens does; with one it failed, and stays so until the
-- person retries it.
CREATE TABLE IF NOT EXISTS import_candidate_pick_cover (
    content_hash  TEXT PRIMARY KEY,
    fetch_id      TEXT NOT NULL,
    -- The copy of the files that an import after the fetch is of.
    candidate_key BLOB NOT NULL,
    -- The covers to try in their order until one gives a picture, as a JSON
    -- array of `CoverEntry`.
    covers        TEXT NOT NULL CHECK (json_valid(covers) AND json_array_length(covers) > 0),
    -- The fetches that this one replaced and that have not ended, as a JSON
    -- array of each one's id and the covers of it that `covers` has too. The
    -- draft takes a picture one of them brings, and a library that opens runs
    -- them again.
    replaced      TEXT NOT NULL CHECK (json_valid(replaced)),
    -- While to fetch: whether a person asked for the candidate to be imported
    -- once the fetch ends.
    import_asked  INTEGER CHECK (import_asked IN (0, 1)),
    -- Whether "Import automatically when identified" may import once the fetch
    -- ends. 'awaits_check': not while the answer that picked is still to be
    -- checked against the folder's pictures, which that check's write lifts.
    -- 'held': not after the person retried a failed fetch or cancelled an
    -- identification, or after a later run was admitted.
    automatic_import TEXT NOT NULL
        CHECK (automatic_import IN ('allowed', 'awaits_check', 'held')),
    -- How the fetch failed: the error chain and its category, and the catalog
    -- of the entry it failed at, where it failed at one.
    error         TEXT,
    category      TEXT,
    failed_catalog TEXT CHECK (failed_catalog IN ('musicbrainz', 'discogs')),
    FOREIGN KEY (content_hash) REFERENCES import_candidate_state (content_hash) ON DELETE CASCADE,
    CHECK ((import_asked IS NULL) = (error IS NOT NULL)),
    CHECK ((category IS NULL) = (error IS NULL)),
    CHECK (failed_catalog IS NULL OR error IS NOT NULL)
) STRICT;

-- The covers still to fetch, which a library that opens reads without the
-- failed ones.
CREATE INDEX IF NOT EXISTS import_candidate_pick_cover_to_fetch
    ON import_candidate_pick_cover (content_hash) WHERE error IS NULL;

-- A candidate that leaves the scan takes its pick's cover with it: one to
-- fetch for an import of that candidate, or any when no other copy of its
-- files stays.
CREATE TRIGGER IF NOT EXISTS import_candidate_pick_cover_leaves_with_its_files
AFTER DELETE ON scan_candidate
WHEN OLD.content_hash IS NOT NULL
BEGIN
    DELETE FROM import_candidate_pick_cover
    WHERE content_hash = OLD.content_hash
      AND ((candidate_key = OLD.path AND error IS NULL)
           OR NOT EXISTS (
               SELECT 1 FROM scan_candidate AS kept WHERE kept.content_hash = OLD.content_hash));
END;

CREATE TRIGGER IF NOT EXISTS import_candidate_pick_cover_leaves_with_files_read_again
AFTER UPDATE OF content_hash ON scan_candidate
WHEN OLD.content_hash IS NOT NULL AND NEW.content_hash IS NOT OLD.content_hash
BEGIN
    DELETE FROM import_candidate_pick_cover
    WHERE content_hash = OLD.content_hash
      AND NOT EXISTS (SELECT 1 FROM scan_candidate AS kept WHERE kept.content_hash = OLD.content_hash);
END;
