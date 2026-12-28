-- The artist list counts each artist's albums (§2.3). `artist_listing` holds what
-- it sorts and what the sections of the grid grouped by artist show, kept by the
-- triggers below and by `album_person_link`'s (`album/listing.sql`).

-- Each artist the artist list shows: one an album the library shows credits,
-- with its name and that name's sort key (`name_sort`) for the list's order,
-- the sort key of its sort name (else name), which orders the grid grouped by
-- artist and which each of its `album_person_link` rows copies,
-- and how many of those albums credit it.
CREATE TABLE IF NOT EXISTS artist_listing (
    person_id TEXT PRIMARY KEY REFERENCES people (id) ON DELETE CASCADE,
    name TEXT NOT NULL,
    name_sort_key BLOB NOT NULL,
    sort_name_sort_key BLOB NOT NULL,
    album_count INTEGER NOT NULL CHECK (album_count > 0),
    -- The artist list's sorts that run descending, each a column that sorts
    -- ascending: the count negated, and the name's key in hex, which does in
    -- the `descending` collation.
    sort_name_back TEXT NOT NULL COLLATE descending GENERATED ALWAYS AS (hex(name_sort_key)) VIRTUAL,
    sort_albums_back INTEGER NOT NULL GENERATED ALWAYS AS (-album_count) VIRTUAL
) STRICT;

-- An index for each way of the artist list's names, and for each way of a count
-- with the names each way after it.
CREATE INDEX IF NOT EXISTS idx_artist_listing_name ON artist_listing (name_sort_key, person_id);
CREATE INDEX IF NOT EXISTS idx_artist_listing_name_back ON artist_listing (sort_name_back, person_id);
CREATE INDEX IF NOT EXISTS idx_artist_listing_albums ON artist_listing (album_count, name_sort_key, person_id);
CREATE INDEX IF NOT EXISTS idx_artist_listing_albums_name_back ON artist_listing (album_count, sort_name_back, person_id);
CREATE INDEX IF NOT EXISTS idx_artist_listing_albums_back ON artist_listing (sort_albums_back, name_sort_key, person_id);
CREATE INDEX IF NOT EXISTS idx_artist_listing_albums_back_name_back ON artist_listing (sort_albums_back, sort_name_back, person_id);

-- Both columns run one way, so the index serves the grid grouped by artist's
-- sections in either direction.
CREATE UNIQUE INDEX IF NOT EXISTS idx_artist_listing_sort_name_key ON artist_listing (sort_name_sort_key DESC, person_id DESC);

-- Each link added to or removed from `album_person_link` counts in or out of
-- its artist's listing row.
CREATE TRIGGER IF NOT EXISTS album_person_link_added AFTER INSERT ON album_person_link
BEGIN
    INSERT INTO artist_listing (person_id, name, name_sort_key, sort_name_sort_key, album_count)
    SELECT id, name, bae_name_key(name, language), bae_name_key(COALESCE(sort_name, name), language), 1
    FROM people CROSS JOIN (SELECT language FROM name_sort) WHERE id = NEW.person_id
    ON CONFLICT (person_id) DO UPDATE SET album_count = album_count + 1;
END;

CREATE TRIGGER IF NOT EXISTS album_person_link_removed AFTER DELETE ON album_person_link
BEGIN
    DELETE FROM artist_listing WHERE person_id = OLD.person_id AND album_count = 1;
    UPDATE artist_listing SET album_count = album_count - 1 WHERE person_id = OLD.person_id;
END;

-- An artist's new sort key moves its albums in the grid grouped by artist,
-- whose order reads the key from each album's link.
CREATE TRIGGER IF NOT EXISTS artist_listing_sort_key_changed AFTER UPDATE OF sort_name_sort_key ON artist_listing
WHEN OLD.sort_name_sort_key IS NOT NEW.sort_name_sort_key
BEGIN
    UPDATE album_person_link SET artist_sort_key = NEW.sort_name_sort_key WHERE person_id = NEW.person_id;
END;

-- A renamed artist moves in the artist list.
CREATE TRIGGER IF NOT EXISTS artist_listing_renamed AFTER UPDATE OF name, sort_name ON people
BEGIN
    UPDATE artist_listing SET name = NEW.name,
        name_sort_key = bae_name_key(NEW.name, (SELECT language FROM name_sort)),
        sort_name_sort_key = bae_name_key(COALESCE(NEW.sort_name, NEW.name), (SELECT language FROM name_sort))
    WHERE person_id = NEW.id;
END;
