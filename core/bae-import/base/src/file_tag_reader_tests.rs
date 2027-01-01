use super::*;
use bae_catalogs::remote_image::CoverImageType;
use bae_util::content_type::ContentType;
use bae_util::test_files::TestFolder;
use lofty::tag::{Tag, TagType};
use std::path::PathBuf;

const PLACEHOLDER_MP3: &[u8] = bae_audio::test_fixtures::PLACEHOLDER_MP3;

fn synchsafe(value: usize) -> [u8; 4] {
    [
        ((value >> 21) & 0x7f) as u8,
        ((value >> 14) & 0x7f) as u8,
        ((value >> 7) & 0x7f) as u8,
        (value & 0x7f) as u8,
    ]
}

fn legacy_id3v23_frame(id: &[u8; 4], value: &str) -> Vec<u8> {
    let (encoded, _, had_errors) = encoding_rs::WINDOWS_1251.encode(value);
    assert!(!had_errors);
    let size = encoded.len() + 1;
    let mut frame = Vec::with_capacity(10 + size);
    frame.extend_from_slice(id);
    frame.extend_from_slice(&(size as u32).to_be_bytes());
    frame.extend_from_slice(&[0, 0]);
    frame.push(0);
    frame.extend_from_slice(&encoded);
    frame
}

fn legacy_cyrillic_mp3() -> Vec<u8> {
    let mut frames = Vec::new();
    frames.extend(legacy_id3v23_frame(b"TIT2", "Название дорожки"));
    frames.extend(legacy_id3v23_frame(b"TPE1", "Имя исполнителя"));
    frames.extend(legacy_id3v23_frame(b"TALB", "Название альбома"));
    frames.extend(legacy_id3v23_frame(b"TPE2", "Исполнитель альбома"));

    let mut file = b"ID3\x03\x00\x00".to_vec();
    file.extend_from_slice(&synchsafe(frames.len()));
    file.extend(frames);

    let existing_tag_size = 10
        + PLACEHOLDER_MP3[6..10].iter().fold(0usize, |size, byte| (size << 7) | usize::from(*byte));
    file.extend_from_slice(&PLACEHOLDER_MP3[existing_tag_size..]);
    file
}

fn legacy_cyrillic_multivalue_mp3() -> Vec<u8> {
    let mut frames = legacy_id3v23_frame(b"TPE1", "Исполнитель Один");
    let separator = frames.len();
    frames.extend(legacy_id3v23_frame(b"TPE1", "Исполнитель Два"));
    let second_frame = frames.split_off(separator);
    let second_value = &second_frame[11..];
    let combined_size = frames.len() - 10 + 1 + second_value.len();
    frames[4..8].copy_from_slice(&(combined_size as u32).to_be_bytes());
    frames.push(0);
    frames.extend_from_slice(second_value);

    let mut file = b"ID3\x04\x00\x00".to_vec();
    file.extend_from_slice(&synchsafe(frames.len()));
    file.extend(frames);
    let existing_tag_size = 10
        + PLACEHOLDER_MP3[6..10].iter().fold(0usize, |size, byte| (size << 7) | usize::from(*byte));
    file.extend_from_slice(&PLACEHOLDER_MP3[existing_tag_size..]);
    file
}

fn legacy_cyrillic_id3v1_mp3() -> Vec<u8> {
    let existing_tag_size = 10
        + PLACEHOLDER_MP3[6..10].iter().fold(0usize, |size, byte| (size << 7) | usize::from(*byte));
    let mut file = PLACEHOLDER_MP3[existing_tag_size..].to_vec();
    let mut tag = [0_u8; 128];
    tag[..3].copy_from_slice(b"TAG");
    write_id3v1_field(&mut tag[3..33], "Название дорожки");
    write_id3v1_field(&mut tag[33..63], "Имя исполнителя");
    write_id3v1_field(&mut tag[63..93], "Название альбома");
    tag[127] = u8::MAX;
    file.extend_from_slice(&tag);
    file
}

