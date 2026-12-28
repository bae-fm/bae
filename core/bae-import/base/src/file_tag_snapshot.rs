//! A stable reading of one import candidate's embedded metadata.

use super::file_tag_reader::{FileTagRead, FileTagReader, TagReadFailure};
use super::folder_scanner::ScannedFile;
use super::left_out::{FolderInputs, InputRead, LeftOut};
use super::track_numbers::TrackNumbers;
use super::ImportError;
use bae_catalogs::remote_image::CoverImageType;
use bae_catalogs::StoreMarker;
use bae_diagnostics::{error_kind, ErrorFields, TypedError};
use bae_util::content_type::ContentType;
use coven::{FileLease, LeasePlace};
use tokio_util::sync::CancellationToken;

#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub struct FileObservation {
    pub relative_path: String,
    pub size: u64,
    pub modified_at_ns: i64,
}

impl FileObservation {
    /// `file` as the scan saw it: what a rescan compares a stored reading's
    /// file against to tell whether it changed.
    pub fn scanned(file: &ScannedFile) -> Self {
        Self {
            relative_path: file.relative_path.clone(),
            size: file.version.size,
            modified_at_ns: file.version.modified_at_ns,
        }
    }

    /// `file` as it stands on disk now: the size and modification time a stat
    /// reads.
    #[expect(
        clippy::disallowed_methods,
        reason = "file system: reads the person's folder before coven records its files"
    )]
    pub fn of(file: &ScannedFile) -> Result<Self, crate::folder_scanner::FolderScanError> {
        let metadata = std::fs::metadata(&file.version.path).map_err(|source| {
            crate::folder_scanner::FolderScanError::io(&file.version.path, source)
        })?;
        Ok(Self {
            relative_path: file.relative_path.clone(),
            size: metadata.len(),
            modified_at_ns: crate::folder_scanner::file_modified_at_ns(
                &file.version.path,
                &metadata,
            )?,
        })
    }
}

/// One audio file's tags, beside the file as they were read from it.
#[derive(Debug, Clone, PartialEq)]
pub struct FileTagFact {
    pub observation: FileObservation,
    pub tags: TagReading,
    /// The pictures its tag embeds in a format a cover can be made from, in
    /// the tag's order: none where its tags do not parse.
    pub pictures: Vec<FilePictureFact>,
}

/// One picture of a file's tag: the picture its hash names, as the tag types
/// it.
#[derive(Debug, Clone, PartialEq)]
pub struct FilePictureFact {
    pub hash: String,
    pub picture_type: CoverImageType,
}

/// What one audio file's tags were read as.
#[derive(Debug, Clone, PartialEq)]
pub enum TagReading {
    /// What they state.
    Stated(FileTags),
    /// They do not parse, for this reason, so they state nothing: the file's
    /// name places and titles its track.
    Unparseable(String),
}

impl TagReading {
    /// What the tags state: nothing, where they do not parse.
    pub fn stated(&self) -> &FileTags {
        static NOTHING: FileTags = FileTags::untagged();
        match self {
            Self::Stated(tags) => tags,
            Self::Unparseable(_) => &NOTHING,
        }
    }
}

/// What one file's tags state. A tag that holds a value more than once — two
/// `ARTIST` comments, an ID3v2.4 frame of two values — states each, in its
/// order; a blank value states nothing.
#[derive(Debug, Clone, PartialEq)]
pub struct FileTags {
    pub title: Option<String>,
    pub track_artists: Vec<String>,
    pub album_title: Option<String>,
    pub album_artists: Vec<String>,
    /// Whether the tags mark the file part of a compilation (Vorbis
    /// `COMPILATION`, ID3 `TCMP`, iTunes `cpil`).
    pub compilation: bool,
    /// Every year a date the tags state names — the recording date (`DATE`,
    /// ID3 `TDRC`, MP4 `©day`), `YEAR`, the release date and the original
    /// release date — each once, in the order the tags state them.
    pub years: Vec<u16>,
    /// The disc and track numbers the tags state.
    pub numbers: TrackNumbers,
}

impl FileTags {
    /// What a file carrying no tag states: nothing.
    pub const fn untagged() -> Self {
        Self {
            title: None,
            track_artists: Vec::new(),
            album_title: None,
            album_artists: Vec::new(),
            compilation: false,
            years: Vec::new(),
            numbers: TrackNumbers::unstated(),
        }
    }
}

