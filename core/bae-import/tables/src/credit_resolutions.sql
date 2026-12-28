-- Which library artists the records' rule (`bae_records::records::credit_rule::CreditAnswers`)
-- names for each artist credit a candidate's draft holds, stored once per
-- distinct credit as the rule reads one: its folded name and its two catalog
-- ids. The rule reads nothing else of a credit, so two credits alike in these
-- name the same artists.
--
-- Every write that changes a credit or an artist the rule can name for it
-- adds the credit to `import_credit_resolution_due` through the triggers
-- below, whether this device made the write or coven applies another
-- device's. bae-import's before-commit function answers each due credit in
-- the same transaction and empties the list, so no transaction commits with
-- a due credit and no reader sees a credit without its answer.

-- One row per distinct credit that a draft holds, answered.
-- Its artists are the answer: none for a new artist, one for the library
-- artist whose catalog id the credit carries.
CREATE TABLE IF NOT EXISTS import_credit_resolution (
    id                    INTEGER PRIMARY KEY,
    name_key              TEXT NOT NULL,
    musicbrainz_artist_id TEXT,
    discogs_artist_id     TEXT,
    -- The artist id each catalog id derives, which the triggers below find
    -- an artist's answers by. Columns with a declared type, so that a TEXT
    -- artist id searches their indexes.
    musicbrainz_identity  TEXT GENERATED ALWAYS AS (bae_person_identity(musicbrainz_artist_id, NULL)) VIRTUAL,
    discogs_identity      TEXT GENERATED ALWAYS AS (bae_person_identity(NULL, discogs_artist_id)) VIRTUAL
) STRICT;

-- One answer per credit: SQLite takes two NULLs in a plain unique index as
-- different, and the JSON array tells NULL from every text.
CREATE UNIQUE INDEX IF NOT EXISTS import_credit_resolution_by_credit
    ON import_credit_resolution (json_array(name_key, musicbrainz_artist_id, discogs_artist_id));

-- The indexes the triggers below find the answers an artist's change reaches
-- by: its catalog ids, its own id as one a catalog id derives,
-- and Various Artists.
CREATE INDEX IF NOT EXISTS import_credit_resolution_by_musicbrainz
    ON import_credit_resolution (musicbrainz_artist_id) WHERE musicbrainz_artist_id IS NOT NULL;

CREATE INDEX IF NOT EXISTS import_credit_resolution_by_discogs
    ON import_credit_resolution (discogs_artist_id) WHERE discogs_artist_id IS NOT NULL;

CREATE INDEX IF NOT EXISTS import_credit_resolution_by_musicbrainz_identity
    ON import_credit_resolution (musicbrainz_identity);

CREATE INDEX IF NOT EXISTS import_credit_resolution_by_discogs_identity
    ON import_credit_resolution (discogs_identity);

CREATE INDEX IF NOT EXISTS import_credit_resolution_by_various_artists
    ON import_credit_resolution (bae_artist_is_various_artists(musicbrainz_artist_id, discogs_artist_id));

-- The library artist an answer names, with the fields the rule gave it: an artist that one catalog id names on several artists
-- holds the ids and sort name it takes from the others.
CREATE TABLE IF NOT EXISTS import_credit_resolution_person (
    resolution            INTEGER NOT NULL PRIMARY KEY
        REFERENCES import_credit_resolution (id) ON DELETE CASCADE,
    person_id             TEXT NOT NULL,
    name                  TEXT NOT NULL,
    sort_name             TEXT,
    musicbrainz_artist_id TEXT,
    discogs_artist_id     TEXT
) STRICT;

CREATE INDEX IF NOT EXISTS import_credit_resolution_person_by_person
    ON import_credit_resolution_person (person_id);

-- The credits the transaction's writes may have changed the answer of, a
-- credit once for each write that reached it. The before-commit function
-- empties it before every commit.
CREATE TABLE IF NOT EXISTS import_credit_resolution_due (
    id                    INTEGER PRIMARY KEY,
    name_key              TEXT NOT NULL,
    musicbrainz_artist_id TEXT,
    discogs_artist_id     TEXT
) STRICT;

-- A credit a draft gains, loses or changes is due: the old one
-- and the new one.

CREATE TRIGGER IF NOT EXISTS import_credit_resolution_on_draft_album_credit_added
AFTER INSERT ON import_candidate_album_person_assignment
WHEN NEW.assignment_kind = 'credit'
BEGIN
    INSERT INTO import_credit_resolution_due (name_key, musicbrainz_artist_id, discogs_artist_id)
    VALUES (NEW.name_key, NEW.musicbrainz_artist_id, NEW.discogs_artist_id);
