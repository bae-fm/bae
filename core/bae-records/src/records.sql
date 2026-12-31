-- The library's records: bae's tables of artists, albums, releases and
-- tracks with their credits, labels, files and audio. Part of the schema
-- coven applies as host migration 1.

-- Every artist the library knows. A lookup matches an incoming artist by
-- provider id first, then by `name_key`: `name` with case, accents and spacing
-- folded by `text_match::person_name_key`, always written together with `name`.
CREATE TABLE IF NOT EXISTS people (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    name_key TEXT NOT NULL,
    sort_name TEXT,
    discogs_artist_id TEXT,
    musicbrainz_artist_id TEXT,
    -- The source the person picked the name from in the editor ('wikipedia',
    -- 'discogs' or 'musicbrainz'); none for a name any other write gave.
    name_source TEXT CHECK (name_source IN ('wikipedia', 'discogs', 'musicbrainz')),

    created_at TEXT NOT NULL
) STRICT;

CREATE INDEX IF NOT EXISTS idx_people_name_key ON people (name_key);

CREATE INDEX IF NOT EXISTS idx_artists_discogs_id ON people (discogs_artist_id) WHERE discogs_artist_id IS NOT NULL;

CREATE INDEX IF NOT EXISTS idx_artists_mb_id ON people (musicbrainz_artist_id) WHERE musicbrainz_artist_id IS NOT NULL;

-- An artist's other names, none of them its own (`people.name`): a name a
-- credit prints for it, or an alias of a catalog record its data comes from.
-- A row is keyed by the artist and the folded name, so one name of an artist
-- is one row.
CREATE TABLE IF NOT EXISTS person_names (
    person_id TEXT NOT NULL,
    name_key TEXT NOT NULL,
    name TEXT NOT NULL CHECK (name <> ''),
    created_at TEXT NOT NULL,
    PRIMARY KEY (person_id, name_key),
    FOREIGN KEY (person_id) REFERENCES people (id) ON DELETE CASCADE
) STRICT;

-- The artists that go by a name.
CREATE INDEX IF NOT EXISTS idx_person_names_name_key ON person_names (name_key);

-- Two library artists the user confirmed are one: `id` was absorbed into
-- `into_person_id`. Both rows stay so credits naming the absorbed artist still
-- resolve; reads go through `person_shown_as`.
CREATE TABLE IF NOT EXISTS person_merges (
    id TEXT PRIMARY KEY,
    into_person_id TEXT NOT NULL,
    CHECK (id <> into_person_id),
    FOREIGN KEY (id) REFERENCES people (id) ON DELETE CASCADE,
    FOREIGN KEY (into_person_id) REFERENCES people (id) ON DELETE CASCADE
) STRICT;

CREATE INDEX IF NOT EXISTS idx_person_merges_into ON person_merges (into_person_id);

-- Each merged artist and the artist it shows as: the end of its merge chain.
-- Every merge points at the smaller id of its two artists, so every chain
-- ends. An artist absent here shows as itself.
CREATE VIEW IF NOT EXISTS merged_person_survivors AS
WITH RECURSIVE hop(start, current) AS (
    SELECT id, into_person_id FROM person_merges
    UNION ALL
    SELECT hop.start, merge.into_person_id
    FROM hop JOIN person_merges merge ON merge.id = hop.current
)
SELECT start AS person_id, current AS survivor_id FROM hop
WHERE current NOT IN (SELECT id FROM person_merges);

-- Each artist and the artist it shows as (§2.3): the survivor of its merges
-- (`merged_person_survivors`), else itself. Every read of a credit goes
-- through it.
CREATE TABLE IF NOT EXISTS person_shown_as (
    person_id TEXT PRIMARY KEY REFERENCES people (id) ON DELETE CASCADE,
    shown_person_id TEXT NOT NULL
) STRICT;

CREATE INDEX IF NOT EXISTS idx_person_shown_as_shown ON person_shown_as (shown_person_id);

-- Each artist a merge names, and every artist joined to it through merges in
-- either direction: the artists a change to one of those merges can show as
-- another artist.
CREATE VIEW IF NOT EXISTS person_merge_groups AS
WITH RECURSIVE edge(person_id, other_id) AS (
    SELECT id, into_person_id FROM person_merges
    UNION SELECT into_person_id, id FROM person_merges
),
reach(person_id, member_id) AS (
    SELECT person_id, person_id FROM edge
    UNION SELECT reach.person_id, edge.other_id FROM reach JOIN edge ON edge.person_id = reach.member_id
)
SELECT person_id, member_id FROM reach;

-- An artist arrives showing as itself: a merge names both its artists, so
-- none naming it is written or applied before it.
CREATE TRIGGER IF NOT EXISTS person_added AFTER INSERT ON people
BEGIN
    INSERT INTO person_shown_as (person_id, shown_person_id) VALUES (NEW.id, NEW.id);
END;

-- Inserting a merge's two artists into `person_merge_refresh` sets the shown
-- artist of every artist joined to either. The view holds no rows: it names
-- the statement its INSTEAD OF trigger runs, which the two triggers on
-- `person_merges` share. No write deletes a merge, so none follows a delete.
CREATE VIEW IF NOT EXISTS person_merge_refresh AS SELECT NULL AS person_id, NULL AS into_person_id WHERE 0;

CREATE TRIGGER IF NOT EXISTS person_merge_refresh INSTEAD OF INSERT ON person_merge_refresh
BEGIN
    UPDATE person_shown_as
    SET shown_person_id = COALESCE(
        (SELECT survivor_id FROM merged_person_survivors WHERE person_id = person_shown_as.person_id),
        person_shown_as.person_id)
    WHERE person_id IN (NEW.person_id, NEW.into_person_id)
       OR person_id IN (SELECT member_id FROM person_merge_groups WHERE person_id IN (NEW.person_id, NEW.into_person_id));
END;

CREATE TRIGGER IF NOT EXISTS person_merge_added AFTER INSERT ON person_merges
BEGIN
    INSERT INTO person_merge_refresh (person_id, into_person_id) VALUES (NEW.id, NEW.into_person_id);
END;

CREATE TRIGGER IF NOT EXISTS person_merge_changed AFTER UPDATE OF into_person_id ON person_merges
BEGIN
    INSERT INTO person_merge_refresh (person_id, into_person_id) VALUES (OLD.id, OLD.into_person_id);
    INSERT INTO person_merge_refresh (person_id, into_person_id) VALUES (NEW.id, NEW.into_person_id);
END;

-- The pictures kept for an artist, any number each. `id` is the picture's
-- own id. `file` is the picture's coven file (`coven_files`). `origin_url`
-- is the address of the source picture a Keep or a download of the person's
-- data copied, NULL for a picture the person added from a file; a source picture is kept once its
-- address is here.
CREATE TABLE IF NOT EXISTS person_images (
    id TEXT PRIMARY KEY,
    person_id TEXT NOT NULL,
    file TEXT NOT NULL,
    content_type TEXT NOT NULL,
    origin_url TEXT CHECK (origin_url IS NULL OR origin_url <> ''),
    -- The picture's place among the artist's pictures, from 0, in the order
    -- they were kept.
    position INTEGER NOT NULL CHECK (position >= 0),
    FOREIGN KEY (person_id) REFERENCES people (id) ON DELETE CASCADE
) STRICT;

-- An artist's pictures in their order.
CREATE INDEX IF NOT EXISTS idx_person_images_person ON person_images (person_id, position, id);

-- An artist image's row by its file, which coven's pending records name.
CREATE INDEX IF NOT EXISTS idx_person_images_file ON person_images (file);

-- The picture an artist's page shows, one of its kept pictures; `id` is the
-- artist's id. An artist with no row has no main picture.
CREATE TABLE IF NOT EXISTS person_main_pictures (
    id TEXT PRIMARY KEY,
    picture_id TEXT NOT NULL,
    FOREIGN KEY (id) REFERENCES people (id) ON DELETE CASCADE,
    FOREIGN KEY (picture_id) REFERENCES person_images (id) ON DELETE CASCADE
) STRICT;

-- A main picture by its picture, which a removed picture's cascade finds.
CREATE INDEX IF NOT EXISTS idx_person_main_pictures_picture ON person_main_pictures (picture_id);

-- What MusicBrainz says of an artist in its short fields, which tell two
-- artists of one name apart: its disambiguation, type, country and life span,
-- each as MusicBrainz writes it. `id` is the artist's id. An artist with no
-- row has nothing said of them; a row says at least one thing.
CREATE TABLE IF NOT EXISTS person_descriptions (
    id TEXT PRIMARY KEY,
    disambiguation TEXT CHECK (disambiguation <> ''),
    kind TEXT CHECK (kind IN ('Person', 'Group', 'Orchestra', 'Character', 'Choir', 'Other')),
    country TEXT CHECK (country <> ''),
    begin_date TEXT CHECK (begin_date <> ''),
    end_date TEXT CHECK (end_date <> ''),
    CHECK (COALESCE(disambiguation, kind, country, begin_date, end_date) IS NOT NULL),
    FOREIGN KEY (id) REFERENCES people (id) ON DELETE CASCADE
) STRICT;

-- An artist's bio in one language (§2.3, §5.3): the text, and the source it
-- came from ('wikipedia', 'discogs' or 'musicbrainz'). A row exists for a
-- language only while the artist keeps a bio or a link in it. `language` is a
-- canonical language tag; a language the library no longer lists keeps its
-- row, which shows again when the library lists it again.
CREATE TABLE IF NOT EXISTS person_texts (
    person_id TEXT NOT NULL,
    language TEXT NOT NULL CHECK (length(trim(language)) > 0),
    bio TEXT CHECK (bio IS NULL OR bio <> ''),
    bio_source TEXT CHECK (bio_source IN ('wikipedia', 'discogs', 'musicbrainz')),
    -- The source the person picked the language's links from in the editor;
    -- none for links any other write gave.
    links_source TEXT CHECK (links_source IN ('wikipedia', 'discogs', 'musicbrainz')),
    CHECK ((bio IS NULL) = (bio_source IS NULL)),
    PRIMARY KEY (person_id, language),
    FOREIGN KEY (person_id) REFERENCES people (id) ON DELETE CASCADE
) STRICT;

-- An artist's links in one language, from position 0 in the order the person
-- gave them. Each is a web address (`bae_types::person_link`).
CREATE TABLE IF NOT EXISTS person_links (
    id TEXT PRIMARY KEY,
    person_id TEXT NOT NULL,
    language TEXT NOT NULL,
    url TEXT NOT NULL CHECK (url <> ''),
    position INTEGER NOT NULL CHECK (position >= 0),
    FOREIGN KEY (person_id, language) REFERENCES person_texts (person_id, language)
        ON DELETE CASCADE
) STRICT;

-- An artist's links in one language in their order.
CREATE INDEX IF NOT EXISTS idx_person_links_text ON person_links (person_id, language, position, id);

