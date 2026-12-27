//! What the import list states for other reads: each release it places, what
//! the candidate pane reads of a candidate's place and draft, and whether bae
//! watches any folder and Found has any group.

// Each release the list places: its key, what it is, its tab, its watched
// folder, the folder of the group it is listed under, its row's number, the
// commands it offers, and the title or folder name its row shows, case folded
// as `bae_fold_case` folds it. A group's header is none.
coven::fragment!(
    PlacedReleases {
        placed_key: sql,
        placed_item: sql,
        placed_tab: sql,
        placed_root: sql,
        placed_group: sql,
        placed_entry: sql,
        placed_actions: sql,
        placed_filter_title: sql
    },
    r#"
    SELECT placed.key AS placed_key, placed.item AS placed_item, placed.tab AS placed_tab,
           placed.watched_folder_path AS placed_root, placed.group_folder AS placed_group,
           placed.entry AS placed_entry,
           @crate::row_fragments::ListedActions(parent: placed) AS placed_actions,
           placed.filter_title AS placed_filter_title
    FROM import_list_placement AS placed
    WHERE placed.item <> 'group'
"#
);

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
    CROSS JOIN import_list_placement AS p ON p.key = keys.candidate_key AND p.item = 'candidate'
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
    WITH raw AS MATERIALIZED (
        SELECT credit.part, credit.track_id, credit.position, credit.assignment_kind,
               credit.person_id, credit.name, credit.sort_name,
               credit.musicbrainz_artist_id, credit.discogs_artist_id,
               credit.credit_key, credit.credited_as, credit.join_phrase
        FROM @bae_import_tables::import_state::row_fragments::DraftCreditRows(
            keys: (SELECT * FROM keys)) AS credit
    ), credited AS MATERIALIZED (
        SELECT DISTINCT json_array(bae_person_name_key(raw.name), raw.musicbrainz_artist_id,
            raw.discogs_artist_id) AS credit
        FROM raw
        WHERE raw.assignment_kind = 'credit'
    )
    SELECT standing.part, standing.track_id, standing.field
    FROM @bae_records::records::person_standing::ArtistFieldStanding(
        raw: (SELECT * FROM raw),
        credit_answer: (
            SELECT answer.name_key, answer.musicbrainz_artist_id, answer.discogs_artist_id,
                   answer.artist
            FROM credited
            CROSS JOIN @bae_import_tables::credit_resolutions::row_fragments::StoredCreditAnswers
                AS answer ON answer.credit = credited.credit)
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