/// What the label or store that issued a file wrote into its tags.
/// Identification reads these from the file on each run, so a scan's stored
/// reading keeps none of them.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DeliveryTags {
    /// The codes the track's recording is registered under, as the tag
    /// writes them.
    pub isrcs: Vec<String>,
    /// The labels the tag names (Vorbis `LABEL` or `ORGANIZATION`, ID3
    /// `TPUB`, iTunes `LABEL`).
    pub labels: Vec<String>,
    /// The copyright lines, as the tag writes them.
    pub copyrights: Vec<String>,
    /// The store the tags say sold the file, when they say so.
    pub store: Option<StoreMarker>,
}

/// One distinct picture the tags of a candidate's audio embed, named by the
/// SHA-256 of its bytes.
#[derive(Debug, Clone, PartialEq)]
pub struct EmbeddedPictureFact {
    pub hash: String,
    pub content_type: ContentType,
    pub data: Vec<u8>,
}

/// One picture a read of a file's tag found.
#[derive(Debug, Clone, PartialEq)]
pub struct TagPictureRead {
    pub picture: EmbeddedPictureFact,
    pub picture_type: CoverImageType,
}

impl TagPictureRead {
    /// `picture` as the tag types it.
    pub fn of(picture: bae_audio::tag_art::TagPicture) -> Self {
        Self {
            picture: EmbeddedPictureFact {
                hash: bae_util::fs::hash_bytes(&picture.data),
                content_type: picture.content_type,
                data: picture.data,
            },
            picture_type: tag_picture_type(&picture.picture_type),
        }
    }

    /// The place this picture has in its file's tag.
    pub(crate) fn in_file(&self) -> FilePictureFact {
        FilePictureFact { hash: self.picture.hash.clone(), picture_type: self.picture_type }
    }
}

/// How bae names what a tag says a picture shows, with the nearest of the
/// types bae words: a front cover, a back cover, a leaflet and the media are
/// themselves, and every other kind is `Other`.
fn tag_picture_type(picture_type: &lofty::picture::PictureType) -> CoverImageType {
    use lofty::picture::PictureType;
    match picture_type {
        PictureType::CoverFront => CoverImageType::Front,
        PictureType::CoverBack => CoverImageType::Back,
        PictureType::Leaflet => CoverImageType::Booklet,
        PictureType::Media => CoverImageType::Medium,
        _ => CoverImageType::Other,
    }
}

#[cfg(any(test, feature = "test-utils"))]
impl EmbeddedPictureFact {
    /// A JPEG picture of `data`, named by its hash.
    pub fn test_jpeg(data: Vec<u8>) -> Self {
        Self { hash: bae_util::fs::hash_bytes(&data), content_type: ContentType::Jpeg, data }
    }
}

#[cfg(any(test, feature = "test-utils"))]
impl TagPictureRead {
    /// A JPEG picture of `data` that a tag types `picture_type`.
    pub fn test_jpeg(data: Vec<u8>, picture_type: CoverImageType) -> Self {
        Self { picture: EmbeddedPictureFact::test_jpeg(data), picture_type }
    }
}

/// The distinct pictures of the files read so far, in the order each first
/// appears.
#[derive(Default)]
pub struct DistinctPictures {
    pictures: Vec<EmbeddedPictureFact>,
}

impl DistinctPictures {
    /// Add `picture` unless a picture of the same bytes is there already.
    pub fn add(&mut self, picture: &EmbeddedPictureFact) {
        if !self.pictures.iter().any(|known| known.hash == picture.hash) {
            self.pictures.push(picture.clone());
        }
    }

