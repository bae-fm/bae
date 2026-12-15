//! What the cache offers the reads of other crates: the size of each entry it
//! keeps, and its kind.

// The size of each entry the cache keeps, and its kind.
coven::fragment!(
    CachedEntryBytes complete,
    r#"
    SELECT entry.kind, entry.bytes
    FROM cached_entry AS entry
"#
);
