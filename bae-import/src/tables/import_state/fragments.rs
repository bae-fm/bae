//! What the candidate state offers the candidate pane: what is running for the candidate, the evidence in its files, its draft and cover, its failures, and the records and album its draft links to.

coven::fragment!(
    Standing with keys(candidate_key TEXT) {
        standing_key: crate::CandidateKey,
        identification: Option<String>,
        standing_content_hash: Option<String>,
        standing_file_edit_revision: Option<i64>,
        admission: Option<String>,
        identify_run: Option<i64>,
        import_asked: Option<bool>,
        save_failure_error: Option<String>,
        import_step: Option<String>,
        import_id: Option<String>
    },
    r#"
    SELECT standing.candidate_key AS standing_key, standing.identification,
        standing.content_hash AS standing_content_hash,
        standing.file_edit_revision AS standing_file_edit_revision, standing.admission,
        standing.identify_run, standing.import_asked, standing.save_failure_error,
        standing.import_step, standing.import_id
    FROM keys
    JOIN import_candidate_standing AS standing ON standing.candidate_key = keys.candidate_key
"#);

// The values each scanned candidate of `keys` read from its files that name
// the file they came from: its disc IDs, then its barcodes.
coven::fragment!(
    FileEvidence with keys(candidate_key BLOB) {
        file_evidence_key: crate::CandidateKey,
        file_evidence: String
    },
    r#"
    SELECT scan.candidate_key AS file_evidence_key,
           COALESCE(
               (SELECT json_group_array(json_object(
                           'list', listed.list, 'value', listed.value,
                           'origin_path', listed.origin_path)
                           ORDER BY listed.list = 'barcode', listed.position)
                FROM import_candidate_signal_value AS listed
                WHERE listed.signals_id = (
                          SELECT signals.signals_id
                          FROM import_candidate_signals AS signals
                          WHERE signals.content_hash = owner.content_hash)
                  AND listed.list IN ('disc_id', 'barcode')
                  AND listed.origin_path IS NOT NULL),
               '[]') AS file_evidence
    FROM keys
    JOIN @crate::tables::folder_scans::row_fragments::ScanContent AS scan
        ON scan.candidate_key = keys.candidate_key
    LEFT JOIN @crate::tables::import_state::current_owner::CurrentOwner(keys: (SELECT * FROM keys)) AS owner
        ON owner.owner_key = scan.candidate_key
"#);

// Which library albums hold the pressing each scanned candidate of `keys`
// links its draft to; no row for a candidate whose draft links no pressing.
// Each link is checked once, numbered by its row.
coven::fragment!(
    PickedLibraryStatus with keys(candidate_key BLOB) {
        picked_status_key: crate::CandidateKey,
        picked_status_release_id: Option<String>,
        picked_status_albums: Option<String>
    },
    r#"
    WITH linked(candidate_key, position, release_id, source, source_group_id) AS (
        SELECT scan.candidate_key, link.rowid, link.release_id, link.source,
               @crate::tables::source_releases::row_fragments::LinkedAlbumGroup(parent: link)
        FROM keys
        JOIN @crate::tables::folder_scans::row_fragments::ScanContent AS scan
            ON scan.candidate_key = keys.candidate_key
        JOIN import_candidate_release_link AS link
            ON link.content_hash = scan.content_hash AND link.kind = 'pressing')
    SELECT linked.candidate_key AS picked_status_key,
           found.release_id AS picked_status_release_id, found.albums AS picked_status_albums
    FROM linked
    JOIN @bae_records::records::fragments::LibraryStatusRows(checks: (
        SELECT DISTINCT position, release_id, source, source_group_id FROM linked)) AS found
        ON found.position = linked.position
"#);

coven::fragment!(
    CandidateAlbum with keys(candidate_key BLOB) {
        candidate_album_key: crate::CandidateKey,
        candidate_album_kind: String
    },
    r#"
    WITH pick AS (
        SELECT keys.candidate_key, scan.content_hash,
               CASE WHEN pick.pick_hash IS NULL THEN 'records'
                    WHEN pick.picked_album_id IS NULL THEN 'new'
                    ELSE 'album' END AS pick,
               pick.picked_album_id AS album_id
        FROM keys
        LEFT JOIN @crate::tables::folder_scans::row_fragments::ScanContent AS scan
               ON scan.candidate_key = keys.candidate_key
        LEFT JOIN @crate::tables::import_state::album_pick_rows::AlbumPickRow AS pick
               ON pick.pick_hash = scan.content_hash),
    named(candidate_key, album_id) AS (
        SELECT named.owner, named.album_id
        FROM @bae_records::records::fragments::AlbumRecordsNames(
            records: (
                SELECT pick.candidate_key, claimed.position, claimed.catalog, claimed.kind,
                       claimed.key, claimed.album
                FROM pick
                JOIN import_candidate_claimed_record AS claimed
                    ON claimed.content_hash = pick.content_hash
                WHERE pick.pick = 'records'),
            excluding: (SELECT NULL WHERE 0)) AS named),
    choice(candidate_key, kind, album_id) AS (
        SELECT pick.candidate_key, pick.pick, pick.album_id FROM pick WHERE pick.pick <> 'records'
        UNION ALL
        SELECT named.candidate_key, 'named', named.album_id FROM named)
    SELECT keys.candidate_key AS candidate_album_key,
           COALESCE(choice.kind, 'none') AS candidate_album_kind, album.*
    FROM keys
    LEFT JOIN choice ON choice.candidate_key = keys.candidate_key
    LEFT JOIN @bae_records::records::fragments::LibraryAlbum AS album
           ON album.album_id = choice.album_id
"#);

coven::fragment!(
    DraftRows with candidate(content_hash TEXT) {
        draft_hash: String,
        album_title: String,
        album_year: String,
        year: String,
        country: Option<String>,
        region: Option<String>,
        media: String,
        status: Option<String>,
        packaging: Option<String>,
        discogs_details: String,
        labels: String,
        barcodes: String,
        album_assignments: String,
        mediums: String,
        tracks: String,
        release_roles: String,
        works: String,
        draft_parts: String
    },
    r#"
    WITH statement(draft_hash, album_title, album_year, year, country, region, media, status, packaging, discogs_details, labels, barcodes, album_assignments, mediums, tracks, release_roles, works, draft_parts) AS (
            SELECT edit.content_hash, album_title, album_year, year, country, region, media, status,
                packaging, discogs_details,(
            SELECT json_group_array(json_object('name', label.name, 'catalog_number',
                label.catalog_number, 'musicbrainz_label_id', label.musicbrainz_label_id,
                'discogs_label_id', label.discogs_label_id) ORDER BY label.position)
            FROM import_candidate_edit_label AS label
            WHERE label.content_hash = edit.content_hash
            ) AS labels,(
            SELECT json_group_array(barcode.barcode ORDER BY barcode.position)
            FROM import_candidate_edit_barcode AS barcode
            WHERE barcode.content_hash = edit.content_hash
            ) AS barcodes,(
            SELECT json_group_array(json_object('kind', assignment.assignment_kind, 'person_id',
                assignment.person_id, 'name', CASE assignment.assignment_kind WHEN 'picked' THEN
                picked.name WHEN 'credit' THEN assignment.name END, 'sort_name', CASE
                assignment.assignment_kind WHEN 'picked' THEN picked.sort_name WHEN 'credit'
                THEN assignment.sort_name END, 'musicbrainz_artist_id', CASE
                assignment.assignment_kind WHEN 'picked' THEN picked.musicbrainz_artist_id WHEN
                'credit' THEN assignment.musicbrainz_artist_id END, 'discogs_artist_id', CASE
                assignment.assignment_kind WHEN 'picked' THEN picked.discogs_artist_id WHEN
                'credit' THEN assignment.discogs_artist_id END, 'credit_key',
                picked_credit.name_key, 'credit_name', picked_credit.name, 'credited_as',
                assignment.credited_as, 'join_phrase', assignment.join_phrase) ORDER BY
                assignment.position)
            FROM import_candidate_album_person_assignment AS assignment
            LEFT JOIN @bae_records::records::spread_fragments::PersonRow AS picked ON
                picked.person_id = assignment.person_id
            LEFT JOIN @bae_records::records::spread_fragments::PersonCreditName AS picked_credit
                ON picked_credit.person_id = assignment.person_id AND picked_credit.name_key =
                assignment.credit_key
            WHERE assignment.content_hash = edit.content_hash
            ) AS album_assignments,(
            SELECT json_group_array(json_object('carrier', medium.medium, 'sides',
                medium.side_count) ORDER BY medium.position)
            FROM import_candidate_medium AS medium
            WHERE medium.content_hash = edit.content_hash
            ) AS mediums,(
                SELECT json_group_array(
                    json(@crate::tables::import_state::row_fragments::DraftTrackRecord(
                        parent: track))
                    ORDER BY track.position)
            FROM import_candidate_track AS track
            WHERE track.content_hash = edit.content_hash
            ) AS tracks,(
            SELECT json_group_array(json_object('name', role.name, 'sort_name', role.sort_name,
                'musicbrainz_artist_id', role.musicbrainz_artist_id, 'discogs_artist_id',
                role.discogs_artist_id, 'credited_as', role.credited_as, 'source', role.source,
                'role', role.role, 'role_words', role.role_words, 'qualifiers', role.qualifiers)
                ORDER BY role.position)
            FROM import_candidate_release_role AS role
            WHERE role.content_hash = edit.content_hash
            ) AS release_roles,(
                SELECT json_group_array(json_object('musicbrainz_work_id',
                    work.musicbrainz_work_id, 'title', work.title, 'disambiguation',
                    work.disambiguation, 'work_type', work.work_type, 'credits', json((
                SELECT json_group_array(json_object('name', credit.name, 'sort_name',
                    credit.sort_name, 'musicbrainz_artist_id', credit.musicbrainz_artist_id,
                    'discogs_artist_id', credit.discogs_artist_id, 'credited_as',
                    credit.credited_as, 'role', credit.role, 'role_words', credit.role_words,
                    'qualifiers', credit.qualifiers) ORDER BY credit.position)
                FROM import_candidate_work_credit AS credit
                WHERE credit.content_hash = work.content_hash AND credit.musicbrainz_work_id =
                    work.musicbrainz_work_id
            ))) ORDER BY work.position)
            FROM import_candidate_work AS work
            WHERE work.content_hash = edit.content_hash
            ) AS works,(
            SELECT json_group_array(json_object('parent', part.parent_work_id, 'child',
                part.child_work_id) ORDER BY part.position)
            FROM import_candidate_work_part AS part
            WHERE part.content_hash = edit.content_hash
        ) AS parts
        FROM import_candidate_edit AS edit
            WHERE edit.content_hash IN (
            SELECT content_hash
            FROM candidate
        )
    )
    SELECT draft_hash, album_title, album_year, year, country, region, media, status, packaging, discogs_details, labels, barcodes, album_assignments, mediums, tracks, release_roles, works, draft_parts
    FROM statement
"#);

coven::fragment!(
    DraftFlags with keys(candidate_key BLOB) {
        draft_flags_key: crate::CandidateKey,
        draft_blank: bool,
        draft_valid: bool
    },
    r#"
    SELECT scan.candidate_key AS draft_flags_key, edit.draft_blank, edit.draft_valid
    FROM keys
    JOIN @crate::tables::folder_scans::row_fragments::ScanContent AS scan
        ON scan.candidate_key = keys.candidate_key
    JOIN import_candidate_edit AS edit ON edit.content_hash = scan.content_hash
"#);

coven::fragment!(
    Failure with keys(candidate_key BLOB) {
        failure_key: crate::CandidateKey,
        failure_error: String,
        failed_at: String
    },
    r#"
    SELECT scan.candidate_key AS failure_key, failure.error AS failure_error, failure.failed_at
    FROM keys
    JOIN @crate::tables::folder_scans::row_fragments::ScanContent AS scan
        ON scan.candidate_key = keys.candidate_key
    JOIN import_candidate_failure AS failure ON failure.content_hash = scan.content_hash
"#);

coven::fragment!(
    PaneFailure with keys(candidate_key BLOB) {
        pane_failure_key: crate::CandidateKey,
        pane_failure_command: String,
        pane_failure_category: String,
        pane_failure_detail: String
    },
    r#"
    SELECT scan.candidate_key AS pane_failure_key, failure.command AS pane_failure_command, failure.category AS pane_failure_category,
        failure.detail AS pane_failure_detail
    FROM keys
    JOIN @crate::tables::folder_scans::row_fragments::ScanContent AS scan
        ON scan.candidate_key = keys.candidate_key
    JOIN import_candidate_pane_failure AS failure ON failure.content_hash = scan.content_hash
"#);

// The records each scanned candidate of `keys` claims for its draft, as a JSON
// array; empty while the candidate has no current state.
coven::fragment!(
    ClaimedRecords with keys(candidate_key BLOB) {
        claimed_key: crate::CandidateKey,
        claimed_records: Option<String>
    },
    r#"
    SELECT scan.candidate_key AS claimed_key, (
            SELECT CASE WHEN owner.owner_key IS NOT NULL THEN (
            SELECT json_group_array(json_object('catalog', claimed.catalog, 'kind',
                claimed.kind, 'key', claimed.key, 'album', claimed.album) ORDER BY
                claimed.position)
            FROM import_candidate_claimed_record AS claimed
                WHERE claimed.content_hash = scan.content_hash
        ) ELSE '[]' END
    ) AS claimed_records
    FROM keys
    JOIN @crate::tables::folder_scans::row_fragments::ScanContent AS scan
        ON scan.candidate_key = keys.candidate_key
    LEFT JOIN @crate::tables::import_state::current_owner::CurrentOwner(keys: (SELECT * FROM keys)) AS owner
        ON owner.owner_key = scan.candidate_key
"#);

coven::fragment!(
    CoverChoice with keys(candidate_key BLOB) {
        cover_choice_key: crate::CandidateKey,
        cover_row: String,
        cover_kind: String,
        cover_file_id: Option<String>,
        cover_embedded_hash: Option<String>,
        cover_url: Option<String>,
        cover_source: Option<String>,
        cover_copies: String,
        cover_local_path: Option<Vec<u8>>,
        cover_local_size: Option<i64>,
        cover_local_modified: Option<i64>,
        cover_embedded_held: bool
    },
    r#"
    WITH chosen(candidate_key, content_hash) AS (
        SELECT keys.candidate_key, (
            SELECT c.content_hash
            FROM @crate::tables::folder_scans::row_fragments::ScanContent AS c
            JOIN import_candidate_cover AS cover ON cover.content_hash = c.content_hash
            WHERE c.candidate_key = keys.candidate_key
            LIMIT 1)
        FROM keys)
    SELECT chosen.candidate_key AS cover_choice_key, cover.content_hash AS cover_row,
        cover.kind AS cover_kind, cover.file_id AS cover_file_id,
        cover.embedded_hash AS cover_embedded_hash, cover.url AS cover_url,
        cover.source AS cover_source, (
            SELECT json_group_array(json_object('url', copy.url, 'max_edge', copy.max_edge)
                ORDER BY copy.max_edge)
            FROM import_candidate_cover_copy AS copy
            WHERE copy.content_hash = cover.content_hash AND copy.image_url = cover.url
        ) AS cover_copies, cover_local.absolute_path AS cover_local_path, cover_local.size AS
        cover_local_size, cover_local.modified_at_ns AS cover_local_modified,
        cover_picture.hash IS NOT NULL AS cover_embedded_held
    FROM chosen
    JOIN import_candidate_cover AS cover ON cover.content_hash = chosen.content_hash
    LEFT JOIN @crate::tables::folder_scans::row_fragments::CandidateFiles AS cover_local
        ON cover_local.candidate_key = chosen.candidate_key AND cover.kind = 'local'
        AND cover_local.relative_path = cover.file_id
    LEFT JOIN @crate::tables::folder_scans::row_fragments::CandidateEmbeddedPictures AS cover_picture
        ON cover_picture.candidate_key = chosen.candidate_key AND cover.kind = 'embedded'
        AND cover_picture.hash = cover.embedded_hash
"#);

// The verdict the stored state of each candidate of `keys` holds, as far as
// the pane's head decides from it: whether the tables hold one, and the check
// against the folder a found verdict declined to pick a release for, which is
// `source_tracks_unknown` or `medium_disagrees` with the medium conflict the
// verdict stores. No row for a candidate with no current state.
coven::fragment!(
    VerdictDecision with keys(candidate_key BLOB) {
        decision_key: crate::CandidateKey,
        verdict_stored: bool,
        decision_check: Option<String>,
        decision_medium_conflict: Option<String>
    },
    r#"
    SELECT owner.owner_key AS decision_key, verdict.verdict_id IS NOT NULL AS verdict_stored,
           CASE WHEN verdict.kind = 'found'
                     AND verdict.declined IN ('source_tracks_unknown', 'medium_disagrees')
                THEN verdict.declined END AS decision_check,
           verdict.medium_conflict AS decision_medium_conflict
    FROM @crate::tables::import_state::current_owner::CurrentOwner(keys: (SELECT * FROM keys))
        AS owner
    LEFT JOIN import_candidate_verdict AS verdict ON verdict.content_hash = owner.content_hash
"#);

// Who wrote the draft of each candidate of `keys`, and whether the draft
// records where its values were read from and what the candidate is linked to.
// No row for a candidate with no current state.
coven::fragment!(
    DraftOrigin with keys(candidate_key BLOB) {
        origin_key: crate::CandidateKey,
        draft_author: Option<String>,
        draft_valid: bool,
        has_provenance: bool,
        has_link: bool
    },
    r#"
    SELECT owner.owner_key AS origin_key, edit.author AS draft_author,
           COALESCE(edit.draft_valid, 0) AS draft_valid,
           EXISTS (SELECT 1 FROM import_candidate_draft_provenance AS provenance
                   WHERE provenance.content_hash = owner.content_hash) AS has_provenance,
           EXISTS (SELECT 1 FROM import_candidate_release_link AS link
                   WHERE link.content_hash = owner.content_hash) AS has_link
    FROM @crate::tables::import_state::current_owner::CurrentOwner(keys: (SELECT * FROM keys))
        AS owner
    LEFT JOIN import_candidate_edit AS edit ON edit.content_hash = owner.content_hash
"#);

// Where each candidate of `keys` read its draft from; no row for a draft that
// records none.
coven::fragment!(
    DraftProvenance with keys(candidate_key BLOB) {
        provenance_key: crate::CandidateKey,
        provenance_kind: String,
        provenance_source: Option<String>,
        provenance_release_id: Option<String>
    },
    r#"
    SELECT owner.owner_key AS provenance_key, provenance.kind AS provenance_kind,
           provenance.source AS provenance_source, provenance.release_id AS provenance_release_id
    FROM @crate::tables::import_state::current_owner::CurrentOwner(keys: (SELECT * FROM keys))
        AS owner
    JOIN import_candidate_draft_provenance AS provenance
        ON provenance.content_hash = owner.content_hash
"#);

// What each candidate of `keys` is linked to in the catalogs, with the
// pressing's partners and the album's catalogs as JSON arrays; no row for an
// unlinked candidate.
coven::fragment!(
    DraftLink with keys(candidate_key BLOB) {
        link_key: crate::CandidateKey,
        link_kind: String,
        link_source: Option<String>,
        link_release_id: Option<String>,
        link_partners: String,
        link_albums: String
    },
    r#"
    SELECT owner.owner_key AS link_key, link.kind AS link_kind, link.source AS link_source,
           link.release_id AS link_release_id,
           (SELECT json_group_array(json_array(partner.source, partner.release_id)
                                    ORDER BY partner.source)
            FROM import_candidate_release_link_partner AS partner
            WHERE partner.content_hash = link.content_hash) AS link_partners,
           (SELECT json_group_array(json_array(album.catalog, album.album_id)
                                    ORDER BY bae_catalog_rank(album.catalog))
            FROM import_candidate_release_link_album AS album
            WHERE album.content_hash = link.content_hash) AS link_albums
    FROM @crate::tables::import_state::current_owner::CurrentOwner(keys: (SELECT * FROM keys))
        AS owner
    JOIN import_candidate_release_link AS link ON link.content_hash = owner.content_hash
"#);
