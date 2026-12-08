//! The import list's placement: where every row of the list sits, its
//! indexes for each order, and the rules that place a release
//! (`import_list_entry`), which `import_list_replace` places one release by.
//! `Placement` states each row of it.

// Each row of the import list's placement with only what places it: its key,
// its watched folder's path and what it lists. A read that lists keys reads
// this, since `Placement` carries the `ListedRow` document, whose many joins
// cost a statement that reads the placement many times more than it can
// prepare.
coven::fragment!(
    PlacementKeys complete {
        placement_key_of: Vec<u8>,
        placement_folder_of: Vec<u8>,
        placement_kind_of: String
    },
    r#"
    SELECT p.key AS placement_key_of, p.watched_folder_path AS placement_folder_of,
           p.item AS placement_kind_of
    FROM import_list_placement AS p
"#
);

// Each row of the import list's placement: its key (a release's
// `CandidateKey`, or a group's folder as `RelativeFolder` bytes), its watched
// folder's path, what it lists ('candidate' for a release, 'invalid' for a
// folder that failed validation, 'group' for the header of a group of Found's
// releases), and, for a release or a folder that failed validation, its
// `ListedRow` document, which `row_columns` decodes; NULL for a header.
coven::fragment!(
    Placement complete {
        placement_key: Vec<u8>,
        placement_watched_folder: Vec<u8>,
        placement_kind: String,
        placement_listed_row: Option<String>
    },
    r#"
    SELECT p.key AS placement_key, p.watched_folder_path AS placement_watched_folder,
           p.item AS placement_kind,
           CASE WHEN p.item <> 'group'
               THEN @crate::tables::import_list::row_fragments::ListedRow(parent: p) END
               AS placement_listed_row
    FROM import_list_placement AS p
"#
);

#[cfg(test)]
#[path = "placement_tests.rs"]
pub(crate) mod tests;
