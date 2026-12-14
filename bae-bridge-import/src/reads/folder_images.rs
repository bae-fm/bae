//! The images of a candidate's folder as its lightbox shows them, read in one
//! statement: every image in the order the scan stored them, the image the
//! lightbox shows, and the images before and after it.

use crate::types::{BridgeFolderImageFocus, BridgeFolderImageNeighbors, BridgeFolderImagesRequest};
use bae_bridge_shared::BridgeMappingImage;
use bae_import::folder_scanner::FileVersion;
use bae_store::{DbError, Store};

// Each candidate's files, with what the lightbox reads of each image.
coven::fragment!(
    LightboxFile {
        candidate_key: sql,
        role: sql,
        position: sql,
        relative_path: sql,
        file_name: sql,
        absolute_path: sql,
        size: sql,
        modified_at_ns: sql
    },
    r#"
    SELECT file.candidate_key, file.role, file.position, file.relative_path, file.file_name,
           file.absolute_path, file.size, file.modified_at_ns
    FROM @bae_import::tables::folder_scans::row_fragments::CandidateFiles AS file
"#
);

// One row: the images of the folder of the candidate `:key` as a JSON array,
// in the order the scan stored them, and the image the lightbox shows with the
// file ids before and after it, wrapping around the ends. The lightbox shows
// the image `:focus` names while the folder holds it, else the first.
coven::read!(
    LightboxImages(key: bae_import::CandidateKey, focus: Option<String>) {
        struct LightboxImage { id: String, name: String, path: hex, size: u64, modified_at_ns: i64 }
        struct LightboxAround { previous: String, next: String }
        struct LightboxFocus { image: LightboxImage, neighbors: Option<LightboxAround> }
        images: json<Vec<LightboxImage>>,
        focus: json<Option<LightboxFocus>>
    }
    record Option<BridgeFolderImages> {
        images: Vec<bae_bridge_shared::BridgeMappingImage> =
            crate::reads::folder_images::mapping_images(images)?,
        focus: Option<crate::types::BridgeFolderImageFocus> =
            crate::reads::folder_images::image_focus(focus)?,
    },
    r#"
    WITH images AS MATERIALIZED (
        SELECT file.relative_path AS id, file.file_name, file.absolute_path, file.size,
               file.modified_at_ns,
               ROW_NUMBER() OVER (ORDER BY file.position) - 1 AS n, COUNT(*) OVER () AS total
        FROM @crate::reads::folder_images::LightboxFile AS file
        WHERE file.candidate_key = :key AND file.role = 'artwork'
    ),
    focused AS (SELECT n FROM images ORDER BY id IS :focus DESC, n LIMIT 1)
    SELECT json_group_array(json_object('id', i.id, 'name', i.file_name,
               'path', hex(i.absolute_path), 'size', i.size,
               'modified_at_ns', i.modified_at_ns) ORDER BY i.n) AS images,
           CASE WHEN COUNT(i.n) > 0 THEN json_object(
               'image', json(MAX(CASE WHEN i.n = f.n THEN json_object(
                   'id', i.id, 'name', i.file_name, 'path', hex(i.absolute_path),
                   'size', i.size, 'modified_at_ns', i.modified_at_ns) END)),
               'neighbors', CASE WHEN COUNT(i.n) > 1 THEN json_object(
                   'previous',
                   MAX(CASE WHEN i.n = (f.n + i.total - 1) % i.total THEN i.id END),
                   'next', MAX(CASE WHEN i.n = (f.n + 1) % i.total THEN i.id END)) END)
           END AS focus
    FROM images AS i LEFT JOIN focused AS f
"#
);

/// One image of the folder, as the lightbox reads it.
fn mapping_image(image: LightboxImage) -> Result<BridgeMappingImage, DbError> {
    Ok(BridgeMappingImage::from_core(bae_import::MappingImage {
        file_id: image.id,
        name: image.name,
        file: FileVersion {
            path: bae_store::path_column::decode(image.path)?,
            size: image.size,
            modified_at_ns: image.modified_at_ns,
        },
    }))
}

/// Every image of the folder.
pub(crate) fn mapping_images(
    images: Vec<LightboxImage>,
) -> Result<Vec<BridgeMappingImage>, DbError> {
    images.into_iter().map(mapping_image).collect()
}

/// The image the lightbox shows, with the images before and after it.
pub(crate) fn image_focus(
    focus: Option<LightboxFocus>,
) -> Result<Option<BridgeFolderImageFocus>, DbError> {
    focus
        .map(|focus| {
            Ok(BridgeFolderImageFocus {
                image: mapping_image(focus.image)?,
                neighbors: focus.neighbors.map(|around| BridgeFolderImageNeighbors {
                    previous: around.previous,
                    next: around.next,
                }),
            })
        })
        .transpose()
}

/// Follow the images the lightbox of the candidate a request names shows, or
/// nothing, which is what it starts with. A new request changes them on the
/// same query, and coven reruns the query when a scan changes the folder's
/// files.
pub(crate) fn subscribe_folder_images(
    store: &Store,
) -> coven::ReconfigurableLiveQuery<
    Option<BridgeFolderImagesRequest>,
    Option<BridgeFolderImages>,
    DbError,
> {
    store
        .subscribe_reconfigurable(None, |request: &Option<BridgeFolderImagesRequest>| {
            Ok(coven::Maybe::new(request.clone(), |request| LightboxImagesParams {
                key: request.candidate_key.clone().into(),
                focus: request.focus.clone(),
            }))
        })
        .process(|_, rows| match rows {
            Some((_, rows)) => Ok(LightboxImagesRow::records(rows)?),
            None => Ok(None),
        })
}

#[cfg(test)]
#[path = "folder_images_tests.rs"]
mod tests;
