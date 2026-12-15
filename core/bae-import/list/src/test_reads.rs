//! Reads and a write of the import list that this domain's tests and the
//! import's tests check it with.

// How many placement rows each tab, item and filter entry holds, by a count
// over the placement.
#[cfg(any(test, feature = "test-utils"))]
coven::read!(
    PlacedCounts { held: i64 },
    r#"
    SELECT placed.tab, placed.item, placed.pending_entry, COUNT(*) AS held
    FROM import_list_placement AS placed
    GROUP BY placed.tab, placed.item, placed.pending_entry
    ORDER BY placed.tab, placed.item, placed.pending_entry
"#
);

// The counts kept beside the placement, in order.
#[cfg(any(test, feature = "test-utils"))]
coven::read!(
    StoredCounts record Vec<PlacementCount> { tab, item, pending_entry, count },
    r#"
    SELECT kept.tab, kept.item, kept.pending_entry, kept.count
    FROM import_list_count AS kept
    ORDER BY kept.tab, kept.item, kept.pending_entry
"#
);

// Each group's members in each filter entry, by a count over the placement,
// in the order of `StoredGroupCounts`.
#[cfg(any(test, feature = "test-utils"))]
coven::read!(
    PlacedGroupCounts { watched: String, group_text: String, held: i64 },
    r#"
    SELECT coven_path_text(placed.watched_folder_path) AS watched,
        coven_path_text(placed.group_folder) AS group_text, placed.pending_entry,
        COUNT(*) AS held
    FROM import_list_placement AS placed
    WHERE placed.item <> 'group' AND placed.group_folder IS NOT NULL
    GROUP BY placed.watched_folder_path, placed.group_folder, placed.pending_entry
    ORDER BY 1, 2, 3
"#
);

// The group counts kept beside the placement, in order.
#[cfg(any(test, feature = "test-utils"))]
coven::read!(
    StoredGroupCounts { watched: String, group_text: String },
    r#"
    SELECT coven_path_text(kept.watched_folder_path) AS watched,
        coven_path_text(kept.group_folder) AS group_text, kept.pending_entry, kept.count
    FROM import_list_group_count AS kept
    ORDER BY 1, 2, 3
"#
);

// Every row of the search index, by its placement row's number.
#[cfg(any(test, feature = "test-utils"))]
coven::read!(
    IndexedText { title: Option<String>, artists: Option<String> },
    r#"
    SELECT indexed.rowid AS entry, indexed.title, indexed.artists
    FROM import_list_search AS indexed
    ORDER BY indexed.rowid
"#
);

// The folded shown text of every placement row that is not a group's header,
// by its number.
#[cfg(any(test, feature = "test-utils"))]
coven::read!(
    PlacedText,
    r#"
    SELECT placed.entry, placed.filter_title, placed.filter_people
    FROM import_list_placement AS placed
    WHERE placed.item <> 'group'
    ORDER BY placed.entry
"#
);

// The folder of each group header that says nothing of whether its folder
// reads as one release.
#[cfg(any(test, feature = "test-utils"))]
coven::read!(
    UnjudgedHeaders { folder: String },
    r#"
    SELECT coven_path_text(header.key) AS folder
    FROM import_list_placement AS header
    WHERE header.item = 'group' AND header.combinable IS NULL
"#
);

// The key of each placement row that does not sort under its group's header.
#[cfg(any(test, feature = "test-utils"))]
coven::read!(
    MisplacedRows { folder: String },
    r#"
    SELECT coven_path_text(placed.key) AS folder
    FROM import_list_placement AS placed
    WHERE placed.unit_entry IS NOT COALESCE((
        SELECT header.entry FROM import_list_placement AS header
        WHERE header.watched_folder_path = placed.watched_folder_path
          AND header.item = 'group' AND header.key = placed.group_folder), placed.entry)
"#
);

// Every placement row as it stands.
#[cfg(test)]
coven::read!(
    EveryPlacement {
        watched: String,
        key_text: String,
        unit_date: Option<i64>,
        display_path: Option<String>,
    },
    r#"
    SELECT coven_path_text(placed.watched_folder_path) AS watched, placed.item,
        coven_path_text(placed.key) AS key_text, placed.root_position, placed.tab,
        placed.pending_state, placed.needs_you_reason, placed.group_name, placed.own_date,
        CASE placed.item WHEN 'group' THEN placed.group_date ELSE placed.own_date END
            AS unit_date,
        iif(placed.folder IS NULL, NULL, placed.path_text) AS display_path,
        placed.shown_title, placed.shown_people
    FROM import_list_placement AS placed
"#
);

