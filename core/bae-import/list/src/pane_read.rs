//! What the candidate pane reads of a candidate, in eight parts, each over a
//! relation of candidate keys. The head is where the candidate stands, as
//! the scan, the list and the candidate's state hold it, with the placement,
//! folder check, import status and opening each computed in SQL. The draft's
//! parts are what the candidate files under, one for each thing the pane shows:
//! the summary, the album artists, the track table, the files no track plays,
//! the images, the album it files under, and the audio it leaves out. This crate
//! reads them once for its own operations and tests, in the reads below. The
//! apps' interface reads each part live: the summary, the track table, the files
//! and the images through the reads below, which this crate's operations run,
//! and the other four through reads of its own over the fragments here.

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
        CROSS JOIN import_list_placement AS placed
            ON placed.key = keys.candidate_key AND placed.item = 'candidate'
        LEFT JOIN @bae_import_tables::import_state::fragments::VerdictDecision(
            keys: (SELECT * FROM keys)) AS decision ON decision.decision_key = keys.candidate_key
        LEFT JOIN @bae_import_tables::import_state::fragments::DraftOrigin(
            keys: (SELECT * FROM keys)) AS origin ON origin.origin_key = keys.candidate_key
        LEFT JOIN @bae_import_tables::import_state::fragments::Standing(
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
            FROM @bae_import_tables::import_state::state_fragments::NotCdRate(
                owner: (SELECT current.content_hash, current.identify_run
                    FROM @bae_import_tables::import_state::current_owner::CurrentOwner(
                        keys: (SELECT * FROM keys)) AS current)) AS rate
            WHERE rate.rate_owner_row = owner.content_hash) AS head_not_cd_rate,
           stated.*, failure.*, pane_failure.*
    FROM keys
    CROSS JOIN @crate::fragments::Listed(keys: (SELECT * FROM keys)) AS listed
        ON listed.listed_key = keys.candidate_key
    LEFT JOIN @bae_import_tables::folder_scans::fragments::ScanItems(keys: (SELECT * FROM keys))
        AS scan ON scan.path = keys.candidate_key
    LEFT JOIN @bae_import_tables::release_groupings::fragments::GroupingOfCandidate(
        keys: (SELECT * FROM keys)) AS grouping ON grouping.grouping_of_key = keys.candidate_key
    LEFT JOIN @bae_import_tables::import_state::fragments::Standing(keys: (SELECT * FROM keys))
        AS standing ON standing.standing_key = keys.candidate_key
    LEFT JOIN @bae_import_tables::import_origin::fragments::ImportedRelease(
        keys: (SELECT * FROM keys)) AS imported ON imported.imported_key = keys.candidate_key
    LEFT JOIN @bae_import_tables::import_state::current_owner::CurrentOwner(
        keys: (SELECT * FROM keys)) AS owner ON owner.owner_key = keys.candidate_key
    LEFT JOIN @crate::pane_read::PaneStated(keys: (SELECT * FROM keys))
        AS stated ON stated.stated_key = keys.candidate_key
    LEFT JOIN @bae_import_tables::import_state::fragments::Failure(keys: (SELECT * FROM keys))
        AS failure ON imported.imported_key IS NULL AND failure.failure_key = keys.candidate_key
    LEFT JOIN @bae_import_tables::import_state::fragments::PaneFailure(keys: (SELECT * FROM keys))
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
    CROSS JOIN import_list_placement AS placed
        ON placed.key = keys.candidate_key AND placed.item = 'candidate'
"#);

