-- An identify run in flight: the key it identifies. How it stands is its
-- import_candidate_verdict row, its matches and its ledger rows, and what
-- extraction read for it is its import_candidate_signals row, each owned by
-- `identify_run`, so a run in flight is stored in the shape of the verdict it
-- may end on. A folder candidate's run has its row only while the
-- candidate's standing names the run: its first state is written in the
-- write that starts it, a later one only while the standing still names it,
-- and the triggers below delete it in the write that moves the standing off
-- it. A library release's re-identify run, which has no standing, keeps its
-- row until it ends or its sheet closes. The run that checks a candidate's
-- stored answer against its pictures has no standing either: its row goes
-- when the check ends, the triggers below leave it, and no screen shows it as
-- the candidate's run. No run outlives the process, so the table is emptied as
-- the library opens, with the standings.
CREATE TABLE IF NOT EXISTS import_identify_run (
    identify_run  INTEGER PRIMARY KEY CHECK (identify_run >= 0),
    candidate_key BLOB NOT NULL,
    picture_check INTEGER NOT NULL CHECK (picture_check IN (0, 1))
) STRICT;

CREATE INDEX IF NOT EXISTS idx_import_identify_run_key ON import_identify_run (candidate_key);

-- A run that MusicBrainz keeps waiting by turning everyone away: a row from
-- the write its driver makes as the wait begins to the write it makes as the
-- wait ends, or to the write that stores the run's answer or ends the run.
CREATE TABLE IF NOT EXISTS import_identify_run_musicbrainz_wait (
    identify_run INTEGER PRIMARY KEY,
    FOREIGN KEY (identify_run) REFERENCES import_identify_run (identify_run) ON DELETE CASCADE
) STRICT;

-- Each run of a folder candidate's identification that started, the files it
-- reads, and whether its answer is refused: a person's decision or an import's
-- claim ended the candidate's identification, a person's decision about what
-- the files are ended it for each candidate that has them, or the run started
-- when it was cancelled or its candidate no longer waited for it. The row
-- outlives the run's standing and its published rows, so the write
-- of an answer and of a failure read it however late they come. The write that
-- stores the run's answer deletes it, and the table is emptied as the library
-- opens.
CREATE TABLE IF NOT EXISTS import_candidate_run (
    identify_run  INTEGER PRIMARY KEY CHECK (identify_run >= 0),
    candidate_key BLOB NOT NULL,
    content_hash  TEXT NOT NULL,
    refused       INTEGER NOT NULL CHECK (refused IN (0, 1))
) STRICT;

CREATE INDEX IF NOT EXISTS idx_import_candidate_run_key ON import_candidate_run (candidate_key);

CREATE INDEX IF NOT EXISTS idx_import_candidate_run_files ON import_candidate_run (content_hash);

CREATE TRIGGER IF NOT EXISTS import_identify_run_on_standing_moved
AFTER UPDATE OF identify_run ON import_candidate_standing
WHEN OLD.identify_run IS NOT NEW.identify_run
BEGIN
    DELETE FROM import_identify_run
    WHERE candidate_key = NEW.candidate_key AND identify_run IS NOT NEW.identify_run
        AND picture_check = 0;
END;

CREATE TRIGGER IF NOT EXISTS import_identify_run_on_standing_removed
AFTER DELETE ON import_candidate_standing
BEGIN
    DELETE FROM import_identify_run
    WHERE candidate_key = OLD.candidate_key AND picture_check = 0;
END;