-- A band's members (§2.3): one row for each person who is or was a member of
-- a band, both rows of `people`. `instruments` is a JSON array of what the
-- member plays in the band, each a non-empty text, `[]` when the catalog names
-- none. `catalog` is the catalog of the lookup that wrote the row last. A member the library has no other credit for is still an artist, kept
-- while a row names it as a member or a band.
CREATE TABLE IF NOT EXISTS person_members (
    band_id TEXT NOT NULL,
    member_id TEXT NOT NULL,
    instruments TEXT NOT NULL CHECK (json_valid(instruments) AND json_type(instruments) = 'array'),
    catalog TEXT NOT NULL CHECK (catalog IN ('musicbrainz', 'discogs')),
    PRIMARY KEY (band_id, member_id),
    CHECK (band_id <> member_id),
    FOREIGN KEY (band_id) REFERENCES people (id) ON DELETE CASCADE,
    FOREIGN KEY (member_id) REFERENCES people (id) ON DELETE CASCADE
) STRICT;

-- A member's bands.
CREATE INDEX IF NOT EXISTS idx_person_members_member ON person_members (member_id, band_id);

-- The people whose data this device is still to download from their catalog
-- records (§2.3, "A person's data"). A write that credits a person who links a
-- record, or gives a person a record, adds the row in its own transaction, as
-- opening the page of a person who links a record does, unless
-- `person_data_downloaded` has the person; the download that stores
-- everything the person's sources give deletes it, as does one that a
-- source's key kept something back from. The table is this device's
-- own, so one device downloads what its writes and the pages opened on it
-- asked for. `id` is the person's id. `retry_at`, in milliseconds since the
-- epoch, is when bae asks again about a person whom a source did not answer
-- for, and NULL for a person to ask about now; the library's opening and the
-- person's page opening clear it. `musicbrainz_busy` is 1 while MusicBrainz
-- keeps the person's download waiting by turning everyone away.
CREATE TABLE IF NOT EXISTS person_download_queue (
    id TEXT PRIMARY KEY,
    queued_at TEXT NOT NULL,
    retry_at INTEGER,
    musicbrainz_busy INTEGER NOT NULL DEFAULT 0 CHECK (musicbrainz_busy IN (0, 1)),
    FOREIGN KEY (id) REFERENCES people (id) ON DELETE CASCADE
) STRICT;

-- The order the people to ask about now are downloaded in.
CREATE INDEX IF NOT EXISTS idx_person_download_queue_order
    ON person_download_queue (queued_at, id) WHERE retry_at IS NULL;

-- The people waiting to be asked about again, the soonest first.
CREATE INDEX IF NOT EXISTS idx_person_download_queue_retry
    ON person_download_queue (retry_at) WHERE retry_at IS NOT NULL;

-- The person whose download MusicBrainz keeps waiting.
CREATE INDEX IF NOT EXISTS idx_person_download_queue_busy
    ON person_download_queue (id) WHERE musicbrainz_busy = 1;

-- The people bae has had to download data for since none was left: what the
-- Activity panel's Downloading metadata line counts. Only membership: whether
-- a person is done is read from the queue. A person removed from the library
-- leaves it. Never synced.
CREATE TABLE IF NOT EXISTS person_download_batch (
    id TEXT PRIMARY KEY,
    FOREIGN KEY (id) REFERENCES people (id) ON DELETE CASCADE
) STRICT, WITHOUT ROWID;

CREATE TRIGGER IF NOT EXISTS person_download_batch_queued AFTER INSERT ON person_download_queue
WHEN NOT EXISTS (SELECT 1 FROM person_download_batch WHERE id = NEW.id)
BEGIN
    INSERT INTO person_download_batch (id) VALUES (NEW.id);
END;

-- A queued person merged into another is downloaded as that one, who joins the
-- batch in their place.
CREATE TRIGGER IF NOT EXISTS person_download_batch_merged
AFTER UPDATE OF shown_person_id ON person_shown_as
WHEN EXISTS (SELECT 1 FROM person_download_queue WHERE id = NEW.person_id)
    AND NOT EXISTS (SELECT 1 FROM person_download_batch WHERE id = NEW.shown_person_id)
BEGIN
    INSERT INTO person_download_batch (id) VALUES (NEW.shown_person_id);
END;

-- The batch ends once nobody is left to download.
CREATE TRIGGER IF NOT EXISTS person_download_batch_done AFTER DELETE ON person_download_queue
WHEN NOT EXISTS (SELECT 1 FROM person_download_queue)
BEGIN
    DELETE FROM person_download_batch;
END;

-- The parts of a queued person's data that a download on this device gave
-- them: their picture, the bio or the links of a language, or another name.
-- A later download of them gives no part twice, so what the person removed
-- stays removed. The download that stores everything the person's sources
-- give deletes their rows. `key` is the language of a bio or of links, the
-- folded form of a name, and empty for the picture.
CREATE TABLE IF NOT EXISTS person_download_parts (
    person_id TEXT NOT NULL,
    field TEXT NOT NULL CHECK (field IN ('picture', 'bio', 'links', 'name')),
    key TEXT NOT NULL,
    PRIMARY KEY (person_id, field, key),
    FOREIGN KEY (person_id) REFERENCES people (id) ON DELETE CASCADE
) STRICT;

-- The people whose data bae has downloaded from every source of their
-- records, so that a later credit asks nothing about them again. A record
-- given to a person deletes their row, since its sources are still to be
-- asked. `id` is the person's id.
CREATE TABLE IF NOT EXISTS person_data_downloaded (
    id TEXT PRIMARY KEY,
    FOREIGN KEY (id) REFERENCES people (id) ON DELETE CASCADE
) STRICT;

-- The lists bae reads of a catalog's artists, for the pages of the people who
-- link them (§2.3, "A person's page"). A list is keyed by its catalog's id of
-- the artist and not by a person, so a merge of two people moves nothing and a
-- person who links the artist again finds it saved.
CREATE VIEW IF NOT EXISTS artist_list_kinds AS
SELECT 'musicbrainz_albums' AS list_key, 'musicbrainz' AS catalog, 0 AS list_order
UNION ALL SELECT 'musicbrainz_works', 'musicbrainz', 1
UNION ALL SELECT 'musicbrainz_roles', 'musicbrainz', 2
UNION ALL SELECT 'discogs', 'discogs', 3;

-- One album or work of a list. An album or work the library holds stays a row
-- here: `artist_list_item_held` gives the album the library holds of a row, and
-- the reads look the work up in `works`. `item_key` is the catalog's id of the item: a MusicBrainz release
-- group's or work's, or Discogs' `master:123` or `release:456`.
CREATE TABLE IF NOT EXISTS artist_list_items (
    list_key TEXT NOT NULL
        CHECK (list_key IN ('musicbrainz_albums', 'musicbrainz_works', 'musicbrainz_roles', 'discogs')),
    artist_key TEXT NOT NULL CHECK (artist_key <> ''),
    item_key TEXT NOT NULL CHECK (item_key <> ''),
    title TEXT NOT NULL,
    year INTEGER,
    -- The line of the artists the album is credited to, or of a work's writers.
    credit TEXT CHECK (credit <> ''),
    cover_url TEXT CHECK (cover_url <> ''),
    -- The MusicBrainz release group the album is, or that links its Discogs
    -- master: two catalogs' rows of one release group are one album.
    release_group TEXT CHECK (release_group <> ''),
    discogs_master TEXT CHECK (discogs_master <> ''),
    discogs_release TEXT CHECK (discogs_release <> ''),
    -- The MusicBrainz work a work is a part of.
    part_of TEXT CHECK (part_of <> ''),
    PRIMARY KEY (list_key, artist_key, item_key)
) STRICT;

-- The rows of one album across the lists, which a read asks the Discogs pages
-- of.
CREATE INDEX IF NOT EXISTS idx_artist_list_items_release_group
    ON artist_list_items (release_group) WHERE release_group IS NOT NULL;

-- The rows of one item across the artists, which the page of a lacked work asks
-- the title and writers of.
CREATE INDEX IF NOT EXISTS idx_artist_list_items_item
    ON artist_list_items (list_key, item_key);

-- The rows that name a Discogs page, which a catalog record of that page asks
-- for.
CREATE INDEX IF NOT EXISTS idx_artist_list_items_discogs_master
    ON artist_list_items (discogs_master) WHERE discogs_master IS NOT NULL;
CREATE INDEX IF NOT EXISTS idx_artist_list_items_discogs_release
    ON artist_list_items (discogs_release) WHERE discogs_release IS NOT NULL;

-- The sections of a person's page an item is listed in: Albums, Works, or one
-- role's. `role` and `role_words` are a credit's role columns in a role
-- section and empty in every other.
CREATE TABLE IF NOT EXISTS artist_list_sections (
    list_key TEXT NOT NULL,
    artist_key TEXT NOT NULL,
    item_key TEXT NOT NULL,
    section TEXT NOT NULL CHECK (section IN ('albums', 'works', 'role')),
    role TEXT NOT NULL,
    role_words TEXT NOT NULL,
    CHECK ((section = 'role') = (role <> '')),
    CHECK (section = 'role' OR role_words = ''),
    PRIMARY KEY (list_key, artist_key, item_key, section, role, role_words),
    FOREIGN KEY (list_key, artist_key, item_key)
        REFERENCES artist_list_items (list_key, artist_key, item_key) ON DELETE CASCADE
) STRICT;

-- The lists that are saved whole, and when the last read of each ended.
CREATE TABLE IF NOT EXISTS artist_lists_saved (
    list_key TEXT NOT NULL
        CHECK (list_key IN ('musicbrainz_albums', 'musicbrainz_works', 'musicbrainz_roles', 'discogs')),
    artist_key TEXT NOT NULL CHECK (artist_key <> ''),
    saved_at TEXT NOT NULL,
    PRIMARY KEY (list_key, artist_key)
) STRICT;

-- The lists this device is reading, which it goes on with after a restart.
-- `from_position` is where the next call reads the list from, and `listed` is
-- 1 once the catalog has answered the whole list, when only its roles are left
-- to resolve (`artist_list_unresolved`) and `from_position` is 0. `server` is
-- the server that answered what has been read, NULL while nothing has: the two
-- servers order and count a list differently, so a read goes on only at that
-- one. `next_at`, in milliseconds since the epoch, is when the list is to be
-- read on: 0 for now, and NULL for a list that waits until someone opens a page
-- that shows it or the library opens again. `failure` says why the last call
-- failed: `no_record` when the mirror has no such artist. The table is this
-- device's own.
CREATE TABLE IF NOT EXISTS artist_list_queue (
    list_key TEXT NOT NULL,
    artist_key TEXT NOT NULL,
    queued_at TEXT NOT NULL,
    from_position INTEGER NOT NULL DEFAULT 0 CHECK (from_position >= 0),
    listed INTEGER NOT NULL DEFAULT 0 CHECK (listed IN (0, 1)),
    server TEXT CHECK (server IN ('mirror', 'official')),
    next_at INTEGER,
    failure TEXT CHECK (failure IN ('unreachable', 'needs_key', 'no_record')),
    CHECK ((server IS NULL) = (from_position = 0 AND listed = 0)),
    CHECK (listed = 0 OR from_position = 0),
    PRIMARY KEY (list_key, artist_key)
) STRICT;

