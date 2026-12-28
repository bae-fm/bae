-- The composer list (§2.4) counts three things for each artist it shows: the
-- works it is credited on, the releases a track of which performs one of them,
-- and its catalog role credits in a writing role that none of its works link.
-- Each is a view,
-- kept in a table of its own by the triggers below; the list's counts follow
-- those tables.

-- Each work and each artist shown credited on it in a writing role.
CREATE VIEW IF NOT EXISTS work_composers AS
SELECT DISTINCT shown.shown_person_id AS person_id, wa.work_id
FROM work_people wa
JOIN person_shown_as shown ON shown.person_id = wa.person_id
WHERE wa.role IN (SELECT role FROM writing_credit_roles);

-- Each release and each artist shown credited in a writing role on a work one
-- of its tracks performs.
CREATE VIEW IF NOT EXISTS release_work_composers AS
SELECT DISTINCT shown.shown_person_id AS person_id, t.release_id
FROM tracks t
JOIN track_works tw ON tw.track_id = t.id
JOIN work_people wa ON wa.work_id = tw.work_id
JOIN person_shown_as shown ON shown.person_id = wa.person_id
WHERE wa.role IN (SELECT role FROM writing_credit_roles);

-- Each catalog role credit, in any role, that no work its artist wrote links,
-- with the artist it shows as, the release it is on and whether its role is a
-- writing one: a release's credit when no track of the release performs a work
-- that artist is credited on in a writing role, a track's when the track
-- performs none.
CREATE VIEW IF NOT EXISTS unlinked_composer_credits AS
SELECT rar.id AS credit_id, credited.shown_person_id AS person_id, rar.release_id,
       rar.role IN (SELECT role FROM writing_credit_roles) AS writing
FROM release_person_roles rar
JOIN person_shown_as credited ON credited.person_id = rar.person_id
WHERE NOT EXISTS (
    SELECT 1 FROM tracks t
    JOIN track_works tw ON tw.track_id = t.id
    JOIN work_people wa ON wa.work_id = tw.work_id
    WHERE t.release_id = rar.release_id
      AND wa.role IN (SELECT role FROM writing_credit_roles)
      AND (SELECT shown_person_id FROM person_shown_as WHERE person_id = wa.person_id)
          = credited.shown_person_id
)
UNION ALL
SELECT tar.id, credited.shown_person_id, t.release_id,
       tar.role IN (SELECT role FROM writing_credit_roles)
FROM track_person_roles tar
JOIN person_shown_as credited ON credited.person_id = tar.person_id
JOIN tracks t ON t.id = tar.track_id
WHERE NOT EXISTS (
    SELECT 1 FROM track_works tw
    JOIN work_people wa ON wa.work_id = tw.work_id
    WHERE tw.track_id = tar.track_id
      AND wa.role IN (SELECT role FROM writing_credit_roles)
      AND (SELECT shown_person_id FROM person_shown_as WHERE person_id = wa.person_id)
          = credited.shown_person_id
);

-- The rows of `work_composers`.
CREATE TABLE IF NOT EXISTS composer_work (
    person_id TEXT NOT NULL,
    work_id TEXT NOT NULL,
    PRIMARY KEY (person_id, work_id)
) STRICT;

CREATE INDEX IF NOT EXISTS idx_composer_work_work ON composer_work (work_id);

-- The rows of `release_work_composers`.
CREATE TABLE IF NOT EXISTS composer_release (
    person_id TEXT NOT NULL,
    release_id TEXT NOT NULL,
    PRIMARY KEY (person_id, release_id)
) STRICT;

CREATE INDEX IF NOT EXISTS idx_composer_release_release ON composer_release (release_id);

-- The rows of `unlinked_composer_credits`. A composer's page lists every one;
-- the composer list counts the writing ones.
CREATE TABLE IF NOT EXISTS composer_unlinked_credit (
    credit_id TEXT PRIMARY KEY,
    person_id TEXT NOT NULL,
    release_id TEXT NOT NULL,
    writing INTEGER NOT NULL CHECK (writing IN (0, 1))
) STRICT;

CREATE INDEX IF NOT EXISTS idx_composer_unlinked_credit_person ON composer_unlinked_credit (person_id);

