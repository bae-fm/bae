//! The workspace's check of columns for SQL alone, apart from every crate's
//! build. A fragment's columns are for the statements that spread it, which
//! can be in any crate above it, and a crate's build sees only the fragments
//! of the crates below it. So the check reads the fragments manifest that each
//! crate's build step wrote, and gives coven's check all of them.

use super::{read_file, FRAGMENTS_MANIFEST};
use sqlive_compose::compiler::unread_sql_columns;
use std::path::PathBuf;

/// Each column that a fragment declares for SQL alone and no statement of any
/// crate names, as a line of text that names the fragment's call, given the
/// output folder of each crate's build step; or why the check could not tell.
pub fn unnamed_sql_columns(build_outputs: &[PathBuf]) -> Result<Vec<String>, String> {
    let manifests = build_outputs
        .iter()
        .map(|folder| read_file(&folder.join(FRAGMENTS_MANIFEST)))
        .collect::<Result<Vec<_>, _>>()
        .map_err(|error| error.to_string())?;
    let unread = unread_sql_columns(&manifests).map_err(|error| error.to_string())?;
    Ok(unread.iter().map(ToString::to_string).collect())
}
