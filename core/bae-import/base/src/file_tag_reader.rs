//! Reading one audio file's tags with lofty: what its tags state, what a
//! label or store wrote there, and its embedded artwork, with the legacy
//! ID3 text encodings decoded as the file wrote them.

use super::file_tag_snapshot::{DeliveryTags, FileTags, TagPictureRead};
use super::track_numbers::TrackNumbers;
use bae_catalogs::StoreMarker;
use coven::LeasePlace;
use lofty::config::ParseOptions;
use lofty::file::{AudioFile, FileType};
use lofty::id3::v2::{Frame, Id3v2Tag, Id3v2Version};
use lofty::prelude::*;
use lofty::probe::Probe;
use lofty::tag::TagType;
use lofty::TextEncoding;
use std::io::{BufReader, Read, Seek, SeekFrom};
use std::path::Path;

pub struct FileTagRead {
    pub tags: FileTags,
    /// The pictures its tag embeds in a format a cover can be made from, in
    /// the tag's order.
    pub pictures: Vec<TagPictureRead>,
}

/// One file's bytes as a reader parses them.
pub trait TagSource: Read + Seek {}

impl<T: Read + Seek> TagSource for T {}

pub trait FileTagReader: Send + Sync {
    /// The tags of the file at `path`, whose bytes are `source`, at whatever
    /// position an earlier read left it. `path` says the file's format and
    /// names it in a failure.
    fn read(&self, path: &Path, source: &mut dyn TagSource) -> Result<FileTagRead, TagReadFailure>;
}

/// The tags of the file at `path` as `reader` reads them, which opens the file
/// in `place`.
#[expect(
    clippy::disallowed_methods,
    reason = "file system: reads the person's folder before coven records its files"
)]
pub fn read_tags_at(
    reader: &dyn FileTagReader,
    path: &Path,
    place: LeasePlace,
) -> Result<FileTagRead, TagReadFailure> {
    #[cfg(any(test, feature = "test-instrumentation"))]
    crate::test_reads::record(crate::test_reads::FileRead::SongOpen, path);
    let mut file = place.open(path).map_err(|error| TagReadFailure::Fault {
        detail: format!("failed to open {}: {error}", path.display()),
        kind: error.kind(),
        system_error: error.raw_os_error(),
    })?;
    reader.read(path, &mut *file)
}

/// The tags of the stored file named `name`, read from coven's bytes of it.
pub fn read_stored_tags(
    reader: &dyn FileTagReader,
    name: &Path,
    source: &mut dyn TagSource,
) -> Result<FileTagRead, StoredTagFailure> {
    let mut source = KeepingFailure { source, failure: None };
    let read = reader.read(name, &mut source);
    match source.failure {
        Some(error) => Err(StoredTagFailure::Read(error)),
        None => read.map_err(StoredTagFailure::Tags),
    }
}

/// Why a stored file's tags were not read.
#[derive(Debug)]
pub enum StoredTagFailure {
    /// coven could not read its bytes, for this reason.
    Read(coven::FileReadError),
    /// Its bytes were read, or asked for wrongly, and gave no tags.
    Tags(TagReadFailure),
}

/// A source that keeps the [`coven::FileReadError`] of its first failed read,
/// which a parser would give back as text.
struct KeepingFailure<'a> {
    source: &'a mut dyn TagSource,
    failure: Option<coven::FileReadError>,
}

impl Read for KeepingFailure<'_> {
    fn read(&mut self, buffer: &mut [u8]) -> std::io::Result<usize> {
        self.source.read(buffer).map_err(|error| match error.downcast::<coven::FileReadError>() {
            Ok(failure) => {
                let kind = std::io::Error::other(failure.to_string());
                self.failure.get_or_insert(failure);
                kind
            }
            Err(error) => error,
        })
    }
}

impl Seek for KeepingFailure<'_> {
    fn seek(&mut self, to: SeekFrom) -> std::io::Result<u64> {
        self.source.seek(to)
    }
}

