//! What the import list offers the candidate pane: where the list places a candidate and what it can do there.

// Where the list places each candidate of `keys`, what it can do there, and
// how many parts it has; no row for a key the list lists as no candidate.
coven::fragment!(
    Listed with keys(candidate_key BLOB) {
        listed_key: bae_import_base::CandidateKey,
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
           @crate::row_fragments::ListedActions(parent: p) AS actions,
           (SELECT COUNT(*)
            FROM @bae_import_tables::folder_scans::row_fragments::CandidatePartRows AS part
            WHERE part.candidate_key = p.key)
               AS part_count
    FROM keys
    JOIN import_list_placement AS p ON p.key = keys.candidate_key AND p.item = 'candidate'
"#);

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
               JOIN @bae_import_tables::import_state::row_fragments::DraftCreditRows AS credit
                   ON credit.candidate_key = keys.candidate_key),
        credit_answer:
            @bae_import_tables::credit_resolutions::row_fragments::StoredCreditAnswers
        ) AS standing
"#);

// Whether bae watches any folder, and whether Found has any group: a group's
// header is a placement row of its own, which the counts count.
coven::fragment!(
    ListPresence { has_watched_folders: sql, has_groups: sql },
    r#"
    SELECT EXISTS (
               SELECT 1 FROM @bae_import_tables::watched_folders::fragments::WatchedFolderRows
                   AS watched) AS has_watched_folders,
           EXISTS (
               SELECT 1 FROM import_list_count
               WHERE tab = 'pending' AND item = 'group') AS has_groups
"#
);