CREATE INDEX IF NOT EXISTS idx_artist_list_queue_due
    ON artist_list_queue (next_at, queued_at) WHERE next_at IS NOT NULL;

-- The lists of each batch that this device counts for a person's page: a batch
-- is the lists of a person queued since it began, and ends once the person has
-- no queued list but those held for a key or because the mirror has no such
-- artist, when its rows go. `total` is how
-- many entries the list has, NULL until a call of it has answered, and
-- `fetched` how many of them the calls have answered; for a list of roles, the
-- releases and recordings it resolves. A list keeps its row after it is saved,
-- so the share the page's ring shows does not fall as one list finishes. This
-- device's own.
CREATE TABLE IF NOT EXISTS artist_list_batch (
    list_key TEXT NOT NULL,
    artist_key TEXT NOT NULL,
    total INTEGER CHECK (total >= 0),
    fetched INTEGER NOT NULL DEFAULT 0 CHECK (fetched >= 0),
    CHECK (total IS NOT NULL OR fetched = 0),
    PRIMARY KEY (list_key, artist_key)
) STRICT;

-- A list that joins the queue is counted afresh: with no total and nothing
-- fetched.
CREATE TRIGGER IF NOT EXISTS artist_list_counted AFTER INSERT ON artist_list_queue
BEGIN
    INSERT INTO artist_list_batch (list_key, artist_key) VALUES (new.list_key, new.artist_key)
    ON CONFLICT (list_key, artist_key) DO UPDATE SET total = NULL, fetched = 0;
END;

-- The roles on releases and recordings that the reading of a list of roles has
-- still to resolve to albums. This device's own.
CREATE TABLE IF NOT EXISTS artist_list_unresolved (
    list_key TEXT NOT NULL,
    artist_key TEXT NOT NULL,
    target TEXT NOT NULL CHECK (target IN ('release', 'recording')),
    target_key TEXT NOT NULL,
    role TEXT NOT NULL,
    role_words TEXT NOT NULL,
    PRIMARY KEY (list_key, artist_key, target, target_key, role, role_words)
) STRICT, WITHOUT ROWID;

-- The rows of `artist_list_sections` that the read in progress has answered. A
-- list saved before is read over: once the read ends, the rows it did not
-- answer go. This device's own.
CREATE TABLE IF NOT EXISTS artist_list_seen (
    list_key TEXT NOT NULL,
    artist_key TEXT NOT NULL,
    item_key TEXT NOT NULL,
    section TEXT NOT NULL,
    role TEXT NOT NULL,
    role_words TEXT NOT NULL,
    PRIMARY KEY (list_key, artist_key, item_key, section, role, role_words)
) STRICT, WITHOUT ROWID;

