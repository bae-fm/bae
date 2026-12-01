//! Removing a JPEG's personal metadata without touching its image data.
//!
//! A camera's photo carries its GPS position and camera details in EXIF, and
//! often more in XMP and comments. [`without_metadata`] copies every other byte
//! of the file as it is, so it costs no quality. The EXIF segment is replaced
//! by one that holds only the orientation field, which tells a viewer which way
//! up the picture goes, since turning JPEG data without a re-encode works only
//! when the image's sides are whole blocks.

const MARKER_START: u8 = 0xFF;
const SOI: u8 = 0xD8;
const SOS: u8 = 0xDA;
const APP1: u8 = 0xE1;
const APP2: u8 = 0xE2;
const COM: u8 = 0xFE;

const ICC_HEADER: &[u8] = b"ICC_PROFILE\0";
const EXIF_HEADER: &[u8] = b"Exif\0\0";
const XMP_HEADER: &[u8] = b"http://ns.adobe.com/xap/1.0/\0";
const EXTENDED_XMP_HEADER: &[u8] = b"http://ns.adobe.com/xmp/extension/\0";

/// The EXIF tag of the orientation, a 16-bit value from 1 to 8.
const ORIENTATION_TAG: u16 = 0x0112;
const SHORT_TYPE: u16 = 3;

/// A segment of a JPEG's headers: its marker, and where its bytes, marker
/// included, start and end.
struct Segment {
    marker: u8,
    start: usize,
    end: usize,
}

impl Segment {
    /// The bytes after the marker and the two length bytes.
    fn payload<'a>(&self, jpeg: &'a [u8]) -> &'a [u8] {
        jpeg.get(self.start + 4..self.end).unwrap_or_default()
    }

    fn is_exif(&self, jpeg: &[u8]) -> bool {
        self.marker == APP1 && self.payload(jpeg).starts_with(EXIF_HEADER)
    }
}

/// The segments of `jpeg` before its image data, and where the image data
/// starts. A file whose headers do not parse as JPEG segments is refused.
fn header_segments(jpeg: &[u8]) -> Result<(Vec<Segment>, usize), String> {
    if jpeg.get(..2) != Some(&[MARKER_START, SOI]) {
        return Err("The JPEG does not start with its start marker".to_string());
    }
    let mut segments = Vec::new();
    let mut at = 2;
    loop {
        let (marker, end) = segment_at(jpeg, at)?;
        if marker == SOS {
            return Ok((segments, at));
        }
        segments.push(Segment { marker, start: at, end });
        at = end;
    }
}

/// `jpeg` without its EXIF, XMP and comment segments, except that a file whose
/// EXIF gives an orientation other than the upright default gets a new EXIF
/// segment with that field alone, in the place of the first EXIF segment. Every
/// other byte is copied unchanged. A file whose headers do not parse as JPEG
/// segments is refused.
pub fn without_metadata(jpeg: &[u8]) -> Result<Vec<u8>, String> {
    let (segments, scan_start) = header_segments(jpeg)?;
    let mut out = Vec::with_capacity(jpeg.len());
    out.extend_from_slice(&jpeg[..2]);
    let mut exif_seen = false;
    for segment in &segments {
        let payload = segment.payload(jpeg);
        let is_exif = segment.is_exif(jpeg);
        let dropped = segment.marker == COM
            || is_exif
            || (segment.marker == APP1
                && (payload.starts_with(XMP_HEADER) || payload.starts_with(EXTENDED_XMP_HEADER)));
        if is_exif && !exif_seen {
            exif_seen = true;
            // A later EXIF segment's orientation is not read: viewers read
            // the first.
            if let Some(value) = exif_orientation(&payload[EXIF_HEADER.len()..]) {
                out.extend_from_slice(&orientation_segment(value));
            }
        }
        if !dropped {
            out.extend_from_slice(&jpeg[segment.start..segment.end]);
        }
    }
    out.extend_from_slice(&jpeg[scan_start..]);
    Ok(out)
}

/// The orientation, from 2 to 8, that the first EXIF segment of `jpeg` gives.
/// Absent for an upright picture, a file with no EXIF and one whose headers or
/// EXIF do not parse.
pub fn orientation(jpeg: &[u8]) -> Option<u16> {
    let (segments, _) = header_segments(jpeg).ok()?;
    let exif = segments.iter().find(|segment| segment.is_exif(jpeg))?;
    exif_orientation(&exif.payload(jpeg)[EXIF_HEADER.len()..])
}

