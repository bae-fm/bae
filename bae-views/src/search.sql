-- Library search (§2.3) matches a query anywhere inside a title or a name,
-- ignoring case: each searched text is kept in an FTS5 table as
-- `bae_fold_case` folds it, which is how the query is folded too, indexed by
-- its runs of three characters, so a query of three or more finds its rows
-- without reading every title; a shorter one reads the whole table. Each FTS5
-- row also carries, unindexed, the key of the row it searches. An FTS5 row is
-- found by an integer, which each `_entry` table pairs with the searched
-- row's key for the triggers that keep it: SQLite's own rowid of a synced row
-- is no part of it. A track's and a work's entry also holds its title's sort
-- key in the device's language, with an index in the order a search lists
-- them, so a search reads the tracks or works it finds in order and stops at
-- its limit, computing no key; the language change that writes every name
-- key again writes these too (`name_keys.sql`).

-- Album titles.
CREATE TABLE IF NOT EXISTS album_search_entry (
    entry INTEGER PRIMARY KEY,
    album_id TEXT NOT NULL,
    UNIQUE (album_id)
) STRICT;

CREATE VIRTUAL TABLE IF NOT EXISTS album_search USING fts5(
    title, album_id UNINDEXED,
    tokenize = 'trigram case_sensitive 1'
);

CREATE TRIGGER IF NOT EXISTS album_search_added AFTER INSERT ON albums
BEGIN
    INSERT INTO album_search_entry (album_id) VALUES (NEW.id);
    INSERT INTO album_search (rowid, title, album_id)
    VALUES ((SELECT entry FROM album_search_entry WHERE album_id = NEW.id), bae_fold_case(NEW.title), NEW.id);
END;

CREATE TRIGGER IF NOT EXISTS album_search_changed AFTER UPDATE OF title ON albums
BEGIN
    UPDATE album_search SET title = bae_fold_case(NEW.title) WHERE rowid = (SELECT entry FROM album_search_entry WHERE album_id = NEW.id);
END;

CREATE TRIGGER IF NOT EXISTS album_search_removed AFTER DELETE ON albums
BEGIN
    DELETE FROM album_search WHERE rowid = (SELECT entry FROM album_search_entry WHERE album_id = OLD.id);
    DELETE FROM album_search_entry WHERE album_id = OLD.id;
END;

-- Track titles.
CREATE TABLE IF NOT EXISTS track_search_entry (
    entry INTEGER PRIMARY KEY,
    track_id TEXT NOT NULL,
    title_sort_key BLOB NOT NULL,
    UNIQUE (track_id)
) STRICT;

CREATE INDEX IF NOT EXISTS idx_track_search_entry_title ON track_search_entry (title_sort_key, track_id);

CREATE VIRTUAL TABLE IF NOT EXISTS track_search USING fts5(
    title, track_id UNINDEXED,
    tokenize = 'trigram case_sensitive 1'
);

CREATE TRIGGER IF NOT EXISTS track_search_added AFTER INSERT ON tracks
BEGIN
    INSERT INTO track_search_entry (track_id, title_sort_key)
    VALUES (NEW.id, bae_name_key(NEW.title, (SELECT language FROM name_sort)));
    INSERT INTO track_search (rowid, title, track_id)
    VALUES ((SELECT entry FROM track_search_entry WHERE track_id = NEW.id), bae_fold_case(NEW.title), NEW.id);
END;

CREATE TRIGGER IF NOT EXISTS track_search_changed AFTER UPDATE OF title ON tracks
BEGIN
    UPDATE track_search_entry SET title_sort_key = bae_name_key(NEW.title, (SELECT language FROM name_sort))
    WHERE track_id = NEW.id;
    UPDATE track_search SET title = bae_fold_case(NEW.title) WHERE rowid = (SELECT entry FROM track_search_entry WHERE track_id = NEW.id);
END;

CREATE TRIGGER IF NOT EXISTS track_search_removed AFTER DELETE ON tracks
BEGIN
    DELETE FROM track_search WHERE rowid = (SELECT entry FROM track_search_entry WHERE track_id = OLD.id);
    DELETE FROM track_search_entry WHERE track_id = OLD.id;
END;

-- Work titles.
CREATE TABLE IF NOT EXISTS work_search_entry (
    entry INTEGER PRIMARY KEY,
    work_id TEXT NOT NULL,
    title_sort_key BLOB NOT NULL,
    UNIQUE (work_id)
) STRICT;

CREATE INDEX IF NOT EXISTS idx_work_search_entry_title ON work_search_entry (title_sort_key, work_id);

CREATE VIRTUAL TABLE IF NOT EXISTS work_search USING fts5(
    title, work_id UNINDEXED,
    tokenize = 'trigram case_sensitive 1'
);

