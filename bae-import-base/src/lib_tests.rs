//! The base crate's own test tools: the checked-in fixture files.

use std::path::PathBuf;

/// Resolve a checked-in test fixture by path relative to the crate root, so
/// tests don't depend on the process working directory.
pub fn fixture(rel: &str) -> PathBuf {
    bae_util::test_files::crate_folder().join("tests/fixtures").join(rel)
}