CREATE INDEX IF NOT EXISTS idx_composer_unlinked_credit_release ON composer_unlinked_credit (release_id);

-- Each artist the composer list shows, with its name and the name's sort key
-- (`name_sort`) for the list's order and the three counts: a row while any count is above zero.
CREATE TABLE IF NOT EXISTS composer_listing (
    person_id TEXT PRIMARY KEY REFERENCES people (id) ON DELETE CASCADE,
    name TEXT NOT NULL,
    name_sort_key BLOB NOT NULL,
    work_count INTEGER NOT NULL CHECK (work_count >= 0),
    linked_release_count INTEGER NOT NULL CHECK (linked_release_count >= 0),
    unlinked_credit_count INTEGER NOT NULL CHECK (unlinked_credit_count >= 0),
    -- The composer list's sorts that run descending, each a column that sorts
    -- ascending: a count negated, and the name's key in hex, which does in the
    -- `descending` collation.
    sort_name_back TEXT NOT NULL COLLATE descending GENERATED ALWAYS AS (hex(name_sort_key)) VIRTUAL,
    sort_works_back INTEGER NOT NULL GENERATED ALWAYS AS (-work_count) VIRTUAL,
    sort_releases_back INTEGER NOT NULL GENERATED ALWAYS AS (-linked_release_count) VIRTUAL,
    -- One count and then the other, each its own way, as one number: the first
    -- count in the bits above the second's 32.
    sort_works_releases INTEGER NOT NULL GENERATED ALWAYS AS (work_count * 4294967296 + linked_release_count) VIRTUAL,
    sort_works_releases_back INTEGER NOT NULL GENERATED ALWAYS AS (work_count * 4294967296 - linked_release_count) VIRTUAL,
    sort_works_back_releases INTEGER NOT NULL GENERATED ALWAYS AS (-work_count * 4294967296 + linked_release_count) VIRTUAL,
    sort_works_back_releases_back INTEGER NOT NULL GENERATED ALWAYS AS (-work_count * 4294967296 - linked_release_count) VIRTUAL,
    sort_releases_works INTEGER NOT NULL GENERATED ALWAYS AS (linked_release_count * 4294967296 + work_count) VIRTUAL,
    sort_releases_works_back INTEGER NOT NULL GENERATED ALWAYS AS (linked_release_count * 4294967296 - work_count) VIRTUAL,
    sort_releases_back_works INTEGER NOT NULL GENERATED ALWAYS AS (-linked_release_count * 4294967296 + work_count) VIRTUAL,
    sort_releases_back_works_back INTEGER NOT NULL GENERATED ALWAYS AS (-linked_release_count * 4294967296 - work_count) VIRTUAL
) STRICT;