/// Why one file's tags were not read.
#[derive(Debug, Clone, PartialEq)]
pub enum TagReadFailure {
    /// Its bytes hold no tags that parse, for this reason: a fact of the file
    /// at the size and modification time it was read at, which another read
    /// of the same bytes finds again.
    Unparseable(String),
    /// The file could not be read: a fault of reading it then, such as a
    /// share that went away, which says nothing of the file. `detail` names
    /// the file, and `kind` and `system_error` are the I/O error's.
    Fault { detail: String, kind: std::io::ErrorKind, system_error: Option<i32> },
}

pub struct LoftyFileTagReader;

impl FileTagReader for LoftyFileTagReader {
    /// Parses `source` once: the concrete format's own reading, for the ID3v2
    /// frames and MP4 atoms only it keeps, is the one the generic tag is taken
    /// from.
    fn read(&self, path: &Path, source: &mut dyn TagSource) -> Result<FileTagRead, TagReadFailure> {
        let file_type = FileType::from_path(path);
        source.rewind().map_err(|error| TagReadFailure::Fault {
            detail: format!("failed to seek to the start of {}: {error}", path.display()),
            kind: error.kind(),
            system_error: error.raw_os_error(),
        })?;
        let mut reader = BufReader::new(source);
        let parsed = parse(&mut reader, path, file_type)?;
        let tag = bae_audio::tag_art::primary_tag(&parsed.tagged);
        let store = store_marker(parsed.itunes_purchase, tag);
        let Some(tag) = tag else {
            return Ok(FileTagRead {
                tags: FileTags {
                    delivery: DeliveryTags { store, ..DeliveryTags::default() },
                    ..FileTags::untagged()
                },
                pictures: Vec::new(),
            });
        };
        let legacy = match tag.tag_type() {
            TagType::Id3v2 => match parsed.id3v2 {
                Id3v2Frames::Kept(Some(legacy)) => legacy,
                Id3v2Frames::Kept(None) => {
                    return Err(TagReadFailure::Unparseable(
                        "it reads as ID3v2-tagged but holds no ID3v2 tag".to_string(),
                    ))
                }
                Id3v2Frames::Unkept => {
                    return Err(TagReadFailure::Unparseable(
                        "it holds an ID3v2 tag in an audio format that cannot keep its frames' encoding"
                            .to_string(),
                    ))
                }
            },
            TagType::Id3v1 => legacy_id3v1_text(&mut reader, path)?,
            _ => LegacyTagText::default(),
        };
        let values = |legacy: Option<Vec<String>>, key: ItemKey| {
            stated_values(
                legacy.unwrap_or_else(|| tag.get_strings(key).map(String::from).collect()),
            )
        };
        Ok(FileTagRead {
            tags: FileTags {
                title: non_empty(legacy.title.or_else(|| tag.title().map(String::from))),
                track_artists: values(legacy.track_artists, ItemKey::TrackArtist),
                album_title: non_empty(
                    legacy.album_title.or_else(|| tag.album().map(String::from)),
                ),
                album_artists: values(legacy.album_artists, ItemKey::AlbumArtist),
                compilation: tag
                    .get_string(ItemKey::FlagCompilation)
                    .is_some_and(|flag| flag.trim() == "1"),
                years: tag_years(tag),
                numbers: TrackNumbers::of_tag(tag),
                delivery: DeliveryTags {
                    isrcs: values(None, ItemKey::Isrc),
                    labels: values(legacy.labels, ItemKey::Label),
                    copyrights: values(legacy.copyrights, ItemKey::CopyrightMessage),
                    store,
                },
            },
            pictures: bae_audio::tag_art::tag_pictures(tag)
                .into_iter()
                .map(TagPictureRead::of)
                .collect(),
        })
    }
}

/// One file as lofty parses it: its tags, and what only its concrete format's
/// reading says.
struct ParsedFile {
    tagged: lofty::file::TaggedFile,
    id3v2: Id3v2Frames,
    /// Whether an MP4 file carries an atom iTunes writes only into a purchase.
    itunes_purchase: bool,
}

