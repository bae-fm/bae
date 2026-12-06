//! The candidate pane's reads. The pane reads two concerns, each one live
//! query: the head reads where the candidate stands, as the scan, the list and
//! the candidate's state hold it, with the placement, folder check, import
//! status and opening each computed in SQL; and the draft reads what it files
//! under, which is the draft it holds. Each statement is a fragment over a
//! relation of candidate keys, which the pane reads at its one key.

// What the pane's head decides of each candidate of `keys` from its verdict,
// its draft and its placement, one row for each key the list lists as a
// candidate: the check against the folder that the pane states beside Import
// unless a person or the tags wrote a valid draft (`stated_check`, the found
// release's, which the stored verdict decides), where the placement states it
// (`placed_check`, only in Pending, and not after a failed import), and whether
// the pane opens on Find online: while identification runs for the candidate,
// or while its stored verdict waits on the person, which it does when nothing
// drafted the candidate from anywhere or when the release it picked failed the
// check.
coven::fragment!(
    PaneStated with keys(candidate_key BLOB) {
        stated_key: crate::CandidateKey,
        stated_check: Option<String>,
        stated_medium_conflict: Option<String>,
        placed_check: Option<String>,
        finds_online: bool
    },
    r#"
    WITH stated(stated_key, tab, import_failed, verdict_stored, answered, identifying,
                check_kind, medium_conflict) AS (
        SELECT placed.key, placed.tab, placed.import_failed, COALESCE(decision.verdict_stored, 0),
               COALESCE(origin.has_provenance OR origin.has_link, 0),
               COALESCE(standing.identification IN ('queued', 'running', 'finalizing', 'reading_pick'), 0),
               CASE WHEN placed.actionable
                         AND NOT COALESCE(origin.draft_author IN ('person', 'prefill')
                                          AND origin.draft_valid, 0)
                    THEN decision.decision_check END,
               decision.decision_medium_conflict
        FROM keys
        JOIN import_list_placement AS placed
            ON placed.key = keys.candidate_key AND placed.item = 'candidate'
        LEFT JOIN @crate::tables::import_state::fragments::VerdictDecision(
            keys: (SELECT * FROM keys)) AS decision ON decision.decision_key = keys.candidate_key
        LEFT JOIN @crate::tables::import_state::fragments::DraftOrigin(
            keys: (SELECT * FROM keys)) AS origin ON origin.origin_key = keys.candidate_key
        LEFT JOIN @crate::tables::import_state::fragments::Standing(
            keys: (SELECT * FROM keys)) AS standing ON standing.standing_key = keys.candidate_key)
    SELECT stated_key, check_kind AS stated_check, medium_conflict AS stated_medium_conflict,
           CASE WHEN tab = 'pending' AND NOT import_failed THEN check_kind END AS placed_check,
           identifying OR (verdict_stored AND (NOT answered OR check_kind IS NOT NULL))
               AS finds_online
    FROM stated
"#);

// The pane's head of each candidate of `keys` the list lists as one: no row
// for a key it lists as no candidate. The import status is the step running
// now, else the release this device imported, else why a grouping's release
// cannot be worked on, else the failure the last attempt left.
coven::fragment!(
    PaneHeadRows with keys(candidate_key BLOB) { import_status: Option<String> },
    r#"
    SELECT listed.*, scan.*, grouping.*, files.*, standing.*, imported.*, signals.*, stated.*,
           failure.*, pane_failure.*,
           CASE WHEN standing.import_step IS NOT NULL THEN 'importing'
                WHEN imported.imported_key IS NOT NULL THEN 'complete'
                WHEN grouping.blocked IS NOT NULL THEN 'blocked'
                WHEN failure.failure_key IS NOT NULL THEN 'error' END AS import_status
    FROM keys
    JOIN @crate::tables::import_list::fragments::Listed(keys: (SELECT * FROM keys)) AS listed
        ON listed.listed_key = keys.candidate_key
    LEFT JOIN @crate::tables::folder_scans::fragments::ScanItems(keys: (SELECT * FROM keys))
        AS scan ON scan.path = keys.candidate_key
    LEFT JOIN @crate::tables::release_groupings::fragments::GroupingOfCandidate(
        keys: (SELECT * FROM keys)) AS grouping ON grouping.grouping_of_key = keys.candidate_key
    LEFT JOIN @crate::tables::folder_scans::fragments::PaneFiles(keys: (SELECT * FROM keys))
        AS files ON files.pane_files_key = keys.candidate_key
    LEFT JOIN @crate::tables::import_state::fragments::Standing(keys: (SELECT * FROM keys))
        AS standing ON standing.standing_key = keys.candidate_key
    LEFT JOIN @crate::tables::import_origin::fragments::ImportedRelease(
        keys: (SELECT * FROM keys)) AS imported ON imported.imported_key = keys.candidate_key
    LEFT JOIN @crate::tables::import_state::current_owner::CurrentOwner(
        keys: (SELECT * FROM keys)) AS owner ON owner.owner_key = keys.candidate_key
    LEFT JOIN @crate::tables::import_state::state_fragments::Signals(
        owner: (SELECT owner.content_hash, owner.identify_run
            FROM @crate::tables::import_state::current_owner::CurrentOwner(
                keys: (SELECT * FROM keys)) AS owner))
        AS signals ON signals.owner_row = owner.content_hash
    LEFT JOIN @crate::tables::import_list::pane_read::PaneStated(keys: (SELECT * FROM keys))
        AS stated ON stated.stated_key = keys.candidate_key
    LEFT JOIN @crate::tables::import_state::fragments::Failure(keys: (SELECT * FROM keys))
        AS failure ON imported.imported_key IS NULL AND failure.failure_key = keys.candidate_key
    LEFT JOIN @crate::tables::import_state::fragments::PaneFailure(keys: (SELECT * FROM keys))
        AS pane_failure ON imported.imported_key IS NULL
        AND pane_failure.pane_failure_key = keys.candidate_key
"#);

// The pane's draft of each candidate of `keys` the list lists as one, one row
// for each key: what the candidate files under, unless this device imported a
// release from it (`drafting`), and the catalogs the linked release is
// described in while the candidate is actionable and linked.
coven::fragment!(
    PaneDraftRows with keys(candidate_key BLOB) {
        pane_key: crate::CandidateKey,
        drafting: bool,
        linked_records: Option<String>
    },
    r#"
    SELECT keys.candidate_key AS pane_key, imported.imported_key IS NULL AS drafting,
           CASE WHEN placed.actionable AND link.link_key IS NOT NULL
                THEN claimed.claimed_records END AS linked_records,
           draft.*, flags.*, mapping.*, artist_field.*, provenance.*, link.*, status.*, album.*,
           cover.*, previewed.*
    FROM keys
    JOIN import_list_placement AS placed
        ON placed.key = keys.candidate_key AND placed.item = 'candidate'
    LEFT JOIN @crate::tables::import_origin::fragments::ImportedRelease(
        keys: (SELECT * FROM keys)) AS imported ON imported.imported_key = keys.candidate_key
    LEFT JOIN @crate::tables::folder_scans::row_fragments::ScanContent AS scan
        ON scan.candidate_key = keys.candidate_key
    LEFT JOIN @crate::tables::import_state::fragments::DraftRows(
        candidate: (SELECT scanned.content_hash
            FROM keys
            JOIN @crate::tables::folder_scans::row_fragments::ScanContent AS scanned
                ON scanned.candidate_key = keys.candidate_key))
        AS draft ON imported.imported_key IS NULL AND draft.draft_hash = scan.content_hash
    LEFT JOIN @crate::tables::import_state::fragments::DraftFlags(keys: (SELECT * FROM keys))
        AS flags ON imported.imported_key IS NULL AND flags.draft_flags_key = keys.candidate_key
    LEFT JOIN @crate::tables::import_list::fragments::Mapping(keys: (SELECT * FROM keys))
        AS mapping ON imported.imported_key IS NULL AND mapping.mapping_key = keys.candidate_key
    LEFT JOIN @crate::tables::import_list::fragments::ArtistField(keys: (SELECT * FROM keys))
        AS artist_field ON imported.imported_key IS NULL
        AND artist_field.artist_field_key = keys.candidate_key
    LEFT JOIN @crate::tables::import_state::fragments::DraftProvenance(keys: (SELECT * FROM keys))
        AS provenance ON imported.imported_key IS NULL
        AND provenance.provenance_key = keys.candidate_key
    LEFT JOIN @crate::tables::import_state::fragments::DraftLink(keys: (SELECT * FROM keys))
        AS link ON imported.imported_key IS NULL AND link.link_key = keys.candidate_key
    LEFT JOIN @crate::tables::import_state::fragments::ClaimedRecords(keys: (SELECT * FROM keys))
        AS claimed ON imported.imported_key IS NULL AND claimed.claimed_key = keys.candidate_key
    LEFT JOIN @crate::tables::import_state::fragments::PickedLibraryStatus(
        keys: (SELECT * FROM keys)) AS status ON imported.imported_key IS NULL
        AND status.picked_status_key = keys.candidate_key
    LEFT JOIN @crate::tables::import_state::fragments::CandidateAlbum(keys: (SELECT * FROM keys))
        AS album ON imported.imported_key IS NULL
        AND album.candidate_album_key = keys.candidate_key
    LEFT JOIN @crate::tables::import_state::fragments::CoverChoice(keys: (SELECT * FROM keys))
        AS cover ON imported.imported_key IS NULL AND cover.cover_choice_key = keys.candidate_key
    LEFT JOIN @bae_playback::tables::now::PreviewedWindow AS previewed
        ON imported.imported_key IS NULL
"#);

coven::read!(
    writer PaneHead(key: Option<crate::CandidateKey>),
    r#"
    SELECT head.*
    FROM @crate::tables::import_list::pane_read::PaneHeadRows(
        keys: (SELECT :key AS candidate_key)) AS head
"#
);

coven::read!(
    writer PaneDraft(key: Option<crate::CandidateKey>),
    r#"
    SELECT draft.*
    FROM @crate::tables::import_list::pane_read::PaneDraftRows(
        keys: (SELECT :key AS candidate_key)) AS draft
"#
);
