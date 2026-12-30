//! What a row of the import list holds past its placement, as fragments over
//! the row of the placement that lists it: the commands it offers, what its
//! release's other tables hold, and the header of its group. Each is one JSON
//! document, which `row_columns` decodes.

// The commands the release the placement row lists offers, one flag per
// command, `1` when the release offers it. They are decided from the
// placement row and what is running for the release, so every surface offers
// the same commands.
//
// While an import runs for the release, the release offers only Cancel, not
// even Skip. Once the import starts writing the release, it offers nothing,
// because the write finishes whatever the person asks. While an identify run
// is in progress, the release offers only Cancel and Skip, and Import once
// the run reads its pick, until the person asks for the import. Import is not
// offered either once it was asked while the cover of the pick is fetched.
// Identifying
// again after a finished answer would fail the same way, so bae does not
// offer it, and the list shows a stored lookup unchanged, so only a release
// with no stored lookup offers Identify. Regrouping comes before any of that:
// a release that is imported, or has an import running for it, offers neither
// Separate nor Combine; any other release, one being identified included,
// since either command ends its identification, offers Separate when a
// grouping reads it, even one that cannot be worked on as it stands, and
// Combine when the person can act on it. Every release offers to reveal its
// folders.
coven::fragment!(
    ListedActions on import_list_placement { actions: String },
    r#"
    SELECT json_object(
        'can_Import', COALESCE((@parent.item = 'candidate' AND @parent.actionable AND
            NOT (st.import_step IS NOT NULL) AND @parent.tab = 'pending' AND
            ((COALESCE(st.identification IN ('queued', 'running', 'finalizing',
            'reading_pick'), 0) AND st.identification = 'reading_pick' AND NOT
            st.import_asked) OR (NOT COALESCE(st.identification IN ('queued', 'running',
            'finalizing', 'reading_pick'), 0) AND @parent.draft_valid AND NOT EXISTS (
                SELECT 1
                FROM @bae_import_tables::import_state::pick_cover_rows::PickCoverImportAsked
                    AS asked
                JOIN @bae_import_tables::folder_scans::row_fragments::ScanContent AS scan
                    ON scan.content_hash = asked.asked_hash
                WHERE scan.candidate_key = @parent.key)))), 0),
        'can_CancelImport', COALESCE((@parent.item = 'candidate' AND @parent.actionable
            AND st.import_step IN ('queued', 'validating_source_files',
            'reading_files', 'measuring_loudness')), 0),
        'can_Identify', COALESCE((@parent.item = 'candidate' AND @parent.actionable AND
            NOT (st.import_step IS NOT NULL) AND @parent.tab = 'pending' AND NOT
            COALESCE(st.identification IN ('queued', 'running', 'finalizing',
            'reading_pick'), 0) AND @parent.lookup IS NULL AND
            COALESCE(st.identification <> 'inapplicable', 1)), 0),
        'can_CancelIdentification', COALESCE((@parent.item = 'candidate' AND
            @parent.actionable AND NOT (st.import_step IS NOT NULL) AND @parent.tab =
            'pending' AND COALESCE(st.identification IN ('queued', 'running',
            'finalizing', 'reading_pick'), 0)), 0),
        'can_RetryIdentification', COALESCE((@parent.item = 'candidate' AND
            @parent.actionable AND NOT (st.import_step IS NOT NULL) AND @parent.tab =
            'pending' AND NOT COALESCE(st.identification IN ('queued', 'running',
            'finalizing', 'reading_pick'), 0) AND (@parent.lookup = 'failed' OR
            st.identification = 'not_written')), 0),
        'can_ResetToFileMetadata', COALESCE((@parent.item = 'candidate' AND
            @parent.actionable AND NOT (st.import_step IS NOT NULL) AND @parent.tab =
            'pending' AND NOT COALESCE(st.identification IN ('queued', 'running',
            'finalizing', 'reading_pick'), 0)), 0),
        'can_ClearMetadata', COALESCE((@parent.item = 'candidate' AND
            @parent.actionable AND NOT (st.import_step IS NOT NULL) AND @parent.tab =
            'pending' AND NOT COALESCE(st.identification IN ('queued', 'running',
            'finalizing', 'reading_pick'), 0)), 0),
        'can_Combine', COALESCE((@parent.item = 'candidate' AND NOT (@parent.tab =
            'done' OR st.import_step IS NOT NULL) AND NOT @parent.separable AND
            @parent.actionable), 0),
        'can_Separate', COALESCE((@parent.item = 'candidate' AND NOT (@parent.tab =
            'done' OR st.import_step IS NOT NULL) AND @parent.separable), 0),
        'can_Skip', COALESCE((@parent.item = 'candidate' AND @parent.actionable AND NOT
            (st.import_step IS NOT NULL) AND @parent.tab = 'pending' AND NOT
            @parent.import_failed), 0),
        'can_Restore', COALESCE((@parent.item = 'candidate' AND @parent.actionable AND
            NOT (st.import_step IS NOT NULL) AND @parent.tab = 'skipped'), 0),
        'can_RevealFolder', COALESCE((@parent.item = 'candidate'), 0)) AS actions
    FROM (SELECT 1) AS one
    LEFT JOIN @bae_import_tables::import_state::listed_fragments::ListedStanding AS st
        ON st.standing_candidate = @parent.key
"#
);

