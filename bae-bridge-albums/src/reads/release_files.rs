//! A release's files in the order a person sorts the Storage sheet's file
//! table by, read through one live subscription whose release and order
//! change in place.

use crate::types::{BridgeReleaseFileColumn, BridgeReleaseFilesRequest};
use bae_bridge_shared::BridgeFile;
use bae_records::records::file_fragments::ReleaseFileRecord;
use bae_store::{DbError, Store};
use bae_views::album_detail::FileDetail;

// A release's files in each order the Storage sheet sorts them by, one
// statement for each: by name in natural order, by size or by kind, ties going
// by name and then id, the whole order running backward in the `Backward` one.
// Each walks the index of the release's files its order names; sizes are
// coven's, so the size orders sort the release's files. A release with no
// files gives one row with no file, and a release the library does not hold
// gives none.
coven::read!(
    ReleaseFilesByName(release: String),
    r#"
    SELECT file.*
    FROM @bae_records::records::fragments::ReleaseAlbum AS held
    LEFT JOIN @bae_records::records::file_fragments::ReleaseFileRecord AS file
           ON file.release_id = :release
    WHERE held.release_id = :release
    ORDER BY file.original_filename COLLATE natural_order, file.id
"#
);

coven::read!(
    ReleaseFilesByNameBackward(release: String),
    r#"
    SELECT file.*
    FROM @bae_records::records::fragments::ReleaseAlbum AS held
    LEFT JOIN @bae_records::records::file_fragments::ReleaseFileRecord AS file
           ON file.release_id = :release
    WHERE held.release_id = :release
    ORDER BY file.original_filename COLLATE natural_order DESC, file.id DESC
"#
);

coven::read!(
    ReleaseFilesBySize(release: String),
    r#"
    SELECT file.*
    FROM @bae_records::records::fragments::ReleaseAlbum AS held
    LEFT JOIN @bae_records::records::file_fragments::ReleaseFileRecord AS file
           ON file.release_id = :release
    WHERE held.release_id = :release
    ORDER BY file.file_size, file.original_filename COLLATE natural_order, file.id
"#
);

coven::read!(
    ReleaseFilesBySizeBackward(release: String),
    r#"
    SELECT file.*
    FROM @bae_records::records::fragments::ReleaseAlbum AS held
    LEFT JOIN @bae_records::records::file_fragments::ReleaseFileRecord AS file
           ON file.release_id = :release
    WHERE held.release_id = :release
    ORDER BY file.file_size DESC, file.original_filename COLLATE natural_order DESC, file.id DESC
"#
);

coven::read!(
    ReleaseFilesByKind(release: String),
    r#"
    SELECT file.*
    FROM @bae_records::records::fragments::ReleaseAlbum AS held
    LEFT JOIN @bae_records::records::file_fragments::ReleaseFileRecord AS file
           ON file.release_id = :release
    WHERE held.release_id = :release
    ORDER BY file.content_type, file.original_filename COLLATE natural_order, file.id
"#
);

coven::read!(
    ReleaseFilesByKindBackward(release: String),
    r#"
    SELECT file.*
    FROM @bae_records::records::fragments::ReleaseAlbum AS held
    LEFT JOIN @bae_records::records::file_fragments::ReleaseFileRecord AS file
           ON file.release_id = :release
    WHERE held.release_id = :release
    ORDER BY file.content_type DESC, file.original_filename COLLATE natural_order DESC, file.id DESC
"#
);

/// The read of the files `request` names in its order: the file of each row.
fn params(request: &BridgeReleaseFilesRequest) -> coven::ReadAs<Option<ReleaseFileRecord>> {
    let release = request.release_id.clone();
    match (request.order.column, request.order.descending) {
        (BridgeReleaseFileColumn::Name, false) => {
            coven::ReadAs::new(ReleaseFilesByNameParams { release }, |row| row.file)
        }
        (BridgeReleaseFileColumn::Name, true) => {
            coven::ReadAs::new(ReleaseFilesByNameBackwardParams { release }, |row| row.file)
        }
        (BridgeReleaseFileColumn::Size, false) => {
            coven::ReadAs::new(ReleaseFilesBySizeParams { release }, |row| row.file)
        }
        (BridgeReleaseFileColumn::Size, true) => {
            coven::ReadAs::new(ReleaseFilesBySizeBackwardParams { release }, |row| row.file)
        }
        (BridgeReleaseFileColumn::Kind, false) => {
            coven::ReadAs::new(ReleaseFilesByKindParams { release }, |row| row.file)
        }
        (BridgeReleaseFileColumn::Kind, true) => {
            coven::ReadAs::new(ReleaseFilesByKindBackwardParams { release }, |row| row.file)
        }
    }
}

/// The files `rows` hold; `None` when there are none, as the library holds no
/// such release.
fn files_of(rows: Vec<Option<ReleaseFileRecord>>) -> Result<Option<Vec<BridgeFile>>, DbError> {
    if rows.is_empty() {
        return Ok(None);
    }
    rows.into_iter()
        .flatten()
        .map(|row| Ok(BridgeFile::from_core(FileDetail::from_raw(row.into_file()?))))
        .collect::<Result<_, DbError>>()
        .map(Some)
}

/// Follow the files of the release the request names, from none, in its order.
/// Another release or order is a new request on the same query.
pub(crate) fn subscribe_release_files(
    store: &Store,
) -> coven::ReconfigurableLiveQuery<
    Option<BridgeReleaseFilesRequest>,
    Option<Vec<BridgeFile>>,
    DbError,
> {
    store
        .subscribe_reconfigurable(None::<BridgeReleaseFilesRequest>, |request| {
            Ok(coven::Maybe::new(request.clone(), params))
        })
        .process(|_, rows| Ok(rows.map(|(_, rows)| files_of(rows)).transpose()?.flatten()))
}

#[cfg(test)]
#[path = "release_files_tests.rs"]
mod tests;
