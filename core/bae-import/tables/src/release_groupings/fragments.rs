//! What release groupings offer other reads: whether a grouping took the
//! candidate in, why it cannot be worked on, and whether the candidate is
//! skipped; and a candidate's entry with where it stands, which composes that
//! with the scan's rows, the standing and the release imported from it.

// Each scanned candidate of `keys`: whether a grouping took it in, why it
// cannot be worked on, and whether it is skipped.
coven::fragment!(
    GroupingOfCandidate complete with keys(candidate_key BLOB) {
        grouping_of_key: sql,
        taken_in: bool,
        skipped: Option<bool>
    },
    r#"
    SELECT scan.candidate_key AS grouping_of_key,
           EXISTS (SELECT 1 FROM release_grouping_member
                   WHERE member_key = scan.candidate_key) AS taken_in,
           CASE WHEN scan.grouping_key IS NOT NULL THEN grouping.skipped
                ELSE EXISTS (
                    SELECT 1
                    FROM @crate::skipped_candidates::row_fragments::SkippedFolder AS aside
                    WHERE aside.candidate_path = scan.candidate_key) END AS skipped,
           grouping.blocked, grouping.blocked_subject, grouping.blocked_holder
    FROM @crate::folder_scans::row_fragments::ScanGrouping AS scan
    LEFT JOIN release_grouping AS grouping ON grouping.key = scan.grouping_key
    WHERE scan.candidate_key IN (SELECT candidate_key FROM keys)
"#);

coven::fragment!(
    EnteredCandidate with keys(candidate_key BLOB),
    r#"
    SELECT scan.*, grouping.*, standing.*, imported.*
    FROM @crate::folder_scans::fragments::ScanItems(keys: (SELECT * FROM keys)) AS scan
    LEFT JOIN @crate::release_groupings::fragments::GroupingOfCandidate(keys: (SELECT * FROM keys))
        AS grouping ON grouping.grouping_of_key = scan.path
    LEFT JOIN @crate::import_state::fragments::Standing(keys: (SELECT * FROM keys)) AS standing
        ON standing.standing_key = scan.path
    LEFT JOIN @crate::import_origin::fragments::ImportedRelease(keys: (SELECT * FROM keys))
        AS imported ON imported.imported_key = scan.path
"#
);

// The candidates of `keys` that may be identified, as
// `CandidateEntry::identifiable` says of a candidate's entry: the scan settled
// on the release, no grouping took it in, and it is not blocked, skipped,
// imported on this device or claimed by an import.
coven::fragment!(
    IdentifiableCandidates complete with keys(candidate_key BLOB) { identifiable_key: sql },
    r#"
    SELECT scan.candidate_key AS identifiable_key
    FROM keys
    CROSS JOIN @crate::folder_scans::row_fragments::ScanContent AS scan
        ON scan.candidate_key = keys.candidate_key
    JOIN @crate::release_groupings::fragments::GroupingOfCandidate(keys: (SELECT * FROM keys))
        AS grouping ON grouping.grouping_of_key = scan.candidate_key
    LEFT JOIN @crate::import_state::fragments::Standing(keys: (SELECT * FROM keys)) AS standing
        ON standing.standing_key = scan.candidate_key
    LEFT JOIN @crate::import_origin::fragments::ImportedRelease(keys: (SELECT * FROM keys))
        AS imported ON imported.imported_key = scan.candidate_key
    WHERE scan.settled AND NOT grouping.taken_in AND grouping.blocked IS NULL
        AND grouping.skipped IS NOT 1 AND imported.imported_key IS NULL
        AND standing.import_step IS NULL
"#
);

// Each grouping in `keys`: the folder it is anchored at, if any, how it reads
// and who decided that, and the releases a grouping with no anchor takes in,
// as a JSON array in play order.
coven::fragment!(
    Groupings with keys(grouping_key BLOB) {
        struct StoredMember { key: hex }
        stored_key: bae_import_base::CandidateKey,
        combined: bool,
        members: json<Vec<StoredMember>>
    },
    r#"
    SELECT stored.key AS stored_key, stored.anchor_folder, stored.combined, stored.author,
        (SELECT json_group_array(json_object('key', hex(member.member_key))
                    ORDER BY member.position)
         FROM release_grouping_member AS member
         WHERE member.grouping_key = stored.key) AS members
    FROM keys
    CROSS JOIN release_grouping AS stored ON stored.key = keys.grouping_key
"#
);