// What the row of a release shows past its placement, read by the release's
// key from each table that holds a part of it: its scan, why a grouping
// holds it back, its last import's failure and what is running for it, and
// then either, for a release this device imported, the library release's
// album, cover, catalog records and upload, or its draft's provenance, link
// and chosen cover with the versions of the files the cover reads. A part
// whose row is missing is JSON null.
coven::fragment!(
    ListedRow on import_list_placement { listed_row: String },
    r#"
    SELECT json_object(
        'name', scan.listed_name,
        'block', json_array(block.blocked, block.blocked_subject, block.blocked_holder),
        'failure', iif(failure.failed_hash IS NULL, NULL,
            json_array(failure.failed_error, failure.failed_category)),
        'facts', json_array(st.identification, st.import_asked, st.save_failure_error,
            st.import_step),
        'musicbrainz_wait', COALESCE(st.musicbrainz_wait, 0),
        'invalid', iif(scan.listed_invalid_reason IS NULL, NULL, json_object(
            'folder', hex(scan.listed_folder),
            'separable', scan.listed_grouping_key IS NOT NULL,
            'reason', scan.listed_invalid_reason,
            'file_name', scan.listed_invalid_file_name,
            'damaged_audio', scan.listed_damaged_audio,
            'audio_bits', scan.listed_audio_bits,
            'tags', json(scan.listed_invalid_tags),
            'cover', json(scan.listed_invalid_cover))),
        'imported', iif(origin.origin_release_id IS NULL, NULL, json_object(
            'release_id', origin.origin_release_id,
            'album_id', released.album_id,
            'cover', library_cover.version,
            'records', json(library_records.records),
            'records_kind', library_records.records_kind,
            'upload', iif(storage.release_id IS NULL, NULL,
                json_array(storage.waiting_files, storage.sending_files)))),
        'provenance', iif(provenance.provenance_hash IS NULL, NULL, json_array(
            provenance.provenance_kind, provenance.provenance_source,
            provenance.provenance_release_id)),
        'link', iif(link.link_hash IS NULL, NULL, json_object(
            'content_hash', link.link_hash,
            'kind', link.link_kind,
            'source', link.link_source,
            'release_id', link.link_release_id,
            'partners', link.link_partners,
            'albums', link.link_albums,
            'records', link.link_records)),
        'cover', iif(cover.cover_hash IS NULL, NULL, json_object(
            'kind', cover.cover_kind,
            'file_id', cover.cover_file_id,
            'embedded_hash', cover.cover_embedded_hash,
            'url', cover.cover_url,
            'source', cover.cover_source,
            'copies', cover.cover_copies,
            'local', json_array(hex(local.file_path), local.file_size, local.file_modified),
            'embedded_held', iif(embedded.picture_hash IS NULL, json('false'), json('true'))))) AS listed_row
    FROM (SELECT 1) AS one
    LEFT JOIN @bae_import_tables::folder_scans::listed_fragments::ListedScan AS scan
        ON scan.listed_root = @parent.watched_folder_path AND scan.listed_key = @parent.key
    LEFT JOIN @bae_import_tables::release_groupings::row_fragments::ListedBlock AS block
        ON block.block_key = scan.listed_grouping_key
    LEFT JOIN @bae_import_tables::import_state::listed_fragments::ListedState AS state
        ON state.state_hash = scan.listed_content_hash
       AND state.state_revision = scan.listed_revision
    LEFT JOIN @bae_import_tables::import_origin::fragments::ReleaseOrigin AS origin
        ON origin.origin_hash = scan.listed_content_hash
    LEFT JOIN @bae_records::records::fragments::ReleaseAlbum AS released
        ON released.release_id = origin.origin_release_id
    LEFT JOIN @bae_records::records::files::CoverVersion AS library_cover
        ON library_cover.id = origin.origin_release_id
    LEFT JOIN @bae_records::records::fragments::ReleaseRecords AS library_records
        ON library_records.records_release_id = origin.origin_release_id
    LEFT JOIN @bae_records::release_storage::ReleaseStorage AS storage
        ON storage.release_id = origin.origin_release_id AND storage.queued_count > 0
    LEFT JOIN @bae_import_tables::import_state::listed_fragments::ListedFailure AS failure
        ON failure.failed_hash = scan.listed_content_hash
    LEFT JOIN @bae_import_tables::import_state::listed_fragments::ListedStanding AS st
        ON st.standing_candidate = @parent.key
    LEFT JOIN @bae_import_tables::import_state::listed_fragments::ListedProvenance AS provenance
        ON provenance.provenance_hash = state.state_hash AND origin.origin_release_id IS NULL
    LEFT JOIN @bae_import_tables::import_state::listed_fragments::ListedLink AS link
        ON link.link_hash = state.state_hash AND origin.origin_release_id IS NULL
    LEFT JOIN @bae_import_tables::import_state::listed_fragments::ListedCover AS cover
        ON cover.cover_hash = state.state_hash AND origin.origin_release_id IS NULL
    LEFT JOIN @bae_import_tables::folder_scans::listed_fragments::ListedFile AS local
        ON cover.cover_kind = 'local'
       AND local.file_root = scan.listed_root AND local.file_candidate = scan.listed_key
       AND local.file_name = cover.cover_file_id
    LEFT JOIN @bae_import_tables::folder_scans::listed_fragments::ListedEmbeddedPicture AS embedded
        ON cover.cover_kind = 'embedded'
       AND embedded.picture_root = scan.listed_root
       AND embedded.picture_candidate = scan.listed_key
       AND embedded.picture_hash = cover.cover_embedded_hash
"#
);

