//! The releases bae is identifying, in a list order.

// The releases whose identification is queued, running or having its answer
// written, each with its place among them in the list `list_order` names:
// Found's first, then Imported's, then the rest, every tab's rows unfiltered
// and no group folded. The one arm that `list_order` names reads a row. The
// arms start at what is running, so they number those releases alone.
coven::fragment!(
    IdentifyingReleases(list_order: String) { release_key: sql, identifying_position: sql },
    r#"
    SELECT p.key AS release_key,
        row_number() OVER (ORDER BY CASE p.tab WHEN 'pending' THEN 0 WHEN 'done' THEN 1 ELSE 2 END,
            u.sort_queued, u.sort_queue, u.sort_undated, u.sort_newest, u.root_position,
            u.watched_folder_path, u.path_text, u.entry, p.sort_member, p.sort_undated,
            p.sort_newest, p.path_text, p.key, p.entry) - 1 AS identifying_position
    FROM @bae_import_tables::import_state::listed_fragments::ListedStanding AS st
    CROSS JOIN import_list_placement AS p ON p.key = st.standing_candidate AND p.item = 'candidate'
    CROSS JOIN import_list_placement AS u ON u.entry = p.unit_entry
    WHERE st.identification IN ('queued', 'running', 'finalizing', 'reading_pick')
      AND :list_order = 'newest_first'
    UNION ALL
    SELECT p.key AS release_key,
        row_number() OVER (ORDER BY CASE p.tab WHEN 'pending' THEN 0 WHEN 'done' THEN 1 ELSE 2 END,
            u.sort_queued, u.sort_queue, u.sort_undated, u.sort_oldest, u.root_position,
            u.watched_folder_path, u.path_text, u.entry, p.sort_member, p.sort_undated,
            p.sort_oldest, p.path_text, p.key, p.entry) - 1 AS identifying_position
    FROM @bae_import_tables::import_state::listed_fragments::ListedStanding AS st
    CROSS JOIN import_list_placement AS p ON p.key = st.standing_candidate AND p.item = 'candidate'
    CROSS JOIN import_list_placement AS u ON u.entry = p.unit_entry
    WHERE st.identification IN ('queued', 'running', 'finalizing', 'reading_pick')
      AND :list_order = 'oldest_first'
    UNION ALL
    SELECT p.key AS release_key,
        row_number() OVER (ORDER BY CASE p.tab WHEN 'pending' THEN 0 WHEN 'done' THEN 1 ELSE 2 END,
            u.sort_queued, u.sort_queue, u.root_position, u.watched_folder_path,
            u.path_text, u.entry, p.sort_member, p.path_text, p.key, p.entry) - 1
            AS identifying_position
    FROM @bae_import_tables::import_state::listed_fragments::ListedStanding AS st
    CROSS JOIN import_list_placement AS p ON p.key = st.standing_candidate AND p.item = 'candidate'
    CROSS JOIN import_list_placement AS u ON u.entry = p.unit_entry
    WHERE st.identification IN ('queued', 'running', 'finalizing', 'reading_pick')
      AND :list_order = 'path_ascending'
    UNION ALL
    SELECT p.key AS release_key,
        row_number() OVER (ORDER BY CASE p.tab WHEN 'pending' THEN 0 WHEN 'done' THEN 1 ELSE 2 END,
            u.sort_queued_back DESC, u.sort_queue_back DESC, u.root_position DESC,
            u.watched_folder_path DESC, u.path_text DESC, u.entry DESC,
            p.sort_header DESC, p.path_text DESC, p.key DESC, p.entry DESC) - 1
            AS identifying_position
    FROM @bae_import_tables::import_state::listed_fragments::ListedStanding AS st
    CROSS JOIN import_list_placement AS p ON p.key = st.standing_candidate AND p.item = 'candidate'
    CROSS JOIN import_list_placement AS u ON u.entry = p.unit_entry
    WHERE st.identification IN ('queued', 'running', 'finalizing', 'reading_pick')
      AND :list_order = 'path_descending'
"#
);