-- An index for each way of the composer list's names, and for each way of a count,
-- alone or followed by the other count, with the names each way after it.
CREATE INDEX IF NOT EXISTS idx_composer_listing_name ON composer_listing (name_sort_key, person_id);
CREATE INDEX IF NOT EXISTS idx_composer_listing_name_back ON composer_listing (sort_name_back, person_id);
CREATE INDEX IF NOT EXISTS idx_composer_listing_works ON composer_listing (work_count, name_sort_key, person_id);
CREATE INDEX IF NOT EXISTS idx_composer_listing_works_name_back ON composer_listing (work_count, sort_name_back, person_id);
CREATE INDEX IF NOT EXISTS idx_composer_listing_works_back ON composer_listing (sort_works_back, name_sort_key, person_id);
CREATE INDEX IF NOT EXISTS idx_composer_listing_works_back_name_back ON composer_listing (sort_works_back, sort_name_back, person_id);
CREATE INDEX IF NOT EXISTS idx_composer_listing_releases ON composer_listing (linked_release_count, name_sort_key, person_id);
CREATE INDEX IF NOT EXISTS idx_composer_listing_releases_name_back ON composer_listing (linked_release_count, sort_name_back, person_id);
CREATE INDEX IF NOT EXISTS idx_composer_listing_releases_back ON composer_listing (sort_releases_back, name_sort_key, person_id);
CREATE INDEX IF NOT EXISTS idx_composer_listing_releases_back_name_back ON composer_listing (sort_releases_back, sort_name_back, person_id);
CREATE INDEX IF NOT EXISTS idx_composer_listing_works_releases ON composer_listing (sort_works_releases, name_sort_key, person_id);
CREATE INDEX IF NOT EXISTS idx_composer_listing_works_releases_name_back ON composer_listing (sort_works_releases, sort_name_back, person_id);
CREATE INDEX IF NOT EXISTS idx_composer_listing_works_releases_back ON composer_listing (sort_works_releases_back, name_sort_key, person_id);
CREATE INDEX IF NOT EXISTS idx_composer_listing_works_releases_back_name_back ON composer_listing (sort_works_releases_back, sort_name_back, person_id);
CREATE INDEX IF NOT EXISTS idx_composer_listing_works_back_releases ON composer_listing (sort_works_back_releases, name_sort_key, person_id);
CREATE INDEX IF NOT EXISTS idx_composer_listing_works_back_releases_name_back ON composer_listing (sort_works_back_releases, sort_name_back, person_id);
CREATE INDEX IF NOT EXISTS idx_composer_listing_works_back_releases_back ON composer_listing (sort_works_back_releases_back, name_sort_key, person_id);
CREATE INDEX IF NOT EXISTS idx_composer_listing_works_back_releases_back_name_back ON composer_listing (sort_works_back_releases_back, sort_name_back, person_id);
CREATE INDEX IF NOT EXISTS idx_composer_listing_releases_works ON composer_listing (sort_releases_works, name_sort_key, person_id);
CREATE INDEX IF NOT EXISTS idx_composer_listing_releases_works_name_back ON composer_listing (sort_releases_works, sort_name_back, person_id);
CREATE INDEX IF NOT EXISTS idx_composer_listing_releases_works_back ON composer_listing (sort_releases_works_back, name_sort_key, person_id);
CREATE INDEX IF NOT EXISTS idx_composer_listing_releases_works_back_name_back ON composer_listing (sort_releases_works_back, sort_name_back, person_id);
CREATE INDEX IF NOT EXISTS idx_composer_listing_releases_back_works ON composer_listing (sort_releases_back_works, name_sort_key, person_id);
CREATE INDEX IF NOT EXISTS idx_composer_listing_releases_back_works_name_back ON composer_listing (sort_releases_back_works, sort_name_back, person_id);
CREATE INDEX IF NOT EXISTS idx_composer_listing_releases_back_works_back ON composer_listing (sort_releases_back_works_back, name_sort_key, person_id);
CREATE INDEX IF NOT EXISTS idx_composer_listing_releases_back_works_back_name_back ON composer_listing (sort_releases_back_works_back, sort_name_back, person_id);

-- Each row added to or removed from the three tables counts in or out of its
-- artist's listing row, named by the artist the row's credit names.
CREATE TRIGGER IF NOT EXISTS composer_work_added AFTER INSERT ON composer_work
BEGIN
    INSERT INTO composer_listing (person_id, name, name_sort_key, work_count, linked_release_count, unlinked_credit_count)
    VALUES (NEW.person_id, (SELECT name FROM people WHERE id = NEW.person_id), (SELECT bae_name_key(name, (SELECT language FROM name_sort)) FROM people WHERE id = NEW.person_id), 1, 0, 0)
    ON CONFLICT (person_id) DO UPDATE SET work_count = work_count + 1;
END;

CREATE TRIGGER IF NOT EXISTS composer_work_removed AFTER DELETE ON composer_work
BEGIN
    UPDATE composer_listing SET work_count = work_count - 1 WHERE person_id = OLD.person_id;
    DELETE FROM composer_listing WHERE person_id = OLD.person_id
        AND work_count = 0 AND linked_release_count = 0 AND unlinked_credit_count = 0;
END;

CREATE TRIGGER IF NOT EXISTS composer_release_added AFTER INSERT ON composer_release
BEGIN
    INSERT INTO composer_listing (person_id, name, name_sort_key, work_count, linked_release_count, unlinked_credit_count)
    VALUES (NEW.person_id, (SELECT name FROM people WHERE id = NEW.person_id), (SELECT bae_name_key(name, (SELECT language FROM name_sort)) FROM people WHERE id = NEW.person_id), 0, 1, 0)
    ON CONFLICT (person_id) DO UPDATE SET linked_release_count = linked_release_count + 1;
