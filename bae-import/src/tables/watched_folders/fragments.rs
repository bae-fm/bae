//! What the watched folders offer other reads.

coven::fragment!(
    WatchedFolderRows { watched_path: Vec<u8>, position: sql },
    r#"
    SELECT watched.path AS watched_path, watched.position
    FROM watched_import_folders AS watched
"#
);