    pub fn into_pictures(self) -> Vec<EmbeddedPictureFact> {
        self.pictures
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct FileTagSnapshot {
    pub scan_generation: u64,
    pub file_edit_revision: u64,
    pub files: Vec<FileTagFact>,
    /// The distinct pictures the files' tags embed, in the order each first
    /// appears.
    pub pictures: Vec<EmbeddedPictureFact>,
}

impl FileTagSnapshot {
    /// The embedded picture named by `hash`.
    pub fn picture(&self, hash: &str) -> Option<&EmbeddedPictureFact> {
        self.pictures.iter().find(|picture| picture.hash == hash)
    }

    /// Whether the reading holds the embedded picture named by `hash`.
    pub fn holds_picture(&self, hash: &str) -> bool {
        self.picture(hash).is_some()
    }

    /// Whether this reading was taken from exactly `audio_files`: the same
    /// files in the same order, each the size and modification time it was
    /// read at. A reading is a reading of the files it names and of nothing
    /// else, so a candidate holding any other audio — or none at all — holds
    /// no reading.
    pub fn was_read_from<'a>(&self, audio_files: impl Iterator<Item = &'a ScannedFile>) -> bool {
        let mut facts = self.files.iter();
        for file in audio_files {
            let Some(fact) = facts.next() else {
                return false;
            };
            if fact.observation.relative_path != file.relative_path
                || fact.observation.size != file.version.size
                || fact.observation.modified_at_ns != file.version.modified_at_ns
            {
                return false;
            }
        }
        facts.next().is_none()
    }

    /// Whether `other` says what this reading says about the same files at the
    /// same file edit revision. The scan stamp is left out: a pass that finds
    /// the candidate unchanged moves its stamp onto the reading it keeps.
    pub fn same_reading(&self, other: &Self) -> bool {
        let Self { scan_generation: _, file_edit_revision, files, pictures } = self;
        *file_edit_revision == other.file_edit_revision
            && *files == other.files
            && *pictures == other.pictures
    }
}

/// A reading of a release's files' tags and embedded pictures.
#[derive(Debug, Clone, PartialEq)]
pub struct FileTagReading {
    pub files: Vec<FileTagFact>,
    /// The distinct pictures its files' tags embed.
    pub pictures: Vec<EmbeddedPictureFact>,
}

impl FileTagReading {
    pub fn into_snapshot(self, scan_generation: u64, file_edit_revision: u64) -> FileTagSnapshot {
        FileTagSnapshot {
            scan_generation,
            file_edit_revision,
            files: self.files,
            pictures: self.pictures,
        }
    }

    /// The bytes of the picture named `hash`.
    pub fn picture(&self, hash: &str) -> Option<&EmbeddedPictureFact> {
        self.pictures.iter().find(|picture| picture.hash == hash)
    }
}

/// [`ImportError::Stopped`] once `stop` is cancelled, which a loop over files
/// asks before each file, so that a stop waits for one file at most.
fn unless_cancelled(stop: &CancellationToken) -> Result<(), ImportError> {
    match stop.is_cancelled() {
        true => Err(ImportError::Stopped),
        false => Ok(()),
    }
}

/// Each of `audio_files` as it stands now, given up once `stop` is cancelled.
pub fn observe_audio_files(
    audio_files: &[ScannedFile],
    stop: &CancellationToken,
) -> Result<Vec<FileObservation>, ImportError> {
    audio_files
        .iter()
        .map(|file| {
            unless_cancelled(stop)?;
            Ok(observe_file(file)?)
        })
        .collect()
}

/// Why a read of one file's tags failed at the file itself.
#[derive(Debug)]
pub enum TagFileError {
    /// The file could not be looked at.
    Stat(crate::folder_scanner::FolderScanError),
    /// It is not the file the scan read.
    Changed(String),
    /// Reading it failed, for an I/O error of `kind` and `system_error`.
    /// `detail` names the file.
    Fault { detail: String, kind: std::io::ErrorKind, system_error: Option<i32> },
}

impl std::fmt::Display for TagFileError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Stat(error) => error.fmt(f),
            Self::Changed(detail) | Self::Fault { detail, .. } => f.write_str(detail),
        }
    }
}

impl From<TagFileError> for ImportError {
    fn from(error: TagFileError) -> Self {
        Self::FileTags { detail: error.to_string() }
    }
}

impl TypedError for TagFileError {
    fn record(&self, fields: &mut ErrorFields) {
        fields.kind(error_kind!(self, TagFileError { Stat, Changed, Fault }));
        match self {
            Self::Stat(error) => error.record(fields),
            Self::Changed(_) => {}
            Self::Fault { kind, system_error, .. } => match system_error {
                Some(number) => std::io::Error::from_raw_os_error(*number).record(fields),
                None => std::io::Error::from(*kind).record(fields),
            },
        }
    }
}

impl From<TagFileError> for LeftOut {
    fn from(error: TagFileError) -> Self {
        Self::of(&error)
    }
}

