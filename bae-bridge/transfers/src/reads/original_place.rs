//! Where a release's original is on this device, as the file manager can show
//! it: what *Reveal in Finder* opens for an original that this computer, which
//! keeps the library, can't read.

use bae_store::{statement_optional, DbError, Store};
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

// Where the release's file of this name was imported from on this device. The
// index of a release's files has their names in natural order, so the read
// compares the name in that order, in which two different names never tie.
coven::read!(
    OriginalPathOf(release: String, file_name: String) { original_path: Vec<u8> },
    r#"
    SELECT original.original_path
    FROM @bae_records::records::file_fragments::ReleaseFileName AS file
    JOIN @bae_records::records::file_fragments::DeviceOriginal AS original
      ON original.original_file = file.file
    WHERE file.release_id = :release
      AND file.original_filename COLLATE natural_order = :file_name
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
/// is. A place that the system doesn't let bae look at is passed over, since
/// the file manager may not show it either.
#[expect(
    clippy::disallowed_methods,
    reason = "file system: looks at the person's originals, which coven does not own"
)]
async fn nearest_there(path: &Path) -> Option<PathBuf> {
    for place in path.ancestors() {
        match tokio::fs::symlink_metadata(place).await {
            Ok(_) => return Some(place.to_path_buf()),
            Err(error)
                if matches!(error.kind(), ErrorKind::NotFound | ErrorKind::NotADirectory) => {}
            Err(error) => {
                tracing::warn!(place = %place.display(), %error, "can't look at where an original was");
            }
        }
    }
    None
}

#[cfg(test)]
#[path = "original_place_tests.rs"]
mod tests;
