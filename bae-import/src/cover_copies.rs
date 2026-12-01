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
            Ok::<_, ImportError>((
                make_copy(&bytes, CoverCopy::Browse)?,
                make_copy(&bytes, CoverCopy::Large)?,
            ))
        })
        .await??;
    cover_copies_of(browse, large)
}

/// The cover's copy of `bytes`.
fn make_copy(bytes: &[u8], copy: CoverCopy) -> Result<PictureCopy, ImportError> {
    if let Some(copy) = copy_as_written(bytes, copy)? {
        return Ok(copy);
    }
    bae_pictures::make_copy_of_bytes(bytes.to_vec(), copy.step())
        .map_err(|error| ImportError::CoverArt { detail: error.to_string() })
}

/// The cover's copy of `bytes` when the picture is its own copy: a JPEG that
/// fits the copy's size, is upright, is greyscale or RGB and, as written,
/// takes at most the copy's limit.
pub(crate) fn copy_as_written(
    bytes: &[u8],
    copy: CoverCopy,
) -> Result<Option<PictureCopy>, ImportError> {
    let cover_art = |detail: String| ImportError::CoverArt { detail };
    let Some(jpeg) = bae_util::stored_image::fitting_jpeg(bytes, u32::from(copy.step().edge()))
        .map_err(cover_art)?
    else {
        return Ok(None);
    };
    let upright = bae_util::jpeg_metadata::orientation(&jpeg).map_err(cover_art)?.is_none();
    let fits_limit = u64::try_from(jpeg.len()).is_ok_and(|length| length <= copy.limit());
    Ok((upright && fits_limit).then_some(PictureCopy { format: CopyFormat::Jpeg, bytes: jpeg }))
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
