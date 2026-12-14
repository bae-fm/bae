//! What the import list offers the candidate pane: where the list places a candidate, what it can do, and the draft's tracks' units and the audio they leave out.

// Where the list places each candidate of `keys`, what it can do there, and
// how many parts it has; no row for a key the list lists as no candidate.
coven::fragment!(
    Listed with keys(candidate_key BLOB) {
        listed_key: crate::CandidateKey,
        tab: String,
        import_failed: Option<bool>,
        actionable: Option<bool>,
        pending_state: Option<String>,
        needs_you_reason: Option<String>,
        reason_pressings: Option<i64>,
        error_detail: Option<String>,
        actions: String,
        part_count: i64
    },
    r#"
    SELECT p.key AS listed_key, p.tab, p.import_failed, p.actionable, p.pending_state,
           p.needs_you_reason, p.reason_pressings, p.error_detail,
           @crate::tables::import_list::row_fragments::ListedActions(parent: p) AS actions,
           (SELECT COUNT(*)
            FROM @crate::tables::folder_scans::row_fragments::CandidatePartRows AS part
            WHERE part.candidate_key = p.key)
               AS part_count
    FROM keys
    JOIN import_list_placement AS p ON p.key = keys.candidate_key AND p.item = 'candidate'
"#);

// Each scanned candidate's draft tracks, under its key, with the place among
// the folder's units of the one each plays: the unit of the same kind, file,
// sheet and slice. The place is NULL where the folder has no such unit, which
// the reads refuse.
coven::fragment!(
    DraftUnits { candidate_key: sql, draft_track_id: String, draft_unit_position: sql },
    r#"
    SELECT t.candidate_key, t.track_id AS draft_track_id, u.position AS draft_unit_position
    FROM @crate::tables::import_state::row_fragments::DraftTrackRows AS t
    LEFT JOIN @crate::tables::folder_scans::row_fragments::CandidateUnits AS u
        ON u.candidate_key = t.candidate_key AND u.file_kind IS t.file_kind
        AND u.file_id IS t.file_id AND u.sheet_id IS t.sheet_id
        AND u.slice_index IS t.slice_index
"#
);

// Each candidate's audio files that no draft track reads, under its key, which
// an import of the draft leaves out: of the files the folder's units read,
// those that no unit a draft track plays reads. A unit reads the file it plays
// from, and a CUE track also the file its pregap is in. The pane names these
// files and the import writes none of them.
coven::fragment!(
    LeftOutAudio { candidate_key: sql, relative_path: String, position: sql },
    r#"
    WITH unit_reads(candidate_key, position, file_id) AS (
    SELECT whole.candidate_key, whole.position, whole.file_id
    FROM @crate::tables::folder_scans::row_fragments::CandidateUnits AS whole
    UNION ALL
    SELECT gap.candidate_key, gap.position, gap.pregap_file_id
    FROM @crate::tables::folder_scans::row_fragments::CandidateUnits AS gap
    WHERE gap.pregap_file_id IS NOT NULL
    )
    SELECT file.candidate_key, file.relative_path, file.position
    FROM @crate::tables::folder_scans::row_fragments::CandidateFiles AS file
    WHERE file.relative_path IN (
        SELECT read.file_id
        FROM unit_reads AS read
        WHERE read.candidate_key = file.candidate_key
    ) AND file.relative_path NOT IN (
        SELECT taken.file_id
        FROM unit_reads AS taken
        JOIN @crate::tables::import_list::fragments::DraftUnits AS played ON
            played.candidate_key = taken.candidate_key
            AND played.draft_unit_position = taken.position
        WHERE taken.candidate_key = file.candidate_key
    )
"#
);

// The artist fields of the draft of the one candidate `keys` names: the
// album's, part 0, then each track's that names its own, part 1, each with how
// its credits stand.
coven::fragment!(
    DraftPersonFields with keys(candidate_key BLOB) {
        part: sql,
        track_id: sql,
        field: String
    },
    r#"
    SELECT standing.part, standing.track_id, standing.field
    FROM @bae_records::records::person_standing::ArtistFieldStanding(
        raw: (SELECT credit.part, credit.track_id, credit.position, credit.assignment_kind,
                   credit.person_id, credit.name, credit.sort_name,
                   credit.musicbrainz_artist_id, credit.discogs_artist_id,
                   credit.credit_key, credit.credited_as, credit.join_phrase
               FROM keys
               JOIN @crate::tables::import_state::row_fragments::DraftCreditRows AS credit
                   ON credit.candidate_key = keys.candidate_key),
        credit_answer:
            @crate::tables::credit_resolutions::row_fragments::StoredCreditAnswers
        ) AS standing
"#);

// Whether bae watches any folder, and whether Found has any group: a group's
// header is a placement row of its own, which the counts count.
coven::fragment!(
    ListPresence { has_watched_folders: sql, has_groups: sql },
    r#"
    SELECT EXISTS (
               SELECT 1 FROM @crate::tables::watched_folders::fragments::WatchedFolderRows
                   AS watched) AS has_watched_folders,
           EXISTS (
               SELECT 1 FROM import_list_count
               WHERE tab = 'pending' AND item = 'group') AS has_groups
"#
);
