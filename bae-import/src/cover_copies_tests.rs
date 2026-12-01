use super::*;

/// The cover's copy of `bytes`, as a cover's copies are made.
fn make_copy(bytes: &[u8], copy: CoverCopy) -> Result<PictureCopy, ImportError> {
    super::make_copy(bytes, jpeg_as_written(bytes)?.as_ref(), copy)
}

/// A JPEG of a gradient, `width` by `height`.
fn jpeg_source(width: u32, height: u32) -> Vec<u8> {
    let picture = image::RgbImage::from_fn(width, height, |x, y| {
        image::Rgb([(x % 251) as u8, (y % 241) as u8, 90])
    });
    let mut jpeg = std::io::Cursor::new(Vec::new());
    image::DynamicImage::ImageRgb8(picture).write_to(&mut jpeg, image::ImageFormat::Jpeg).unwrap();
    jpeg.into_inner()
}

/// `jpeg` with an APP1 segment of `payload` after its start marker.
fn with_app1(jpeg: &[u8], payload: &[u8]) -> Vec<u8> {
    let mut bytes = jpeg[..2].to_vec();
    bytes.extend_from_slice(&[0xFF, 0xE1]);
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

fn dimensions(copy: &PictureCopy) -> (u32, u32) {
    let picture = image::load_from_memory(&copy.bytes).unwrap();
    (picture.width(), picture.height())
}

#[test]
fn a_jpeg_that_fits_both_copies_is_both_copies_as_written() {
    let source = jpeg_source(500, 300);
    for cover_copy in [CoverCopy::Browse, CoverCopy::Large] {
        let copy = make_copy(&source, cover_copy).unwrap();
        assert_eq!(copy, PictureCopy { format: CopyFormat::Jpeg, bytes: source.clone() });
    }
}

#[test]
fn a_jpeg_that_fits_only_the_large_copy_is_made_for_the_browse_copy_alone() {
    let source = jpeg_source(1000, 600);
    let browse = make_copy(&source, CoverCopy::Browse).unwrap();
    let large = make_copy(&source, CoverCopy::Large).unwrap();
    assert_eq!(dimensions(&browse), (768, 461));
    assert_eq!(large.bytes, source);
}

#[test]
fn a_copy_as_written_has_no_exif_and_a_sideways_one_is_made_upright() {
    let tagged = with_app1(&jpeg_source(500, 300), &exif(1));
    let copy = make_copy(&tagged, CoverCopy::Browse).unwrap();
    assert!(!copy.bytes.windows(4).any(|window| window == [0x88, 0x25, 0, 4]));
    assert_eq!(dimensions(&copy), (500, 300));

    let sideways = with_app1(&jpeg_source(500, 300), &exif(6));
    let copy = make_copy(&sideways, CoverCopy::Browse).unwrap();
    assert_ne!(copy.bytes, sideways);
    assert_eq!(dimensions(&copy), (300, 500));
}

#[test]
fn a_jpeg_over_the_limit_of_its_copy_is_made_by_libvips() {
    // A JPEG that fits takes at most a few megabytes of image data, so one
    // over the limit is padded with application segments, which the as-written
    // copy keeps whole when they are not EXIF, XMP or a comment.
    let plain = jpeg_source(500, 300);
    let mut source = plain[..2].to_vec();
    for _ in 0..70 {
        source.extend_from_slice(&[0xFF, 0xE5, 0xFF, 0xFF]);
        source.extend_from_slice(&[0; 0xFFFD]);
    }
    source.extend_from_slice(&plain[2..]);
    assert!(u64::try_from(source.len()).unwrap() > CoverCopy::Browse.limit());

    let copy = make_copy(&source, CoverCopy::Browse).unwrap();
    assert_ne!(copy.bytes, source);
    assert_eq!(dimensions(&copy), (500, 300));
}

#[test]
fn a_png_is_made_by_libvips() {
    let mut png = std::io::Cursor::new(Vec::new());
    image::DynamicImage::ImageRgb8(image::RgbImage::from_pixel(40, 30, image::Rgb([1, 2, 3])))
        .write_to(&mut png, image::ImageFormat::Png)
        .unwrap();
    let copy = make_copy(png.get_ref(), CoverCopy::Browse).unwrap();
    assert_eq!(copy.format, CopyFormat::Jpeg);
    assert_eq!(dimensions(&copy), (40, 30));
}