-- The albums the library lacks whose pages someone opened (§2.3, "A person's
-- page"), by the catalog's id of the album as the lists name it, with what the
-- page shows of the release bae read it from. bae keeps them for good. Such an
-- album is no row of `albums`, so no grid, search, count or Storage shows it.
-- `discogs_page` is the Discogs page that gave values the page shows.
CREATE TABLE IF NOT EXISTS lacked_albums (
    item_key TEXT PRIMARY KEY CHECK (item_key <> ''),
    title TEXT NOT NULL,
    year INTEGER,
    discogs_page TEXT CHECK (discogs_page <> '')
) STRICT;

-- The catalog records of a lacked album, as `release_records` states a
-- release's.
CREATE TABLE IF NOT EXISTS lacked_album_records (
    item_key TEXT NOT NULL,
    catalog TEXT NOT NULL,
    key TEXT NOT NULL,
    album_key TEXT,
    kind TEXT NOT NULL CHECK (kind IN ('pressing', 'album')),
    CHECK (kind = 'pressing' OR album_key IS NULL),
    PRIMARY KEY (item_key, catalog),
    FOREIGN KEY (item_key) REFERENCES lacked_albums (item_key) ON DELETE CASCADE
) STRICT;

-- A lacked album's tracks in playing order, each on a medium of the release,
-- with the position its catalog prints.
CREATE TABLE IF NOT EXISTS lacked_album_tracks (
    item_key TEXT NOT NULL,
    track INTEGER NOT NULL CHECK (track >= 0),
    medium INTEGER NOT NULL CHECK (medium >= 0),
    position TEXT CHECK (position <> ''),
    title TEXT NOT NULL,
    duration_ms INTEGER CHECK (duration_ms >= 0),
    PRIMARY KEY (item_key, track),
    FOREIGN KEY (item_key) REFERENCES lacked_albums (item_key) ON DELETE CASCADE
) STRICT;

-- A credit on a lacked album (`track` NULL) or on one of its tracks: a place in
-- its artist line (`role` NULL), or a role, as `track_person_roles` states one.
-- `name` is the name the catalog prints where it is not the person's own.
CREATE TABLE IF NOT EXISTS lacked_album_credits (
    item_key TEXT NOT NULL,
    ordinal INTEGER NOT NULL CHECK (ordinal >= 0),
    track INTEGER,
    person_id TEXT NOT NULL,
    name TEXT CHECK (name <> ''),
    join_phrase TEXT CHECK (join_phrase <> ''),
    role TEXT CHECK (role IN ('writer', 'composer', 'lyricist', 'librettist', 'translator', 'reviser', 'scriptwriter', 'reconstructor', 'arranger', 'producer', 'engineer', 'mixer', 'mastering', 'performer', 'instrument', 'voice', 'stated')),
    role_words TEXT CHECK (role_words <> ''),
    qualifiers TEXT CHECK (json_valid(qualifiers) AND json_type(qualifiers) = 'array'),
    CHECK ((role IS NULL) = (qualifiers IS NULL)),
    CHECK (role IS NOT NULL OR role_words IS NULL),
    CHECK (role IS NULL OR join_phrase IS NULL),
    PRIMARY KEY (item_key, ordinal),
    FOREIGN KEY (item_key) REFERENCES lacked_albums (item_key) ON DELETE CASCADE,
    FOREIGN KEY (person_id) REFERENCES people (id) ON DELETE CASCADE
) STRICT;

CREATE INDEX IF NOT EXISTS idx_lacked_album_credits_person ON lacked_album_credits (person_id);

-- The works a lacked album's tracks perform, by MusicBrainz's id of each.
CREATE TABLE IF NOT EXISTS lacked_album_works (
    item_key TEXT NOT NULL,
    track INTEGER NOT NULL,
    position INTEGER NOT NULL CHECK (position >= 0),
    work_key TEXT NOT NULL CHECK (work_key <> ''),
    title TEXT NOT NULL,
    PRIMARY KEY (item_key, track, position),
    FOREIGN KEY (item_key, track)
        REFERENCES lacked_album_tracks (item_key, track) ON DELETE CASCADE
) STRICT;

CREATE INDEX IF NOT EXISTS idx_lacked_album_works_work ON lacked_album_works (work_key);

-- A writer of a work a lacked album performs.
CREATE TABLE IF NOT EXISTS lacked_album_work_people (
    item_key TEXT NOT NULL,
    work_key TEXT NOT NULL,
    position INTEGER NOT NULL CHECK (position >= 0),
    person_id TEXT NOT NULL,
    PRIMARY KEY (item_key, work_key, position),
    FOREIGN KEY (item_key) REFERENCES lacked_albums (item_key) ON DELETE CASCADE,
    FOREIGN KEY (person_id) REFERENCES people (id) ON DELETE CASCADE
) STRICT;

CREATE INDEX IF NOT EXISTS idx_lacked_album_work_people_person
    ON lacked_album_work_people (person_id);

-- The lacked albums whose release this device's last read did not keep, with why and the
-- catalog that failed, which their open pages say. This device's own.
CREATE TABLE IF NOT EXISTS lacked_album_failures (
    item_key TEXT PRIMARY KEY CHECK (item_key <> ''),
    failure TEXT NOT NULL CHECK (
        failure IN ('may_pass', 'needs_key', 'key_refused', 'no_record', 'unreadable')
    ),
    catalog TEXT NOT NULL CHECK (catalog <> '')
) STRICT;

-- A work the library lacks whose page someone opened, as MusicBrainz states it.
CREATE TABLE IF NOT EXISTS lacked_works (
    work_key TEXT PRIMARY KEY CHECK (work_key <> ''),
    title TEXT NOT NULL,
    work_type TEXT CHECK (work_type <> '')
) STRICT;

-- A writer of a lacked work, as `lacked_album_credits` states a credit.
CREATE TABLE IF NOT EXISTS lacked_work_people (
    work_key TEXT NOT NULL,
    position INTEGER NOT NULL CHECK (position >= 0),
    person_id TEXT NOT NULL,
    name TEXT CHECK (name <> ''),
    role TEXT NOT NULL CHECK (role IN ('writer', 'composer', 'lyricist', 'librettist', 'translator', 'reviser', 'scriptwriter', 'reconstructor', 'arranger', 'producer', 'engineer', 'mixer', 'mastering', 'performer', 'instrument', 'voice', 'stated')),
    role_words TEXT CHECK (role_words <> ''),
    qualifiers TEXT NOT NULL CHECK (json_valid(qualifiers) AND json_type(qualifiers) = 'array'),
    PRIMARY KEY (work_key, position),
    FOREIGN KEY (work_key) REFERENCES lacked_works (work_key) ON DELETE CASCADE,
    FOREIGN KEY (person_id) REFERENCES people (id) ON DELETE CASCADE
) STRICT;

CREATE INDEX IF NOT EXISTS idx_lacked_work_people_person ON lacked_work_people (person_id);

-- The works that are parts of a lacked work, by MusicBrainz's id of each.
CREATE TABLE IF NOT EXISTS lacked_work_parts (
    work_key TEXT NOT NULL,
    position INTEGER NOT NULL CHECK (position >= 0),
    part_key TEXT NOT NULL CHECK (part_key <> ''),
    title TEXT NOT NULL,
    PRIMARY KEY (work_key, position),
    FOREIGN KEY (work_key) REFERENCES lacked_works (work_key) ON DELETE CASCADE
) STRICT;

CREATE INDEX IF NOT EXISTS idx_lacked_work_parts_part ON lacked_work_parts (part_key);

-- The lacked works that this device's last read did not keep, with why, which their open
-- pages say. This device's own.
CREATE TABLE IF NOT EXISTS lacked_work_failures (
    work_key TEXT PRIMARY KEY CHECK (work_key <> ''),
    failure TEXT NOT NULL CHECK (
        failure IN ('may_pass', 'needs_key', 'key_refused', 'no_record', 'unreadable')
    )
) STRICT;

-- The covers of albums the library lacks, each kept once a tile has shown it,
-- by the address its catalog serves it from.
CREATE TABLE IF NOT EXISTS catalog_covers (
    url TEXT PRIMARY KEY CHECK (url <> ''),
    file TEXT NOT NULL
) STRICT;

-- A cover's row by its file, which coven's pending records name.
CREATE INDEX IF NOT EXISTS idx_catalog_covers_file ON catalog_covers (file);

-- An album groups releases; each pressing's own facts are on its `releases`
-- row.
CREATE TABLE IF NOT EXISTS albums (
    id TEXT PRIMARY KEY,
    title TEXT NOT NULL,
    year INTEGER,
    is_compilation INTEGER NOT NULL DEFAULT 0,
    created_at TEXT NOT NULL
) STRICT;

-- The album's credits, in credit order from position 0. A save replaces the
-- album's whole list, so a list that names one artist twice keeps both
-- credits. `credit_key` names one of the artist's other names
-- (`person_names`); NULL prints the artist's own name. `join_phrase` is
-- printed after the credit when another follows; NULL prints ", ".
CREATE TABLE IF NOT EXISTS album_people (
    id TEXT PRIMARY KEY,
    album_id TEXT NOT NULL,
    person_id TEXT NOT NULL,
    position INTEGER NOT NULL CHECK (position >= 0),
    credit_key TEXT,
    join_phrase TEXT CHECK (join_phrase IS NULL OR join_phrase <> ''),
    created_at TEXT NOT NULL,
    FOREIGN KEY (album_id) REFERENCES albums (id) ON DELETE CASCADE,
    FOREIGN KEY (person_id) REFERENCES people (id) ON DELETE CASCADE,
    FOREIGN KEY (person_id, credit_key) REFERENCES person_names (person_id, name_key),
    UNIQUE(album_id, position)
) STRICT;

CREATE INDEX IF NOT EXISTS idx_album_people_credit ON album_people (person_id, credit_key);

CREATE INDEX IF NOT EXISTS idx_album_people_album_id ON album_people (album_id);

CREATE INDEX IF NOT EXISTS idx_album_people_person_id ON album_people (person_id);

-- The compositions tracks perform, as MusicBrainz names them.
CREATE TABLE IF NOT EXISTS works (
    id TEXT PRIMARY KEY,
    title TEXT NOT NULL,
    disambiguation TEXT,
    work_type TEXT,
    musicbrainz_work_id TEXT NOT NULL,
    created_at TEXT NOT NULL
) STRICT;

CREATE INDEX IF NOT EXISTS idx_works_mb_id ON works (musicbrainz_work_id);

-- Who wrote, arranged, or is otherwise credited on a work.
CREATE TABLE IF NOT EXISTS work_people (
    id TEXT PRIMARY KEY,
    work_id TEXT NOT NULL,
    person_id TEXT NOT NULL,
    position INTEGER NOT NULL,
    source TEXT NOT NULL,
    -- What the artist did on the work: a `bae_types::credit_role::CreditRoleKind`
    -- key, or 'stated' for a role in the catalog's own words (`role_words`).
    role TEXT NOT NULL CHECK (role IN ('writer', 'composer', 'lyricist', 'librettist', 'translator', 'reviser', 'scriptwriter', 'reconstructor', 'arranger', 'producer', 'engineer', 'mixer', 'mastering', 'performer', 'instrument', 'voice', 'stated')),
    role_words TEXT CHECK (role_words IS NULL OR role_words <> ''),
    -- The role's qualifiers, a JSON list (`bae_types::credit_role::RoleQualifier`).
    qualifiers TEXT NOT NULL CHECK (json_valid(qualifiers) AND json_type(qualifiers) = 'array'),
    -- One of the artist's other names (`person_names`) this credit
    -- prints; NULL prints the artist's own.
    credit_key TEXT,
    created_at TEXT NOT NULL,
    CHECK (CASE role WHEN 'stated' THEN role_words IS NOT NULL WHEN 'instrument' THEN role_words IS NOT NULL WHEN 'voice' THEN role_words IS NOT NULL WHEN 'performer' THEN 1 ELSE role_words IS NULL END),
    FOREIGN KEY (work_id) REFERENCES works (id) ON DELETE CASCADE,
    FOREIGN KEY (person_id) REFERENCES people (id) ON DELETE CASCADE,
    FOREIGN KEY (person_id, credit_key) REFERENCES person_names (person_id, name_key),
    UNIQUE(work_id, person_id, position)
) STRICT;

CREATE INDEX IF NOT EXISTS idx_work_people_credit ON work_people (person_id, credit_key);

-- The roles that make an artist a composer of a work: the writing roles
-- (`bae_types::credit_role::CreditRoleKind::is_writing`), as `work_people.role`
-- holds them.
CREATE VIEW IF NOT EXISTS writing_credit_roles AS
SELECT 'writer' AS role
UNION ALL SELECT 'composer'
UNION ALL SELECT 'lyricist'
UNION ALL SELECT 'librettist'
UNION ALL SELECT 'translator'
UNION ALL SELECT 'reviser'
UNION ALL SELECT 'scriptwriter'
UNION ALL SELECT 'reconstructor';

-- The part of an album's Details each stored credit role is listed under
-- (`bae_types::credit_role::CreditSection`), as the `role` column of a credit
-- holds it.
CREATE VIEW IF NOT EXISTS credit_role_sections AS
SELECT 'performer' AS role, 'musicians' AS section
UNION ALL SELECT 'instrument', 'musicians'
UNION ALL SELECT 'voice', 'musicians'
UNION ALL SELECT 'arranger', 'production'
UNION ALL SELECT 'producer', 'production'
UNION ALL SELECT 'engineer', 'production'
UNION ALL SELECT 'mixer', 'production'
UNION ALL SELECT 'mastering', 'production'
UNION ALL SELECT 'stated', 'other'
UNION ALL SELECT 'writer', 'other'
UNION ALL SELECT 'composer', 'other'
UNION ALL SELECT 'lyricist', 'other'
UNION ALL SELECT 'librettist', 'other'
UNION ALL SELECT 'translator', 'other'
UNION ALL SELECT 'reviser', 'other'
UNION ALL SELECT 'scriptwriter', 'other'
UNION ALL SELECT 'reconstructor', 'other';

CREATE INDEX IF NOT EXISTS idx_work_people_work ON work_people(work_id);

CREATE INDEX IF NOT EXISTS idx_work_people_person ON work_people(person_id);

-- A work that is part of a larger work, in the parent's order.
CREATE TABLE IF NOT EXISTS work_parts (
    id TEXT PRIMARY KEY,
    parent_work_id TEXT NOT NULL,
    child_work_id TEXT NOT NULL,
    position INTEGER NOT NULL,
    source TEXT NOT NULL,
    created_at TEXT NOT NULL,
    FOREIGN KEY (parent_work_id) REFERENCES works (id) ON DELETE CASCADE,
    FOREIGN KEY (child_work_id) REFERENCES works (id) ON DELETE CASCADE,
    UNIQUE(parent_work_id, child_work_id)
) STRICT;

CREATE INDEX IF NOT EXISTS idx_work_parts_parent ON work_parts(parent_work_id);

CREATE INDEX IF NOT EXISTS idx_work_parts_child ON work_parts(child_work_id);

-- One pressing of an album whose audio the library holds.
CREATE TABLE IF NOT EXISTS releases (
    id TEXT PRIMARY KEY,
    album_id TEXT NOT NULL,
    -- Where the release stands among its album's: the album's primary release
    -- — the one whose cover the album shows and that plays by default — is its
    -- lowest, ties broken by release id. A release joining an album is ordered
    -- after the album's others; making one primary orders it below the
    -- album's lowest.
    album_order REAL NOT NULL,
    release_name TEXT,
    year INTEGER,
    -- Where the pressing was released: an ISO 3166-1 alpha-2 country code, or a
    -- `crate::pressing::Region` key for a region no current code names.
    country            TEXT CHECK (country IS NULL OR (length(country) = 2 AND country = upper(country))),
    region             TEXT CHECK (region IS NULL OR region <> ''),
    -- Its labels are its `release_labels` rows, its barcodes its
    -- `release_barcodes` rows, its media its `release_media` rows, its
    -- Discogs details its `release_discogs_details` rows.
    status             TEXT CHECK (status IS NULL OR status IN ('official', 'promotion', 'bootleg', 'pseudo_release', 'withdrawn', 'expunged', 'cancelled')),
    packaging          TEXT CHECK (packaging IS NULL OR packaging IN ('jewel_case', 'slim_jewel_case', 'digipak', 'cardboard_sleeve', 'other', 'keep_case', 'unpackaged', 'cassette_case', 'book', 'fatbox', 'snap_case', 'gatefold_cover', 'discbox_slider', 'super_jewel_box', 'digibook', 'plastic_sleeve', 'box', 'slidepack', 'snap_pack', 'metal_tin', 'longbox', 'clamshell_case', 'digifile', 'slipcase')),
    -- The name of the folder the release was imported from, as
    -- `coven::path_text` shows it: the folder an export recreates. One name,
    -- never empty (a path of no names is no folder), `/` included.
    source_folder_name TEXT CHECK (source_folder_name <> ''),
    -- The page on Discogs that has the values the release took from Discogs.
    -- NULL when Discogs gave none.
    discogs_page TEXT CHECK (discogs_page <> ''),
    -- EBU R128 integrated loudness over all tracks, in LUFS, measured at import;
    -- NULL when measuring failed. Playback derives the gain from it.
    album_loudness_lufs REAL,
    -- True peak as a linear ratio (1.0 = 0 dBTP), the max over all tracks;
    -- playback caps the gain at 1.0/peak.
    album_peak_linear REAL,
    created_at TEXT NOT NULL,
    CHECK (country IS NULL OR region IS NULL),
    FOREIGN KEY (album_id) REFERENCES albums (id) ON DELETE CASCADE
) STRICT;

CREATE INDEX IF NOT EXISTS idx_releases_album_id ON releases (album_id, album_order, id);

-- One row for each release, with its place among its album's releases,
-- counted from 1 by `album_order`, then id. A release with no stored name,
-- year or media shows this number as its name. The count reads the album's
-- releases on `idx_releases_album_id`, so reading one release's number, or
-- an album's, reads no other album's releases.
CREATE VIEW IF NOT EXISTS release_number_in_album AS
SELECT r.id AS release_id,
       (SELECT COUNT(*) FROM releases AS earlier
        WHERE earlier.album_id = r.album_id
          AND (earlier.album_order < r.album_order
               OR (earlier.album_order = r.album_order AND earlier.id <= r.id))) AS number
FROM releases AS r;

-- Every record label the library knows. A label is found by a catalog id it
-- carries first, then by `name_key`: `name` read by
-- `text_match::label_name_key` (its words run together, without the trade
-- words it ends on), always written together with `name`.
CREATE TABLE IF NOT EXISTS labels (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL CHECK (name <> ''),
    name_key TEXT NOT NULL,
    musicbrainz_label_id TEXT CHECK (musicbrainz_label_id IS NULL OR musicbrainz_label_id <> ''),
    discogs_label_id TEXT CHECK (discogs_label_id IS NULL OR discogs_label_id <> ''),
    created_at TEXT NOT NULL
) STRICT;

CREATE INDEX IF NOT EXISTS idx_labels_name_key ON labels (name_key);

CREATE INDEX IF NOT EXISTS idx_labels_musicbrainz_id ON labels (musicbrainz_label_id) WHERE musicbrainz_label_id IS NOT NULL;

CREATE INDEX IF NOT EXISTS idx_labels_discogs_id ON labels (discogs_label_id) WHERE discogs_label_id IS NOT NULL;

-- Two library labels the person confirmed are one: `id` was absorbed into
-- `into_label_id`. Both rows stay so a release naming the absorbed label still
-- resolves; reads go through `label_shown_as`.
CREATE TABLE IF NOT EXISTS label_merges (
    id TEXT PRIMARY KEY,
    into_label_id TEXT NOT NULL,
    CHECK (id <> into_label_id),
    FOREIGN KEY (id) REFERENCES labels (id) ON DELETE CASCADE,
    FOREIGN KEY (into_label_id) REFERENCES labels (id) ON DELETE CASCADE
) STRICT;

CREATE INDEX IF NOT EXISTS idx_label_merges_into ON label_merges (into_label_id);

-- Each merged label and the label it shows as: the end of its merge chain.
-- Every merge points at the smaller id of its two labels, so every chain
-- ends. A label absent here shows as itself.
CREATE VIEW IF NOT EXISTS merged_label_survivors AS
WITH RECURSIVE hop(start, current) AS (
    SELECT id, into_label_id FROM label_merges
    UNION ALL
    SELECT hop.start, merge.into_label_id
    FROM hop JOIN label_merges merge ON merge.id = hop.current
)
SELECT start AS label_id, current AS survivor_id FROM hop
WHERE current NOT IN (SELECT id FROM label_merges);

-- Each label and the label it shows as (§2.3): the survivor of its merges
-- (`merged_label_survivors`), else itself. Every read of a label a release
-- names goes through it, and only triggers read the recursive view.
CREATE TABLE IF NOT EXISTS label_shown_as (
    label_id TEXT PRIMARY KEY REFERENCES labels (id) ON DELETE CASCADE,
    shown_label_id TEXT NOT NULL
) STRICT;

-- Each label a merge names, and every label joined to it through merges in
-- either direction: the labels a change to one of those merges can show as
-- another label.
CREATE VIEW IF NOT EXISTS label_merge_groups AS
WITH RECURSIVE edge(label_id, other_id) AS (
    SELECT id, into_label_id FROM label_merges
    UNION SELECT into_label_id, id FROM label_merges
),
reach(label_id, member_id) AS (
    SELECT label_id, label_id FROM edge
    UNION SELECT reach.label_id, edge.other_id FROM reach JOIN edge ON edge.label_id = reach.member_id
)
SELECT label_id, member_id FROM reach;

-- A label arrives showing as itself: a merge names both its labels, so none
-- naming it is written or applied before it.
CREATE TRIGGER IF NOT EXISTS label_added AFTER INSERT ON labels
BEGIN
    INSERT INTO label_shown_as (label_id, shown_label_id) VALUES (NEW.id, NEW.id);
END;

-- Inserting a merge's two labels into `label_merge_refresh` sets the shown
-- label of every label joined to either. The view holds no rows: it names the
-- statement its INSTEAD OF trigger runs, which the two triggers on
-- `label_merges` share. No write deletes a merge, so none follows a delete.
CREATE VIEW IF NOT EXISTS label_merge_refresh AS SELECT NULL AS label_id, NULL AS into_label_id WHERE 0;

CREATE TRIGGER IF NOT EXISTS label_merge_refresh INSTEAD OF INSERT ON label_merge_refresh
BEGIN
    UPDATE label_shown_as
    SET shown_label_id = COALESCE(
        (SELECT survivor_id FROM merged_label_survivors WHERE label_id = label_shown_as.label_id),
        label_shown_as.label_id)
    WHERE label_id IN (NEW.label_id, NEW.into_label_id)
       OR label_id IN (SELECT member_id FROM label_merge_groups WHERE label_id IN (NEW.label_id, NEW.into_label_id));
END;

CREATE TRIGGER IF NOT EXISTS label_merge_added AFTER INSERT ON label_merges
BEGIN
    INSERT INTO label_merge_refresh (label_id, into_label_id) VALUES (NEW.id, NEW.into_label_id);
END;

CREATE TRIGGER IF NOT EXISTS label_merge_changed AFTER UPDATE OF into_label_id ON label_merges
BEGIN
    INSERT INTO label_merge_refresh (label_id, into_label_id) VALUES (OLD.id, OLD.into_label_id);
    INSERT INTO label_merge_refresh (label_id, into_label_id) VALUES (NEW.id, NEW.into_label_id);
END;

-- Every label a pressing is on, in its source's order, each naming a library
-- label, the catalog number that label gives the pressing, or both. A save
-- replaces the release's whole list.
CREATE TABLE IF NOT EXISTS release_labels (
    id TEXT PRIMARY KEY,
    release_id TEXT NOT NULL,
    -- Counted from zero.
    position INTEGER NOT NULL CHECK (position >= 0),
    label_id TEXT,
    catalog_number TEXT CHECK (catalog_number IS NULL OR catalog_number <> ''),
    UNIQUE (release_id, position),
    FOREIGN KEY (release_id) REFERENCES releases (id) ON DELETE CASCADE,
    FOREIGN KEY (label_id) REFERENCES labels (id) ON DELETE CASCADE,
    CHECK (label_id IS NOT NULL OR catalog_number IS NOT NULL)
) STRICT;

CREATE INDEX IF NOT EXISTS idx_release_labels_label ON release_labels (label_id) WHERE label_id IS NOT NULL;

-- Every barcode a pressing is printed with, in its source's order. A save
-- replaces the release's whole list.
CREATE TABLE IF NOT EXISTS release_barcodes (
    id TEXT PRIMARY KEY,
    release_id TEXT NOT NULL,
    -- Counted from zero.
    position INTEGER NOT NULL CHECK (position >= 0),
    barcode TEXT NOT NULL CHECK (barcode <> ''),
    UNIQUE (release_id, position),
    FOREIGN KEY (release_id) REFERENCES releases (id) ON DELETE CASCADE
) STRICT;

-- The carriers a pressing is made of, each with how many of it there are, in
-- the record's order: two CDs, one vinyl record. A save replaces the
-- release's whole list.
CREATE TABLE IF NOT EXISTS release_media (
    id TEXT PRIMARY KEY,
    release_id TEXT NOT NULL,
    -- Counted from zero.
    position INTEGER NOT NULL CHECK (position >= 0),
    -- A `crate::pressing::Medium` key.
    medium TEXT NOT NULL CHECK (medium <> ''),
    count INTEGER NOT NULL CHECK (count >= 1),
    UNIQUE (release_id, position),
    FOREIGN KEY (release_id) REFERENCES releases (id) ON DELETE CASCADE
) STRICT;

-- What Discogs says about a pressing that nothing else here holds, each
-- detail once, in order. A save replaces the release's whole list.
CREATE TABLE IF NOT EXISTS release_discogs_details (
    id TEXT PRIMARY KEY,
    release_id TEXT NOT NULL,
    -- Counted from zero.
    position INTEGER NOT NULL CHECK (position >= 0),
    -- A `crate::pressing::DiscogsDetail` key.
    detail TEXT NOT NULL CHECK (detail <> ''),
    UNIQUE (release_id, position),
    UNIQUE (release_id, detail),
    FOREIGN KEY (release_id) REFERENCES releases (id) ON DELETE CASCADE
) STRICT;

-- One cover per release; `id` is the release's id. A cover is a choice of
-- one picture, and names it in exactly one of three columns: one of the
-- release's image files (`source_file`), one of the release's embedded
-- pictures (`embedded_picture`), or the catalog image the person picked,
-- which the cover keeps as its own original (`original_file`, in
-- `cover_originals`) with the catalog it came from (`original_catalog`) and
-- its address there (`original_url`), the image's identity, which the picker
-- matches against the covers the catalogs offer. The viewer opens that
-- picture. The
-- grids and the album panel draw two copies made from it, a browse copy at
-- 768 pixels (`browse_file`) and a large copy at 1536 (`large_file`). A new
-- cover replaces the row; each file is a coven file (`coven_files`).
CREATE TABLE IF NOT EXISTS covers (
    id TEXT PRIMARY KEY,
    source_file TEXT,
    embedded_picture TEXT,
    original_file TEXT,
    original_catalog TEXT CHECK (original_catalog IN ('musicbrainz', 'discogs')),
    original_url TEXT CHECK (original_url <> ''),
    browse_file TEXT NOT NULL,
    large_file TEXT NOT NULL,
    -- The format of both copies: they come from one picture, so a picture
    -- with transparency makes two PNGs and any other two JPEGs.
    content_type TEXT NOT NULL,
    CHECK (
        (source_file IS NOT NULL) + (embedded_picture IS NOT NULL) + (original_file IS NOT NULL) = 1
    ),
    CHECK (
        (original_file IS NOT NULL) = (original_catalog IS NOT NULL)
        AND (original_file IS NOT NULL) = (original_url IS NOT NULL)
    ),
    FOREIGN KEY (id) REFERENCES releases (id) ON DELETE CASCADE,
    FOREIGN KEY (source_file) REFERENCES release_files (id) ON DELETE CASCADE,
    FOREIGN KEY (embedded_picture) REFERENCES release_embedded_pictures (id) ON DELETE CASCADE
) STRICT;

-- A cover's row by each of its files, which coven's pending records name.
CREATE INDEX IF NOT EXISTS idx_covers_browse_file ON covers (browse_file);
CREATE INDEX IF NOT EXISTS idx_covers_large_file ON covers (large_file);
CREATE INDEX IF NOT EXISTS idx_covers_original_file ON covers (original_file) WHERE original_file IS NOT NULL;
CREATE INDEX IF NOT EXISTS idx_covers_source_file ON covers (source_file) WHERE source_file IS NOT NULL;
CREATE INDEX IF NOT EXISTS idx_covers_embedded_picture ON covers (embedded_picture) WHERE embedded_picture IS NOT NULL;

-- Each distinct picture the tags of a release's audio files embed, once per
-- set of identical bytes (`hash`, the SHA-256 of the picture's bytes), in the
-- order the picker lists them: where it first appears in the files' play
-- order, then each tag's order (`position`). `picture_type` is what the tag
-- that first holds it says it shows, in the Cover Art Archive's words. The
-- original is the picture's bytes, a coven file in `embedded_pictures` that
-- only the viewer reads. The preview fits 384 pixels on its longer side: a
-- coven file in `release_previews`, or the original's own coven file when the
-- original already fits.
CREATE TABLE IF NOT EXISTS release_embedded_pictures (
    id TEXT PRIMARY KEY,
    release_id TEXT NOT NULL,
    hash TEXT NOT NULL CHECK (hash <> ''),
    position INTEGER NOT NULL CHECK (position >= 0),
    picture_type TEXT NOT NULL CHECK (picture_type IN ('front', 'back', 'booklet', 'medium', 'other')),
    original_file TEXT NOT NULL,
    original_content_type TEXT NOT NULL,
    preview_file TEXT NOT NULL,
    preview_content_type TEXT NOT NULL,
    UNIQUE (release_id, hash),
    UNIQUE (release_id, position),
    FOREIGN KEY (release_id) REFERENCES releases (id) ON DELETE CASCADE
) STRICT;

-- A picture's row by each of its files, which coven's pending records name.
CREATE INDEX IF NOT EXISTS idx_release_embedded_pictures_original ON release_embedded_pictures (original_file);
CREATE INDEX IF NOT EXISTS idx_release_embedded_pictures_preview ON release_embedded_pictures (preview_file);

-- The audio files of a release whose tags hold each embedded picture. Audio an
-- import leaves out is no release file, so it has no row here.
CREATE TABLE IF NOT EXISTS release_embedded_picture_files (
    picture_id TEXT NOT NULL,
    release_file_id TEXT NOT NULL,
    PRIMARY KEY (picture_id, release_file_id),
    FOREIGN KEY (picture_id) REFERENCES release_embedded_pictures (id) ON DELETE CASCADE,
    FOREIGN KEY (release_file_id) REFERENCES release_files (id) ON DELETE CASCADE
) STRICT;

CREATE INDEX IF NOT EXISTS idx_release_embedded_picture_files_file ON release_embedded_picture_files (release_file_id);

-- A small copy of each image file of a release (a scan, a booklet page,
-- artwork), 384 pixels on its longer side, which the device that imports the
-- release makes from the original. Every device shows the release's pictures
-- from these copies, and downloads an original only for the viewer. `id` is
-- the release file's id; `file` is the copy's coven file (`coven_files`).
CREATE TABLE IF NOT EXISTS release_file_previews (
    id TEXT PRIMARY KEY,
    file TEXT NOT NULL,
    content_type TEXT NOT NULL,
    FOREIGN KEY (id) REFERENCES release_files (id) ON DELETE CASCADE
) STRICT;

-- A preview's row by its file, which coven's pending records name.
CREATE INDEX IF NOT EXISTS idx_release_file_previews_file ON release_file_previews (file);

-- The files a release's audio and artwork are stored as, with the facts of the
-- audio they were imported from.
CREATE TABLE IF NOT EXISTS release_files (
    id TEXT PRIMARY KEY,
    release_id TEXT NOT NULL,
    -- The file's names in its release joined by `/`, none of them empty: a
    -- name, or one that begins, ends or holds a doubled `/`, names no file.
    original_filename TEXT NOT NULL CHECK (
        original_filename <> ''
        AND substr(original_filename, 1, 1) <> '/'
        AND substr(original_filename, -1) <> '/'
        AND instr(original_filename, '//') = 0
    ),
    content_type TEXT NOT NULL,
    created_at TEXT NOT NULL,
    -- The file's coven file (`coven_files`), which holds its size, its hash
    -- and where it is: on the device that imported it, or in the cloud.
    file TEXT NOT NULL,
    -- What the file is to its release, as the import's scan read it. Its
    -- content type can't say: a damaged image is stored as plain bytes, and
    -- a CUE sheet, a rip log and a playlist all as text. Audio, and only
    -- audio, states the facts below.
    role TEXT NOT NULL CHECK (role IN (
        'audio', 'track_sheet', 'artwork', 'damaged_image', 'document', 'other'
    )),
    -- Which document the file is, as the scan read it; set for a document,
    -- and only a document.
    document_kind TEXT CHECK (document_kind IS NULL OR document_kind IN (
        'cue_sheet', 'rip_log', 'accuraterip_report', 'playlist', 'text'
    )),
    -- How the file gives the release its tracks, its bytes stored as they
    -- were: as its own audio ('file'), or as a CUE-described image whose
    -- tracks are slices of it ('cue'). NULL when it gives no tracks.
    source_audio_layout TEXT,
    source_audio_content_type TEXT,
    source_audio_container TEXT,
    source_audio_duration_ms INTEGER CHECK (source_audio_duration_ms IS NULL OR source_audio_duration_ms >= 0),
    source_audio_sample_rate_hz INTEGER CHECK (source_audio_sample_rate_hz IS NULL OR source_audio_sample_rate_hz > 0),
    source_audio_bits_per_sample INTEGER CHECK (source_audio_bits_per_sample IS NULL OR source_audio_bits_per_sample > 0),
    source_audio_bitrate_kbps INTEGER CHECK (source_audio_bitrate_kbps IS NULL OR source_audio_bitrate_kbps > 0),
    source_audio_channels INTEGER,
    FOREIGN KEY (release_id) REFERENCES releases (id) ON DELETE CASCADE,
    CHECK ((role = 'audio') = (source_audio_content_type IS NOT NULL)),
    CHECK ((role = 'document') = (document_kind IS NOT NULL)),
    -- A file that is not audio states no audio facts. An audio file states
    -- them all, the codec deciding whether bits per sample or bitrate is set,
    -- and a layout unless the release carries it with the tracklist leaving
    -- it out.
    CHECK (
        (source_audio_layout IS NULL
            AND source_audio_content_type IS NULL
            AND source_audio_container IS NULL
            AND source_audio_duration_ms IS NULL
            AND source_audio_sample_rate_hz IS NULL
            AND source_audio_bits_per_sample IS NULL
            AND source_audio_bitrate_kbps IS NULL
            AND source_audio_channels IS NULL)
        OR (
            (source_audio_layout IS NULL OR source_audio_layout IN ('file', 'cue'))
            AND source_audio_channels IS NOT NULL
            AND source_audio_channels > 0
            AND source_audio_content_type IS NOT NULL
            AND source_audio_container IS NOT NULL
            AND source_audio_duration_ms IS NOT NULL
            AND source_audio_sample_rate_hz IS NOT NULL
            AND (
                (source_audio_content_type IN (
                    'audio/flac', 'audio/x-ape', 'audio/alac', 'audio/pcm',
                    'audio/wavpack', 'audio/dsd'
                ) AND source_audio_bits_per_sample IS NOT NULL
                    AND source_audio_bitrate_kbps IS NULL)
                OR
                (source_audio_content_type IN (
                    'audio/mpeg', 'audio/aac', 'audio/opus', 'audio/vorbis'
                ) AND source_audio_bits_per_sample IS NULL
                    AND source_audio_bitrate_kbps IS NOT NULL)
            )
        )
    )
) STRICT;

-- Each release's files in natural order of their names (`natural_order`:
-- "Disc 2" before "Disc 10", case aside), id breaking a tie: the order every
-- list of a release's files shows, read straight from this index.
CREATE INDEX IF NOT EXISTS idx_release_files_release_order
    ON release_files (release_id, original_filename COLLATE natural_order, id);

-- A release file's row by its coven file, which coven's views and pending
-- records name.
CREATE INDEX IF NOT EXISTS idx_release_files_file ON release_files (file);

-- Each release's files by kind (content type), name and id breaking a tie:
-- another order the Storage sheet's file table sorts by, read from its index
-- either way. Its order by size sorts one release's few dozen files by their
-- coven files' sizes, with no index.
CREATE INDEX IF NOT EXISTS idx_release_files_release_kind
    ON release_files (release_id, content_type, original_filename COLLATE natural_order, id);

-- Who is credited on a release, and in what role.
CREATE TABLE IF NOT EXISTS release_person_roles (
    id TEXT PRIMARY KEY,
    release_id TEXT NOT NULL,
    person_id TEXT NOT NULL,
    position INTEGER NOT NULL,
    source TEXT NOT NULL,
    -- What the artist did: a `bae_types::credit_role::CreditRoleKind` key,
    -- 'performer' (its part in the catalog's words, if the catalog names one
    -- bae's lists lack, in `role_words`), 'instrument' (the id of an instrument on
    -- MusicBrainz's list in `role_words`), 'voice' (the id of a voice on MusicBrainz's list in `role_words`), or
    -- 'stated' for the catalog's own words (`role_words`), with the role's
    -- qualifiers as a JSON list.
    role TEXT NOT NULL CHECK (role IN ('writer', 'composer', 'lyricist', 'librettist', 'translator', 'reviser', 'scriptwriter', 'reconstructor', 'arranger', 'producer', 'engineer', 'mixer', 'mastering', 'performer', 'instrument', 'voice', 'stated')),
    role_words TEXT CHECK (role_words IS NULL OR role_words <> ''),
    qualifiers TEXT NOT NULL CHECK (json_valid(qualifiers) AND json_type(qualifiers) = 'array'),
    -- One of the artist's other names (`person_names`) this credit
    -- prints; NULL prints the artist's own.
    credit_key TEXT,
    created_at TEXT NOT NULL,
    CHECK (CASE role WHEN 'stated' THEN role_words IS NOT NULL WHEN 'instrument' THEN role_words IS NOT NULL WHEN 'voice' THEN role_words IS NOT NULL WHEN 'performer' THEN 1 ELSE role_words IS NULL END),
    FOREIGN KEY (release_id) REFERENCES releases (id) ON DELETE CASCADE,
    FOREIGN KEY (person_id) REFERENCES people (id) ON DELETE CASCADE,
    FOREIGN KEY (person_id, credit_key) REFERENCES person_names (person_id, name_key),
    UNIQUE(release_id, person_id, position, source)
) STRICT;

CREATE INDEX IF NOT EXISTS idx_release_person_roles_credit ON release_person_roles (person_id, credit_key);

CREATE INDEX IF NOT EXISTS idx_release_person_roles_release ON release_person_roles(release_id);

CREATE INDEX IF NOT EXISTS idx_release_person_roles_person ON release_person_roles(person_id);

-- The catalog entries describing a release, one per catalog, each naming the
-- pressing or its album.
CREATE TABLE IF NOT EXISTS release_records (
    id          TEXT NOT NULL PRIMARY KEY,
    release_id  TEXT NOT NULL,
    catalog     TEXT NOT NULL,
    key         TEXT NOT NULL,
    album_key   TEXT,
    kind        TEXT NOT NULL CHECK (kind IN ('pressing', 'album')),
    CHECK (kind = 'pressing' OR album_key IS NULL),
    UNIQUE (release_id, catalog),
    FOREIGN KEY (release_id) REFERENCES releases (id) ON DELETE CASCADE
) STRICT;

CREATE INDEX IF NOT EXISTS idx_release_records_catalog_key ON release_records (catalog, key) WHERE kind = 'pressing';

CREATE INDEX IF NOT EXISTS idx_release_records_catalog_album ON release_records
    (catalog, CASE WHEN kind = 'album' THEN key ELSE album_key END);

-- Each row of a list with the album the library holds of it, or null:
-- `artist_list_item_held` stores what this finds.
--
-- The library holds the album by the release records of the release group, or
-- of a Discogs page that a listed row of the group names, so that each row of
-- one album finds the same one; an item of no group, by its own Discogs page.
-- A `+` takes a column's affinity away, so that the index of release records by
-- album key answers the lookup.
CREATE VIEW IF NOT EXISTS artist_list_item_held_found AS
SELECT item.list_key, item.artist_key, item.item_key,
    COALESCE(
        (SELECT MIN(release.album_id)
         FROM release_records AS record
         CROSS JOIN releases AS release ON release.id = record.release_id
         WHERE record.catalog = 'musicbrainz'
           AND (CASE WHEN record.kind = 'album' THEN record.key ELSE record.album_key END)
               = +item.release_group),
        (SELECT MIN(release.album_id)
         FROM artist_list_items AS linked
         CROSS JOIN release_records AS record
                 ON record.catalog = 'discogs'
                    AND (CASE WHEN record.kind = 'album' THEN record.key
                              ELSE record.album_key END) = +linked.discogs_master
         CROSS JOIN releases AS release ON release.id = record.release_id
         WHERE linked.release_group = item.release_group),
        (SELECT MIN(release.album_id)
         FROM artist_list_items AS linked
         CROSS JOIN release_records AS record
                 ON record.catalog = 'discogs' AND record.kind = 'pressing'
                    AND record.key = linked.discogs_release
         CROSS JOIN releases AS release ON release.id = record.release_id
         WHERE linked.release_group = item.release_group),
        (SELECT MIN(release.album_id)
         FROM release_records AS record
         CROSS JOIN releases AS release ON release.id = record.release_id
         WHERE record.catalog = 'discogs'
           AND (CASE WHEN record.kind = 'album' THEN record.key ELSE record.album_key END)
               = +item.discogs_master),
        (SELECT MIN(release.album_id)
         FROM release_records AS record
         CROSS JOIN releases AS release ON release.id = record.release_id
         WHERE record.catalog = 'discogs' AND record.kind = 'pressing'
           AND record.key = item.discogs_release)) AS held_album
FROM artist_list_items AS item;

-- The album the library holds of each listed row that it holds one of. A
-- person's page and the page of a lacked album ask it: a page reads each
-- listed album of its person, so the triggers below look the album up as a row
-- or a record it depends on changes, and a read looks nothing up. This
-- device's own.
CREATE TABLE IF NOT EXISTS artist_list_item_held (
    list_key TEXT NOT NULL,
    artist_key TEXT NOT NULL,
    item_key TEXT NOT NULL,
    held_album TEXT NOT NULL,
    PRIMARY KEY (list_key, artist_key, item_key)
) STRICT, WITHOUT ROWID;

-- Inserting a listed row's key writes its row of `artist_list_item_held`
-- again, only where it differs, and deletes it where the library holds no
-- album of the listed row or the listed row is gone.
CREATE VIEW IF NOT EXISTS artist_list_item_held_refresh AS
SELECT NULL AS list_key, NULL AS artist_key, NULL AS item_key WHERE 0;

CREATE TRIGGER IF NOT EXISTS artist_list_item_held_refresh
INSTEAD OF INSERT ON artist_list_item_held_refresh
BEGIN
    DELETE FROM artist_list_item_held
    WHERE list_key = NEW.list_key AND artist_key = NEW.artist_key AND item_key = NEW.item_key
      AND NOT EXISTS (
          SELECT 1 FROM artist_list_item_held_found AS found
          WHERE found.list_key = NEW.list_key AND found.artist_key = NEW.artist_key
            AND found.item_key = NEW.item_key AND found.held_album IS NOT NULL);
    INSERT INTO artist_list_item_held (list_key, artist_key, item_key, held_album)
    SELECT found.list_key, found.artist_key, found.item_key, found.held_album
    FROM artist_list_item_held_found AS found
    WHERE found.list_key = NEW.list_key AND found.artist_key = NEW.artist_key
      AND found.item_key = NEW.item_key AND found.held_album IS NOT NULL
    ON CONFLICT (list_key, artist_key, item_key) DO UPDATE SET held_album = excluded.held_album
    WHERE artist_list_item_held.held_album IS NOT excluded.held_album;
END;

-- A listed row arriving, changing the ids that name it or going changes what
-- the library holds of it and of the other rows of its release group, which
-- find the album by its Discogs pages too.
CREATE TRIGGER IF NOT EXISTS artist_list_item_held_listed AFTER INSERT ON artist_list_items
BEGIN
    INSERT INTO artist_list_item_held_refresh (list_key, artist_key, item_key)
    VALUES (NEW.list_key, NEW.artist_key, NEW.item_key);
    INSERT INTO artist_list_item_held_refresh (list_key, artist_key, item_key)
    SELECT list_key, artist_key, item_key FROM artist_list_items
    WHERE release_group = NEW.release_group;
END;

CREATE TRIGGER IF NOT EXISTS artist_list_item_held_renamed
AFTER UPDATE OF release_group, discogs_master, discogs_release ON artist_list_items
BEGIN
    INSERT INTO artist_list_item_held_refresh (list_key, artist_key, item_key)
    VALUES (NEW.list_key, NEW.artist_key, NEW.item_key);
    INSERT INTO artist_list_item_held_refresh (list_key, artist_key, item_key)
    SELECT list_key, artist_key, item_key FROM artist_list_items
    WHERE release_group = OLD.release_group;
    INSERT INTO artist_list_item_held_refresh (list_key, artist_key, item_key)
    SELECT list_key, artist_key, item_key FROM artist_list_items
    WHERE release_group = NEW.release_group;
END;

CREATE TRIGGER IF NOT EXISTS artist_list_item_held_unlisted AFTER DELETE ON artist_list_items
BEGIN
    INSERT INTO artist_list_item_held_refresh (list_key, artist_key, item_key)
    VALUES (OLD.list_key, OLD.artist_key, OLD.item_key);
    INSERT INTO artist_list_item_held_refresh (list_key, artist_key, item_key)
    SELECT list_key, artist_key, item_key FROM artist_list_items
    WHERE release_group = OLD.release_group;
END;

-- Inserting a catalog record refreshes the listed rows that it can settle:
-- those of its MusicBrainz release group, or those that name its Discogs master
-- or release with the other rows of their release groups. A record's album key
-- is its own key when it is an album's and its `album_key` otherwise, and only a
-- pressing's record has a pressing key; a record may lack either.
CREATE VIEW IF NOT EXISTS artist_list_item_held_record AS
SELECT NULL AS catalog, NULL AS kind, NULL AS key, NULL AS album_key WHERE 0;

CREATE TRIGGER IF NOT EXISTS artist_list_item_held_record
INSTEAD OF INSERT ON artist_list_item_held_record
BEGIN
    INSERT INTO artist_list_item_held_refresh (list_key, artist_key, item_key)
    SELECT list_key, artist_key, item_key FROM artist_list_items
    WHERE NEW.catalog = 'musicbrainz'
      AND release_group = CASE WHEN NEW.kind = 'album' THEN NEW.key ELSE NEW.album_key END;
    INSERT INTO artist_list_item_held_refresh (list_key, artist_key, item_key)
    SELECT list_key, artist_key, item_key FROM artist_list_items
    WHERE NEW.catalog = 'discogs'
      AND discogs_master = CASE WHEN NEW.kind = 'album' THEN NEW.key ELSE NEW.album_key END;
    INSERT INTO artist_list_item_held_refresh (list_key, artist_key, item_key)
    SELECT member.list_key, member.artist_key, member.item_key
    FROM artist_list_items AS named
    CROSS JOIN artist_list_items AS member ON member.release_group = named.release_group
    WHERE NEW.catalog = 'discogs'
      AND named.discogs_master = CASE WHEN NEW.kind = 'album' THEN NEW.key ELSE NEW.album_key END;
    INSERT INTO artist_list_item_held_refresh (list_key, artist_key, item_key)
    SELECT list_key, artist_key, item_key FROM artist_list_items
    WHERE NEW.catalog = 'discogs' AND NEW.kind = 'pressing' AND discogs_release = NEW.key;
    INSERT INTO artist_list_item_held_refresh (list_key, artist_key, item_key)
    SELECT member.list_key, member.artist_key, member.item_key
    FROM artist_list_items AS named
    CROSS JOIN artist_list_items AS member ON member.release_group = named.release_group
    WHERE NEW.catalog = 'discogs' AND NEW.kind = 'pressing' AND named.discogs_release = NEW.key;
END;

CREATE TRIGGER IF NOT EXISTS artist_list_item_held_record_added AFTER INSERT ON release_records
BEGIN
    INSERT INTO artist_list_item_held_record (catalog, kind, key, album_key)
    VALUES (NEW.catalog, NEW.kind, NEW.key, NEW.album_key);
END;

CREATE TRIGGER IF NOT EXISTS artist_list_item_held_record_changed
AFTER UPDATE OF release_id, catalog, key, album_key, kind ON release_records
BEGIN
    INSERT INTO artist_list_item_held_record (catalog, kind, key, album_key)
    VALUES (OLD.catalog, OLD.kind, OLD.key, OLD.album_key);
    INSERT INTO artist_list_item_held_record (catalog, kind, key, album_key)
    VALUES (NEW.catalog, NEW.kind, NEW.key, NEW.album_key);
END;

CREATE TRIGGER IF NOT EXISTS artist_list_item_held_record_removed AFTER DELETE ON release_records
BEGIN
    INSERT INTO artist_list_item_held_record (catalog, kind, key, album_key)
    VALUES (OLD.catalog, OLD.kind, OLD.key, OLD.album_key);
END;

-- A release that moves to another album changes the album that its records say
-- the library holds.
CREATE TRIGGER IF NOT EXISTS artist_list_item_held_release_moved
AFTER UPDATE OF album_id ON releases
BEGIN
    INSERT INTO artist_list_item_held_record (catalog, kind, key, album_key)
    SELECT catalog, kind, key, album_key FROM release_records WHERE release_id = NEW.id;
END;

-- The mediums a release holds — the discs, records or tapes its audio was
-- read from — in order.
CREATE TABLE IF NOT EXISTS release_mediums (
    id TEXT NOT NULL,
    release_id TEXT NOT NULL,
    -- Counted from one.
    position INTEGER NOT NULL CHECK (position >= 1),
    -- The carrier (a `crate::pressing::Medium` key), where the source states one.
    medium TEXT CHECK (medium IS NULL OR medium <> ''),
    -- A CD is one side; a record or a cassette as many as its tracks name.
    side_count INTEGER NOT NULL CHECK (side_count >= 1),
    created_at TEXT NOT NULL,
    UNIQUE (release_id, position),
    -- The key includes the release so a track's (medium, release) pair names
    -- it: a track's medium is one of its own release's.
    PRIMARY KEY (id, release_id),
    -- A medium id still names one medium on its own.
    UNIQUE (id),
    FOREIGN KEY (release_id) REFERENCES releases (id) ON DELETE CASCADE
) STRICT;

-- The tracks of a release, in playing order.
CREATE TABLE IF NOT EXISTS tracks (
    id TEXT PRIMARY KEY,
    release_id TEXT NOT NULL,
    title TEXT NOT NULL,
    -- The medium the track sits on, one of its release's.
    medium_id TEXT NOT NULL,
    -- The side of that medium, counted from one.
    side INTEGER NOT NULL CHECK (side >= 1),
    -- The track's number on that side.
    track_number INTEGER NOT NULL CHECK (track_number >= 1),
    -- How long the track's audio plays, measured when it was imported.
    duration_ms INTEGER NOT NULL CHECK (duration_ms >= 0),
    -- How long the source the release's values came from lists the track:
    -- the catalog an import or a saved edit applied. NULL where that source
    -- lists no length, or where no source gave the release its values.
    stated_length_ms INTEGER CHECK (stated_length_ms IS NULL OR stated_length_ms >= 0),
    created_at TEXT NOT NULL,
    -- Playing order within the release, from zero across all sides.
    position INTEGER NOT NULL DEFAULT 0 CHECK (position >= 0),
    FOREIGN KEY (release_id) REFERENCES releases (id) ON DELETE CASCADE,
    FOREIGN KEY (medium_id, release_id) REFERENCES release_mediums (id, release_id)
) STRICT;

CREATE INDEX IF NOT EXISTS idx_tracks_medium_id ON tracks (medium_id);

CREATE INDEX IF NOT EXISTS idx_tracks_release_id ON tracks (release_id);

CREATE UNIQUE INDEX IF NOT EXISTS tracks_release_position ON tracks(release_id, position);

-- A track's own credits, in credit order from position 0, saved like
-- `album_people`, with the same printed name and join.
-- A track with none takes the album's.
CREATE TABLE IF NOT EXISTS track_people (
    id TEXT PRIMARY KEY,
    track_id TEXT NOT NULL,
    person_id TEXT NOT NULL,
    position INTEGER NOT NULL CHECK (position >= 0),
    credit_key TEXT,
    join_phrase TEXT CHECK (join_phrase IS NULL OR join_phrase <> ''),
    created_at TEXT NOT NULL,
    FOREIGN KEY (track_id) REFERENCES tracks (id) ON DELETE CASCADE,
    FOREIGN KEY (person_id) REFERENCES people (id) ON DELETE CASCADE,
    FOREIGN KEY (person_id, credit_key) REFERENCES person_names (person_id, name_key),
    UNIQUE(track_id, position)
) STRICT;

CREATE INDEX IF NOT EXISTS idx_track_people_credit ON track_people (person_id, credit_key);

CREATE INDEX IF NOT EXISTS idx_track_people_track_id ON track_people (track_id);

CREATE INDEX IF NOT EXISTS idx_track_people_person_id ON track_people (person_id);

-- Who is credited on a track, and in what role.
CREATE TABLE IF NOT EXISTS track_person_roles (
    id TEXT PRIMARY KEY,
    track_id TEXT NOT NULL,
    person_id TEXT NOT NULL,
    position INTEGER NOT NULL,
    source TEXT NOT NULL,
    -- What the artist did: a `bae_types::credit_role::CreditRoleKind` key,
    -- 'performer' (its part in the catalog's words, if the catalog names one
    -- bae's lists lack, in `role_words`), 'instrument' (the id of an instrument on
    -- MusicBrainz's list in `role_words`), 'voice' (the id of a voice on MusicBrainz's list in `role_words`), or
    -- 'stated' for the catalog's own words (`role_words`), with the role's
    -- qualifiers as a JSON list.
    role TEXT NOT NULL CHECK (role IN ('writer', 'composer', 'lyricist', 'librettist', 'translator', 'reviser', 'scriptwriter', 'reconstructor', 'arranger', 'producer', 'engineer', 'mixer', 'mastering', 'performer', 'instrument', 'voice', 'stated')),
    role_words TEXT CHECK (role_words IS NULL OR role_words <> ''),
    qualifiers TEXT NOT NULL CHECK (json_valid(qualifiers) AND json_type(qualifiers) = 'array'),
    -- One of the artist's other names (`person_names`) this credit
    -- prints; NULL prints the artist's own.
    credit_key TEXT,
    created_at TEXT NOT NULL,
    CHECK (CASE role WHEN 'stated' THEN role_words IS NOT NULL WHEN 'instrument' THEN role_words IS NOT NULL WHEN 'voice' THEN role_words IS NOT NULL WHEN 'performer' THEN 1 ELSE role_words IS NULL END),
    FOREIGN KEY (track_id) REFERENCES tracks (id) ON DELETE CASCADE,
    FOREIGN KEY (person_id) REFERENCES people (id) ON DELETE CASCADE,
    FOREIGN KEY (person_id, credit_key) REFERENCES person_names (person_id, name_key),
    UNIQUE(track_id, person_id, position, source)
) STRICT;

CREATE INDEX IF NOT EXISTS idx_track_person_roles_credit ON track_person_roles (person_id, credit_key);

CREATE INDEX IF NOT EXISTS idx_track_person_roles_track ON track_person_roles(track_id);

CREATE INDEX IF NOT EXISTS idx_track_person_roles_person ON track_person_roles(person_id);

-- The works a track performs, in the order the track performs them.
CREATE TABLE IF NOT EXISTS track_works (
    id TEXT PRIMARY KEY,
    track_id TEXT NOT NULL,
    work_id TEXT NOT NULL,
    position INTEGER NOT NULL,
    source TEXT NOT NULL,
    created_at TEXT NOT NULL,
    FOREIGN KEY (track_id) REFERENCES tracks (id) ON DELETE CASCADE,
    FOREIGN KEY (work_id) REFERENCES works (id) ON DELETE CASCADE,
    UNIQUE(track_id, work_id)
) STRICT;

CREATE INDEX IF NOT EXISTS idx_track_works_track ON track_works(track_id);

CREATE INDEX IF NOT EXISTS idx_track_works_work ON track_works(work_id);

-- How a track's audio is laid out in the stored files, and the loudness it was
-- measured at.
CREATE TABLE IF NOT EXISTS audio_formats (
    id TEXT PRIMARY KEY,
    track_id TEXT NOT NULL UNIQUE,
    content_type TEXT NOT NULL,
    -- Sample counts: never negative.
    pregap_samples INTEGER CHECK (pregap_samples >= 0),
    generated_pregap_samples INTEGER CHECK (generated_pregap_samples >= 0),
    -- A rate and a channel count above zero; a bit depth only for lossless
    -- audio, 1 to 32.
    sample_rate INTEGER NOT NULL CHECK (sample_rate > 0),
    bits_per_sample INTEGER CHECK (bits_per_sample IS NULL OR bits_per_sample BETWEEN 1 AND 32),
    channels INTEGER NOT NULL CHECK (channels > 0),
    -- EBU R128 integrated loudness of the track, in LUFS, measured at import;
    -- NULL when measuring failed or the track is near-silent. Playback derives
    -- the gain from it.
    track_loudness_lufs REAL,
    -- True peak as a linear ratio (1.0 = 0 dBTP), the max over channels;
    -- playback caps the gain at 1.0/peak.
    track_peak_linear REAL,
    created_at TEXT NOT NULL,
    FOREIGN KEY (track_id) REFERENCES tracks (id) ON DELETE CASCADE
) STRICT;

-- The consecutive spans of a file a track's audio is read from: its pregap,
-- then its main body.
CREATE TABLE IF NOT EXISTS audio_format_segments (
    id TEXT PRIMARY KEY,
    audio_format_id TEXT NOT NULL,
    segment_index INTEGER NOT NULL,
    role TEXT NOT NULL CHECK (role IN ('audio_pregap', 'main')),
    file_id TEXT NOT NULL,
    -- Positions within the file: never negative.
    start_sample INTEGER NOT NULL CHECK (start_sample >= 0),
    end_sample INTEGER CHECK (end_sample >= 0),
    start_byte INTEGER CHECK (start_byte >= 0),
    end_byte INTEGER CHECK (end_byte >= 0),
    created_at TEXT NOT NULL,
    UNIQUE (audio_format_id, segment_index),
    FOREIGN KEY (audio_format_id) REFERENCES audio_formats (id) ON DELETE CASCADE,
    FOREIGN KEY (file_id) REFERENCES release_files(id) ON DELETE CASCADE
) STRICT;

CREATE INDEX IF NOT EXISTS idx_audio_format_segments_format_id ON audio_format_segments (audio_format_id);
-- The segments that read a file: a release's files ask it of each of them,
-- and deleting a file takes its segments with it.
CREATE INDEX IF NOT EXISTS idx_audio_format_segments_file_id ON audio_format_segments (file_id);

-- A track's audio has one body, the span from its INDEX 01 on, and at most
-- one pregap before it, which can lie in the file before the body's (§2.2).
-- Each format's segments are written with the format, in one write.
CREATE UNIQUE INDEX IF NOT EXISTS idx_audio_format_segments_one_main
    ON audio_format_segments (audio_format_id) WHERE role = 'main';
CREATE UNIQUE INDEX IF NOT EXISTS idx_audio_format_segments_one_pregap
    ON audio_format_segments (audio_format_id) WHERE role = 'audio_pregap';

-- The frames in a segment's file that a scrub starts its decode at, one row
-- per segment that has any: each frame's first sample, the byte it begins at,
-- and the first sample a decode from it plays as a decode from the stream's
-- start does. Import writes them for a FLAC the demuxer can only binary-search
-- (no SEEKTABLE, or one with no point past the first sample), whose frames
-- stand alone (exact_from is the frame's own sample): the segment's first
-- frame, then the first frame 10 seconds of audio on, or sooner where the
-- bytes from the last point would outgrow the window a scrub's jump fetches.
-- And for every MP3, whose frames state no position and lean on the frames
-- before them: for the first frame each 10 seconds of audio past the
-- stream's first, the latest frame a decode can start at and still play it
-- exactly.
CREATE TABLE IF NOT EXISTS audio_segment_scrub_points (
    audio_format_segment_id TEXT PRIMARY KEY NOT NULL,
    -- The points in sample order, each three unsigned LEB128 varints: how far
    -- its sample is past the point before's, less one (the first point: its
    -- sample), the same for its byte, and how far exact_from is past its
    -- sample. At least one point, and the last byte ends a varint; a blob
    -- that still doesn't decode to whole points reads as a damaged database.
    points BLOB NOT NULL CHECK (length(points) >= 3 AND hex(substr(points, -1)) < '80'),
    FOREIGN KEY (audio_format_segment_id) REFERENCES audio_format_segments (id) ON DELETE CASCADE
) STRICT;

-- The CUE sheet that carves each track a CUE sheet carves out of an image,
-- as the import read it: the sheet's file in the release's files, and the
-- text of the sheet's `FILE` line the track's INDEX 01 is under, as
-- `release_sheet_bindings` keys a line. A track that plays a whole file has
-- no row. Deleting the track or the sheet's file deletes the row. The disc a
-- sheet is, is the disc its first track sits on.
CREATE TABLE IF NOT EXISTS carved_tracks (
    track_id TEXT PRIMARY KEY NOT NULL,
    sheet_file_id TEXT NOT NULL,
    file_reference TEXT NOT NULL,
    FOREIGN KEY (track_id) REFERENCES tracks (id) ON DELETE CASCADE,
    FOREIGN KEY (sheet_file_id) REFERENCES release_files (id) ON DELETE CASCADE
) STRICT;

CREATE INDEX IF NOT EXISTS idx_carved_tracks_sheet
    ON carved_tracks (sheet_file_id, file_reference);