/// The colour profile of `jpeg`, joined from the numbered pieces its APP2
/// segments carry. Absent when the file has none or its pieces are incomplete.
pub fn icc_profile(jpeg: &[u8]) -> Option<Vec<u8>> {
    let (segments, _) = header_segments(jpeg).ok()?;
    let mut pieces: Vec<(u8, u8, &[u8])> = segments
        .iter()
        .filter(|segment| segment.marker == APP2)
        .filter_map(|segment| {
            let rest = segment.payload(jpeg).strip_prefix(ICC_HEADER)?;
            let (&[number, count], data) = rest.split_first_chunk::<2>()?;
            Some((number, count, data))
        })
        .collect();
    pieces.sort_by_key(|piece| piece.0);
    let count = usize::from(pieces.first()?.1);
    let complete = pieces.len() == count
        && pieces.iter().enumerate().all(|(index, piece)| {
            usize::from(piece.0) == index + 1 && usize::from(piece.1) == count
        });
    complete.then(|| pieces.into_iter().flat_map(|piece| piece.2.iter().copied()).collect())
}

/// The marker at `at` and where its segment ends, which is the marker's own end
/// for a marker with no length.
fn segment_at(jpeg: &[u8], mut at: usize) -> Result<(u8, usize), String> {
    let truncated = || "The JPEG is cut off inside its headers".to_string();
    if *jpeg.get(at).ok_or_else(truncated)? != MARKER_START {
        return Err("The JPEG has bytes where a marker belongs".to_string());
    }
    // Any number of 0xFF fill bytes may precede a marker's code.
    while *jpeg.get(at + 1).ok_or_else(truncated)? == MARKER_START {
        at += 1;
    }
    let marker = jpeg[at + 1];
    if marker == SOS {
        return Ok((marker, at));
    }
    // Markers without a length: TEM, the restart markers, SOI and EOI.
    if marker == 0x01 || (0xD0..=0xD9).contains(&marker) {
        return Ok((marker, at + 2));
    }
    let length = jpeg.get(at + 2..at + 4).ok_or_else(truncated)?;
    let length = usize::from(u16::from_be_bytes([length[0], length[1]]));
    if length < 2 || at + 2 + length > jpeg.len() {
        return Err(truncated());
    }
    Ok((marker, at + 2 + length))
}

/// The orientation of the TIFF structure `tiff`, when it is a value from 2 to 8:
/// 1 is the upright default, which a viewer assumes when the field is absent.
fn exif_orientation(tiff: &[u8]) -> Option<u16> {
    let big_endian = match tiff.get(..2)? {
        b"MM" => true,
        b"II" => false,
        _ => return None,
    };
    let short = |at: usize| -> Option<u16> {
        let bytes = [*tiff.get(at)?, *tiff.get(at + 1)?];
        Some(if big_endian { u16::from_be_bytes(bytes) } else { u16::from_le_bytes(bytes) })
    };
    let long = |at: usize| -> Option<usize> {
        let bytes = [*tiff.get(at)?, *tiff.get(at + 1)?, *tiff.get(at + 2)?, *tiff.get(at + 3)?];
        let value = if big_endian { u32::from_be_bytes(bytes) } else { u32::from_le_bytes(bytes) };
        usize::try_from(value).ok()
    };
    if short(2)? != 42 {
        return None;
    }
    let first_directory = long(4)?;
    let entries = usize::from(short(first_directory)?);
    (0..entries).find_map(|index| {
        let entry = first_directory + 2 + index * 12;
        if short(entry)? != ORIENTATION_TAG || short(entry + 2)? != SHORT_TYPE {
            return None;
        }
        let value = short(entry + 8)?;
        (2..=8).contains(&value).then_some(value)
    })
}

/// An EXIF segment that holds the orientation field alone.
fn orientation_segment(orientation: u16) -> Vec<u8> {
    let mut tiff = Vec::new();
    // Big-endian byte order, the TIFF magic number and the first directory's
    // offset.
    tiff.extend_from_slice(b"MM\0\x2A\0\0\0\x08");
    // One entry: the tag, a short, a count of one, the value padded to four
    // bytes. No next directory follows.
    tiff.extend_from_slice(&1u16.to_be_bytes());
    tiff.extend_from_slice(&ORIENTATION_TAG.to_be_bytes());
    tiff.extend_from_slice(&SHORT_TYPE.to_be_bytes());
    tiff.extend_from_slice(&1u32.to_be_bytes());
    tiff.extend_from_slice(&orientation.to_be_bytes());
    tiff.extend_from_slice(&[0, 0]);
    tiff.extend_from_slice(&[0, 0, 0, 0]);

    let length = u16::try_from(2 + EXIF_HEADER.len() + tiff.len())
        .expect("a one-field EXIF segment is a few dozen bytes");
    let mut segment = vec![MARKER_START, APP1];
    segment.extend_from_slice(&length.to_be_bytes());
    segment.extend_from_slice(EXIF_HEADER);
    segment.extend_from_slice(&tiff);
    segment
}

#[cfg(test)]
#[path = "jpeg_metadata_tests.rs"]
mod tests;