END;

CREATE TRIGGER IF NOT EXISTS import_credit_resolution_on_draft_album_credit_removed
AFTER DELETE ON import_candidate_album_person_assignment
WHEN OLD.assignment_kind = 'credit'
BEGIN
    INSERT INTO import_credit_resolution_due (name_key, musicbrainz_artist_id, discogs_artist_id)
    VALUES (OLD.name_key, OLD.musicbrainz_artist_id, OLD.discogs_artist_id);
END;

CREATE TRIGGER IF NOT EXISTS import_credit_resolution_on_draft_album_credit_changed
AFTER UPDATE OF assignment_kind, name, musicbrainz_artist_id, discogs_artist_id
ON import_candidate_album_person_assignment
BEGIN
    INSERT INTO import_credit_resolution_due (name_key, musicbrainz_artist_id, discogs_artist_id)
    SELECT OLD.name_key, OLD.musicbrainz_artist_id, OLD.discogs_artist_id
    WHERE OLD.assignment_kind = 'credit';
    INSERT INTO import_credit_resolution_due (name_key, musicbrainz_artist_id, discogs_artist_id)
    SELECT NEW.name_key, NEW.musicbrainz_artist_id, NEW.discogs_artist_id
    WHERE NEW.assignment_kind = 'credit';
END;

CREATE TRIGGER IF NOT EXISTS import_credit_resolution_on_draft_track_credit_added
AFTER INSERT ON import_candidate_track_person_assignment
WHEN NEW.assignment_kind = 'credit'
BEGIN
    INSERT INTO import_credit_resolution_due (name_key, musicbrainz_artist_id, discogs_artist_id)
    VALUES (NEW.name_key, NEW.musicbrainz_artist_id, NEW.discogs_artist_id);
END;

CREATE TRIGGER IF NOT EXISTS import_credit_resolution_on_draft_track_credit_removed
AFTER DELETE ON import_candidate_track_person_assignment
WHEN OLD.assignment_kind = 'credit'
BEGIN
    INSERT INTO import_credit_resolution_due (name_key, musicbrainz_artist_id, discogs_artist_id)
    VALUES (OLD.name_key, OLD.musicbrainz_artist_id, OLD.discogs_artist_id);
END;

CREATE TRIGGER IF NOT EXISTS import_credit_resolution_on_draft_track_credit_changed
AFTER UPDATE OF assignment_kind, name, musicbrainz_artist_id, discogs_artist_id
ON import_candidate_track_person_assignment
BEGIN
    INSERT INTO import_credit_resolution_due (name_key, musicbrainz_artist_id, discogs_artist_id)
    SELECT OLD.name_key, OLD.musicbrainz_artist_id, OLD.discogs_artist_id
    WHERE OLD.assignment_kind = 'credit';
    INSERT INTO import_credit_resolution_due (name_key, musicbrainz_artist_id, discogs_artist_id)
    SELECT NEW.name_key, NEW.musicbrainz_artist_id, NEW.discogs_artist_id
    WHERE NEW.assignment_kind = 'credit';
END;

-- Inserting an artist's id, with the catalog ids it held before a change, marks
-- due every stored answer the change can reach. The view holds no rows: it
-- names the statement its INSTEAD OF trigger runs, which the triggers on
-- `people` and `person_shown_as` share.
--
-- The rule names an artist for a credit by what the artist and the artists
-- it shows as hold: their catalog ids, their own id as the one a catalog id
-- derives, and the other catalog's Various Artists id for a credit naming one
-- alone. So the statement marks every answer whose credit carries a catalog id
-- or a derived id of the artist or of an artist that shows as it, old or new;
-- every answer of a Various Artists credit when one of them holds a Various
-- Artists id; and every answer that names the artist. These are more answers
-- than the change alters: the statement reaches them and the rule decides.
CREATE VIEW IF NOT EXISTS import_credit_resolution_follow AS
SELECT NULL AS person_id, NULL AS musicbrainz_artist_id, NULL AS discogs_artist_id
WHERE 0;

