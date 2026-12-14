-- A composer's page (§2.4) lists its works, then its unlinked release
-- credits, then its unlinked track credits, in one order that reads works'
-- titles and parts and the credits' albums, releases and tracks. No index
-- reaches across those, so `composer_detail_row` holds each row of each page
-- with what it sorts by, kept by the triggers below.

-- Each row of each composer's page, in the page's order. In the works, each
-- credited work is listed under every work it is part of, each of those
-- heading its group whether the composer is credited on it or not, and a
-- credited work part of none heads a group of its own; a group sorts by its
-- heading work's title, its works heading first, then by title.
-- Each unlinked credit is listed under its release, the releases by album
-- title, then by album, so two albums sharing a title don't interleave, then
-- by the release's place among its album's; the credits by track and then by
-- their own order. Titles compare by their sort keys (`name_sort`), as the
-- album grid's do.
CREATE TABLE IF NOT EXISTS composer_detail_row (
    -- The row's number: what a screen tells it apart by.
    entry       INTEGER PRIMARY KEY,
    -- The composer, as the composer list shows it.
    person_id   TEXT NOT NULL,
    -- The part of the page: 0 the works, 1 the release credits, 2 the track
    -- credits.
    section     INTEGER NOT NULL CHECK (section IN (0, 1, 2)),
    -- The row's group: in the works, the work heading it; for a credit, its
    -- release.
    group_id    TEXT NOT NULL,
    -- The sort key of the heading work's title, or of the release's album's.
    group_title_sort_key BLOB NOT NULL,
    -- For a credit, the release's album.
    group_album TEXT,
    -- For a credit, the release's place among its album's (`album_order`).
    group_order REAL,
    -- In the works, 0 for the work heading its group and 1 for a part; for a
    -- track credit, its track's position. NULL for a release credit.
    place       INTEGER,
    -- The sort key of a work's title.
    title_sort_key BLOB,
    -- A credit's position among its release's or its track's.
    position    INTEGER,
    -- The work or the credit the row shows.
    item_id     TEXT NOT NULL,
    -- The page's sort terms for the columns above that can be NULL, each
    -- never NULL, so a window starts at a row by one comparison of row
    -- values. A column is NULL either in every row of a part or in none, so
    -- the value standing for NULL orders no two rows.
    sort_group_album TEXT NOT NULL GENERATED ALWAYS AS (COALESCE(group_album, '')) VIRTUAL,
    sort_group_order REAL NOT NULL GENERATED ALWAYS AS (COALESCE(group_order, 0)) VIRTUAL,
    sort_place INTEGER NOT NULL GENERATED ALWAYS AS (COALESCE(place, 0)) VIRTUAL,
    sort_title BLOB NOT NULL GENERATED ALWAYS AS (COALESCE(title_sort_key, X'')) VIRTUAL,
    sort_position INTEGER NOT NULL GENERATED ALWAYS AS (COALESCE(position, 0)) VIRTUAL,
    UNIQUE (person_id, section, group_id, item_id),
    CHECK ((section = 0) = (title_sort_key IS NOT NULL)),
    CHECK ((section = 0) = (group_album IS NULL)),
    CHECK ((section = 0) = (group_order IS NULL)),
    CHECK ((section = 0) = (position IS NULL)),
    CHECK ((section = 1) = (place IS NULL)),
    CHECK (section <> 0 OR place = (group_id <> item_id))
) STRICT;

CREATE INDEX IF NOT EXISTS idx_composer_detail_row_order ON composer_detail_row
    (person_id, section, group_title_sort_key, sort_group_album, sort_group_order, group_id, sort_place, sort_title, sort_position, item_id);

CREATE INDEX IF NOT EXISTS idx_composer_detail_row_item ON composer_detail_row (item_id);

-- The works rows of every composer's page: each credited work under each
-- work it is part of, each such work heading its group, and each credited
-- work part of none heading its own. A refresh reads it for one artist and
-- one work, which SQLite pushes into each arm; the heading arm is read from
-- the heading work through its parts (CROSS JOIN keeps that order), so it
-- costs the work's parts rather than every work the artist is credited on.
CREATE VIEW IF NOT EXISTS composer_detail_works AS
SELECT credited.person_id, part.parent_work_id AS group_id, parent.title AS group_title,
       1 AS place, work.title, credited.work_id AS item_id
FROM composer_work credited
JOIN work_parts part ON part.child_work_id = credited.work_id
JOIN works parent ON parent.id = part.parent_work_id
JOIN works work ON work.id = credited.work_id
UNION
SELECT credited.person_id, parent.id, parent.title, 0, parent.title, parent.id
FROM works parent
CROSS JOIN work_parts part ON part.parent_work_id = parent.id
CROSS JOIN composer_work credited ON credited.work_id = part.child_work_id
UNION
SELECT credited.person_id, work.id, work.title, 0, work.title, work.id
FROM composer_work credited
JOIN works work ON work.id = credited.work_id
WHERE NOT EXISTS (SELECT 1 FROM work_parts part WHERE part.child_work_id = credited.work_id);