fn write_id3v1_field(destination: &mut [u8], value: &str) {
    let (encoded, _, had_errors) = encoding_rs::WINDOWS_1251.encode(value);
    assert!(!had_errors);
    assert!(encoded.len() <= destination.len());
    destination[..encoded.len()].copy_from_slice(&encoded);
}

/// Placeholder JPEG bytes: a start-of-image marker, an APP0 marker and
/// a scan marker whose `0xff` bytes each need an unsynchronisation guard
/// byte, and an end-of-image marker.
const PLACEHOLDER_JPEG: &[u8] = &[
    0xff, 0xd8, 0xff, 0xe0, 0x00, 0x10, b'J', b'F', b'I', b'F', 0x00, 0xff, 0x00, 0xff, 0xda, 0x12,
    0x34, 0xff, 0xd9,
];

/// ID3v2 unsynchronisation: a `0x00` after every `0xff` that precedes a
/// byte of `0xe0` or more, or a `0x00`.
fn unsynchronise(data: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(data.len() * 2);
    for (index, byte) in data.iter().enumerate() {
        out.push(*byte);
        let next = data.get(index + 1).copied();
        if *byte == 0xff && next.is_some_and(|next| next >= 0xe0 || next == 0x00) {
            out.push(0x00);
        }
    }
    out
}

/// An ID3v2.4 tag the way some taggers write one: the header's
/// unsynchronisation flag set, and each frame unsynchronised with a data
/// length indicator (frame flags `0x0003`). A title frame follows the
/// picture so a misread picture size shows up as a lost title.
fn unsynchronised_id3v24_mp3(jpeg: &[u8]) -> Vec<u8> {
    fn frame(id: &[u8; 4], data: &[u8]) -> Vec<u8> {
        let stored = unsynchronise(data);
        let mut frame = Vec::new();
        frame.extend_from_slice(id);
        frame.extend_from_slice(&synchsafe(4 + stored.len()));
        frame.extend_from_slice(&[0x00, 0x03]);
        frame.extend_from_slice(&synchsafe(data.len()));
        frame.extend(stored);
        frame
    }
    let mut picture = vec![0x00];
    picture.extend_from_slice(b"image/jpeg\0");
    picture.push(0x03);
    picture.push(0x00);
    picture.extend_from_slice(jpeg);
    let mut title = vec![0x03];
    title.extend_from_slice("Track Alpha".as_bytes());

    let mut frames = frame(b"APIC", &picture);
    frames.extend(frame(b"TIT2", &title));

    let mut file = b"ID3\x04\x00\x80".to_vec();
    file.extend_from_slice(&synchsafe(frames.len()));
    file.extend(frames);
    let existing_tag_size = 10
        + PLACEHOLDER_MP3[6..10].iter().fold(0usize, |size, byte| (size << 7) | usize::from(*byte));
    file.extend_from_slice(&PLACEHOLDER_MP3[existing_tag_size..]);
    file
}

/// A track's ISRC is read off its tag as the tag writes it.
#[test]
fn a_tag_s_isrc_is_read() {
    let mut frames = legacy_id3v23_frame(b"TIT2", "Track Alpha");
    frames.extend(legacy_id3v23_frame(b"TSRC", "IT-00G-91-70501"));
    let mut file = b"ID3\x03\x00\x00".to_vec();
    file.extend_from_slice(&synchsafe(frames.len()));
    file.extend(frames);
    let existing_tag_size = 10
        + PLACEHOLDER_MP3[6..10].iter().fold(0usize, |size, byte| (size << 7) | usize::from(*byte));
    file.extend_from_slice(&PLACEHOLDER_MP3[existing_tag_size..]);
    let dir = TestFolder::new();
    let path = dir.write("01.mp3", file);

    assert_eq!(
        read_tags_at(&LoftyFileTagReader, &path, bae_util::test_files::place())
            .unwrap()
            .tags
            .delivery
            .isrcs,
        ["IT-00G-91-70501"]
    );
}