CREATE TRIGGER IF NOT EXISTS work_search_added AFTER INSERT ON works
BEGIN
    INSERT INTO work_search_entry (work_id, title_sort_key)
    VALUES (NEW.id, bae_name_key(NEW.title, (SELECT language FROM name_sort)));
    INSERT INTO work_search (rowid, title, work_id)
    VALUES ((SELECT entry FROM work_search_entry WHERE work_id = NEW.id), bae_fold_case(NEW.title), NEW.id);
END;

CREATE TRIGGER IF NOT EXISTS work_search_changed AFTER UPDATE OF title ON works
BEGIN
    UPDATE work_search_entry SET title_sort_key = bae_name_key(NEW.title, (SELECT language FROM name_sort))
    WHERE work_id = NEW.id;
    UPDATE work_search SET title = bae_fold_case(NEW.title) WHERE rowid = (SELECT entry FROM work_search_entry WHERE work_id = NEW.id);
END;

CREATE TRIGGER IF NOT EXISTS work_search_removed AFTER DELETE ON works
BEGIN
    DELETE FROM work_search WHERE rowid = (SELECT entry FROM work_search_entry WHERE work_id = OLD.id);
    DELETE FROM work_search_entry WHERE work_id = OLD.id;
END;

-- Artists' names and sort names.
CREATE TABLE IF NOT EXISTS artist_search_entry (
    entry INTEGER PRIMARY KEY,
    person_id TEXT NOT NULL,
    UNIQUE (person_id)
) STRICT;

CREATE VIRTUAL TABLE IF NOT EXISTS artist_search USING fts5(
    name, sort_name, person_id UNINDEXED,
    tokenize = 'trigram case_sensitive 1'
);

CREATE TRIGGER IF NOT EXISTS artist_search_added AFTER INSERT ON people
BEGIN
    INSERT INTO artist_search_entry (person_id) VALUES (NEW.id);
    INSERT INTO artist_search (rowid, name, sort_name, person_id)
    VALUES ((SELECT entry FROM artist_search_entry WHERE person_id = NEW.id), bae_fold_case(NEW.name), bae_fold_case(NEW.sort_name), NEW.id);
END;

CREATE TRIGGER IF NOT EXISTS artist_search_changed AFTER UPDATE OF name, sort_name ON people
BEGIN
    UPDATE artist_search SET name = bae_fold_case(NEW.name), sort_name = bae_fold_case(NEW.sort_name) WHERE rowid = (SELECT entry FROM artist_search_entry WHERE person_id = NEW.id);
END;

CREATE TRIGGER IF NOT EXISTS artist_search_removed AFTER DELETE ON people
BEGIN
    DELETE FROM artist_search WHERE rowid = (SELECT entry FROM artist_search_entry WHERE person_id = OLD.id);
    DELETE FROM artist_search_entry WHERE person_id = OLD.id;
END;

-- Artists' other names.
CREATE TABLE IF NOT EXISTS artist_other_name_search_entry (
    entry INTEGER PRIMARY KEY,
    person_id TEXT NOT NULL,
    name_key TEXT NOT NULL,
    UNIQUE (person_id, name_key)
) STRICT;

CREATE VIRTUAL TABLE IF NOT EXISTS artist_other_name_search USING fts5(
    name, person_id UNINDEXED, name_key UNINDEXED,
    tokenize = 'trigram case_sensitive 1'
);

CREATE TRIGGER IF NOT EXISTS artist_other_name_search_added AFTER INSERT ON person_names
BEGIN
    INSERT INTO artist_other_name_search_entry (person_id, name_key) VALUES (NEW.person_id, NEW.name_key);
    INSERT INTO artist_other_name_search (rowid, name, person_id, name_key)
    VALUES ((SELECT entry FROM artist_other_name_search_entry WHERE person_id = NEW.person_id AND name_key = NEW.name_key), bae_fold_case(NEW.name), NEW.person_id, NEW.name_key);
END;

CREATE TRIGGER IF NOT EXISTS artist_other_name_search_changed AFTER UPDATE OF name ON person_names
BEGIN
    UPDATE artist_other_name_search SET name = bae_fold_case(NEW.name) WHERE rowid = (SELECT entry FROM artist_other_name_search_entry WHERE person_id = NEW.person_id AND name_key = NEW.name_key);
END;

CREATE TRIGGER IF NOT EXISTS artist_other_name_search_removed AFTER DELETE ON person_names
BEGIN
    DELETE FROM artist_other_name_search WHERE rowid = (SELECT entry FROM artist_other_name_search_entry WHERE person_id = OLD.person_id AND name_key = OLD.name_key);
    DELETE FROM artist_other_name_search_entry WHERE person_id = OLD.person_id AND name_key = OLD.name_key;
END;
