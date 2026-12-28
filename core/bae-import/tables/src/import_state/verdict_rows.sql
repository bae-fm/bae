-- What an identify run concluded, owned by the candidate's files
-- (`content_hash`); or how a run in flight stands, owned by the run
-- (`identify_run`): 'running' while its lookups are out, with the ledger as
-- it stands and the releases its answers so far combine to, then the answer
-- it reached while that is written. A run's rows go with its
-- import_identify_run row.
CREATE TABLE IF NOT EXISTS import_candidate_verdict (
    -- The id every row under the verdict (its failures, its ledger, its
    -- matches and their lists) names it by, whichever of the two owners it
    -- has.
    verdict_id    INTEGER PRIMARY KEY,
    content_hash  TEXT UNIQUE,
    identify_run  INTEGER,
    kind          TEXT NOT NULL
        CHECK (kind IN ('running', 'found', 'not_found', 'manual_only', 'failed', 'error')),
    -- How many tracks the folder played when the verdict was reached.
    track_count   INTEGER CHECK (track_count IS NULL OR track_count >= 0),
    -- How each clue stood in the ledger the run recorded as it ended, or as
    -- it stands for a run in flight, all NULL when it recorded none. The
    -- ledger's rows and lookups are import_candidate_lookup_value and the
    -- tables beside it. 'absent': no LOG or CUE, no barcode source, no ISRC.
    -- 'not_cd_audio': the CUE lays out audio at a rate no CD has.
    -- 'no_codes': a barcode source held no code. 'none_found': no catalog
    -- number was offered or in effect. 'not_needed': the clues answered or
    -- there was no title to search by, so no title search went out.
    -- Only a run in flight stands at 'reading' (extraction has not reported
    -- the disc IDs or the ISRCs), 'scanning' (the artwork is still being read,
    -- so more barcodes or catalog numbers may come) or 'waiting' (the title
    -- search goes out once the clues have answered).
    disc_id_step  TEXT CHECK (disc_id_step IN ('reading', 'absent', 'not_cd_audio', 'read')),
    barcode_step  TEXT CHECK (barcode_step IN ('absent', 'no_codes', 'rows', 'scanning')),
    catalog_step  TEXT CHECK (catalog_step IN ('none_found', 'numbers', 'scanning')),
    isrc_step     TEXT CHECK (isrc_step IN ('reading', 'absent', 'read')),
    search_step   TEXT CHECK (search_step IN ('not_needed', 'waiting', 'searched')),
    -- The words the title search asked, or will ask, for a 'searched' or
    -- 'waiting' step: the album, and the album artist, blank where the draft
    -- named none.
    search_album  TEXT CHECK (search_album <> ''),
    search_artist TEXT,
    -- The image of the artwork a run in flight is reading, `artwork_position`
    -- of `artwork_total`, both NULL while it reads none.
    artwork_position INTEGER,
    artwork_total    INTEGER,
    -- How bae broke on its own side, for an 'error' verdict: the error chain
    -- the person is shown.
    error_detail  TEXT CHECK (error_detail IS NULL OR error_detail <> ''),
    -- The person kept their own draft over what this verdict offered: none of
    -- its releases is the folder's, or it found none. It goes with the
    -- verdict, so the next identification starts without it.
    kept_own_draft INTEGER NOT NULL CHECK (kept_own_draft IN (0, 1)),
    -- The folder's own files rule out every row found: a CD rip where no row
    -- could be a CD, or a sample rate no CD holds where every row is a CD.
    -- Such a verdict is never Ready.
    medium_conflict TEXT CHECK (medium_conflict IS NULL OR medium_conflict IN ('cd_rip', 'not_cd_audio')),
    -- What a found verdict decides about its releases, which its write works
    -- out by the rule of whether a run picks unattended
    -- (`bae_identify::unattended_pick`): the release it picks, the lead of
    -- its one pressing (`unattended_pick`, a release id), or why it picks
    -- none (`declined`). 'medium_disagrees': the folder's own files rule out
    -- every release found; 'nothing_found': no release found could be the
    -- folder's; 'several': it found several pressings; 'unread_document': a
    -- record of its one pressing could not be read in full;
    -- 'source_tracks_unknown': its release lists no tracks to check against
    -- the folder's. Both NULL for every kind but 'found'.
    unattended_pick TEXT CHECK (unattended_pick <> ''),
    declined        TEXT CHECK (declined IN (
        'medium_disagrees', 'nothing_found', 'several', 'unread_document',
        'source_tracks_unknown')),
    FOREIGN KEY (content_hash) REFERENCES import_candidate_state (content_hash) ON DELETE CASCADE,
    FOREIGN KEY (identify_run) REFERENCES import_identify_run (identify_run) ON DELETE CASCADE,
    CHECK ((content_hash IS NULL) <> (identify_run IS NULL)),
    CHECK (kind <> 'running' OR identify_run IS NOT NULL),
    CHECK (identify_run IS NULL OR kept_own_draft = 0),
    -- A run in flight always lays its clues out; a run that ended recorded
    -- them settled.
    CHECK (kind <> 'running' OR disc_id_step IS NOT NULL),
    CHECK (kind = 'running'
           OR (disc_id_step IS NOT 'reading' AND barcode_step IS NOT 'scanning'
               AND catalog_step IS NOT 'scanning' AND isrc_step IS NOT 'reading'
               AND search_step IS NOT 'waiting')),
    CHECK ((artwork_position IS NULL) = (artwork_total IS NULL)),
    CHECK (artwork_position BETWEEN 1 AND artwork_total),
    -- An image is read only while a clue the artwork feeds is scanning.
    CHECK (artwork_position IS NULL
           OR barcode_step IS 'scanning' OR catalog_step IS 'scanning'),
    CHECK ((kind IN ('not_found', 'error')) = (track_count IS NULL)),
    CHECK ((kind = 'error') = (error_detail IS NOT NULL)),
    CHECK (medium_conflict IS NULL OR kind IN ('found', 'failed')),
    CHECK (kind = 'found' OR (unattended_pick IS NULL AND declined IS NULL)),
    CHECK (kind <> 'found' OR ((unattended_pick IS NULL) <> (declined IS NULL))),
    CHECK ((disc_id_step IS NULL) = (barcode_step IS NULL)
           AND (disc_id_step IS NULL) = (catalog_step IS NULL)
           AND (disc_id_step IS NULL) = (isrc_step IS NULL)
           AND (disc_id_step IS NULL) = (search_step IS NULL)),
    CHECK (kind <> 'error' OR disc_id_step IS NULL),
    CHECK ((search_step IS 'searched' OR search_step IS 'waiting') = (search_album IS NOT NULL)),
    CHECK ((search_album IS NULL) = (search_artist IS NULL)),
    -- Referenced by the cells a run in flight has queued or under way.
    UNIQUE (verdict_id, identify_run)
) STRICT;