/// The ID3v2 frames a format keeps as they were written, which a tag that
/// names its own encoding wrongly is decoded from.
enum Id3v2Frames {
    /// The format keeps them: the legacy text of its ID3v2 tag, when it has
    /// one.
    Kept(Option<LegacyTagText>),
    /// The format keeps none of its own.
    Unkept,
}

/// Parse the file `reader` reads, of `file_type` as its extension says, once.
fn parse(
    reader: &mut BufReader<&mut dyn TagSource>,
    path: &Path,
    file_type: Option<FileType>,
) -> Result<ParsedFile, TagReadFailure> {
    use lofty::mp4::{AtomIdent, Mp4File};
    let options = ParseOptions::new().read_properties(false);
    let parsed = match file_type {
        Some(FileType::Aac) => parse_keeping_id3v2::<lofty::aac::AacFile>(reader, options),
        Some(FileType::Aiff) => parse_keeping_id3v2::<lofty::iff::aiff::AiffFile>(reader, options),
        Some(FileType::Ape) => parse_keeping_id3v2::<lofty::ape::ApeFile>(reader, options),
        Some(FileType::Flac) => parse_keeping_id3v2::<lofty::flac::FlacFile>(reader, options),
        Some(FileType::Mpeg) => parse_keeping_id3v2::<lofty::mpeg::MpegFile>(reader, options),
        Some(FileType::Mpc) => parse_keeping_id3v2::<lofty::musepack::MpcFile>(reader, options),
        Some(FileType::Wav) => parse_keeping_id3v2::<lofty::iff::wav::WavFile>(reader, options),
        Some(FileType::Mp4) => Mp4File::read_from(reader, options).map(|parsed| {
            let itunes_purchase = parsed.ilst().is_some_and(|ilst| {
                [*b"purd", *b"apID", *b"ownr"]
                    .iter()
                    .any(|atom| ilst.get(&AtomIdent::Fourcc(*atom)).is_some())
            });
            ParsedFile { tagged: parsed.into(), id3v2: Id3v2Frames::Unkept, itunes_purchase }
        }),
        other => match other {
            Some(file_type) => Probe::with_file_type(reader, file_type),
            None => Probe::new(reader),
        }
        .options(options)
        .read()
        .map(|tagged| ParsedFile {
            tagged,
            id3v2: Id3v2Frames::Unkept,
            itunes_purchase: false,
        }),
    };
    parsed.map_err(|error| parse_failure(path, &error))
}