END;

CREATE TRIGGER IF NOT EXISTS composer_release_removed AFTER DELETE ON composer_release
BEGIN
    UPDATE composer_listing SET linked_release_count = linked_release_count - 1 WHERE person_id = OLD.person_id;
    DELETE FROM composer_listing WHERE person_id = OLD.person_id
        AND work_count = 0 AND linked_release_count = 0 AND unlinked_credit_count = 0;
END;

CREATE TRIGGER IF NOT EXISTS composer_unlinked_credit_added AFTER INSERT ON composer_unlinked_credit
WHEN NEW.writing = 1
BEGIN
    INSERT INTO composer_listing (person_id, name, name_sort_key, work_count, linked_release_count, unlinked_credit_count)
    VALUES (NEW.person_id, (SELECT name FROM people WHERE id = NEW.person_id), (SELECT bae_name_key(name, (SELECT language FROM name_sort)) FROM people WHERE id = NEW.person_id), 0, 0, 1)
    ON CONFLICT (person_id) DO UPDATE SET unlinked_credit_count = unlinked_credit_count + 1;
END;

CREATE TRIGGER IF NOT EXISTS composer_unlinked_credit_removed AFTER DELETE ON composer_unlinked_credit
WHEN OLD.writing = 1
BEGIN
    UPDATE composer_listing SET unlinked_credit_count = unlinked_credit_count - 1 WHERE person_id = OLD.person_id;
    DELETE FROM composer_listing WHERE person_id = OLD.person_id
        AND work_count = 0 AND linked_release_count = 0 AND unlinked_credit_count = 0;
END;

-- Inserting a release id into `composer_release_refresh` rewrites that
-- release's rows of `composer_release` and `composer_unlinked_credit` from
-- their views, adding and removing only the rows that differ; inserting a work
-- id into `composer_work_refresh` does the same for that work's rows of
-- `composer_work`. These two views hold no rows: they name the statements
-- their INSTEAD OF triggers run, which the triggers on the library tables
-- share.
CREATE VIEW IF NOT EXISTS composer_release_refresh AS SELECT NULL AS release_id WHERE 0;

CREATE TRIGGER IF NOT EXISTS composer_release_refresh INSTEAD OF INSERT ON composer_release_refresh
BEGIN
    DELETE FROM composer_release WHERE release_id = NEW.release_id
        AND person_id NOT IN (SELECT person_id FROM release_work_composers WHERE release_id = NEW.release_id);
    INSERT OR IGNORE INTO composer_release (person_id, release_id)
    SELECT person_id, release_id FROM release_work_composers WHERE release_id = NEW.release_id;
    DELETE FROM composer_unlinked_credit WHERE release_id = NEW.release_id
        AND (credit_id, person_id) NOT IN (
            SELECT credit_id, person_id FROM unlinked_composer_credits WHERE release_id = NEW.release_id);
    INSERT OR IGNORE INTO composer_unlinked_credit (credit_id, person_id, release_id, writing)
    SELECT credit_id, person_id, release_id, writing FROM unlinked_composer_credits WHERE release_id = NEW.release_id;
END;

CREATE VIEW IF NOT EXISTS composer_work_refresh AS SELECT NULL AS work_id WHERE 0;

CREATE TRIGGER IF NOT EXISTS composer_work_refresh INSTEAD OF INSERT ON composer_work_refresh
BEGIN
    DELETE FROM composer_work WHERE work_id = NEW.work_id
        AND person_id NOT IN (SELECT person_id FROM work_composers WHERE work_id = NEW.work_id);
    INSERT OR IGNORE INTO composer_work (person_id, work_id)
    SELECT person_id, work_id FROM work_composers WHERE work_id = NEW.work_id;
END;

-- Each work and each release a track of which performs it.
CREATE VIEW IF NOT EXISTS work_releases AS
SELECT DISTINCT tw.work_id, t.release_id FROM track_works tw JOIN tracks t ON t.id = tw.track_id;

-- Each release an artist is credited on: on a work one of its tracks
-- performs, or with a catalog role on the release or one of its tracks.
CREATE VIEW IF NOT EXISTS person_credited_releases AS
SELECT wa.person_id, t.release_id
FROM work_people wa JOIN track_works tw ON tw.work_id = wa.work_id JOIN tracks t ON t.id = tw.track_id
UNION
SELECT person_id, release_id FROM release_person_roles
UNION
SELECT tar.person_id, t.release_id FROM track_person_roles tar JOIN tracks t ON t.id = tar.track_id;

