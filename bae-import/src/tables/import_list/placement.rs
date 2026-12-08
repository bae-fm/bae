//! The import list's placement: where every row of the list sits, its
//! indexes for each order, and the rules that place a release
//! (`import_list_entry`), which `import_list_replace` places one release by.
//! `Placement` states each row of it.

// Each row of the import list's placement: its key (a release's
// `CandidateKey`, or a group's folder as `RelativeFolder` bytes), its watched
// folder's path, and what it lists ('candidate' for a release, 'invalid' for a
// folder that failed validation, 'group' for the header of a group of Found's
// releases).
coven::fragment!(
    Placement complete {
        placement_key: Vec<u8>,
        placement_watched_folder: Vec<u8>,
        placement_kind: String
    },
    r#"
    SELECT p.key AS placement_key, p.watched_folder_path AS placement_watched_folder,
           p.item AS placement_kind
    FROM import_list_placement AS p
"#
);

// The `ListedRow` document of each placement row that lists a release or a
// folder that failed validation, which `row_columns` decodes; NULL for a
// header. Its joins are many, so a read that needs only `Placement` leaves
// this out, and a read that needs it reads it once.
coven::fragment!(
    PlacementRow complete {
        row_key: Vec<u8>,
        placement_listed_row: Option<String>
    },
    r#"
    SELECT p.key AS row_key,
           CASE WHEN p.item <> 'group'
               THEN @crate::tables::import_list::row_fragments::ListedRow(parent: p) END
               AS placement_listed_row
    FROM import_list_placement AS p
"#
);

#[cfg(test)]
#[path = "placement_tests.rs"]
pub(crate) mod tests;