#[test]
fn embedded_cover_in_an_unsynchronised_id3v24_tag_reads_as_the_original_image() {
    let dir = TestFolder::new();
    let path = dir.write("01.mp3", unsynchronised_id3v24_mp3(PLACEHOLDER_JPEG));

    let pictures = embedded_pictures(&path).unwrap();

    assert_eq!(pictures, [(PLACEHOLDER_JPEG.to_vec(), ContentType::Jpeg, CoverImageType::Front)]);
    assert_eq!(
        read_tags_at(&LoftyFileTagReader, &path, bae_util::test_files::place())
            .unwrap()
            .tags
            .title
            .as_deref(),
        Some("Track Alpha")
    );
}

#[test]
fn lofty_reader_decodes_legacy_cyrillic_id3_text() {
    let dir = TestFolder::new();
    let path = dir.write("01.mp3", legacy_cyrillic_mp3());

    let read =
        read_tags_at(&LoftyFileTagReader, &path, bae_util::test_files::place()).unwrap().tags;

    assert_eq!(read.title.as_deref(), Some("Название дорожки"));
    assert_eq!(read.track_artists, ["Имя исполнителя"]);
    assert_eq!(read.album_title.as_deref(), Some("Название альбома"));
    assert_eq!(read.album_artists, ["Исполнитель альбома"]);
}

/// An ID3v2.4 frame of two values states both, each decoded.
#[test]
fn lofty_reader_keeps_each_value_of_an_id3v24_multivalue_frame() {
    let dir = TestFolder::new();
    let path = dir.write("01.mp3", legacy_cyrillic_multivalue_mp3());

    let read =
        read_tags_at(&LoftyFileTagReader, &path, bae_util::test_files::place()).unwrap().tags;

    assert_eq!(read.track_artists, ["Исполнитель Один", "Исполнитель Два"]);
}

#[test]
fn lofty_reader_decodes_legacy_cyrillic_id3v1_text() {
    let dir = TestFolder::new();
    let path = dir.write("01.mp3", legacy_cyrillic_id3v1_mp3());

    let read =
        read_tags_at(&LoftyFileTagReader, &path, bae_util::test_files::place()).unwrap().tags;

    assert_eq!(read.title.as_deref(), Some("Название дорожки"));
    assert_eq!(read.track_artists, ["Имя исполнителя"]);
    assert_eq!(read.album_title.as_deref(), Some("Название альбома"));
}

const PLACEHOLDER_FLAC: &[u8] = include_bytes!("../tests/fixtures/flac/01 Test Track 1.flac");
const PLACEHOLDER_M4A: &[u8] = bae_audio::test_fixtures::PLACEHOLDER_AAC;

/// A FLAC carrying these Vorbis comments, written to `folder`.
fn flac_with(folder: &TestFolder, comments: &[(&str, &str)]) -> std::path::PathBuf {
    let path = folder.write("01.flac", PLACEHOLDER_FLAC);
    let mut tag = lofty::ogg::tag::VorbisComments::default();
    for (key, value) in comments {
        tag.push((*key).to_string(), (*value).to_string());
    }
    crate::test_fixtures::save_tag(folder, &path, &tag);
    path
}

/// An MP4 file carrying these text atoms, written to `folder`.
fn m4a_with(folder: &TestFolder, atoms: &[([u8; 4], &str)]) -> std::path::PathBuf {
    use lofty::mp4::{Atom, AtomData, AtomIdent, Ilst};
    let path = folder.write("01.m4a", PLACEHOLDER_M4A);
    let mut ilst = Ilst::default();
    ilst.insert(Atom::new(
        AtomIdent::Fourcc(*b"\xa9nam"),
        AtomData::UTF8("Track Alpha".to_string()),
    ));
    for (fourcc, value) in atoms {
        ilst.insert(Atom::new(AtomIdent::Fourcc(*fourcc), AtomData::UTF8((*value).to_string())));
    }
    crate::test_fixtures::save_tag(folder, &path, &ilst);
    path
}

