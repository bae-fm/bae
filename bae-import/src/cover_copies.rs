//! Making the two copies a cover keeps, and the format they share. The import and a
//! library release's Change cover both make them.

use bae_pictures::{CopyFormat, PictureCopy};
use bae_util::content_type::ContentType;

use bae_records::{CoverCopies, CoverCopy};

use crate::ImportError;

/// The copies of the picture `bytes` hold, made on a blocking thread: a JPEG
/// that fits a copy's size, is upright and is in greyscale or RGB is that
/// copy as written, and libvips decodes and shrinks the others, CPU work.
pub async fn make_cover_copies(
    bytes: Vec<u8>,
    diagnostics: &bae_diagnostics::Diagnostics,
) -> Result<CoverCopies, ImportError> {
    let (browse, large) = diagnostics
        .blocking("make a cover's copies", move || {
            let written = jpeg_as_written(&bytes)?;
            let make = |copy| make_copy(&bytes, written.as_ref(), copy);
            Ok::<_, ImportError>((make(CoverCopy::Browse)?, make(CoverCopy::Large)?))
        })
        .await??;
    cover_copies_of(browse, large)
}

/// The cover's copy of `bytes`, which is `written` when that is its own copy.
fn make_copy(
    bytes: &[u8],
    written: Option<&bae_util::stored_image::JpegAsWritten>,
    copy: CoverCopy,
) -> Result<PictureCopy, ImportError> {
    if let Some(made) = written.map(|jpeg| copy_as_written(jpeg, copy)).transpose()?.flatten() {
        return Ok(made);
    }
    bae_pictures::make_copy_of_bytes(bytes.to_vec(), copy.step())
        .map_err(|error| ImportError::CoverArt { detail: error.to_string() })
}

/// `bytes` as a JPEG that is stored as written, when it fits the large copy
/// at most and so may fit a copy.
pub(crate) fn jpeg_as_written(
    bytes: &[u8],
) -> Result<Option<bae_util::stored_image::JpegAsWritten>, ImportError> {
    let edge = u32::from(CoverCopy::Large.step().edge());
    bae_util::stored_image::jpeg_as_written(bytes, edge)
        .map_err(|detail| ImportError::CoverArt { detail })
}

/// The cover's copy made of `jpeg` when the picture is its own copy: it fits
/// the copy's size, is upright and, as written, takes at most the copy's
/// limit.
pub(crate) fn copy_as_written(
    jpeg: &bae_util::stored_image::JpegAsWritten,
    copy: CoverCopy,
) -> Result<Option<PictureCopy>, ImportError> {
    let upright = bae_util::jpeg_metadata::orientation(&jpeg.bytes)
        .map_err(|detail| ImportError::CoverArt { detail })?
        .is_none();
    let fits_size = jpeg.longer_side <= u32::from(copy.step().edge());
    let fits_limit = u64::try_from(jpeg.bytes.len()).is_ok_and(|length| length <= copy.limit());
    Ok((upright && fits_size && fits_limit)
        .then(|| PictureCopy { format: CopyFormat::Jpeg, bytes: jpeg.bytes.clone() }))
}

/// The cover's copies from the two copies of its picture, which share a
/// format.
pub fn cover_copies_of(
    browse: PictureCopy,
    large: PictureCopy,
) -> Result<CoverCopies, ImportError> {
    if browse.format != large.format {
        return Err(ImportError::Internal {
            detail: "a cover's browse and large copies are in different formats".to_string(),
        });
    }
    Ok(CoverCopies {
        content_type: content_type_of(browse.format),
        browse: browse.bytes,
        large: large.bytes,
    })
}

/// The content type of a copy in `format`.
pub fn content_type_of(format: CopyFormat) -> ContentType {
    match format {
        CopyFormat::Jpeg => ContentType::Jpeg,
        CopyFormat::Png => ContentType::Png,
    }
}

#[cfg(test)]
#[path = "cover_copies_tests.rs"]
mod tests;
