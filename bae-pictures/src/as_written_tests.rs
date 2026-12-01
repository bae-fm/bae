use std::io::Cursor;
use std::sync::Arc;

use crate::{make_copy, CopyFormat, PictureCopy, PictureStep};

/// A JPEG of a gradient, `width` by `height`.
fn jpeg_source(width: u32, height: u32) -> Vec<u8> {
    let picture = image::RgbImage::from_fn(width, height, |x, y| {
        image::Rgb([(x % 251) as u8, (y % 241) as u8, 90])
    });
    let mut jpeg = Cursor::new(Vec::new());
    image::DynamicImage::ImageRgb8(picture).write_to(&mut jpeg, image::ImageFormat::Jpeg).unwrap();
    jpeg.into_inner()
}

/// `jpeg` with a segment of `marker` and `payload` after its start marker.
fn with_segment(jpeg: &[u8], marker: u8, payload: &[u8]) -> Vec<u8> {
    let mut bytes = jpeg[..2].to_vec();
    bytes.extend_from_slice(&[0xFF, marker]);
    bytes.extend_from_slice(&u16::try_from(payload.len() + 2).unwrap().to_be_bytes());
    bytes.extend_from_slice(payload);
    bytes.extend_from_slice(&jpeg[2..]);
    bytes
}

/// A big-endian EXIF payload with a GPS pointer and the given orientation.
fn exif(orientation: u8) -> Vec<u8> {
    let mut bytes = b"Exif\0\0MM\0*\0\0\0\x08\0\x02".to_vec();
    bytes.extend_from_slice(&[0x01, 0x12, 0, 3, 0, 0, 0, 1, 0, orientation, 0, 0]);
    bytes.extend_from_slice(&[0x88, 0x25, 0, 4, 0, 0, 0, 1, 0, 0, 0, 0x40]);
    bytes.extend_from_slice(&[0; 4]);
    bytes
}

fn copy_at(bytes: &[u8], step: PictureStep) -> PictureCopy {
    make_copy(Cursor::new(bytes.to_vec()), Arc::new(|| false), step).unwrap()
}

fn dimensions(copy: &PictureCopy) -> (u32, u32) {
    let picture = image::load_from_memory(&copy.bytes).unwrap();
    (picture.width(), picture.height())
}

#[test]
fn a_jpeg_that_fits_a_step_is_its_own_copy() {
    let source = jpeg_source(500, 300);
    for step in [PictureStep::S768, PictureStep::S1536] {
        assert_eq!(
            copy_at(&source, step),
            PictureCopy { format: CopyFormat::Jpeg, bytes: source.clone() }
        );
    }
}

#[test]
fn a_jpeg_that_fits_only_a_larger_step_is_made_for_the_smaller_one() {
    let source = jpeg_source(1000, 600);
    assert_eq!(dimensions(&copy_at(&source, PictureStep::S768)), (768, 461));
    assert_eq!(copy_at(&source, PictureStep::S1536).bytes, source);
}

#[test]
fn a_copy_as_written_has_no_exif_and_a_sideways_jpeg_is_made_upright() {
    let tagged = with_segment(&jpeg_source(500, 300), 0xE1, &exif(1));
    let copy = copy_at(&tagged, PictureStep::S768);
    assert!(!copy.bytes.windows(4).any(|window| window == [0x88, 0x25, 0, 4]));
    assert_eq!(dimensions(&copy), (500, 300));

    let sideways = with_segment(&jpeg_source(500, 300), 0xE1, &exif(6));
    let copy = copy_at(&sideways, PictureStep::S768);
    assert_ne!(copy.bytes, sideways);
    assert_eq!(dimensions(&copy), (300, 500));
}

#[test]
fn a_jpeg_over_its_steps_byte_limit_is_made_by_libvips() {
    // A JPEG that fits a step takes a few megabytes of image data at most, so
    // one over the limit is padded with application segments that are not
    // EXIF, XMP or a comment.
    let plain = jpeg_source(500, 300);
    let mut source = plain[..2].to_vec();
    for _ in 0..70 {
        source.extend_from_slice(&[0xFF, 0xE5, 0xFF, 0xFF]);
        source.extend_from_slice(&[0; 0xFFFD]);
    }
    source.extend_from_slice(&plain[2..]);
    assert!(u64::try_from(source.len()).unwrap() > PictureStep::S768.byte_limit());

    let copy = copy_at(&source, PictureStep::S768);
    assert_ne!(copy.bytes, source);
    assert_eq!(dimensions(&copy), (500, 300));
}

#[test]
fn a_png_is_made_by_libvips() {
    let mut png = Cursor::new(Vec::new());
    image::DynamicImage::ImageRgb8(image::RgbImage::from_pixel(40, 30, image::Rgb([1, 2, 3])))
        .write_to(&mut png, image::ImageFormat::Png)
        .unwrap();
    let copy = copy_at(png.get_ref(), PictureStep::S768);
    assert_eq!(copy.format, CopyFormat::Jpeg);
    assert_eq!(dimensions(&copy), (40, 30));
}
