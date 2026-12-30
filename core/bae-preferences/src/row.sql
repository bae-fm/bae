-- This device's settings for the library: one row, written by each setting's
-- setter, read by what the setting decides and by the settings screens' live
-- query. Never synced: each reflects this device, its link, its network and
-- the servers it runs. A copy of the library new to this device starts at
-- the defaults below.
CREATE TABLE IF NOT EXISTS preferences (
    singleton INTEGER PRIMARY KEY CHECK (singleton = 1),
    -- The stored Discogs key's state; NULL while no key is stored. A state
    -- stands for a key in the keyring, so settings show it without reading
    -- the keyring.
    discogs_key TEXT CHECK (discogs_key IN ('unvalidated', 'valid', 'rejected')),
    -- Which loudness a track plays at (§7.5).
    replay_gain_mode TEXT NOT NULL CHECK (replay_gain_mode IN ('off', 'track', 'album')),
    -- The preset the last save, of a track or a release, used, which the
    -- next save starts with; a preset it names is replaced or removed only in
    -- a write that leaves it naming one.
    last_save_preset TEXT NOT NULL
        REFERENCES save_preset (id) DEFERRABLE INITIALLY DEFERRED,
    -- The settings every save format shares: the cover in each file, the
    -- cover as `cover.jpg` in a release's folder, ReplayGain tags in each file.
    save_embed_cover   INTEGER NOT NULL CHECK (save_embed_cover IN (0, 1)),
    save_cover_file    INTEGER NOT NULL CHECK (save_cover_file IN (0, 1)),
    save_loudness_tags INTEGER NOT NULL CHECK (save_loudness_tags IN (0, 1)),
    -- Whether playback pauses between sides and discs, and how many seconds
    -- such a pause waits before the next side starts on its own; NULL waits
    -- for Play. The countdown is kept while pausing is off.
    pause_between_sides          INTEGER NOT NULL CHECK (pause_between_sides IN (0, 1)),
    side_pause_countdown_seconds INTEGER CHECK (side_pause_countdown_seconds IN (5, 15, 30, 45, 60)),
    -- How many files this device uploads, and downloads, at once.
    max_concurrent_uploads   INTEGER NOT NULL CHECK (max_concurrent_uploads BETWEEN 1 AND 8),
    max_concurrent_downloads INTEGER NOT NULL CHECK (max_concurrent_downloads BETWEEN 1 AND 8),
    show_remaining_time INTEGER NOT NULL CHECK (show_remaining_time IN (0, 1)),
    library_full_width  INTEGER NOT NULL CHECK (library_full_width IN (0, 1)),
    -- How much the Mac's album page shows of a release under its artist and
    -- year: the Detail setting.
    album_head_detail TEXT NOT NULL CHECK (album_head_detail IN ('less', 'more')),
    -- Whether Unpin asks before removing a release's files from this device.
    ask_before_unpinning INTEGER NOT NULL CHECK (ask_before_unpinning IN (0, 1)),
    -- Where an import goes: this device or the cloud.
    import_destination TEXT NOT NULL
        CHECK (import_destination IN ('this_device', 'cloud')),
    -- Whether a found release is identified on its own, and whether what a
    -- run picks unattended is imported.
    identify_automatically INTEGER NOT NULL CHECK (identify_automatically IN (0, 1)),
    import_when_identified INTEGER NOT NULL CHECK (import_when_identified IN (0, 1)),
    -- Where identification asks each catalog: a switch for our mirror and one
    -- for the catalog's own service, and which of the two is asked first. NULL
    -- is a choice the person has not made, where the build's default counts.
    ask_musicbrainz_mirror   INTEGER CHECK (ask_musicbrainz_mirror IN (0, 1)),
    ask_musicbrainz_official INTEGER CHECK (ask_musicbrainz_official IN (0, 1)),
    ask_discogs_mirror       INTEGER CHECK (ask_discogs_mirror IN (0, 1)),
    ask_discogs_official     INTEGER CHECK (ask_discogs_official IN (0, 1)),
    musicbrainz_first        TEXT CHECK (musicbrainz_first IN ('mirror', 'official')),
    discogs_first            TEXT CHECK (discogs_first IN ('mirror', 'official')),
    cast_enabled          INTEGER NOT NULL CHECK (cast_enabled IN (0, 1)),
    cast_transcode_format TEXT NOT NULL CHECK (cast_transcode_format IN ('mp3', 'wav')),
    -- The MCP server; its token is in the keyring.
    mcp_enabled INTEGER NOT NULL CHECK (mcp_enabled IN (0, 1)),
    mcp_port    INTEGER NOT NULL CHECK (mcp_port BETWEEN 1 AND 65535),
    -- The Subsonic server, as the person set it; its password is in the
    -- keyring. The port is kept as typed, and the server says when it can't
    -- run on it. The network is this machine, every network, or one network by
    -- its interface (its BSD name), never by address.
    subsonic_enabled           INTEGER NOT NULL CHECK (subsonic_enabled IN (0, 1)),
    subsonic_port              INTEGER NOT NULL CHECK (subsonic_port >= 0),
    subsonic_username          TEXT NOT NULL,
    subsonic_network           TEXT NOT NULL
        CHECK (subsonic_network IN ('this_machine', 'interface', 'every')),
    subsonic_network_interface TEXT,
    -- Why each save name pattern can't make a name, kept with the pattern's
    -- pieces by the write that stores them; NULL when it can. A forbidden
    -- character is the one character that the pattern's typed text holds.
    filename_pattern_error     TEXT
        CHECK (filename_pattern_error IN ('empty', 'starts_with_dot', 'forbidden_character')),
    filename_pattern_character TEXT CHECK (length(filename_pattern_character) = 1),
    folder_pattern_error       TEXT
        CHECK (folder_pattern_error IN ('empty', 'starts_with_dot', 'forbidden_character')),
    folder_pattern_character   TEXT CHECK (length(folder_pattern_character) = 1),
    CHECK ((filename_pattern_error IS 'forbidden_character')
           = (filename_pattern_character IS NOT NULL)),
    CHECK ((folder_pattern_error IS 'forbidden_character')
           = (folder_pattern_character IS NOT NULL)),
    CHECK ((subsonic_network = 'interface') = (subsonic_network_interface IS NOT NULL)),
    CHECK (subsonic_network_interface IS NULL OR subsonic_network_interface <> ''),
    -- A stored key means that discogs.com is switched on.
    CHECK (discogs_key IS NULL OR ask_discogs_official IS 1)
) STRICT;

