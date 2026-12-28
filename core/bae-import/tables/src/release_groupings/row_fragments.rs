//! The release groupings' rows that other domains' fragments spread to reach
//! them.

// The groupings anchored at the one folder in `under` or at a folder below it,
// whose paths run from `below_first` to `below_past`.
coven::fragment!(
    AnchoredGroupingKeys with under(folder BLOB, below_first BLOB, below_past BLOB) {
        grouping_key: sql
    },
    r#"
    SELECT stored.key AS grouping_key
    FROM under
    CROSS JOIN release_grouping AS stored
    WHERE stored.anchor_folder = under.folder
        OR (stored.anchor_folder >= under.below_first
            AND stored.anchor_folder < under.below_past)
"#
);

// Why each grouping cannot be worked on, if anything holds it.
coven::fragment!(
    ListedBlock { block_key: sql, blocked: sql, blocked_holder: sql, blocked_subject: sql },
    r#"
    SELECT block.key AS block_key, block.blocked, block.blocked_subject, block.blocked_holder
    FROM release_grouping AS block
"#
);