/// A file's label is read off `LABEL`, or `ORGANIZATION` where it has none,
/// and its copyright line as written.
#[test]
fn a_tag_s_label_and_copyright_are_read() {
    let dir = TestFolder::new();
    let read = read_tags_at(
        &LoftyFileTagReader,
        &flac_with(
            &dir,
            &[
                ("LABEL", "Imprint Name"),
                ("COPYRIGHT", "(C) 1999 Imprint Name (P) 1999 Imprint Name"),
            ],
        ),
        bae_util::test_files::place(),
    )
    .unwrap()
    .tags
    .delivery;
    assert_eq!(read.labels, ["Imprint Name"]);
    assert_eq!(read.copyrights, ["(C) 1999 Imprint Name (P) 1999 Imprint Name"]);
    let read = read_tags_at(
        &LoftyFileTagReader,
        &flac_with(&dir, &[("ORGANIZATION", "Other Imprint")]),
        bae_util::test_files::place(),
    )
    .unwrap()
    .tags
    .delivery;
    assert_eq!(read.labels, ["Other Imprint"]);
    assert_eq!(read.store, None);
    let read = read_tags_at(
        &LoftyFileTagReader,
        &flac_with(&dir, &[("LABEL", "Imprint Name"), ("LABEL", "Second Imprint")]),
        bae_util::test_files::place(),
    )
    .unwrap()
    .tags
    .delivery;
    assert_eq!(read.labels, ["Imprint Name", "Second Imprint"]);
}

/// Bandcamp's own comment marks a Bandcamp download; a comment of any other
/// kind marks nothing.
#[test]
fn bandcamp_s_comment_marks_a_bandcamp_download() {
    let dir = TestFolder::new();
    let read = read_tags_at(
        &LoftyFileTagReader,
        &flac_with(&dir, &[("COMMENT", "Visit https://artistname.bandcamp.com")]),
        bae_util::test_files::place(),
    )
    .unwrap();
    assert_eq!(read.tags.delivery.store, Some(StoreMarker::Bandcamp));
    let read = read_tags_at(
        &LoftyFileTagReader,
        &flac_with(&dir, &[("COMMENT", "Ripped with care")]),
        bae_util::test_files::place(),
    )
    .unwrap();
    assert_eq!(read.tags.delivery.store, None);
}

/// The atoms iTunes writes only into a purchase mark an iTunes purchase; its
/// catalog ids alone do not.
#[test]
fn an_itunes_purchase_is_marked_by_its_purchase_atoms() {
    let dir = TestFolder::new();
    for atom in [*b"purd", *b"apID", *b"ownr"] {
        let read = read_tags_at(
            &LoftyFileTagReader,
            &m4a_with(&dir, &[(atom, "placeholder")]),
            bae_util::test_files::place(),
        )
        .unwrap();
        assert_eq!(read.tags.delivery.store, Some(StoreMarker::ITunesPurchase), "{atom:?}");
    }
    let read = read_tags_at(
        &LoftyFileTagReader,
        &m4a_with(&dir, &[(*b"cnID", "1")]),
        bae_util::test_files::place(),
    )
    .unwrap();
    assert_eq!(read.tags.delivery.store, None);
}

/// Every value of a multi-valued comment is its own: two `ARTIST` comments
/// are two artists, and a value written twice is stated once.
#[test]
fn every_artist_a_file_names_is_read() {
    let dir = TestFolder::new();
    let read = read_tags_at(
        &LoftyFileTagReader,
        &flac_with(
            &dir,
            &[
                ("ARTIST", "Artist Alpha"),
                ("ARTIST", "Artist Beta"),
                ("ARTIST", "Artist Alpha"),
                ("ALBUMARTIST", "Artist Alpha"),
                ("ALBUMARTIST", " "),
            ],
        ),
        bae_util::test_files::place(),
    )
    .unwrap()
    .tags;
    assert_eq!(read.track_artists, ["Artist Alpha", "Artist Beta"]);
    assert_eq!(read.album_artists, ["Artist Alpha"]);
}

