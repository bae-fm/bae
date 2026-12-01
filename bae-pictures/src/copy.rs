//! Making a copy of a picture at a step: a JPEG that is its own copy is kept as
//! written; for any other picture libvips reads the original once, top to
//! bottom, shrinking as the rows arrive, turns it upright by its orientation
//! flag and converts its colours to sRGB.

use crate::{IsCancelled, PictureOrigin, PictureStep, PicturesError};

/// How a copy is encoded: JPEG, or PNG for a picture with transparency.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CopyFormat {
    Jpeg,
    Png,
}

impl CopyFormat {
    /// The name a row that keeps a picture's format stores.
    pub fn stored_name(self) -> &'static str {
        match self {
            Self::Jpeg => "jpeg",
            Self::Png => "png",
        }
    }

    /// The format a row's stored name names; none for any other text.
    pub fn from_stored_name(name: &str) -> Option<Self> {
        match name {
            "jpeg" => Some(Self::Jpeg),
            "png" => Some(Self::Png),
            _ => None,
        }
    }
}

/// A picture's copy at one step.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PictureCopy {
    pub format: CopyFormat,
    pub bytes: Vec<u8>,
}

/// The copy of the picture `origin` holds at `step`: it fits a square of the
/// step's edge, and is never larger than the picture. A copy of a picture
/// with transparency is a PNG, any other a JPEG. A JPEG that fits the step's
/// edge, is upright, is in greyscale or RGB and takes at most the step's byte
/// limit is its own copy, as written but for its EXIF, XMP and comment
/// segments (see [`bae_util::stored_image::jpeg_as_written`]); libvips makes
/// every other copy. `origin` is read in chunks,
/// and `cancelled` is asked before each, so a cancelled copy ends with
/// [`PicturesError::Cancelled`] at the next one.
pub fn make_copy(
    mut origin: impl PictureOrigin,
    cancelled: IsCancelled,
    step: PictureStep,
) -> Result<PictureCopy, PicturesError> {
    match copy_as_written(&mut origin, step)? {
        Some(copy) => Ok(copy),
        None => make_copy_with_libvips(origin, cancelled, step),
    }
}

/// The picture `origin` holds as its own copy at `step`, when it is one. The
/// origin is read to its end only when it is no larger than the step's byte
/// limit and starts as a JPEG, and is read from its start again afterwards. A
/// JPEG that does not decode is left to libvips, which reports why.
fn copy_as_written(
    origin: &mut impl PictureOrigin,
    step: PictureStep,
) -> Result<Option<PictureCopy>, PicturesError> {
    use std::io::{Read, SeekFrom};

    let limit = step.byte_limit();
    let length = origin.seek(SeekFrom::End(0)).map_err(PicturesError::Read)?;
    origin.seek(SeekFrom::Start(0)).map_err(PicturesError::Read)?;
    if length > limit {
        return Ok(None);
    }
    let mut bytes = Vec::new();
    (&mut *origin).take(2).read_to_end(&mut bytes).map_err(PicturesError::Read)?;
    if bytes == [0xFF, 0xD8] {
        origin.read_to_end(&mut bytes).map_err(PicturesError::Read)?;
    }
    origin.seek(SeekFrom::Start(0)).map_err(PicturesError::Read)?;
    let jpeg = match bae_util::stored_image::jpeg_as_written(&bytes, u32::from(step.edge())) {
        Ok(Some(jpeg)) => jpeg,
        Ok(None) => return Ok(None),
        Err(reason) => {
            tracing::debug!("A JPEG is not its own copy, and libvips will read it: {reason}");
            return Ok(None);
        }
    };
    let upright =
        bae_util::jpeg_metadata::orientation(&jpeg.bytes).is_ok_and(|turn| turn.is_none());
    let fits = u64::try_from(jpeg.bytes.len()).is_ok_and(|size| size <= limit);
    Ok((upright && fits).then_some(PictureCopy { format: CopyFormat::Jpeg, bytes: jpeg.bytes }))
}