// Every row of the placement as `Placement` and `PlacementRow` state it, with its paths as text.
#[cfg(test)]
coven::read!(
    EveryPlacementStated {
        watched: String,
        key_text: String,
        placement_listed_row: Option<String>
    },
    r#"
    SELECT coven_path_text(placed.placement_watched_folder) AS watched,
        placed.placement_kind, coven_path_text(placed.placement_key) AS key_text,
        row.placement_listed_row
    FROM @crate::placement::Placement AS placed
    JOIN @crate::placement::PlacementRow AS row
        ON row.row_key = placed.placement_key
"#
);

// The tab, title and artists of every candidate's placement row.
#[cfg(any(test, feature = "test-utils"))]
coven::read!(
    CandidatePlacements,
    r#"
    SELECT placed.tab, placed.shown_title, placed.shown_people
    FROM import_list_placement AS placed
    WHERE placed.item = 'candidate'
"#
);

/// The tab, title and artists of every candidate's placement row in `db`, as
/// `tab|title|artists`, with `-` for no artists.
#[cfg(any(test, feature = "test-utils"))]
pub async fn candidate_placements(db: &bae_store::Store) -> Vec<String> {
    db.read(|sql| {
        Ok(bae_store::statement_rows(&sql, &CandidatePlacementsParams {})?
            .into_iter()
            .map(|row| {
                format!(
                    "{}|{}|{}",
                    row.tab,
                    row.shown_title.unwrap_or_default(),
                    row.shown_people.as_deref().unwrap_or("-")
                )
            })
            .collect())
    })
    .await
    .unwrap()
}

// Check the search index against its own records, failing when they differ.
#[cfg(any(test, feature = "test-utils"))]
coven::write!(
    CheckSearchIndex,
    r#"INSERT INTO import_list_search (import_list_search, rank) VALUES ('integrity-check', 1)"#
);

// Where every row of the list stands and what its commands are decided from,
// by its number.
#[cfg(any(test, feature = "test-utils"))]
coven::read!(
    EveryPlacementStanding { key: Vec<u8> }
    record Vec<PlacementStanding> {
        entry,
        item,
        key,
        tab,
        pending_state,
        pending_entry,
        needs_you_reason,
        error_detail,
        own_date,
        group_date,
        upload_position,
        shown_title,
        shown_people,
        actionable,
        import_failed,
        draft_valid,
        lookup,
        separable,
    },
    r#"
    SELECT placed.entry, placed.item, placed.key, placed.tab, placed.pending_state,
        placed.pending_entry, placed.needs_you_reason, placed.error_detail, placed.own_date,
        placed.group_date, placed.upload_position, placed.shown_title, placed.shown_people,
        placed.actionable, placed.import_failed, placed.draft_valid, placed.lookup,
        placed.separable
    FROM import_list_placement AS placed
    ORDER BY placed.entry
"#
);

/// Where every row of the list in `db` stands, by its number.
#[cfg(any(test, feature = "test-utils"))]
pub async fn every_placement_standing(db: &bae_store::Store) -> Vec<PlacementStanding> {
    EveryPlacementStandingRow::records(db.read_rows(EveryPlacementStandingParams {}).await.unwrap())
        .unwrap()
}

/// The counts kept beside the placement in `db`, in order.
#[cfg(any(test, feature = "test-utils"))]
pub async fn stored_counts(db: &bae_store::Store) -> Vec<PlacementCount> {
    StoredCountsRow::records(db.read_rows(StoredCountsParams {}).await.unwrap()).unwrap()
}

// The row `PlantPlacement` planted for `key`.
#[cfg(test)]
coven::write!(
    ErasePlacement(key: &'p bae_import_base::CandidateKey),
    r#"DELETE FROM import_list_placement WHERE key = :key"#
);

// A release placed alone at the top of a watched folder, with the tab and
// command columns a test gives it: what the command columns read.
#[cfg(test)]
coven::write!(
    PlantPlacement(
        key: &'p bae_import_base::CandidateKey,
        tab: &'static str,
        pending_state: Option<&'static str>,
        actionable: bool,
        import_failed: bool,
        draft_valid: bool,
        lookup: Option<&'static str>,
        separable: bool,
    ),
    r#"
    INSERT INTO import_list_placement (watched_folder_path, item, key, root_position, tab,
        pending_state, folder, path_text, own_date, has_summary, shown_title, actionable,
        import_failed, draft_valid, lookup, separable)
    VALUES (X'2F', 'candidate', :key, 0, :tab, :pending_state, :key, coven_path_text(:key),
        iif(:tab = 'done', 0, NULL), 0, 'Planted', :actionable, :import_failed, :draft_valid,
        :lookup, :separable)
"#
);