-- An artist's shown artist moving rewrites the composer rows of every work
-- and release it is credited on, as `album_credit_shown_changed` rewrites
-- its albums. An artist whose shown artist stayed changes no row.
CREATE TRIGGER IF NOT EXISTS composer_person_shown_changed AFTER UPDATE OF shown_person_id ON person_shown_as
WHEN OLD.shown_person_id IS NOT NEW.shown_person_id
BEGIN
    INSERT INTO composer_work_refresh (work_id)
    SELECT DISTINCT work_id FROM work_people WHERE person_id = NEW.person_id;
    INSERT INTO composer_release_refresh (release_id)
    SELECT DISTINCT release_id FROM person_credited_releases WHERE person_id = NEW.person_id;
END;

CREATE TRIGGER IF NOT EXISTS person_renamed AFTER UPDATE OF name ON people
BEGIN
    UPDATE composer_listing SET name = NEW.name,
        name_sort_key = bae_name_key(NEW.name, (SELECT language FROM name_sort))
    WHERE person_id = NEW.id;
END;

-- A work's credited artist arriving changes its rows and those of every
-- release performing it. No write changes a credit: its row's id is made of
-- the work, the artist and the place.
CREATE TRIGGER IF NOT EXISTS work_person_added AFTER INSERT ON work_people
BEGIN
    INSERT INTO composer_work_refresh (work_id) VALUES (NEW.work_id);
    INSERT INTO composer_release_refresh (release_id) SELECT release_id FROM work_releases WHERE work_id = NEW.work_id;
END;

-- A credit leaves only with its work, which a write deletes once nothing
-- performs it: the work's rows go, and no release's rows depend on it.
CREATE TRIGGER IF NOT EXISTS work_person_removed AFTER DELETE ON work_people
BEGIN
    INSERT INTO composer_work_refresh (work_id) VALUES (OLD.work_id);
END;

-- What a track performs changes its release's rows. Deleting a track deletes
-- its links and credits first, which can no longer find its release, so the
-- track's own trigger rewrites the release.
CREATE TRIGGER IF NOT EXISTS track_work_added AFTER INSERT ON track_works
BEGIN
    INSERT INTO composer_release_refresh (release_id) SELECT release_id FROM tracks WHERE id = NEW.track_id;
END;

CREATE TRIGGER IF NOT EXISTS track_work_removed AFTER DELETE ON track_works
BEGIN
    INSERT INTO composer_release_refresh (release_id) SELECT release_id FROM tracks WHERE id = OLD.track_id;
END;

CREATE TRIGGER IF NOT EXISTS track_removed AFTER DELETE ON tracks
BEGIN
    INSERT INTO composer_release_refresh (release_id) VALUES (OLD.release_id);
END;

-- Whether a role credit is linked depends on the release's works, which a
-- write of the credit itself doesn't change: only its own row follows.
CREATE TRIGGER IF NOT EXISTS release_role_added AFTER INSERT ON release_person_roles
BEGIN
    INSERT INTO composer_unlinked_credit (credit_id, person_id, release_id, writing)
    SELECT credit_id, person_id, release_id, writing FROM unlinked_composer_credits WHERE credit_id = NEW.id;
END;

CREATE TRIGGER IF NOT EXISTS release_role_removed AFTER DELETE ON release_person_roles
BEGIN
    DELETE FROM composer_unlinked_credit WHERE credit_id = OLD.id;
END;

CREATE TRIGGER IF NOT EXISTS track_role_added AFTER INSERT ON track_person_roles
BEGIN
    INSERT INTO composer_unlinked_credit (credit_id, person_id, release_id, writing)
    SELECT credit_id, person_id, release_id, writing FROM unlinked_composer_credits WHERE credit_id = NEW.id;
END;

CREATE TRIGGER IF NOT EXISTS track_role_removed AFTER DELETE ON track_person_roles
BEGIN
    DELETE FROM composer_unlinked_credit WHERE credit_id = OLD.id;
END;
