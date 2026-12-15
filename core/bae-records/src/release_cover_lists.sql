-- Release cover lists, part of the schema coven applies as host migration 1.
--
-- For each release, whether a catalog links it and the pictures its catalogs
-- offered the last time this device fetched them for the release's gallery:
-- one `release_cover_fetch` row per release with the fetch's answer, whether a
-- catalog links the release. A fetch that finds the release linked adds its
-- pictures as `release_cover_entry` rows, in the order offered, each the
-- stored `RemoteCover` as JSON with its catalog beside it. Device-local: any
-- device can fetch. A later fetch replaces the release's rows whole, and
-- deleting the release deletes its rows. `opened` numbers the openings of
-- releases' galleries: the greatest number is the release opened last. A
-- fetch that stores a list keeps the lists of the 100 releases opened last
-- and deletes the others.
CREATE TABLE IF NOT EXISTS release_cover_fetch (
    release_id TEXT NOT NULL PRIMARY KEY REFERENCES releases(id) ON DELETE CASCADE,
    linked     INTEGER NOT NULL CHECK (linked IN (0, 1)),
    opened     INTEGER NOT NULL CHECK (opened > 0)
) STRICT;

CREATE TABLE IF NOT EXISTS release_cover_entry (
    release_id TEXT NOT NULL REFERENCES release_cover_fetch(release_id) ON DELETE CASCADE,
    position   INTEGER NOT NULL CHECK (position >= 0),
    source     TEXT NOT NULL CHECK (source IN ('musicbrainz', 'discogs')),
    cover      TEXT NOT NULL CHECK (json_valid(cover)),
    PRIMARY KEY (release_id, position)
) STRICT;
