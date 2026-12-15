//! The release groupings' rows that other domains' fragments spread to reach
//! them.

// The groupings anchored at the folder `root` or at a folder below it, whose
// paths run from `below_first` to `below_past`.
coven::fragment!(
    AnchoredGroupingKeys(root: Vec<u8>, below_first: Vec<u8>, below_past: Vec<u8>) {
        grouping_key: sql
    },
    r#"
    SELECT stored.key AS grouping_key
    FROM release_grouping AS stored
    WHERE stored.anchor_folder = :root
        OR (stored.anchor_folder >= :below_first AND stored.anchor_folder < :below_past)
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