#[cfg(libvips)]
fn make_copy_with_libvips(
    origin: impl PictureOrigin,
    cancelled: IsCancelled,
    step: PictureStep,
) -> Result<PictureCopy, PicturesError> {
    let result = libvips::copy_of(origin, cancelled.clone(), step);
    match result {
        Err(_) if cancelled() => Err(PicturesError::Cancelled),
        other => other,
    }
}

/// [`make_copy`] of a picture held in memory, which nothing cancels.
pub fn make_copy_of_bytes(bytes: Vec<u8>, step: PictureStep) -> Result<PictureCopy, PicturesError> {
    make_copy(std::io::Cursor::new(bytes), std::sync::Arc::new(|| false), step)
}

/// Without libvips there is no copy to make: see `build.rs`.
#[cfg(not(libvips))]
fn make_copy_with_libvips(
    _origin: impl PictureOrigin,
    _cancelled: IsCancelled,
    _step: PictureStep,
) -> Result<PictureCopy, PicturesError> {
    Err(PicturesError::NoLibvips)
}

#[cfg(libvips)]
mod libvips {
    use std::ffi::{c_char, c_int, c_void};
    use std::ptr;
    use std::slice;

    use super::{CopyFormat, PictureCopy};
    use crate::source::OriginSource;
    use crate::vips::{check, Image};
    use crate::{ffi, IsCancelled, PictureOrigin, PictureStep, PicturesError};

    /// The JPEG quality copies are saved at.
    const JPEG_QUALITY: c_int = 85;

    pub(super) fn copy_of(
        origin: impl PictureOrigin,
        cancelled: IsCancelled,
        step: PictureStep,
    ) -> Result<PictureCopy, PicturesError> {
        let edge = c_int::from(step.edge());
        let source = OriginSource::new(origin, cancelled)?;
        let mut image = ptr::null_mut();
        // SAFETY: the options are name and value pairs that end in a null pointer,
        // and `source` outlives the call.
        let status = unsafe {
            ffi::vips_thumbnail_source(
                source.as_ptr(),
                &mut image,
                edge,
                c"height".as_ptr(),
                edge,
                c"size".as_ptr(),
                ffi::VIPS_SIZE_DOWN,
                ptr::null::<c_char>(),
            )
        };
        check(status).map_err(|error| source.blame_read(error))?;
        let image = Image::adopt(image)?;
        // SAFETY: `image` is a valid image.
        let has_alpha = unsafe { ffi::vips_image_hasalpha(image.0) } != 0;
        let mut buffer: *mut c_void = ptr::null_mut();
        let mut length = 0usize;
        // SAFETY: the options are name and value pairs that end in a null
        // pointer, and libvips fills `buffer` and `length` on success.
        let status = unsafe {
            if has_alpha {
                ffi::vips_pngsave_buffer(
                    image.0,
                    &mut buffer,
                    &mut length,
                    c"keep".as_ptr(),
                    0 as c_int,
                    ptr::null::<c_char>(),
                )
            } else {
                ffi::vips_jpegsave_buffer(
                    image.0,
                    &mut buffer,
                    &mut length,
                    c"Q".as_ptr(),
                    JPEG_QUALITY,
                    c"keep".as_ptr(),
                    0 as c_int,
                    ptr::null::<c_char>(),
                )
            }
        };
        check(status).map_err(|error| source.blame_read(error))?;
        // A read that failed ends the picture early, and libvips saves what
        // it has: the failure is the copy's.
        if let Some(failure) = source.take_failure() {
            return Err(failure);
        }
        // SAFETY: on success `buffer` holds `length` bytes that this copies and
        // then frees with the allocator libvips used.
        let bytes = unsafe {
            let bytes = slice::from_raw_parts(buffer.cast::<u8>(), length).to_vec();
            ffi::g_free(buffer);
            bytes
        };
        Ok(PictureCopy {
            format: if has_alpha { CopyFormat::Png } else { CopyFormat::Jpeg },
            bytes,
        })
    }
}
