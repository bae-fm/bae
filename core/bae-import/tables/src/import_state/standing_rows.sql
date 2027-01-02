-- Where each candidate something is running for stands right now, keyed as
-- the import list keys it. This table is the only place that holds it: every
-- change is a write its owner awaits, and the guards that decide what may
-- happen next read it in the write they guard.
--
-- Its identification is of the files it names (`content_hash`,
-- `file_edit_revision`, as `scan_candidate` holds them): queued, running as
-- `identify_run`, having that run's answer written (the release it picked
-- unattended read first, and whether an Import was asked of that answer), or
-- the answer's write failed. It ends in the write of a decision about the
-- candidate, and in the write that leaves the scan holding no candidate with
-- those files, except that a queued candidate read with other files, which can
-- still be identified, is queued for those in that write.
--
-- The queued rows are the identification queue: whoever asks for an
-- identification writes one, and whatever ends the wait removes it. Each is
-- queued at `queue_place`, and the next to run is the one the person has open,
-- else the first by: a place below zero, which is the front of the queue; what a
-- person requested; the lower place. `identify_run` is the run taken from the
-- row, which has published nothing yet, and NULL while the row waits for one. The
-- other rows with a run's files wait for its answer.
--
-- Its import is the one `import_id`
-- names, at the step `import_step` names: queued for the worker, validating
-- its source files, reading files, measuring loudness, or finalizing (writing its release),
-- each step written by the worker before it starts it; a second import is
-- refused while one stands. A
-- row exists only while one of the two is set. No run or import outlives the
-- process, so the table is emptied as the library opens. How far through its
-- step an import is is not here: it moves too often to be written.
CREATE TABLE IF NOT EXISTS import_candidate_standing (
    candidate_key      BLOB PRIMARY KEY,
    identification     TEXT CHECK (identification IN (
        'queued', 'running', 'finalizing', 'reading_pick', 'not_written', 'inapplicable')),
    content_hash       TEXT,
    file_edit_revision INTEGER CHECK (file_edit_revision >= 0),
    admission          TEXT CHECK (admission IN ('automatic', 'requested')),
    queue_place        INTEGER CHECK (queue_place <> 0),
    identify_run       INTEGER CHECK (identify_run >= 0),
    import_asked       INTEGER CHECK (import_asked IN (0, 1)),
    save_failure_error TEXT,
    import_step        TEXT CHECK (import_step IN (
        'queued', 'validating_source_files', 'reading_files', 'measuring_loudness',
        'finalizing')),
    import_id          TEXT,
    CHECK (identification IS NOT NULL OR import_step IS NOT NULL),
    CHECK ((identification IS NOT NULL) = (content_hash IS NOT NULL)),
    CHECK ((identification IS NOT NULL) = (file_edit_revision IS NOT NULL)),
    CHECK ((identification IS 'queued') = (admission IS NOT NULL)),
    CHECK ((identification IS 'queued') = (queue_place IS NOT NULL)),
    CHECK (identification IS 'queued'
        OR (identification IN ('running', 'finalizing', 'reading_pick') IS 1)
            = (identify_run IS NOT NULL)),
    CHECK ((identification IS 'reading_pick') = (import_asked IS NOT NULL)),
    CHECK ((identification IN ('not_written', 'inapplicable') IS 1)
        = (save_failure_error IS NOT NULL)),
    CHECK ((import_step IS NOT NULL) = (import_id IS NOT NULL))
) STRICT;

-- The candidates an import runs for, which a header of the list asks for.
CREATE INDEX IF NOT EXISTS idx_import_candidate_standing_importing
    ON import_candidate_standing (candidate_key) WHERE import_step IS NOT NULL;

-- The rows an import holds, which the count of imports in flight reads.
CREATE INDEX IF NOT EXISTS idx_import_candidate_standing_import
    ON import_candidate_standing (import_step) WHERE import_step IS NOT NULL;

-- The candidates that wait for a run, in the order the queue takes them.
CREATE INDEX IF NOT EXISTS idx_import_candidate_standing_waiting
    ON import_candidate_standing (queue_place > 0, admission DESC, queue_place)
    WHERE identification = 'queued' AND identify_run IS NULL;

-- The places of the queue, whose first and last a new place is beside.
CREATE INDEX IF NOT EXISTS idx_import_candidate_standing_place
    ON import_candidate_standing (queue_place) WHERE queue_place IS NOT NULL;

-- The identification of the files a verdict is of, which the verdict's cards
-- read.
CREATE INDEX IF NOT EXISTS idx_import_candidate_standing_files
    ON import_candidate_standing (content_hash) WHERE content_hash IS NOT NULL;

-- The identifications counted as one batch, for the count the import list
-- draws: each candidate admitted since the batch opened, and whether its
-- identification has ended. Every change to a candidate's identification
-- moves it in that change's own write; the batch is over, and its rows go,
-- once every one has ended. Emptied as the library opens, with the standings.
CREATE TABLE IF NOT EXISTS import_identification_batch (
    candidate_key BLOB PRIMARY KEY,
    ended         INTEGER NOT NULL CHECK (ended IN (0, 1))
) STRICT;

-- The batch's rows counted: how many candidates it admitted and how many of
-- those have ended, which is what the count reads, so a read or an ending
-- reads one row however many folders the batch holds. One row while the batch
-- has any; the triggers below keep it in the write that changes a batch row.
CREATE TABLE IF NOT EXISTS import_identification_count (
    singleton INTEGER PRIMARY KEY CHECK (singleton = 1),
    admitted  INTEGER NOT NULL CHECK (admitted > 0),
    ended     INTEGER NOT NULL CHECK (ended BETWEEN 0 AND admitted)
) STRICT;

CREATE TRIGGER IF NOT EXISTS import_identification_counted_in
AFTER INSERT ON import_identification_batch
BEGIN
    INSERT INTO import_identification_count (singleton, admitted, ended)
    VALUES (1, 1, NEW.ended)
    ON CONFLICT (singleton) DO UPDATE SET
        admitted = admitted + 1,
        ended = ended + excluded.ended;
END;

CREATE TRIGGER IF NOT EXISTS import_identification_counted_again
AFTER UPDATE OF ended ON import_identification_batch
WHEN OLD.ended IS NOT NEW.ended
BEGIN
    UPDATE import_identification_count SET ended = ended - OLD.ended + NEW.ended
    WHERE singleton = 1;
END;

CREATE TRIGGER IF NOT EXISTS import_identification_counted_out
AFTER DELETE ON import_identification_batch
BEGIN
    DELETE FROM import_identification_count WHERE singleton = 1 AND admitted = 1;
    UPDATE import_identification_count
    SET admitted = admitted - 1, ended = ended - OLD.ended
    WHERE singleton = 1;
END;