// The groups `folded` names, each a JSON array of its watched folder's path
// and its folder in hex, as the placement holds them.
coven::fragment!(
    NamedGroups(folded: String) {
        named_root: sql,
        named_folder: sql
    },
    r#"
    SELECT unhex(json_extract(named.value, '$[0]')) AS named_root,
        unhex(json_extract(named.value, '$[1]')) AS named_folder
    FROM json_each(:folded) AS named
"#
);

// Whether the list folds the group of the placement row shut: the group is one
// of those `folded` names, each a JSON array of its watched folder's path and
// its folder in hex, or, when `folds_only` is false, `folded` names the groups
// left open and the group is none of them.
coven::fragment!(
    Folded(folds_only: bool, folded: String) on import_list_placement { folded: sql },
    r#"
    SELECT ((@parent.watched_folder_path, @parent.group_folder) IN (
                SELECT named.named_root, named.named_folder
                FROM @crate::row_fragments::NamedGroups(folded: :folded)
                    AS named)) = :folds_only AS folded
"#
);

// The releases the list folds away: those in a group [`Folded`] says is
// folded. A read finds one by its entry.
coven::fragment!(
    FoldedReleases(folds_only: bool, folded: String) { folded_entry: sql },
    r#"
    SELECT member.entry AS folded_entry
    FROM import_list_placement AS member
    WHERE member.item <> 'group'
      AND member.group_folder IS NOT NULL
      AND @crate::row_fragments::Folded(
          folds_only: :folds_only, folded: :folded, parent: member)
"#
);

// The releases the filters keep: Found's filter entry `filter`, when the list
// narrows to one, and the shown text matching the pattern of `filter_text`,
// when the list searches.
coven::fragment!(
    KeptReleases(filter: Option<String>, filter_text: Option<String>) {
        kept_entry: sql,
        kept_group: sql,
        kept_root: sql
    },
    r#"
    SELECT kept.entry AS kept_entry, kept.watched_folder_path AS kept_root,
        kept.group_folder AS kept_group
    FROM import_list_placement AS kept
    WHERE kept.item <> 'group'
      AND (:filter IS NULL OR kept.pending_entry = :filter)
      AND (:filter_text IS NULL
           OR kept.filter_title GLOB bae_search_pattern(:filter_text)
           OR kept.filter_people GLOB bae_search_pattern(:filter_text))
"#
);