-- A verdict is read by both of its owner's columns, one of them NULL. An index
-- on one column alone finds each verdict of the other kind of owner under its
-- NULL.
CREATE INDEX IF NOT EXISTS import_candidate_verdict_by_owner
    ON import_candidate_verdict (content_hash, identify_run);
-- One verdict for each run. The index leaves out the stored verdicts, which
-- are nearly the whole table: counting them under NULL, SQLite would read the
-- table whole to find a run's verdict.
CREATE UNIQUE INDEX IF NOT EXISTS import_candidate_verdict_by_run
    ON import_candidate_verdict (identify_run) WHERE identify_run IS NOT NULL;

-- The lookups a failed verdict's run could not get answered, in the order the
-- run sent them (a failed verdict holds at least one): the Disc ID, a barcode,
-- a catalog number, the title search or the ISRCs, which the ledger lays out,
-- or the lookup of an offered row's pressing, of the picked release's cover or
-- of which album it is, which it does not. `catalog` is the catalog that
-- failed, none for a disc ID
-- or the ISRCs, which MusicBrainz alone answers; `failure` and
-- `failure_status` are how it failed, as a ledger lookup stores it.
CREATE TABLE IF NOT EXISTS import_candidate_verdict_failure (
    verdict_id     INTEGER NOT NULL
        REFERENCES import_candidate_verdict (verdict_id) ON DELETE CASCADE,
    position       INTEGER NOT NULL CHECK (position >= 0),
    lookup         TEXT NOT NULL
        CHECK (lookup IN
            ('disc_id', 'barcode', 'catalog', 'search', 'isrc', 'pressing', 'cover', 'album')),
    catalog        TEXT CHECK (catalog IN ('musicbrainz', 'discogs', 'wikidata')),
    failure        TEXT NOT NULL CHECK (failure IN ('network', 'provider', 'timeout')),
    failure_status INTEGER,
    PRIMARY KEY (verdict_id, position),
    CHECK ((lookup IN ('disc_id', 'isrc')) = (catalog IS NULL)),
    CHECK (failure_status IS NULL OR failure = 'provider')
) STRICT;