CREATE TRIGGER IF NOT EXISTS import_credit_resolution_follow
INSTEAD OF INSERT ON import_credit_resolution_follow
BEGIN
    INSERT INTO import_credit_resolution_due (name_key, musicbrainz_artist_id, discogs_artist_id)
    SELECT r.name_key, r.musicbrainz_artist_id, r.discogs_artist_id
    FROM import_credit_resolution AS r
    WHERE r.musicbrainz_artist_id IN (
              SELECT NEW.musicbrainz_artist_id
              UNION SELECT a.musicbrainz_artist_id FROM people AS a
                    WHERE a.id = NEW.person_id
                       OR a.id IN (SELECT person_id FROM person_shown_as
                                   WHERE shown_person_id = NEW.person_id))
       OR r.discogs_artist_id IN (
              SELECT NEW.discogs_artist_id
              UNION SELECT a.discogs_artist_id FROM people AS a
                    WHERE a.id = NEW.person_id
                       OR a.id IN (SELECT person_id FROM person_shown_as
                                   WHERE shown_person_id = NEW.person_id))
       OR r.musicbrainz_identity IN (
              SELECT NEW.person_id
              UNION SELECT person_id FROM person_shown_as WHERE shown_person_id = NEW.person_id)
       OR r.discogs_identity IN (
              SELECT NEW.person_id
              UNION SELECT person_id FROM person_shown_as WHERE shown_person_id = NEW.person_id)
       OR (bae_artist_is_various_artists(r.musicbrainz_artist_id, r.discogs_artist_id) = 1
           AND (bae_artist_is_various_artists(NEW.musicbrainz_artist_id, NEW.discogs_artist_id) = 1
                OR EXISTS (SELECT 1 FROM people AS a
                           WHERE (a.id = NEW.person_id
                                  OR a.id IN (SELECT person_id FROM person_shown_as
                                              WHERE shown_person_id = NEW.person_id))
                             AND bae_artist_is_various_artists(a.musicbrainz_artist_id,
                                                               a.discogs_artist_id) = 1)))
       OR r.id IN (SELECT resolution FROM import_credit_resolution_person
                   WHERE person_id = NEW.person_id);
END;

-- An artist arriving, leaving, or changing a column the rule reads or an
-- answer holds.
CREATE TRIGGER IF NOT EXISTS import_credit_resolution_on_person_added AFTER INSERT ON people
BEGIN
    INSERT INTO import_credit_resolution_follow VALUES (NEW.id, NULL, NULL);
END;

CREATE TRIGGER IF NOT EXISTS import_credit_resolution_on_person_removed AFTER DELETE ON people
BEGIN
    INSERT INTO import_credit_resolution_follow
    VALUES (OLD.id, OLD.musicbrainz_artist_id, OLD.discogs_artist_id);
END;

CREATE TRIGGER IF NOT EXISTS import_credit_resolution_on_person_changed
AFTER UPDATE OF name, sort_name, musicbrainz_artist_id, discogs_artist_id ON people
BEGIN
    INSERT INTO import_credit_resolution_follow
    VALUES (OLD.id, OLD.musicbrainz_artist_id, OLD.discogs_artist_id);
END;

-- An artist showing as another artist from now on, or no longer: what it
-- holds reaches the answers through the artist it shows as, before and
-- after.
CREATE TRIGGER IF NOT EXISTS import_credit_resolution_on_shown_as_added
AFTER INSERT ON person_shown_as
BEGIN
    INSERT INTO import_credit_resolution_follow VALUES (NEW.person_id, NULL, NULL);
    INSERT INTO import_credit_resolution_follow VALUES (NEW.shown_person_id, NULL, NULL);
END;

CREATE TRIGGER IF NOT EXISTS import_credit_resolution_on_shown_as_removed
AFTER DELETE ON person_shown_as
BEGIN
    INSERT INTO import_credit_resolution_follow VALUES (OLD.person_id, NULL, NULL);
    INSERT INTO import_credit_resolution_follow VALUES (OLD.shown_person_id, NULL, NULL);
END;

CREATE TRIGGER IF NOT EXISTS import_credit_resolution_on_shown_as_changed
AFTER UPDATE OF shown_person_id ON person_shown_as
WHEN OLD.shown_person_id IS NOT NEW.shown_person_id
BEGIN
    INSERT INTO import_credit_resolution_follow VALUES (NEW.person_id, NULL, NULL);
    INSERT INTO import_credit_resolution_follow VALUES (OLD.shown_person_id, NULL, NULL);
    INSERT INTO import_credit_resolution_follow VALUES (NEW.shown_person_id, NULL, NULL);
END;