/// `file`'s tags as `reader` reads them, or why they do not parse, with the
/// file as it was while they were read: the scanned size, at the modification
/// time it has now. A read that fails at the file itself says nothing of the
/// file, and fails. `reader` opens the file in `place`.
pub fn read_observed(
    file: &ScannedFile,
    reader: &dyn FileTagReader,
    place: LeasePlace,
) -> Result<(FileObservation, Result<FileTagRead, String>), TagFileError> {
    let before = observe_file(file)?;
    let read = reader.read(&file.version.path, place);
    let after = observe_file(file)?;
    if before != after {
        return Err(changed_file_error(file));
    }
    match read {
        Ok(read) => Ok((before, Ok(read))),
        Err(TagReadFailure::Unparseable(reason)) => Ok((before, Err(reason))),
        Err(TagReadFailure::Fault { detail, kind, system_error }) => {
            Err(TagFileError::Fault { detail, kind, system_error })
        }
    }
}

/// One audio file's tags as they were read from it, with what the label or
/// store that issued it wrote there: nothing, where its tags do not parse.
pub struct DeliveredFileTags {
    pub fact: FileTagFact,
    pub delivery: DeliveryTags,
}

/// The tags of each of `audio_files` as `reader` reads them now, in their
/// order, for identification. A file whose read fails at the file itself is
/// left out through `inputs`, so it gives no entry. `reader` opens each file
/// in a place of `lease`, one after the other. Call it on the blocking pool,
/// never in an async task.
pub fn read_delivered_file_tags(
    audio_files: &[ScannedFile],
    reader: &dyn FileTagReader,
    lease: &FileLease,
    inputs: &FolderInputs,
) -> Vec<DeliveredFileTags> {
    audio_files
        .iter()
        .filter_map(|file| {
            let (observation, read) =
                inputs.read(InputRead::AudioTags, &file.version.path, || {
                    Ok(read_observed(file, reader, lease.place_blocking())?)
                })?;
            let (tags, pictures, delivery) = match read {
                Ok(read) => (
                    TagReading::Stated(read.tags),
                    read.pictures.iter().map(TagPictureRead::in_file).collect(),
                    read.delivery,
                ),
                Err(reason) => {
                    (TagReading::Unparseable(reason), Vec::new(), DeliveryTags::default())
                }
            };
            Some(DeliveredFileTags { fact: FileTagFact { observation, tags, pictures }, delivery })
        })
        .collect()
}

pub fn extract_file_tag_snapshot(
    audio_files: &[ScannedFile],
    scan_generation: u64,
    file_edit_revision: u64,
    reader: &dyn FileTagReader,
    lease: &FileLease,
    stop: &CancellationToken,
) -> Result<FileTagSnapshot, ImportError> {
    Ok(extract_file_tag_reading(audio_files, reader, lease, stop)?
        .into_snapshot(scan_generation, file_edit_revision))
}

/// The tags of each of `audio_files` as `reader` reads them now, opening each
/// file in a place of `lease`, given up once `stop` is cancelled.
pub fn extract_file_tag_reading(
    audio_files: &[ScannedFile],
    reader: &dyn FileTagReader,
    lease: &FileLease,
    stop: &CancellationToken,
) -> Result<FileTagReading, ImportError> {
    let mut facts = Vec::with_capacity(audio_files.len());
    let mut distinct = DistinctPictures::default();
    for file in audio_files {
        unless_cancelled(stop)?;
        let (before, read) = read_observed(file, reader, lease.place_blocking())?;
        let (tags, pictures) = match read {
            Ok(read) => {
                for picture in &read.pictures {
                    distinct.add(&picture.picture);
                }
                (
                    TagReading::Stated(read.tags),
                    read.pictures.iter().map(TagPictureRead::in_file).collect(),
                )
            }
            Err(reason) => (TagReading::Unparseable(reason), Vec::new()),
        };
        facts.push(FileTagFact { observation: before, tags, pictures });
    }
    Ok(FileTagReading { files: facts, pictures: distinct.into_pictures() })
}

/// `file` as it stands now, refused when its size is no longer the scanned
/// one.
pub fn observe_file(file: &ScannedFile) -> Result<FileObservation, TagFileError> {
    let observation = FileObservation::of(file).map_err(TagFileError::Stat)?;
    if observation.size != file.version.size {
        return Err(changed_file_error(file));
    }
    Ok(observation)
}

pub fn changed_file_error(file: &ScannedFile) -> TagFileError {
    TagFileError::Changed(format!(
        "{} changed after its import candidate was scanned; rescan before reading file tags",
        file.version.path.display()
    ))
}

#[cfg(test)]
#[path = "file_tag_snapshot_tests.rs"]
pub mod tests;