// Whether the filters keep something of the placement row: a release they
// keep, and a group's header while its group holds a release they keep. With
// nothing narrowing the list, every row.
coven::fragment!(
    Kept(filter: Option<String>, filter_text: Option<String>)
        on import_list_placement { kept: sql },
    r#"
    SELECT CASE
        WHEN :filter IS NULL AND :filter_text IS NULL THEN 1
        WHEN @parent.item = 'group' THEN EXISTS (
            SELECT 1
            FROM @crate::row_fragments::KeptReleases(
                filter: :filter, filter_text: :filter_text) AS member
            WHERE member.kept_root = @parent.watched_folder_path
              AND member.kept_group = @parent.key)
        ELSE EXISTS (
            SELECT 1
            FROM @crate::row_fragments::KeptReleases(
                filter: :filter, filter_text: :filter_text) AS own
            WHERE own.kept_entry = @parent.entry)
    END AS kept
"#
);

// The header the placement row shows, as a JSON object: its own for a header,
// its group's for a member, and JSON null for a release in no group. Its count is the group's
// members that the filter entry keeps, read from the group counts kept beside
// the placement, so a header walks none of its members; while the list
// searches, it counts the matching releases instead. It offers to read its
// folder as one release as its placement row says, and not while an import
// runs for a release at or below the folder, or for a combination that takes
// one in, which that decision refuses.
coven::fragment!(
    ListedHeader(
        filter: Option<String>, filter_text: Option<String>, folds_only: bool, folded: String
    ) on import_list_placement { listed_header: String },
    r#"
    SELECT iif(header.key IS NULL, 'null', json_object(
        'root', hex(header.watched_folder_path),
        'folder', hex(header.key),
        'name', header.group_name,
        'folded', @crate::row_fragments::Folded(
            folds_only: :folds_only, folded: :folded, parent: header),
        'entries', CASE WHEN :filter_text IS NULL
            THEN (SELECT COALESCE(SUM(counted.count ORDER BY counted.pending_entry), 0)
                  FROM import_list_group_count AS counted
                  WHERE counted.watched_folder_path = header.watched_folder_path
                    AND counted.group_folder = header.key
                    AND (:filter IS NULL OR counted.pending_entry = :filter))
            ELSE (SELECT count(*)
                  FROM @crate::row_fragments::KeptReleases(
                      filter: :filter, filter_text: :filter_text) AS matching
                  WHERE matching.kept_root = header.watched_folder_path
                    AND matching.kept_group = header.key) END,
        'combinable', header.combinable AND NOT EXISTS (
            SELECT 1
            FROM @bae_import_tables::import_state::listed_fragments::ListedStanding AS busy
            JOIN import_list_placement AS importing
                ON importing.watched_folder_path = header.watched_folder_path
               AND importing.item = 'candidate' AND importing.key = busy.standing_candidate
            WHERE busy.import_step IS NOT NULL
              AND (importing.folder = header.key
                   OR (importing.folder > CAST(header.key || X'2F' AS BLOB)
                       AND importing.folder < CAST(header.key || X'30' AS BLOB))))
            AND NOT EXISTS (
            SELECT 1
            FROM @bae_import_tables::import_state::listed_fragments::ListedStanding AS busy
            JOIN @bae_import_tables::release_groupings::HeldGroupingMembers AS taken
                ON taken.grouping_key = busy.standing_candidate
            WHERE busy.import_step IS NOT NULL
              AND (taken.member_folder
                       = bae_folder_below(header.watched_folder_path, header.key)
                   OR (taken.member_folder > CAST(
                           bae_folder_below(header.watched_folder_path, header.key)
                           || X'2F' AS BLOB)
                       AND taken.member_folder < CAST(
                           bae_folder_below(header.watched_folder_path, header.key)
                           || X'30' AS BLOB)))))) AS listed_header
    FROM (SELECT 1) AS one
    LEFT JOIN import_list_placement AS header
        ON header.watched_folder_path = @parent.watched_folder_path
       AND header.item = 'group'
       AND header.key = CASE @parent.item WHEN 'group' THEN @parent.key
                                          ELSE @parent.group_folder END
"#
);