// The candidates of `keys` that the list lists as a candidate and that this
// device imported no release from: the ones that hold a draft.
coven::fragment!(
    PaneDrafting with keys(candidate_key BLOB) { drafting_key: sql },
    r#"
    SELECT listed.listed_pane_key AS drafting_key
    FROM @crate::pane_read::PaneListed(keys: (SELECT * FROM keys)) AS listed
    WHERE NOT EXISTS (
        SELECT 1
        FROM @bae_import_tables::import_origin::fragments::ImportedRelease(
            keys: (SELECT * FROM keys)) AS imported
        WHERE imported.imported_key = listed.listed_pane_key)
"#);

// What the pane's summary reads of the draft of each candidate of `keys` that
// holds one: the draft's album values, pressing and provenance, the release it
// is linked to and the catalogs that describe it (while the candidate is
// actionable and linked), the Discogs page of the values read from the
// release its provenance names, the status of the release it picked in the library,
// its cover choice, whether the scan found pictures the cover picker offers (the
// folder's images and the audio tags' embedded pictures), the summary of the
// folder's audio, and the tallies of the draft's tracks.
coven::fragment!(
    PaneSummaryRows with keys(candidate_key BLOB) {
        summary_key: bae_import_base::CandidateKey,
        linked_records: Option<String>,
        has_scanned_pictures: bool,
        source_audio: Option<String>,
        track_count: Option<i64>,
        untitled_track_count: Option<i64>,
        track_length_ms: Option<i64>,
        drafted_discogs_page: Option<String>
    },
    r#"
    SELECT drafting.drafting_key AS summary_key,
           CASE WHEN placed.actionable AND owner.owner_key IS NOT NULL
                     AND link.link_hash IS NOT NULL
                THEN link.link_records END AS linked_records,
           EXISTS (SELECT 1
                   FROM @bae_import_tables::folder_scans::row_fragments::ShowableArtwork AS shown
                   WHERE shown.candidate_key = drafting.drafting_key)
           OR EXISTS (SELECT 1
                   FROM @bae_import_tables::folder_scans::row_fragments::CandidateEmbeddedPictures
                       AS embedded
                   WHERE embedded.candidate_key = drafting.drafting_key) AS has_scanned_pictures,
           audio.audio_summary AS source_audio,
           tally.tally_tracks AS track_count, tally.tally_untitled AS untitled_track_count,
           tally.tally_length_ms AS track_length_ms,
           drafted.discogs_page AS drafted_discogs_page,
           draft.*, flags.*, provenance.*, link.*, status.*, cover.*
    FROM @crate::pane_read::PaneDrafting(keys: (SELECT * FROM keys))
        AS drafting
    JOIN import_list_placement AS placed ON placed.key = drafting.drafting_key
        AND placed.item = 'candidate'
    LEFT JOIN @bae_import_tables::folder_scans::row_fragments::ScanContent AS scan
        ON scan.candidate_key = drafting.drafting_key
    LEFT JOIN @bae_import_tables::import_state::fragments::DraftRows(
        candidate: (SELECT scanned.content_hash
            FROM keys
            CROSS JOIN @bae_import_tables::folder_scans::row_fragments::ScanContent AS scanned
                ON scanned.candidate_key = keys.candidate_key))
        AS draft ON draft.draft_hash = scan.content_hash
    LEFT JOIN @bae_import_tables::import_state::fragments::DraftFlags(keys: (SELECT * FROM keys))
        AS flags ON flags.draft_flags_key = drafting.drafting_key
    LEFT JOIN @bae_import_tables::import_state::listed_fragments::ListedProvenance AS provenance
        ON provenance.provenance_hash = scan.content_hash
    LEFT JOIN @bae_import_tables::source_releases::row_fragments::ReleaseDiscogsPage AS drafted
        ON drafted.page_catalog = provenance.provenance_source
        AND drafted.page_release_id = provenance.provenance_release_id
    LEFT JOIN @bae_import_tables::import_state::listed_fragments::ListedLink AS link
        ON link.link_hash = scan.content_hash
    LEFT JOIN @bae_import_tables::import_state::current_owner::CurrentOwner(
        keys: (SELECT * FROM keys)) AS owner ON owner.owner_key = drafting.drafting_key
    LEFT JOIN @bae_import_tables::import_state::fragments::PickedLibraryStatus(
        keys: (SELECT * FROM keys)) AS status ON status.picked_status_key = drafting.drafting_key
    LEFT JOIN @bae_import_tables::import_state::fragments::CoverChoice(keys: (SELECT * FROM keys))
        AS cover ON cover.cover_choice_key = drafting.drafting_key
    LEFT JOIN @bae_import_tables::folder_scans::fragments::FolderAudio(keys: (SELECT * FROM keys))
        AS audio ON audio.audio_key = drafting.drafting_key
    LEFT JOIN @crate::part_fragments::DraftTally(
        keys: (SELECT * FROM keys)) AS tally ON tally.tally_key = drafting.drafting_key
"#);

// The draft's album artists of the candidate of `keys`, with how each stands to
// the library; no row when the draft names none, or for a candidate that holds
// no draft.
coven::fragment!(
    DraftAlbumArtists with keys(candidate_key BLOB),
    r#"
    SELECT artist.*
    FROM @crate::fragments::DraftPersonFields(
        keys: (SELECT drafting.drafting_key
               FROM @crate::pane_read::PaneDrafting(
                   keys: (SELECT * FROM keys)) AS drafting)) AS artist
    WHERE artist.part = 0
"#);

// The library album an import of the draft of the candidate of `keys` files
// under; no row for a candidate that holds no draft.
coven::fragment!(
    DraftLibraryAlbum with keys(candidate_key BLOB),
    r#"
    SELECT album.*
    FROM @bae_import_tables::import_state::fragments::CandidateAlbum(
        keys: (SELECT drafting.drafting_key
               FROM @crate::pane_read::PaneDrafting(
                   keys: (SELECT * FROM keys)) AS drafting)) AS album
"#);

// The audio files no track of the draft of the candidate of `keys` reads, with
// how many there are; `position` is the folder's order. No row for a candidate
// that holds no draft.
coven::fragment!(
    DraftLeftOutFiles with keys(candidate_key BLOB) { left_out_count: i64 },
    r#"
    WITH left_out AS MATERIALIZED (
        SELECT unread.*
        FROM @bae_import_tables::import_state::row_fragments::LeftOutAudio(
            keys: (SELECT drafting.drafting_key
                   FROM @crate::pane_read::PaneDrafting(
                       keys: (SELECT * FROM keys)) AS drafting)) AS unread
    )
    SELECT unread.*, (SELECT COUNT(*) FROM left_out) AS left_out_count
    FROM left_out AS unread
"#);

#[cfg(any(test, feature = "test-utils"))]
coven::read!(
    PaneHead(key: Option<bae_import_base::CandidateKey>),
    r#"
    SELECT head.*
    FROM @crate::pane_read::PaneHeadRows(
        keys: (SELECT :key AS candidate_key)) AS head
"#
);

// The summary of the draft of the candidate at `key`; no row for a key the
// list lists as no candidate, or one this device imported a release from.
coven::read!(
    PaneSummary(key: Option<bae_import_base::CandidateKey>),
    r#"
    SELECT summary.*
    FROM @crate::pane_read::PaneSummaryRows(
        keys: (SELECT :key AS candidate_key)) AS summary
"#
);

#[cfg(any(test, feature = "test-utils"))]
coven::read!(
    PaneAlbumArtists(key: Option<bae_import_base::CandidateKey>),
    r#"
    SELECT artist.*
    FROM @crate::pane_read::DraftAlbumArtists(
        keys: (SELECT :key AS candidate_key)) AS artist
"#
);

// The draft's tracks in the draft's order, each with its own artists, whether
// the album names an artist, and whether the preview player plays its stretch
// of audio; no row for a candidate that holds no draft. The tracks that follow
// one another on one side from one CUE sheet are a run, and the first track of
// each run carries the sheet's caption.
coven::read!(
    PaneTracks(key: Option<bae_import_base::CandidateKey>) {
        track_sheet: Option<String>,
        track_artists: Option<String>,
        names_artist: bool,
        previewing: bool
    },
    r#"
    WITH drafting(candidate_key) AS MATERIALIZED (
        SELECT drafting.drafting_key
        FROM @crate::pane_read::PaneDrafting(
            keys: (SELECT :key AS candidate_key)) AS drafting
    ), artists AS MATERIALIZED (
        SELECT named.part, named.track_id, named.field
        FROM @crate::fragments::DraftPersonFields(
            keys: (SELECT * FROM drafting)) AS named
    ), listed AS MATERIALIZED (
        SELECT track.*
        FROM @crate::part_fragments::PaneTrackRows(
            keys: (SELECT * FROM drafting)) AS track
    ), run_heads(track_id) AS MATERIALIZED (
        SELECT place.track_id
        FROM (
            SELECT listed.row_track_id AS track_id, listed.row_sheet_id AS sheet,
                listed.row_side_kind AS kind, listed.row_side_ordinal AS ordinal,
                LAG(listed.row_sheet_id) OVER in_order AS sheet_before,
                LAG(listed.row_side_kind) OVER in_order AS kind_before,
                LAG(listed.row_side_ordinal) OVER in_order AS ordinal_before
            FROM listed
            WINDOW in_order AS (ORDER BY listed.row_position)
        ) AS place
        WHERE place.sheet IS NOT place.sheet_before OR place.kind IS NOT place.kind_before
            OR place.ordinal IS NOT place.ordinal_before
    )
    SELECT track.*, sheet.sheet_json AS track_sheet, own.field AS track_artists,
           EXISTS (SELECT 1 FROM artists AS album WHERE album.part = 0) AS names_artist,
           previewed.previewed_state IS NOT NULL AS previewing
    FROM listed AS track
    LEFT JOIN @crate::part_fragments::PaneSheets(
        keys: (SELECT * FROM drafting)) AS sheet ON sheet.sheet_path = track.row_sheet_id
        AND track.row_track_id IN (SELECT run_heads.track_id FROM run_heads)
    LEFT JOIN artists AS own ON own.part = 1 AND own.track_id = track.row_track_id
    LEFT JOIN @bae_playback::tables::now::PreviewedWindow AS previewed
        ON previewed.previewed_path = track.row_unit_path
        AND previewed.previewed_start_sample =
            CASE WHEN track.row_unit_kind = 'sheet_slice' THEN track.row_start_sample ELSE 0 END
        AND previewed.previewed_end_sample IS
            CASE WHEN track.row_unit_kind = 'sheet_slice' THEN track.row_end_sample END
    ORDER BY track.row_position
"#
);

// The files of the candidate's folder that no track of its draft plays from,
// in the folder's order; no row for a candidate that holds no draft.
coven::read!(
    PaneUnplayedFiles(key: Option<bae_import_base::CandidateKey>),
    r#"
    WITH drafting(candidate_key) AS MATERIALIZED (
        SELECT drafting.drafting_key
        FROM @crate::pane_read::PaneDrafting(
            keys: (SELECT :key AS candidate_key)) AS drafting)
    SELECT free.*
    FROM @crate::part_fragments::PaneFileRows(
        keys: (SELECT * FROM drafting)) AS free
    ORDER BY free.unplayed_position
"#
);

// The images of the candidate's folder, in the folder's order, for the
// candidate the list lists, whether it holds a draft or this device imported a
// release from it.
coven::read!(
    PaneImages(key: Option<bae_import_base::CandidateKey>),
    r#"
    WITH listed(candidate_key) AS (
        SELECT listed.listed_pane_key
        FROM @crate::pane_read::PaneListed(
            keys: (SELECT :key AS candidate_key)) AS listed)
    SELECT image.*
    FROM listed
    JOIN @bae_import_tables::folder_scans::row_fragments::CandidateFiles AS image
        ON image.candidate_key = listed.candidate_key
    WHERE image.role = 'artwork'
    ORDER BY image.position
"#
);

#[cfg(any(test, feature = "test-utils"))]
coven::read!(
    PaneFiledAlbum(key: Option<bae_import_base::CandidateKey>),
    r#"
    SELECT album.*
    FROM @crate::pane_read::DraftLibraryAlbum(
        keys: (SELECT :key AS candidate_key)) AS album
"#
);

#[cfg(any(test, feature = "test-utils"))]
coven::read!(
    PaneLeftOut(key: Option<bae_import_base::CandidateKey>),
    r#"
    SELECT unread.*
    FROM @crate::pane_read::DraftLeftOutFiles(
        keys: (SELECT :key AS candidate_key)) AS unread
    ORDER BY unread.position
"#
);