-- The credit rows of every composer's page: each unlinked credit under its
-- release.
CREATE VIEW IF NOT EXISTS composer_detail_credits AS
SELECT unlinked.person_id, 1 AS section, unlinked.release_id AS group_id,
       album.title AS group_title, album.id AS group_album, r.album_order AS group_order,
       NULL AS place, rar.position, unlinked.credit_id AS item_id
FROM composer_unlinked_credit unlinked
JOIN release_person_roles rar ON rar.id = unlinked.credit_id
JOIN releases r ON r.id = unlinked.release_id
JOIN albums album ON album.id = r.album_id
UNION ALL
SELECT unlinked.person_id, 2, unlinked.release_id, album.title, album.id, r.album_order,
       t.position, tar.position, unlinked.credit_id
FROM composer_unlinked_credit unlinked
JOIN track_person_roles tar ON tar.id = unlinked.credit_id
JOIN tracks t ON t.id = tar.track_id
JOIN releases r ON r.id = unlinked.release_id
JOIN albums album ON album.id = r.album_id;

-- Inserting an artist and a work into `composer_detail_work_refresh`
-- rewrites the rows that list that work on that artist's page from
-- `composer_detail_works`, and inserting a credit into
-- `composer_detail_credit_refresh` rewrites the row that lists it from
-- `composer_detail_credits`: each adds and removes only the rows that differ
-- and updates a row in place where only what it sorts by changed. The views
-- hold no rows; they name the statements their INSTEAD OF triggers run.
CREATE VIEW IF NOT EXISTS composer_detail_work_refresh AS SELECT NULL AS person_id, NULL AS work_id WHERE 0;

CREATE TRIGGER IF NOT EXISTS composer_detail_work_refresh INSTEAD OF INSERT ON composer_detail_work_refresh
BEGIN
    DELETE FROM composer_detail_row
    WHERE person_id = NEW.person_id AND section = 0 AND item_id = NEW.work_id
      AND group_id NOT IN (
          SELECT group_id FROM composer_detail_works
          WHERE person_id = NEW.person_id AND item_id = NEW.work_id);
    INSERT INTO composer_detail_row (person_id, section, group_id, group_title_sort_key, place, title_sort_key, item_id)
    SELECT person_id, 0, group_id, bae_name_key(group_title, language), place,
           bae_name_key(title, language), item_id
    FROM composer_detail_works CROSS JOIN (SELECT language FROM name_sort)
    WHERE person_id = NEW.person_id AND item_id = NEW.work_id
    ON CONFLICT (person_id, section, group_id, item_id) DO UPDATE SET
        group_title_sort_key = excluded.group_title_sort_key,
        title_sort_key = excluded.title_sort_key
    WHERE composer_detail_row.group_title_sort_key IS NOT excluded.group_title_sort_key
       OR composer_detail_row.title_sort_key IS NOT excluded.title_sort_key;
END;

CREATE VIEW IF NOT EXISTS composer_detail_credit_refresh AS SELECT NULL AS credit_id WHERE 0;

CREATE TRIGGER IF NOT EXISTS composer_detail_credit_refresh INSTEAD OF INSERT ON composer_detail_credit_refresh
BEGIN
    DELETE FROM composer_detail_row
    WHERE item_id = NEW.credit_id AND section <> 0
      AND (person_id, section, group_id) NOT IN (
          SELECT person_id, section, group_id FROM composer_detail_credits
          WHERE item_id = NEW.credit_id);
    INSERT INTO composer_detail_row
        (person_id, section, group_id, group_title_sort_key, group_album, group_order, place,
         position, item_id)
    SELECT person_id, section, group_id, bae_name_key(group_title, language), group_album,
           group_order, place, position, item_id
    FROM composer_detail_credits CROSS JOIN (SELECT language FROM name_sort)
    WHERE item_id = NEW.credit_id
    ON CONFLICT (person_id, section, group_id, item_id) DO UPDATE SET
        group_title_sort_key = excluded.group_title_sort_key,
        group_album = excluded.group_album,
        group_order = excluded.group_order
    WHERE composer_detail_row.group_title_sort_key IS NOT excluded.group_title_sort_key
       OR composer_detail_row.group_album IS NOT excluded.group_album
       OR composer_detail_row.group_order IS NOT excluded.group_order;
END;