-- The save presets, in the order the settings list them (§4.6). The settings
-- add, change and delete one at a time.
CREATE TABLE IF NOT EXISTS save_preset (
    id       TEXT PRIMARY KEY CHECK (trim(id) <> ''),
    position INTEGER NOT NULL UNIQUE CHECK (position >= 0),
    name     TEXT NOT NULL UNIQUE CHECK (trim(name) <> ''),
    -- A lossless codec writes at a bit depth, a lossy one at a bitrate.
    codec        TEXT NOT NULL CHECK (codec IN ('flac', 'mp3', 'aac', 'opus_ogg', 'wav', 'aiff')),
    bit_depth    TEXT CHECK (bit_depth IN ('same_as_source', 'bits_16')),
    bitrate_kbps INTEGER,
    CHECK ((codec IN ('flac', 'wav', 'aiff')) = (bit_depth IS NOT NULL)),
    CHECK ((codec IN ('flac', 'wav', 'aiff')) = (bitrate_kbps IS NULL)),
    -- The bitrates each encoder writes (SaveFormat::bitrates_kbps).
    CHECK (codec <> 'mp3' OR bitrate_kbps IN (
        32, 40, 48, 56, 64, 80, 96, 112, 128, 160, 192, 224, 256, 320)),
    CHECK (codec <> 'aac' OR bitrate_kbps IN (96, 128, 160, 192, 256, 320)),
    CHECK (codec <> 'opus_ogg' OR bitrate_kbps IN (64, 96, 128, 160, 192, 256))
) STRICT;

-- The file name pattern every save names its files by, whatever the format:
-- its pieces in order, each a value or text typed as it is. No rows is a
-- pattern of no pieces, which can't make a name; a save is then
-- refused.
CREATE TABLE IF NOT EXISTS save_filename_token (
    position INTEGER PRIMARY KEY CHECK (position >= 0),
    value    TEXT CHECK (value IN (
        'title', 'artist', 'album', 'album_year', 'release_year', 'track_number',
        'disc_number', 'track_total')),
    text     TEXT CHECK (text <> ''),
    CHECK ((value IS NULL) <> (text IS NULL))
) STRICT;

-- The folder name pattern a release save names its folder by, in pieces like
-- the file name pattern.
CREATE TABLE IF NOT EXISTS save_folder_token (
    position INTEGER PRIMARY KEY CHECK (position >= 0),
    value    TEXT CHECK (value IN (
        'artist', 'album', 'album_year', 'release_year', 'label', 'catalog_number')),
    text     TEXT CHECK (text <> ''),
    CHECK ((value IS NULL) <> (text IS NULL))
) STRICT;

INSERT OR IGNORE INTO save_preset (
    id, position, name, codec, bit_depth, bitrate_kbps)
VALUES
    ('flac', 0, 'FLAC', 'flac', 'same_as_source', NULL),
    ('mp3', 1, 'MP3', 'mp3', NULL, 320);
INSERT OR IGNORE INTO save_filename_token (position, value, text)
VALUES (0, 'track_number', NULL), (1, NULL, ' '), (2, 'title', NULL);
INSERT OR IGNORE INTO save_folder_token (position, value, text)
VALUES (0, 'artist', NULL), (1, NULL, ' - '), (2, 'album', NULL);
INSERT OR IGNORE INTO preferences (
    singleton, discogs_key, replay_gain_mode, last_save_preset, save_embed_cover,
    save_cover_file, save_loudness_tags, pause_between_sides, side_pause_countdown_seconds,
    max_concurrent_uploads, max_concurrent_downloads, show_remaining_time,
    library_full_width, album_head_detail, ask_before_unpinning, import_destination,
    identify_automatically,
    import_when_identified, cast_enabled,
    cast_transcode_format, mcp_enabled, mcp_port, subsonic_enabled, subsonic_port,
    subsonic_username, subsonic_network, subsonic_network_interface)
VALUES (
    1, NULL, 'album', 'flac', 1, 1, 1, 1, NULL, 3, 3, 0, 0, 'less', 1, 'cloud', 1, 0, 0, 'mp3', 0,
    47777, 0, 4533, '', 'this_machine', NULL);
