use super::*;

fn segment(marker: u8, payload: &[u8]) -> Vec<u8> {
    let mut bytes = vec![MARKER_START, marker];
    bytes.extend_from_slice(&u16::try_from(payload.len() + 2).unwrap().to_be_bytes());
    bytes.extend_from_slice(payload);
    bytes
}

/// A TIFF structure of the byte order, with one directory entry for the tag.
fn tiff(big_endian: bool, tag: u16, value: u16) -> Vec<u8> {
    let short = |v: u16| if big_endian { v.to_be_bytes() } else { v.to_le_bytes() };
    let long = |v: u32| if big_endian { v.to_be_bytes() } else { v.to_le_bytes() };
    let mut bytes = Vec::from(if big_endian { *b"MM" } else { *b"II" });
    bytes.extend_from_slice(&short(42));
    bytes.extend_from_slice(&long(8));
    bytes.extend_from_slice(&short(1));
    bytes.extend_from_slice(&short(tag));
    bytes.extend_from_slice(&short(SHORT_TYPE));
    bytes.extend_from_slice(&long(1));
    bytes.extend_from_slice(&short(value));
    bytes.extend_from_slice(&[0, 0, 0, 0, 0, 0]);
    bytes
}

fn exif(tiff: &[u8]) -> Vec<u8> {
    segment(APP1, &[EXIF_HEADER, tiff].concat())
}

const JFIF: &[u8] = b"JFIF\0\x01\x01\0\0\x01\0\x01\0\0";
const ICC: &[u8] = b"ICC_PROFILE\0\x01\x01profile bytes";
/// The start of scan and image data that holds bytes that look like markers.
const SCAN: &[u8] = &[0xFF, 0xDA, 0, 4, 1, 2, 0xFF, 0xE1, 0xFF, 0xFE, 1, 2, 3, 0xFF, 0xD9];

fn jpeg(segments: &[Vec<u8>]) -> Vec<u8> {
    [&[MARKER_START, SOI][..], &segments.concat(), SCAN].concat()
}

#[test]
fn exif_xmp_and_comments_go_and_every_other_byte_stays() {
    let source = jpeg(&[
        segment(0xE0, JFIF),
        exif(&tiff(true, 0x010F, 7)),
        segment(APP1, &[XMP_HEADER, b"<x:xmpmeta/>"].concat()),
        segment(APP1, &[EXTENDED_XMP_HEADER, b"more"].concat()),
        segment(0xE2, ICC),
        segment(COM, b"taken at a place"),
        segment(0xDB, &[0; 65]),
    ]);
    let expected = jpeg(&[segment(0xE0, JFIF), segment(0xE2, ICC), segment(0xDB, &[0; 65])]);
    assert_eq!(without_metadata(&source).unwrap(), expected);
}

#[test]
fn the_orientation_stays_and_nothing_else_of_the_exif() {
    for big_endian in [true, false] {
        let source = jpeg(&[segment(0xE0, JFIF), exif(&tiff(big_endian, ORIENTATION_TAG, 6))]);
        let expected = jpeg(&[segment(0xE0, JFIF), orientation_segment(6)]);
        assert_eq!(without_metadata(&source).unwrap(), expected);
        let kept = without_metadata(&source).unwrap();
        let exif_start = kept.windows(6).position(|window| window == EXIF_HEADER).unwrap();
        assert_eq!(exif_orientation(&kept[exif_start + 6..]), Some(6));
    }
}

#[test]
fn an_upright_or_missing_orientation_leaves_no_exif() {
    let upright = jpeg(&[exif(&tiff(true, ORIENTATION_TAG, 1))]);
    let other_field = jpeg(&[exif(&tiff(true, 0x010F, 6))]);
    assert_eq!(without_metadata(&upright).unwrap(), jpeg(&[]));
    assert_eq!(without_metadata(&other_field).unwrap(), jpeg(&[]));
}

#[test]
fn a_damaged_exif_leaves_no_exif() {
    let damaged = jpeg(&[exif(b"MM\0*\xFF\xFF\xFF\xFF")]);
    assert_eq!(without_metadata(&damaged).unwrap(), jpeg(&[]));
}

#[test]
fn the_image_data_after_the_scan_header_is_not_read_as_segments() {
    let source = jpeg(&[]);
    assert_eq!(without_metadata(&source).unwrap(), source);
}

#[test]
fn bytes_that_are_not_segments_are_refused() {
    assert!(without_metadata(b"not a jpeg").is_err());
    assert!(without_metadata(&[MARKER_START, SOI, MARKER_START, 0xE1, 0xFF, 0xFF]).is_err());
    assert!(without_metadata(&[MARKER_START, SOI]).is_err());
}

#[test]
fn the_orientation_is_read_from_the_first_exif_segment() {
    let source =
        jpeg(&[exif(&tiff(false, ORIENTATION_TAG, 8)), exif(&tiff(true, ORIENTATION_TAG, 3))]);
    assert_eq!(orientation(&source).unwrap(), Some(8));
    assert_eq!(orientation(&jpeg(&[exif(&tiff(true, ORIENTATION_TAG, 1))])).unwrap(), None);
    assert!(orientation(b"not a jpeg").is_err());
}

#[test]
fn stray_bytes_and_fill_bytes_before_a_marker_are_skipped() {
    let mut source = vec![MARKER_START, SOI, 0, 0, MARKER_START, MARKER_START];
    source.extend_from_slice(&segment(COM, b"note")[1..]);
    source.extend_from_slice(SCAN);
    assert_eq!(without_metadata(&source).unwrap(), jpeg(&[]));
    let mut with_fill = vec![MARKER_START, SOI, MARKER_START];
    with_fill.extend_from_slice(&exif(&tiff(true, ORIENTATION_TAG, 6)));
    with_fill.extend_from_slice(SCAN);
    assert_eq!(orientation(&with_fill).unwrap(), Some(6));
}
