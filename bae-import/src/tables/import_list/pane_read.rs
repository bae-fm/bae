//! What the candidate pane reads of a candidate, in eight parts, each a fragment
//! over a relation of candidate keys. The head is where the candidate stands, as
//! the scan, the list and the candidate's state hold it, with the placement,
//! folder check, import status and opening each computed in SQL. The draft's
//! parts are what the candidate files under, one for each thing the pane shows:
//! the summary, the album artists, the track table, the files no track plays,
//! the images, the album it files under, and the audio it leaves out. The apps'
//! interface reads each part live, and this crate reads them once for its own
//! operations and tests, in the reads below.

// What the pane's head decides of each candidate of `keys` from its verdict,
// its draft and its placement, one row for each key the list lists as a
// candidate: the check against the folder that the pane states beside Import
// unless a person or the tags wrote a valid draft (the found release's, which
// the stored verdict decides), where the placement states it (`placed_check`,
// only in Pending, and not after a failed import), and whether the pane opens on Find online: while identification runs for the candidate,
// or while its stored verdict waits on the person, which it does when nothing
// drafted the candidate from anywhere or when the release it picked failed the
// check.
coven::fragment!(
    PaneStated with keys(candidate_key BLOB) {
        stated_key: sql,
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
    SELECT stated_key, medium_conflict AS stated_medium_conflict,
           CASE WHEN tab = 'pending' AND NOT import_failed THEN check_kind END AS placed_check,
           identifying OR (verdict_stored AND (NOT answered OR check_kind IS NOT NULL))
               AS finds_online
    FROM stated
"#);

// The pane's head of each candidate of `keys` the list lists as one: no row
// for a key it lists as no candidate.
coven::fragment!(
    PaneHeadRows with keys(candidate_key BLOB) { head_not_cd_rate: Option<u32> },
    r#"
    SELECT listed.*, scan.*, grouping.*, standing.*, imported.*,
           (SELECT rate.head_not_cd_rate
            FROM @crate::tables::import_state::state_fragments::NotCdRate(
                owner: (SELECT current.content_hash, current.identify_run
                    FROM @crate::tables::import_state::current_owner::CurrentOwner(
                        keys: (SELECT * FROM keys)) AS current)) AS rate
            WHERE rate.rate_owner_row = owner.content_hash) AS head_not_cd_rate,
           stated.*, failure.*, pane_failure.*
    FROM keys
    JOIN @crate::tables::import_list::fragments::Listed(keys: (SELECT * FROM keys)) AS listed
        ON listed.listed_key = keys.candidate_key
    LEFT JOIN @crate::tables::folder_scans::fragments::ScanItems(keys: (SELECT * FROM keys))
        AS scan ON scan.path = keys.candidate_key
    LEFT JOIN @crate::tables::release_groupings::fragments::GroupingOfCandidate(
        keys: (SELECT * FROM keys)) AS grouping ON grouping.grouping_of_key = keys.candidate_key
    LEFT JOIN @crate::tables::import_state::fragments::Standing(keys: (SELECT * FROM keys))
        AS standing ON standing.standing_key = keys.candidate_key
    LEFT JOIN @crate::tables::import_origin::fragments::ImportedRelease(
        keys: (SELECT * FROM keys)) AS imported ON imported.imported_key = keys.candidate_key
    LEFT JOIN @crate::tables::import_state::current_owner::CurrentOwner(
        keys: (SELECT * FROM keys)) AS owner ON owner.owner_key = keys.candidate_key
    LEFT JOIN @crate::tables::import_list::pane_read::PaneStated(keys: (SELECT * FROM keys))
        AS stated ON stated.stated_key = keys.candidate_key
    LEFT JOIN @crate::tables::import_state::fragments::Failure(keys: (SELECT * FROM keys))
        AS failure ON imported.imported_key IS NULL AND failure.failure_key = keys.candidate_key
    LEFT JOIN @crate::tables::import_state::fragments::PaneFailure(keys: (SELECT * FROM keys))
        AS pane_failure ON imported.imported_key IS NULL
        AND pane_failure.pane_failure_key = keys.candidate_key
"#);

// The candidates of `keys` that the list lists as a candidate, one row for
// each.
coven::fragment!(
    PaneListed with keys(candidate_key BLOB) { listed_pane_key: sql },
    r#"
    SELECT keys.candidate_key AS listed_pane_key
    FROM keys
    JOIN import_list_placement AS placed
        ON placed.key = keys.candidate_key AND placed.item = 'candidate'
"#);

// The candidates of `keys` that the list lists as a candidate and that this
// device imported no release from: the ones that hold a draft.
coven::fragment!(
    PaneDrafting with keys(candidate_key BLOB) { drafting_key: sql },
    r#"
    SELECT listed.listed_pane_key AS drafting_key
    FROM @crate::tables::import_list::pane_read::PaneListed(keys: (SELECT * FROM keys)) AS listed
    WHERE NOT EXISTS (
        SELECT 1
        FROM @crate::tables::import_origin::fragments::ImportedRelease(
            keys: (SELECT * FROM keys)) AS imported
        WHERE imported.imported_key = listed.listed_pane_key)
"#);

// What the pane's summary reads of the draft of each candidate of `keys` that
// holds one: the draft's album values, pressing and provenance, the release it
// is linked to and the catalogs that describe it (while the candidate is
// actionable and linked), the status of the release it picked in the library,
// its cover choice, whether the folder has artwork the cover picker offers,
// the summary of the folder's audio, and the tallies of the draft's tracks.
coven::fragment!(
    PaneSummaryRows with keys(candidate_key BLOB) {
        summary_key: crate::CandidateKey,
        linked_records: Option<String>,
        has_cover_files: bool,
        source_audio: Option<String>,
        track_count: Option<i64>,
        untitled_track_count: Option<i64>,
        track_length_ms: Option<i64>
    },
    r#"
    SELECT drafting.drafting_key AS summary_key,
           CASE WHEN placed.actionable AND owner.owner_key IS NOT NULL
                     AND link.link_hash IS NOT NULL
                THEN link.link_records END AS linked_records,
           EXISTS (SELECT 1
                   FROM @crate::tables::folder_scans::row_fragments::ShowableArtwork AS shown
                   WHERE shown.candidate_key = drafting.drafting_key) AS has_cover_files,
           audio.audio_summary AS source_audio,
           tally.tally_tracks AS track_count, tally.tally_untitled AS untitled_track_count,
           tally.tally_length_ms AS track_length_ms,
           draft.*, flags.*, provenance.*, link.*, status.*, cover.*
    FROM @crate::tables::import_list::pane_read::PaneDrafting(keys: (SELECT * FROM keys))
        AS drafting
    JOIN import_list_placement AS placed ON placed.key = drafting.drafting_key
        AND placed.item = 'candidate'
    LEFT JOIN @crate::tables::folder_scans::row_fragments::ScanContent AS scan
        ON scan.candidate_key = drafting.drafting_key
    LEFT JOIN @crate::tables::import_state::fragments::DraftRows(
        candidate: (SELECT scanned.content_hash
            FROM keys
            JOIN @crate::tables::folder_scans::row_fragments::ScanContent AS scanned
                ON scanned.candidate_key = keys.candidate_key))
        AS draft ON draft.draft_hash = scan.content_hash
    LEFT JOIN @crate::tables::import_state::fragments::DraftFlags(keys: (SELECT * FROM keys))
        AS flags ON flags.draft_flags_key = drafting.drafting_key
    LEFT JOIN @crate::tables::import_state::listed_fragments::ListedProvenance AS provenance
        ON provenance.provenance_hash = scan.content_hash
    LEFT JOIN @crate::tables::import_state::listed_fragments::ListedLink AS link
        ON link.link_hash = scan.content_hash
    LEFT JOIN @crate::tables::import_state::current_owner::CurrentOwner(
        keys: (SELECT * FROM keys)) AS owner ON owner.owner_key = drafting.drafting_key
    LEFT JOIN @crate::tables::import_state::fragments::PickedLibraryStatus(
        keys: (SELECT * FROM keys)) AS status ON status.picked_status_key = drafting.drafting_key
    LEFT JOIN @crate::tables::import_state::fragments::CoverChoice(keys: (SELECT * FROM keys))
        AS cover ON cover.cover_choice_key = drafting.drafting_key
    LEFT JOIN @crate::tables::folder_scans::fragments::FolderAudio(keys: (SELECT * FROM keys))
        AS audio ON audio.audio_key = drafting.drafting_key
    LEFT JOIN @crate::tables::import_list::part_fragments::DraftTally(
        keys: (SELECT * FROM keys)) AS tally ON tally.tally_key = drafting.drafting_key
"#);

// The draft's album artists of the candidate of `keys`, with how each stands to
// the library; no row when the draft names none, or for a candidate that holds
// no draft.
coven::fragment!(
    DraftAlbumArtists with keys(candidate_key BLOB),
    r#"
    SELECT artist.*
    FROM @crate::tables::import_list::fragments::DraftPersonFields(
        keys: (SELECT drafting.drafting_key
               FROM @crate::tables::import_list::pane_read::PaneDrafting(
                   keys: (SELECT * FROM keys)) AS drafting)) AS artist
    WHERE artist.part = 0
"#);

// The tracks of the draft of the candidate of `keys`, a row for each, with the
// sheet that carves it, its own artists, whether the album names an artist, and
// whether the preview player plays its stretch of audio; `row_position` is the
// draft's order. No row for a candidate that holds no draft.
coven::fragment!(
    DraftSidedTracks with keys(candidate_key BLOB) {
        track_sheet: Option<String>,
        track_artists: Option<String>,
        names_artist: bool,
        previewing: bool
    },
    r#"
    WITH drafting(candidate_key) AS (
        SELECT drafting.drafting_key
        FROM @crate::tables::import_list::pane_read::PaneDrafting(
            keys: (SELECT * FROM keys)) AS drafting)
    SELECT track.*, sheet.sheet_json AS track_sheet,
           (SELECT own.field
            FROM @crate::tables::import_list::fragments::DraftPersonFields(
                keys: (SELECT * FROM drafting)) AS own
            WHERE own.part = 1 AND own.track_id = track.row_track_id) AS track_artists,
           EXISTS (SELECT 1
                   FROM @crate::tables::import_list::fragments::DraftPersonFields(
                       keys: (SELECT * FROM drafting)) AS album
                   WHERE album.part = 0) AS names_artist,
           previewed.previewed_state IS NOT NULL AS previewing
    FROM @crate::tables::import_list::part_fragments::PaneTrackRows(
        keys: (SELECT * FROM drafting)) AS track
    LEFT JOIN @crate::tables::import_list::part_fragments::PaneSheets(
        keys: (SELECT * FROM drafting)) AS sheet ON sheet.sheet_path = track.row_sheet_id
    LEFT JOIN @bae_playback::tables::now::PreviewedWindow AS previewed
        ON previewed.previewed_path = track.row_unit_path
        AND previewed.previewed_start_sample =
            CASE WHEN track.row_unit_kind = 'sheet_slice' THEN track.row_start_sample ELSE 0 END
        AND previewed.previewed_end_sample IS
            CASE WHEN track.row_unit_kind = 'sheet_slice' THEN track.row_end_sample END
"#);

// The files of the folder of the candidate of `keys` that no track of its draft
// plays from, `unplayed_position` in the folder's order; no row for a candidate
// that holds no draft.
coven::fragment!(
    DraftUnplayedFiles with keys(candidate_key BLOB),
    r#"
    SELECT free.*
    FROM @crate::tables::import_list::part_fragments::PaneFileRows(
        keys: (SELECT drafting.drafting_key
               FROM @crate::tables::import_list::pane_read::PaneDrafting(
                   keys: (SELECT * FROM keys)) AS drafting)) AS free
"#);

// The images of the folder of the candidate of `keys` the list lists, whether it
// holds a draft or this device imported a release from it; `position` is the
// folder's order.
coven::fragment!(
    ListedCandidateImages with keys(candidate_key BLOB) {
        position: sql,
        file_name: String,
        relative_path: String,
        absolute_path: Vec<u8>,
        size: i64,
        modified_at_ns: i64
    },
    r#"
    SELECT image.position, image.file_name, image.relative_path, image.absolute_path, image.size,
           image.modified_at_ns
    FROM @crate::tables::import_list::pane_read::PaneListed(keys: (SELECT * FROM keys)) AS listed
    JOIN @crate::tables::folder_scans::row_fragments::CandidateFiles AS image
        ON image.candidate_key = listed.listed_pane_key
    WHERE image.role = 'artwork'
"#);

// The library album an import of the draft of the candidate of `keys` files
// under; no row for a candidate that holds no draft.
coven::fragment!(
    DraftLibraryAlbum with keys(candidate_key BLOB),
    r#"
    SELECT album.*
    FROM @crate::tables::import_state::fragments::CandidateAlbum(
        keys: (SELECT drafting.drafting_key
               FROM @crate::tables::import_list::pane_read::PaneDrafting(
                   keys: (SELECT * FROM keys)) AS drafting)) AS album
"#);

// The audio files no track of the draft of the candidate of `keys` reads, with
// how many there are; `position` is the folder's order. No row for a candidate
// that holds no draft.
coven::fragment!(
    DraftLeftOutFiles with keys(candidate_key BLOB) { left_out_count: i64 },
    r#"
    SELECT unread.*,
           (SELECT COUNT(*)
            FROM @crate::tables::import_list::fragments::LeftOutAudio AS counted
            WHERE counted.candidate_key = drafting.drafting_key) AS left_out_count
    FROM @crate::tables::import_list::pane_read::PaneDrafting(keys: (SELECT * FROM keys))
        AS drafting
    JOIN @crate::tables::import_list::fragments::LeftOutAudio AS unread
        ON unread.candidate_key = drafting.drafting_key
"#);

#[cfg(any(test, feature = "test-utils"))]
coven::read!(
    PaneHead(key: Option<crate::CandidateKey>),
    r#"
    SELECT head.*
    FROM @crate::tables::import_list::pane_read::PaneHeadRows(
        keys: (SELECT :key AS candidate_key)) AS head
"#
);

coven::read!(
    PaneSummary(key: Option<crate::CandidateKey>),
    r#"
    SELECT summary.*
    FROM @crate::tables::import_list::pane_read::PaneSummaryRows(
        keys: (SELECT :key AS candidate_key)) AS summary
"#
);

#[cfg(any(test, feature = "test-utils"))]
coven::read!(
    PaneAlbumArtists(key: Option<crate::CandidateKey>),
    r#"
    SELECT artist.*
    FROM @crate::tables::import_list::pane_read::DraftAlbumArtists(
        keys: (SELECT :key AS candidate_key)) AS artist
"#
);

coven::read!(
    PaneTracks(key: Option<crate::CandidateKey>),
    r#"
    SELECT track.*
    FROM @crate::tables::import_list::pane_read::DraftSidedTracks(
        keys: (SELECT :key AS candidate_key)) AS track
    ORDER BY track.row_position
"#
);

coven::read!(
    PaneUnplayedFiles(key: Option<crate::CandidateKey>),
    r#"
    SELECT free.*
    FROM @crate::tables::import_list::pane_read::DraftUnplayedFiles(
        keys: (SELECT :key AS candidate_key)) AS free
    ORDER BY free.unplayed_position
"#
);

coven::read!(
    PaneImages(key: Option<crate::CandidateKey>),
    r#"
    SELECT image.*
    FROM @crate::tables::import_list::pane_read::ListedCandidateImages(
        keys: (SELECT :key AS candidate_key)) AS image
    ORDER BY image.position
"#
);

#[cfg(any(test, feature = "test-utils"))]
coven::read!(
    PaneFiledAlbum(key: Option<crate::CandidateKey>),
    r#"
    SELECT album.*
    FROM @crate::tables::import_list::pane_read::DraftLibraryAlbum(
        keys: (SELECT :key AS candidate_key)) AS album
"#
);

#[cfg(any(test, feature = "test-utils"))]
coven::read!(
    PaneLeftOut(key: Option<crate::CandidateKey>),
    r#"
    SELECT unread.*
    FROM @crate::tables::import_list::pane_read::DraftLeftOutFiles(
        keys: (SELECT :key AS candidate_key)) AS unread
    ORDER BY unread.position
"#
);