/// Every date a file's tags state names its year, each once, in the order
/// the keys are read: the recording date, the year, the release date, the
/// original release date.
#[test]
fn every_year_a_file_s_dates_name_is_read() {
    let dir = TestFolder::new();
    let read = read_tags_at(
        &LoftyFileTagReader,
        &flac_with(
            &dir,
            &[
                ("DATE", "2005-03-01"),
                ("ORIGINALDATE", "1971"),
                ("RELEASEDATE", "2005"),
                ("YEAR", "notayear"),
            ],
        ),
        bae_util::test_files::place(),
    )
    .unwrap()
    .tags;
    assert_eq!(read.years, [2005, 1971]);
    let read = read_tags_at(
        &LoftyFileTagReader,
        &flac_with(&dir, &[("TITLE", "Track Alpha")]),
        bae_util::test_files::place(),
    )
    .unwrap()
    .tags;
    assert!(read.years.is_empty());
}

/// A date names the first four digits of each run of four or more.
#[test]
fn a_date_names_each_year_it_writes() {
    let years = |date| years_in_date(date).collect::<Vec<_>>();
    assert_eq!(years("1970"), [1970]);
    assert_eq!(years("1970-02-03"), [1970]);
    assert_eq!(years("19700203"), [1970]);
    assert_eq!(years("2000 / 2004"), [2000, 2004]);
    assert!(years("rem 99").is_empty());
    assert!(years("0000").is_empty());
}

/// The compilation flag is read as set only when it says 1.
#[test]
fn the_compilation_flag_is_read() {
    let dir = TestFolder::new();
    let flagged = |value: &str| {
        read_tags_at(
            &LoftyFileTagReader,
            &flac_with(&dir, &[("COMPILATION", value)]),
            bae_util::test_files::place(),
        )
        .unwrap()
        .tags
        .compilation
    };
    assert!(flagged("1"));
    assert!(!flagged("0"));
}

/// A few JPEG SOI/EOI bytes — enough to round-trip as opaque cover
/// data; the embedded-cover read never decodes the image.
const JPEG_BYTES: &[u8] = &[0xFF, 0xD8, 0xFF, 0xE0, 0x00, 0x10, 0xFF, 0xD9];

/// Copy the FLAC fixture into `dir/{name}` and embed a picture with the
/// given type and MIME. Returns the destination path.
fn copy_with_picture(
    folder: &TestFolder,
    name: &str,
    pic_type: lofty::picture::PictureType,
    mime: lofty::picture::MimeType,
    data: &[u8],
) -> PathBuf {
    use lofty::picture::Picture;

    let src = crate::test_fixtures::flac_dir().join("01 Test Track 1.flac");
    let dest = folder.copy_fixture(&src, name);
    let mut tagged = crate::test_fixtures::read_tagged(folder, &dest);
    let mut tag = Tag::new(TagType::VorbisComments);
    tag.set_title("Track".to_string());
    tag.push_picture(Picture::unchecked(data.to_vec()).pic_type(pic_type).mime_type(mime).build());
    tagged.insert_tag(tag);
    crate::test_fixtures::save_tagged(folder, &dest, &tagged);
    dest
}

/// The pictures a file's tag read carries, in the tag's order, each with its
/// bytes, format and type.
fn embedded_pictures(
    path: &std::path::Path,
) -> Result<Vec<(Vec<u8>, ContentType, CoverImageType)>, crate::file_tag_reader::TagReadFailure> {
    read_tags_at(&crate::file_tag_reader::LoftyFileTagReader, path, bae_util::test_files::place())
        .map(|read| {
            read.pictures
                .into_iter()
                .map(|read| (read.picture.data, read.picture.content_type, read.picture_type))
                .collect()
        })
}

