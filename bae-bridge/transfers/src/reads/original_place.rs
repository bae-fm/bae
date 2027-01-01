//! Where a release's original is on this device, as the file manager can show
//! it: what *Reveal in Finder* opens for an original that this computer, which
//! keeps the library, can't read.

use bae_store::{statement_optional, DbError, Store};
use std::path::{Path, PathBuf};

// Where the release's file of this name was imported from on this device.
coven::read!(
    OriginalPathOf(release: String, file_name: String) { original_path: Vec<u8> },
    r#"
    SELECT original.original_path
    FROM @bae_records::records::file_fragments::ReleaseFileName AS file
    JOIN @bae_records::records::file_fragments::DeviceOriginal AS original
      ON original.original_file = file.file
    WHERE file.release_id = :release AND file.original_filename = :file_name
"#
);

/// The original of the file `file_name` of the release `release`, or the
/// nearest folder above it that is there when the original is not; `None` for
/// a release with no such original on this device.
pub(crate) async fn original_place(
    store: &Store,
    release: String,
    file_name: String,
) -> Result<Option<PathBuf>, DbError> {
    let statement = OriginalPathOfParams { release, file_name };
    let row = store.read(move |sql| statement_optional(&sql, &statement)).await?;
    let Some(row) = row else {
        return Ok(None);
    };
    let original = coven::path_from_bytes(row.original_path)
        .map_err(|error| DbError::unreadable("where a file was imported from", error))?;
    Ok(nearest_there(&original).await)
}

/// `path` when something is there, or else the nearest folder above it that
/// is.
async fn nearest_there(path: &Path) -> Option<PathBuf> {
    for place in path.ancestors() {
        if tokio::fs::symlink_metadata(place).await.is_ok() {
            return Some(place.to_path_buf());
        }
    }
    None
}

#[cfg(test)]
#[path = "original_place_tests.rs"]
mod tests;