-- A work credited on an artist or no longer lists that work on the artist's
-- page, and the works it is part of, which head a group while any of their
-- parts is credited there.
CREATE TRIGGER IF NOT EXISTS composer_detail_work_credited AFTER INSERT ON composer_work
BEGIN
    INSERT INTO composer_detail_work_refresh (person_id, work_id)
    SELECT NEW.person_id, NEW.work_id
    UNION ALL
    SELECT NEW.person_id, parent_work_id FROM work_parts WHERE child_work_id = NEW.work_id;
END;

CREATE TRIGGER IF NOT EXISTS composer_detail_work_uncredited AFTER DELETE ON composer_work
BEGIN
    INSERT INTO composer_detail_work_refresh (person_id, work_id)
    SELECT OLD.person_id, OLD.work_id
    UNION ALL
    SELECT OLD.person_id, parent_work_id FROM work_parts WHERE child_work_id = OLD.work_id;
END;

-- A part joining a work moves the part on every page it is credited on, and
-- the work's heading there. No write changes which work a part is of: its
-- row's id is made of the two works.
CREATE TRIGGER IF NOT EXISTS composer_detail_part_added AFTER INSERT ON work_parts
BEGIN
    INSERT INTO composer_detail_work_refresh (person_id, work_id)
    SELECT person_id, NEW.child_work_id FROM composer_work WHERE work_id = NEW.child_work_id
    UNION ALL
    SELECT person_id, NEW.parent_work_id FROM composer_work WHERE work_id = NEW.child_work_id;
END;

-- A part leaves a work only when a write deletes one of the two, which moves
-- the part and the heading on every page it is credited on. SQLite deletes a
-- deleted work's parts and credits one table after the other: where the
-- credits go first, `composer_detail_work_uncredited` still reads the part's
-- row and refreshes its heading, and where the parts go first, this trigger
-- still finds the part credited.
CREATE TRIGGER IF NOT EXISTS composer_detail_part_removed AFTER DELETE ON work_parts
BEGIN
    INSERT INTO composer_detail_work_refresh (person_id, work_id)
    SELECT person_id, OLD.child_work_id FROM composer_work WHERE work_id = OLD.child_work_id
    UNION ALL
    SELECT person_id, OLD.parent_work_id FROM composer_work WHERE work_id = OLD.child_work_id;
END;

-- A work retitled changes every row that shows its title: its own on the
-- pages it is credited on or heads a group on, and its parts' on theirs,
-- which it heads.
CREATE TRIGGER IF NOT EXISTS composer_detail_work_retitled AFTER UPDATE OF title ON works
WHEN OLD.title IS NOT NEW.title
BEGIN
    INSERT INTO composer_detail_work_refresh (person_id, work_id)
    SELECT person_id, NEW.id FROM composer_work WHERE work_id = NEW.id
    UNION
    SELECT credited.person_id, NEW.id FROM work_parts part
    JOIN composer_work credited ON credited.work_id = part.child_work_id
    WHERE part.parent_work_id = NEW.id
    UNION
    SELECT credited.person_id, credited.work_id FROM work_parts part
    JOIN composer_work credited ON credited.work_id = part.child_work_id
    WHERE part.parent_work_id = NEW.id;
END;

-- An unlinked credit counted in or out lists or unlists it.
CREATE TRIGGER IF NOT EXISTS composer_detail_credit_added AFTER INSERT ON composer_unlinked_credit
BEGIN
    INSERT INTO composer_detail_credit_refresh (credit_id) VALUES (NEW.credit_id);
END;

CREATE TRIGGER IF NOT EXISTS composer_detail_credit_removed AFTER DELETE ON composer_unlinked_credit
BEGIN
    INSERT INTO composer_detail_credit_refresh (credit_id) VALUES (OLD.credit_id);
END;

-- What a credit sorts by changing moves it: its album retitled, or its
-- release moving to another album or to another place among its album's. A
-- track's place and a credit's own position are written once, with the row.
CREATE TRIGGER IF NOT EXISTS composer_detail_album_retitled AFTER UPDATE OF title ON albums
WHEN OLD.title IS NOT NEW.title
BEGIN
    INSERT INTO composer_detail_credit_refresh (credit_id)
    SELECT unlinked.credit_id FROM releases r
    JOIN composer_unlinked_credit unlinked ON unlinked.release_id = r.id
    WHERE r.album_id = NEW.id;
END;

CREATE TRIGGER IF NOT EXISTS composer_detail_release_moved AFTER UPDATE OF album_id, album_order ON releases
WHEN OLD.album_id IS NOT NEW.album_id OR OLD.album_order IS NOT NEW.album_order
BEGIN
    INSERT INTO composer_detail_credit_refresh (credit_id)
    SELECT credit_id FROM composer_unlinked_credit WHERE release_id = NEW.id;
END;

