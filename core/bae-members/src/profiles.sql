-- The library's people: profiles, ratings and the library's rating systems,
-- playlists and plays. Part of the schema coven applies as host migration 1.

-- Profiles retain the stable member id even after membership removal.
-- `avatar_id` is the profile picture's coven file (`coven_files`); NULL is
-- no picture.
CREATE TABLE profiles (
    id TEXT PRIMARY KEY NOT NULL,
    name TEXT NOT NULL CHECK (length(trim(name)) > 0),
    private_circle TEXT NOT NULL,
    history_sharing TEXT NOT NULL CHECK (history_sharing IN ('off', 'private', 'household')),
    avatar_id TEXT
) STRICT;
-- A profile by its picture's file, which coven's pending records name.
CREATE INDEX profiles_avatar ON profiles(avatar_id) WHERE avatar_id IS NOT NULL;

-- Ratings identify one person's judgment of an album or one release's track.
CREATE TABLE ratings (
    id TEXT PRIMARY KEY NOT NULL,
    profile_id TEXT NOT NULL REFERENCES profiles(id) ON DELETE CASCADE,
    album_id TEXT REFERENCES albums(id) ON DELETE CASCADE,
    track_id TEXT REFERENCES tracks(id) ON DELETE CASCADE,
    stars INTEGER NOT NULL CHECK (stars BETWEEN 1 AND 5),
    CHECK ((album_id IS NULL) <> (track_id IS NULL)),
    UNIQUE (profile_id, album_id),
    UNIQUE (profile_id, track_id)
) STRICT;

-- An album's ratings read along the album.
CREATE INDEX ratings_album ON ratings(album_id) WHERE album_id IS NOT NULL;

-- A track's ratings.
CREATE INDEX ratings_track ON ratings(track_id) WHERE track_id IS NOT NULL;

-- How the library shows ratings, for albums and for tracks: as stars, as a
-- heart for three stars or more, or hidden. One row, keyed 'library', which
-- the library's first write inserts with stars for both, and which only an
-- admin changes.
CREATE TABLE rating_systems (
    id TEXT PRIMARY KEY NOT NULL CHECK (id = 'library'),
    albums TEXT NOT NULL CHECK (albums IN ('stars', 'heart', 'hidden')),
    tracks TEXT NOT NULL CHECK (tracks IN ('stars', 'heart', 'hidden'))
) STRICT;

-- The library's languages, in the order an admin set them (§5.3). Every text
-- field of a person is kept in each of them. The library's first write inserts
-- English, and only an admin changes the rows.
CREATE TABLE library_languages (
    code TEXT PRIMARY KEY NOT NULL CHECK (length(trim(code)) > 0),
    position INTEGER NOT NULL CHECK (position >= 0)
) STRICT;

CREATE TABLE playlists (
    id TEXT PRIMARY KEY NOT NULL,
    profile_id TEXT NOT NULL REFERENCES profiles(id) ON DELETE CASCADE,
    name TEXT NOT NULL CHECK (length(trim(name)) > 0),
    audience TEXT NOT NULL
) STRICT;

-- The position id is the entry's own id, so the same track can sit in a
-- playlist twice. `position` is the entry's position key, which orders it: a
-- text of base-62 digits that sorts byte by byte, with another key between any
-- two that differ. Entries with equal keys order by position id. A move or an
-- insert writes keys to the entries it moves or adds.
CREATE TABLE playlist_entries (
    playlist_id TEXT NOT NULL REFERENCES playlists(id) ON DELETE CASCADE,
    position_id TEXT NOT NULL,
    track_id TEXT NOT NULL REFERENCES tracks(id) ON DELETE CASCADE,
    position TEXT NOT NULL CHECK (position <> '' AND position NOT GLOB '*[^0-9A-Za-z]*'),
    PRIMARY KEY (playlist_id, position_id)
) STRICT;
-- A playlist's entries read in order, and an entry's neighbours found, along
-- the playlist's own run of this index.
CREATE INDEX playlist_entries_position ON playlist_entries(playlist_id, position, position_id);
-- The playlists' entries of a track.
CREATE INDEX playlist_entries_track ON playlist_entries(track_id);

-- One play. `played_on` is the calendar date the playing device's clock
-- showed where it was when the play began (YYYY-MM-DD), which the play's
-- write stores, so History groups plays by the day they were played there.
CREATE TABLE history (
    id TEXT PRIMARY KEY NOT NULL,
    profile_id TEXT NOT NULL REFERENCES profiles(id) ON DELETE CASCADE,
    track_id TEXT NOT NULL REFERENCES tracks(id) ON DELETE CASCADE,
    started_at TEXT NOT NULL,
    played_on TEXT NOT NULL CHECK (played_on GLOB '[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9]'),
    played_ms INTEGER NOT NULL CHECK (played_ms > 0),
    audience TEXT NOT NULL
) STRICT;
-- History lists everyone's plays newest first, and finds each day's newest
-- play, along these indexes; one person's plays along their own runs.
CREATE INDEX history_order ON history(started_at, id);
CREATE INDEX history_day ON history(played_on, started_at, id);
CREATE INDEX history_profile_order ON history(profile_id, started_at, id);
CREATE INDEX history_profile_day ON history(profile_id, played_on, started_at, id);
-- A track's plays.
CREATE INDEX history_track ON history(track_id);