/// An embedded front cover is read and mapped to its `ContentType`.
#[test]
fn tag_read_cover_returns_front_cover() {
    let temp = TestFolder::new();
    let f = copy_with_picture(
        &temp,
        "01.flac",
        lofty::picture::PictureType::CoverFront,
        lofty::picture::MimeType::Jpeg,
        JPEG_BYTES,
    );
    assert_eq!(
        embedded_pictures(&f).unwrap(),
        [(JPEG_BYTES.to_vec(), ContentType::Jpeg, CoverImageType::Front)]
    );
}

/// No embedded picture → none (the caller falls through to no cover).
#[test]
fn tag_read_cover_none_when_no_picture() {
    let temp = TestFolder::new();
    let src = crate::test_fixtures::flac_dir().join("01 Test Track 1.flac");
    let dest = temp.path().join("01.flac");
    temp.copy_fixture(&src, &dest);
    assert!(embedded_pictures(&dest).unwrap().is_empty());
}

/// A file that carries both a back and a front cover keeps both pictures, in
/// the tag's order, each with its type.
#[test]
fn tag_read_keeps_every_picture_in_tag_order() {
    use lofty::picture::{MimeType, Picture, PictureType};

    let temp = TestFolder::new();
    let src = crate::test_fixtures::flac_dir().join("01 Test Track 1.flac");
    let dest = temp.path().join("01.flac");
    temp.copy_fixture(&src, &dest);
    let mut tagged = crate::test_fixtures::read_tagged(&temp, &dest);
    let mut tag = Tag::new(TagType::VorbisComments);
    tag.set_title("Track".to_string());
    // Back cover pushed first, front cover second.
    tag.push_picture(
        Picture::unchecked(vec![0x89, b'P', b'N', b'G'])
            .pic_type(PictureType::CoverBack)
            .mime_type(MimeType::Png)
            .build(),
    );
    tag.push_picture(
        Picture::unchecked(JPEG_BYTES.to_vec())
            .pic_type(PictureType::CoverFront)
            .mime_type(MimeType::Jpeg)
            .build(),
    );
    tagged.insert_tag(tag);
    crate::test_fixtures::save_tagged(&temp, &dest, &tagged);

    assert_eq!(
        embedded_pictures(&dest).unwrap(),
        [
            (vec![0x89, b'P', b'N', b'G'], ContentType::Png, CoverImageType::Back),
            (JPEG_BYTES.to_vec(), ContentType::Jpeg, CoverImageType::Front),
        ]
    );
}

/// A back-cover-only file still carries its picture, typed as a back cover.
#[test]
fn tag_read_types_a_back_picture_as_back() {
    let temp = TestFolder::new();
    let f = copy_with_picture(
        &temp,
        "01.flac",
        lofty::picture::PictureType::CoverBack,
        lofty::picture::MimeType::Jpeg,
        JPEG_BYTES,
    );
    assert_eq!(
        embedded_pictures(&f).unwrap(),
        [(JPEG_BYTES.to_vec(), ContentType::Jpeg, CoverImageType::Back)]
    );
}

/// A picture in an unsupported MIME (lofty `Tiff`) is left out rather than
/// stored as a cover the library can't render.
#[test]
fn tag_read_cover_none_for_unsupported_mime() {
    let temp = TestFolder::new();
    let f = copy_with_picture(
        &temp,
        "01.flac",
        lofty::picture::PictureType::CoverFront,
        lofty::picture::MimeType::Tiff,
        &[0x49, 0x49, 0x2A, 0x00],
    );
    assert!(embedded_pictures(&f).unwrap().is_empty());
}