/// What lofty's failure to parse the file at `path` was: an I/O error below it
/// other than the file's ending early is a fault of reading the file, and
/// anything else is the bytes'.
fn parse_failure(path: &Path, error: &lofty::error::FileParseError) -> TagReadFailure {
    let chain = bae_util::error_text::CauseChain(error);
    let mut cause: Option<&(dyn std::error::Error + 'static)> = Some(error);
    while let Some(error) = cause {
        if let Some(io) = error.downcast_ref::<std::io::Error>() {
            if io.kind() != std::io::ErrorKind::UnexpectedEof {
                return TagReadFailure::Fault {
                    detail: format!("failed to read tags from {}: {chain}", path.display()),
                    kind: io.kind(),
                    system_error: io.raw_os_error(),
                };
            }
        }
        cause = error.source();
    }
    TagReadFailure::Unparseable(chain.to_string())
}

/// The file parsed as the format `F`, which keeps its ID3v2 frames, with the
/// legacy text of its ID3v2 tag.
fn parse_keeping_id3v2<F>(
    reader: &mut BufReader<&mut dyn TagSource>,
    options: ParseOptions,
) -> Result<ParsedFile, lofty::error::FileParseError>
where
    F: AudioFile + HasId3v2Tag + Into<lofty::file::TaggedFile>,
{
    let parsed = F::read_from(reader, options)?;
    let legacy = parsed.id3v2_tag().map(legacy_id3v2_text);
    Ok(ParsedFile {
        tagged: parsed.into(),
        id3v2: Id3v2Frames::Kept(legacy),
        itunes_purchase: false,
    })
}

/// `values` as a tag states them: each trimmed, blank ones dropped, and a
/// value written twice kept once.
fn stated_values(values: Vec<String>) -> Vec<String> {
    let mut stated: Vec<String> = Vec::with_capacity(values.len());
    for value in values {
        if let Some(value) = non_empty(Some(value)) {
            if !stated.contains(&value) {
                stated.push(value);
            }
        }
    }
    stated
}

/// The text of a tag that names its own encoding wrongly, decoded from its
/// bytes (see [`bae_util::text_encoding`]). A field is `None` where the tag holds
/// no such text for it, and the tag's own reading of it stands.
#[derive(Default)]
struct LegacyTagText {
    title: Option<String>,
    track_artists: Option<Vec<String>>,
    album_title: Option<String>,
    album_artists: Option<Vec<String>>,
    labels: Option<Vec<String>>,
    copyrights: Option<Vec<String>>,
}

/// The store a file's tags say sold it, if any — see [`StoreMarker`].
fn store_marker(itunes_purchase: bool, tag: Option<&lofty::tag::Tag>) -> Option<StoreMarker> {
    if itunes_purchase {
        return Some(StoreMarker::ITunesPurchase);
    }
    let bandcamp = tag.and_then(|tag| tag.get_string(ItemKey::Comment)).is_some_and(|comment| {
        comment.trim_start().starts_with("Visit ") && comment.contains(".bandcamp.com")
    });
    bandcamp.then_some(StoreMarker::Bandcamp)
}

trait HasId3v2Tag {
    fn id3v2_tag(&self) -> Option<&Id3v2Tag>;
}

macro_rules! impl_has_id3v2_tag {
    ($($type:path),+ $(,)?) => {
        $(
            impl HasId3v2Tag for $type {
                fn id3v2_tag(&self) -> Option<&Id3v2Tag> {
                    self.id3v2()
                }
            }
        )+
    };
}

impl_has_id3v2_tag!(
    lofty::aac::AacFile,
    lofty::ape::ApeFile,
    lofty::flac::FlacFile,
    lofty::iff::aiff::AiffFile,
    lofty::iff::wav::WavFile,
    lofty::mpeg::MpegFile,
    lofty::musepack::MpcFile,
);

/// The legacy text of an ID3v2 tag's frames.
fn legacy_id3v2_text(tag: &Id3v2Tag) -> LegacyTagText {
    let joined = |values: Option<Vec<String>>| values.map(|values| values.join("/"));
    LegacyTagText {
        title: joined(decoded_latin1_frame(tag, "TIT2")),
        track_artists: decoded_latin1_frame(tag, "TPE1"),
        album_title: joined(decoded_latin1_frame(tag, "TALB")),
        album_artists: decoded_latin1_frame(tag, "TPE2"),
        labels: decoded_latin1_frame(tag, "TPUB"),
        copyrights: decoded_latin1_frame(tag, "TCOP"),
    }
}

/// The legacy text of the ID3v1 tag at the end of the file `reader` reads.
fn legacy_id3v1_text(
    reader: &mut BufReader<&mut dyn TagSource>,
    path: &Path,
) -> Result<LegacyTagText, TagReadFailure> {
    let fault = |action: &str, error: std::io::Error| TagReadFailure::Fault {
        detail: format!("failed to {action} {}: {error}", path.display()),
        kind: error.kind(),
        system_error: error.raw_os_error(),
    };
    reader.seek(SeekFrom::End(-128)).map_err(|error| match error.kind() {
        std::io::ErrorKind::InvalidInput => TagReadFailure::Unparseable(
            "it reads as ID3v1-tagged but is shorter than an ID3v1 tag".to_string(),
        ),
        _ => fault("seek to the ID3v1 tag in", error),
    })?;
    let mut tag = [0_u8; 128];
    reader.read_exact(&mut tag).map_err(|error| match error.kind() {
        std::io::ErrorKind::UnexpectedEof => TagReadFailure::Unparseable(
            "it reads as ID3v1-tagged but ends inside the ID3v1 tag".to_string(),
        ),
        _ => fault("read the ID3v1 tag from", error),
    })?;
    if tag[..3] != *b"TAG" {
        return Err(TagReadFailure::Unparseable(
            "it reads as ID3v1-tagged but holds no ID3v1 footer".to_string(),
        ));
    }
    Ok(LegacyTagText {
        title: decoded_id3v1_field(&tag[3..33]),
        track_artists: decoded_id3v1_field(&tag[33..63]).map(|artist| vec![artist]),
        album_title: decoded_id3v1_field(&tag[63..93]),
        album_artists: None,
        labels: None,
        copyrights: None,
    })
}

fn decoded_id3v1_field(bytes: &[u8]) -> Option<String> {
    let end = bytes.iter().position(|byte| *byte == 0).unwrap_or(bytes.len());
    (end > 0).then(|| bae_util::text_encoding::decode_text(&bytes[..end]).text)
}

/// The values of the Latin-1 text frame `id`, each decoded from its bytes: an
/// ID3v2.4 frame separates its values with a NUL, an older one holds one.
fn decoded_latin1_frame(tag: &Id3v2Tag, id: &str) -> Option<Vec<String>> {
    let frame = tag.into_iter().find(|frame| frame.id_str() == id)?;
    let Frame::Text(text) = frame else {
        return None;
    };
    if text.encoding != TextEncoding::Latin1 {
        return None;
    }
    let bytes = text
        .value
        .chars()
        .map(|character| {
            u8::try_from(u32::from(character))
                .expect("Lofty's Latin-1 decoder emits only byte-valued scalars")
        })
        .collect::<Vec<_>>();
    if tag.original_version() == Id3v2Version::V4 {
        return Some(
            bytes
                .split(|byte| *byte == 0)
                .map(|value| bae_util::text_encoding::decode_text(value).text)
                .collect(),
        );
    }
    Some(vec![bae_util::text_encoding::decode_text(&bytes).text])
}

impl TrackNumbers {
    /// What `tag` states: its track number (Vorbis `TRACKNUMBER`, ID3 `TRCK`,
    /// MP4 `trkn`) and disc number (`DISCNUMBER`, `TPOS`, `disk`), without the
    /// totals some formats write beside them.
    pub(crate) fn of_tag(tag: &lofty::tag::Tag) -> Self {
        use lofty::tag::Accessor;
        Self {
            disc: tag.disk().filter(|number| *number > 0),
            track: tag.track().filter(|number| *number > 0),
        }
    }
}

pub(crate) fn non_empty(value: Option<String>) -> Option<String> {
    value.and_then(|value| {
        let trimmed = value.trim();
        (!trimmed.is_empty()).then(|| trimmed.to_string())
    })
}

/// Every year the dates `tag` states name, each once, in the order stated:
/// the recording date, the year, the release date and the original release
/// date, each as many times as the tag holds it.
fn tag_years(tag: &lofty::tag::Tag) -> Vec<u16> {
    let mut years = Vec::new();
    for key in
        [ItemKey::RecordingDate, ItemKey::Year, ItemKey::ReleaseDate, ItemKey::OriginalReleaseDate]
    {
        for value in tag.get_strings(key) {
            for year in years_in_date(value) {
                if !years.contains(&year) {
                    years.push(year);
                }
            }
        }
    }
    years
}

/// The years a date as a tag or CUE sheet writes it names: the first four
/// digits of each run of four or more — a bare year ("1970"), a date
/// ("1970-03-01", "19700301"), a range ("2000 / 2004"). A run of zeros names
/// no year.
pub(crate) fn years_in_date(date: &str) -> impl Iterator<Item = u16> + '_ {
    date.split(|c: char| !c.is_ascii_digit())
        .filter(|run| run.len() >= 4)
        .map(|run| run[..4].parse::<u16>().expect("four ASCII digits parse as u16"))
        .filter(|year| *year != 0)
}

#[cfg(test)]
#[path = "file_tag_reader_tests.rs"]
pub mod tests;