#[test]
fn unsupported_front_picture_does_not_hide_supported_embedded_picture() {
    use lofty::picture::{MimeType, Picture, PictureType};

    for (mime, bytes, expected_type) in [
        (MimeType::Gif, bae_util::test_cover_art::SOLID_GIF, ContentType::Gif),
        (
            MimeType::Unknown("image/webp".to_string()),
            bae_util::test_cover_art::SOLID_WEBP,
            ContentType::Webp,
        ),
    ] {
        let temp = TestFolder::new();
        let dest =
            copy_with_picture(&temp, "01.flac", PictureType::CoverFront, MimeType::Bmp, b"BM");
        let mut tagged = crate::test_fixtures::read_tagged(&temp, &dest);
        let tag = tagged.primary_tag_mut().unwrap();
        tag.push_picture(
            Picture::unchecked(bytes.to_vec())
                .pic_type(PictureType::CoverBack)
                .mime_type(mime)
                .build(),
        );
        crate::test_fixtures::save_tagged(&temp, &dest, &tagged);

        assert_eq!(
            embedded_pictures(&dest).unwrap(),
            [(bytes.to_vec(), expected_type, CoverImageType::Back)]
        );
    }
}

/// Bytes that hold no tags lofty parses are a fact of the file; a file that
/// can't be opened is a fault of reading it, and names the file.
#[test]
fn a_read_tells_tags_that_do_not_parse_from_a_file_that_cannot_be_read() {
    let dir = TestFolder::new();
    let garbage = dir.write("01.flac", vec![7u8; 4096]);
    let missing = dir.path().join("02.flac");

    let garbage_read =
        read_tags_at(&LoftyFileTagReader, &garbage, bae_util::test_files::place()).map(|_| ());
    let missing_read =
        read_tags_at(&LoftyFileTagReader, &missing, bae_util::test_files::place()).map(|_| ());

    assert!(matches!(garbage_read, Err(TagReadFailure::Unparseable(_))), "{garbage_read:?}");
    // 2 is the system's "no such file" on every platform bae runs on.
    assert!(
        matches!(
            &missing_read,
            Err(TagReadFailure::Fault { detail, system_error: Some(2), .. })
                if detail.contains("02.flac")
        ),
        "{missing_read:?}"
    );
}

/// coven's bytes of a file, whose read fails once `readable` of them are read.
struct CutOff {
    bytes: std::io::Cursor<Vec<u8>>,
    readable: u64,
}

impl std::io::Read for CutOff {
    fn read(&mut self, buffer: &mut [u8]) -> std::io::Result<usize> {
        let left = self.readable.saturating_sub(self.bytes.position());
        if left == 0 {
            return Err(std::io::Error::other(coven::FileReadError::NoStorage));
        }
        let length = buffer.len().min(left.try_into().unwrap_or(usize::MAX));
        std::io::Read::read(&mut self.bytes, &mut buffer[..length])
    }
}

impl std::io::Seek for CutOff {
    fn seek(&mut self, to: std::io::SeekFrom) -> std::io::Result<u64> {
        std::io::Seek::seek(&mut self.bytes, to)
    }
}

#[test]
fn tags_are_read_from_a_source_of_bytes() {
    let mut source = std::io::Cursor::new(crate::test_fixtures::tagged_flac_bytes("Track Alpha"));

    let read = read_stored_tags(&LoftyFileTagReader, std::path::Path::new("01.flac"), &mut source)
        .unwrap()
        .tags;

    assert_eq!(read.title.as_deref(), Some("Track Alpha"));
}

#[test]
fn a_source_that_fails_in_the_middle_keeps_its_file_read_error() {
    let mut source = CutOff {
        bytes: std::io::Cursor::new(crate::test_fixtures::tagged_flac_bytes("Track Alpha")),
        readable: 16,
    };

    let failure =
        read_stored_tags(&LoftyFileTagReader, std::path::Path::new("01.flac"), &mut source)
            .map(|_| ())
            .expect_err("the source fails");

    assert!(
        matches!(failure, StoredTagFailure::Read(coven::FileReadError::NoStorage)),
        "{failure:?}"
    );
}
