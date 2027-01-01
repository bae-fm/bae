//! What a pass knows it has read of each file.
//!
//! A file is the same file while its absolute path, size and modification
//! time are the ones a read was taken under ([`FileVersion`]): the identity
//! the folder hash fingerprints. What a read found about it then still holds —
//! the stream FFmpeg found in a track and what its tags state, whether an image
//! decodes, what a track sheet parses to, what matching takes of a rip log, an
//! AccurateRip report or a text file. A pass starts from what the root's
//! stored rows say the last pass read, and adds what it reads itself, so it
//! opens no file whose reading it holds: neither one the last pass read nor one
//! this pass read for another reading of its folders, nor, when a release's
//! draft is seeded, one the walk read to place the release's tracks.

mod covers;

use super::*;
use crate::document_reading::Document;
use crate::file_tag_reader::{read_tags_at, FileTagRead, FileTagReader, TagReadFailure};
use crate::file_tag_snapshot::{
    DistinctPictures, FileObservation, FilePictureFact, FileTagFact, FileTagSnapshot, FileTags,
    TagReading,
};
use crate::left_out::FolderInputs;
use crate::track_numbers::TrackNumbers;
use crate::ImportError;
use bae_records::DocumentKind;
use coven::{FileBudget, FileLease, LeasePlace};
use covers::Covers;
pub use covers::HELD_COVER_BYTES;
use std::collections::HashSet;
use std::sync::{Arc, Mutex};
use tokio::sync::watch;
use tokio_util::sync::CancellationToken;

/// Whether one track plays, as FFmpeg reads it.
#[derive(Debug, Clone, PartialEq)]
pub(super) enum Playability {
    /// A release can't take the track in.
    Refused(Refusal),
    /// A stream bae plays, as the probe measured it.
    Measured(ScannedAudio),
    /// A stream bae plays, as the row of a folder that can't be imported says.
    /// Such a row keeps no measurements, so a release that takes the track in
    /// measures it.
    Playable,
}

/// Why a release can't take a track in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Refusal {
    /// It holds no stream bae plays.
    Unplayable,
    /// Its stream states `bits` bits per sample, more than
    /// [`MAX_BIT_DEPTH`](bae_records::stated_format::MAX_BIT_DEPTH).
    TooDeep { bits: u32 },
}

/// What is known of one track. Its stream and its tags are known apart: a
/// folder that can't be imported is judged by its streams alone, and a stored
/// reading of a track's tags may outlive the row that measured it.
#[derive(Debug, Clone, PartialEq)]
struct TrackRead {
    stream: Option<Playability>,
    tags: Option<TagRead>,
}

/// What a track's tags were read as.
#[derive(Debug, Clone, PartialEq)]
enum TagRead {
    /// What they state, and which pictures they embed, whose bytes the pass
    /// keeps (`Covers`). `None` where the pass doesn't keep them: the rows
    /// hold them.
    Read { tags: FileTags, pictures: Option<Vec<FilePictureFact>> },
    /// They do not parse, for this reason.
    Unparseable(String),
}

#[derive(Debug, Clone, PartialEq)]
enum FileRead {
    Track(TrackRead),
    Image {
        decodes: bool,
    },
    /// A track sheet, as it parsed: `None` for one that does not.
    Sheet(Option<CueSheet>),
    /// A rip log, an AccurateRip report or a text file.
    Document(Document),
}

#[derive(Default)]
struct Known {
    files: HashMap<FileVersion, FileRead>,
    /// What the tags of a folder that can't be imported call the release, by
    /// the folder's playable tracks in name order: the files that reading
    /// read, in the order it read them.
    skipped_tags: HashMap<Vec<FileVersion>, Option<SkippedTags>>,
    /// The pictures of the tracks whose pictures are kept.
    covers: Covers,
    /// The tracks whose pictures `covers` keeps: those that embed any.
    pictured: HashSet<FileVersion>,
    /// How many items the walk handed over and are still to be stored.
    unstored: usize,
}

/// Every file a pass knows it has read, by its [`FileVersion`], and what
/// reads the tags of a track it has not.
///
/// Shared by everything one pass reads its folders and seeds its drafts
/// with, and only by that: a pass over another root, or a later one, starts
/// from the store again.
pub struct FileReads {
    known: Mutex<Known>,
    tags: Arc<dyn FileTagReader>,
    /// The installation's places for open files: every read of a file takes
    /// one, on the thread that reads, before it opens the file.
    files: FileBudget,
    /// Where a rip log, AccurateRip report or text file that can't be used is
    /// told.
    inputs: FolderInputs,
    /// Cancelled once what these reads are for is given up.
    stop: CancellationToken,
    /// Told each time pictures are let go of or items are stored.
    room: watch::Sender<()>,
    /// How a walk waits for room, for a pass that stores items while it
    /// walks. No other pass waits.
    waits: Option<Waiting>,
    /// Told each time a walk waits for room, for a test to wait for that.
    #[cfg(test)]
    pub(super) waited: watch::Sender<u64>,
}

/// How a walk of a pass that stores items as it reads waits for room.
struct Waiting {
    /// The runtime the walk's thread waits on.
    runtime: tokio::runtime::Handle,
    /// How many bytes of pictures the pass keeps before its walk waits.
    held_cover_bytes: usize,
}

impl FileReads {
    /// A FileReads that has read nothing yet. FileReads reads a track's tags
    /// through `tags`, opens each file in a place of `files`, and tells
    /// `inputs` of a rip log, report or text file it can't use.
    pub fn new(tags: Arc<dyn FileTagReader>, files: FileBudget, inputs: FolderInputs) -> Self {
        Self::knowing(Known::default(), tags, files, inputs)
    }

    fn knowing(
        known: Known,
        tags: Arc<dyn FileTagReader>,
        files: FileBudget,
        inputs: FolderInputs,
    ) -> Self {
        Self {
            known: Mutex::new(known),
            tags,
            files,
            inputs,
            stop: CancellationToken::new(),
            room: watch::channel(()).0,
            waits: None,
            #[cfg(test)]
            waited: watch::channel(0).0,
        }
    }

    /// These reads, for a pass that stores items while it walks: its walk
    /// waits on `runtime` while it keeps more than `held_cover_bytes` of
    /// pictures ([`Self::wait_for_room`]), which a scan takes to be
    /// [`HELD_COVER_BYTES`], and the pass says what it stored
    /// ([`Self::items_stored`]).
    pub fn storing_as_it_reads(
        mut self,
        runtime: tokio::runtime::Handle,
        held_cover_bytes: usize,
    ) -> Self {
        self.waits = Some(Waiting { runtime, held_cover_bytes });
        self
    }

    /// The walk handed over one item to be stored.
    pub(super) fn handed_over(&self) {
        if self.waits.is_some() {
            self.with_known(|known| known.unstored += 1);
        }
    }

    /// `items` that the walk handed over are stored, so the pictures of the
    /// tracks at `finished` are kept no longer: the rows hold them.
    pub fn items_stored<'a>(
        &self,
        items: usize,
        finished: impl IntoIterator<Item = &'a FileVersion>,
    ) {
        self.with_known(|known| {
            if self.waits.is_some() {
                known.unstored -= items;
            }
            for version in finished {
                known.forget_pictures(version);
            }
        });
        self.room.send_replace(());
    }

    /// Keep no pictures of the tracks below `folder`, whose items are stored.
    pub fn forget_pictures_below(&self, folder: &Path) {
        self.with_known(|known| {
            let below: Vec<FileVersion> = known
                .pictured
                .iter()
                .filter(|version| version.path.starts_with(folder))
                .cloned()
                .collect();
            for version in &below {
                known.forget_pictures(version);
            }
        });
        self.room.send_replace(());
    }

    /// Whether the pictures the track at `version` embeds are kept here, so a
    /// draft takes them without reading them from the rows.
    pub fn keeps_pictures(&self, version: &FileVersion) -> bool {
        self.with_known(|known| {
            matches!(
                known.track(version).and_then(|track| track.tags.as_ref()),
                Some(TagRead::Read { pictures: Some(_), .. })
            )
        })
    }

    /// Wait while the pass keeps more than its limit of pictures and an item
    /// the walk handed over is still to be stored, until `cancellation` is
    /// cancelled. A pass that doesn't store as it reads never waits. Call it
    /// on a walk's thread, never on an async worker, holding no place of the
    /// budget.
    pub(super) fn wait_for_room(
        &self,
        cancellation: &ScanCancellation,
    ) -> Result<(), FolderScanError> {
        if let Some(Waiting { runtime, held_cover_bytes }) = &self.waits {
            let mut room = self.room.subscribe();
            let full = || {
                self.with_known(|known| {
                    known.covers.bytes() > *held_cover_bytes && known.unstored > 0
                })
            };
            runtime.block_on(async {
                while full() {
                    #[cfg(test)]
                    self.waited.send_modify(|waits| *waits += 1);
                    tokio::select! {
                        () = cancellation.cancelled() => break,
                        changed = room.changed() => {
                            changed.expect("these reads hold the sender");
                        }
                    }
                }
            });
        }
        cancellation.check()
    }

    /// These reads, given up once `stop` is cancelled:
    /// [`Self::tag_snapshot`] then opens no further file and answers
    /// [`ImportError::Stopped`].
    pub fn given_up_by(mut self, stop: CancellationToken) -> Self {
        self.stop = stop;
        self
    }

    /// One place of the budget, for the read of one file or folder, taken
    /// on this thread, which waits for it: call it only off the async
    /// workers, holding no other place of the budget.
    pub(super) fn place(&self) -> Result<LeasePlace, FolderScanError> {
        Ok(self.lease_one()?.place_blocking())
    }

    /// Take one place of the budget on this thread, which waits for it, and
    /// follow the same rules as [`Self::place`].
    fn lease_one(&self) -> Result<FileLease, FolderScanError> {
        self.files.lease_blocking(1).map_err(|error| FolderScanError::Other(error.to_string()))
    }

    /// What the scan entries stored for one root say their pass read, and
    /// the tags read from their releases' tracks — what they state, or why
    /// they do not parse — each by the version of the file it was read from;
    /// the tags of any other track are read through `tags`.
    ///
    /// Two rows that say different things about one version of a file are a
    /// store no scan wrote, so the pass fails rather than take either.
    pub fn stored(
        entries: &[FolderEntry],
        stored_tags: &[(FileVersion, TagReading)],
        tags: Arc<dyn FileTagReader>,
        files: FileBudget,
        inputs: FolderInputs,
    ) -> Result<Self, FolderScanError> {
        let mut known = Known::default();
        for entry in entries {
            match entry {
                FolderEntry::Release(
                    ScanItem::Discovered(candidate) | ScanItem::Valid(candidate),
                ) => {
                    for file in &candidate.files.files {
                        known.learn_release_file(file)?;
                    }
                }
                FolderEntry::Release(ScanItem::Invalid(candidate)) => {
                    for file in &candidate.files {
                        known.learn_skipped_file(file)?;
                    }
                    let playable: Vec<FileVersion> = candidate
                        .files
                        .iter()
                        .filter(|file| file.role == ProposedRole::Audio)
                        .map(|file| file.file.clone())
                        .collect();
                    if !playable.is_empty() {
                        known.learn_skipped_tags(playable, candidate.tags.clone())?;
                    }
                }
                // A sheet is never parsed as a sidecar file, so only its
                // images and the documents matching reads say anything.
                FolderEntry::Sidecar(sidecar) => match &sidecar.files {
                    SidecarFiles::Valid(files) => {
                        for file in files {
                            if matches!(
                                file.role,
                                FileRole::Artwork
                                    | FileRole::DamagedImage
                                    | FileRole::Document(Document::RipLog(Some(_)))
                                    | FileRole::Document(Document::AccurateRipReport(Some(_)))
                                    | FileRole::Document(Document::Text(Some(_)))
                            ) {
                                known.learn_release_file(file)?;
                            }
                        }
                    }
                    SidecarFiles::Invalid(files) => {
                        for file in files {
                            known.learn_skipped_file(file)?;
                        }
                    }
                    SidecarFiles::Downloading | SidecarFiles::ReleaseDownloading => {}
                },
            }
        }
        for (version, reading) in stored_tags {
            let tags = match reading {
                TagReading::Stated(tags) => TagRead::Read { tags: tags.clone(), pictures: None },
                TagReading::Unparseable(reason) => TagRead::Unparseable(reason.clone()),
            };
            known.learn(
                version.clone(),
                FileRead::Track(TrackRead { stream: None, tags: Some(tags) }),
            )?;
        }
        Ok(Self::knowing(known, tags, files, inputs))
    }

    fn with_known<T>(&self, action: impl FnOnce(&mut Known) -> T) -> T {
        action(&mut self.known.lock().expect("file reads mutex poisoned"))
    }

    fn stream_known(&self, file: &ScannedFile) -> Option<Playability> {
        self.with_known(|known| known.track(&file.version)?.stream.clone())
    }

    fn tags_known(&self, version: &FileVersion) -> bool {
        self.with_known(|known| known.track(version).is_some_and(|track| track.tags.is_some()))
    }

    /// What FFmpeg makes of the track `file`: what is known, or a probe of it
    /// now — with a read of its tags, when it plays and they are not known.
    pub(super) fn stream(&self, file: &ScannedFile) -> Result<Playability, FolderScanError> {
        if let Some(stream) = self.stream_known(file) {
            return Ok(stream);
        }
        self.probe(file)
    }

    /// The track `file`'s measurements, probed now when all that is known is
    /// that it plays, or why a release can't take it in.
    pub(super) fn measured(
        &self,
        file: &ScannedFile,
    ) -> Result<Result<ScannedAudio, Refusal>, FolderScanError> {
        let stream = match self.stream(file)? {
            Playability::Playable => {
                let stream = self.probe(file)?;
                if stream == Playability::Refused(Refusal::Unplayable) {
                    tracing::warn!(
                        "{} was stored as playable, and FFmpeg finds no stream bae plays in it",
                        file.version.path.display()
                    );
                }
                stream
            }
            stream => stream,
        };
        match stream {
            Playability::Measured(audio) => Ok(Ok(audio)),
            Playability::Refused(refusal) => Ok(Err(refusal)),
            Playability::Playable => Err(FolderScanError::Other(format!(
                "a probe of {} measured nothing",
                file.version.path.display()
            ))),
        }
    }

    /// Probe the track `file` now, reading its tags beside it when it plays
    /// and they are not known, and keep both.
    fn probe(&self, file: &ScannedFile) -> Result<Playability, FolderScanError> {
        let version = file.version.clone();
        let reader = (!self.tags_known(&version)).then_some(self.tags.as_ref());
        let (stream, read) = probe(file, reader, &self.lease_one()?)?;
        let read = read.map(parsed).transpose()?;
        self.with_known(|known| {
            known.track_mut(&version).stream = Some(stream.clone());
            if let Some(read) = read {
                known.remember_tags(&version, read);
            }
        });
        Ok(stream)
    }

    /// What the track `file`'s tags state — what is known, or a read of them
    /// now — or why they do not parse. A read that fails at the file itself
    /// fails the pass.
    pub(super) fn tags(
        &self,
        file: &ScannedFile,
    ) -> Result<Result<FileTags, String>, FolderScanError> {
        let version = file.version.clone();
        if !self.tags_known(&version) {
            unchanged(file, "changed before its tags could be read")?;
            let read = read_tags_at(self.tags.as_ref(), &file.version.path, self.place()?);
            unchanged(file, "changed while its tags were being read")?;
            let read = parsed(read)?;
            self.with_known(|known| known.remember_tags(&version, read));
        }
        Ok(self.with_known(|known| {
            match &known.track(&version).expect("its tags were just read").tags {
                Some(TagRead::Read { tags, .. }) => Ok(tags.clone()),
                Some(TagRead::Unparseable(error)) => Err(error.clone()),
                None => unreachable!("its tags were just read"),
            }
        }))
    }

    /// The disc and track numbers the track `file`'s tags state. Playable
    /// audio whose tags do not parse is still the folder's audio; its tags
    /// just place it nowhere, and its name decides.
    pub(super) fn numbers(&self, file: &ScannedFile) -> Result<TrackNumbers, FolderScanError> {
        Ok(match self.tags(file)? {
            Ok(tags) => tags.numbers,
            Err(error) => {
                tracing::warn!(
                    "{}: its tags do not parse, so its name places it: {error}",
                    file.relative_path
                );
                TrackNumbers::unstated()
            }
        })
    }

    /// The reading of `audio_files`' tags a release's draft is seeded from,
    /// in their order, with each file's tags — or why they do not parse, which
    /// leaves the rest to seed it — and pictures, taken from what is known
    /// rather than read again: what this pass read, and `stored` — what the
    /// store holds of these files' versions, under whichever release stored
    /// each, without the tracks whose pictures the pass keeps. A file nothing
    /// knows enough of is read now.
    pub fn tag_snapshot(
        &self,
        audio_files: &[ScannedFile],
        stored: Option<&FileTagSnapshot>,
    ) -> Result<FileTagSnapshot, ImportError> {
        let mut files = Vec::with_capacity(audio_files.len());
        let mut distinct = DistinctPictures::default();
        for file in audio_files {
            let observation = FileObservation::scanned(file);
            let stored_fact = stored.and_then(|stored| {
                stored
                    .files
                    .iter()
                    .find(|fact| fact.observation == observation)
                    .map(|fact| (stored, fact))
            });
            // What the pass knows, its pictures added to the reading's as it
            // says which they are.
            let known = self.with_known(|known| {
                let tags = known.track(&file.version).and_then(|track| track.tags.as_ref())?;
                Some(match tags {
                    TagRead::Read { tags, pictures: Some(kept) } => {
                        for place in kept {
                            distinct.add(known.covers.picture(&place.hash));
                        }
                        (TagReading::Stated(tags.clone()), Some(kept.clone()))
                    }
                    TagRead::Read { tags, pictures: None } => {
                        (TagReading::Stated(tags.clone()), None)
                    }
                    // Tags that do not parse embed no picture bae can take.
                    TagRead::Unparseable(reason) => {
                        (TagReading::Unparseable(reason.clone()), Some(Vec::new()))
                    }
                })
            });
            let (tags, pictures) = match (known, stored_fact) {
                (Some((tags, Some(pictures))), _) => (Some(tags), Some(pictures)),
                (Some((tags, None)), Some((stored, fact))) => {
                    (Some(tags), Some(stored_pictures(stored, fact, file, &mut distinct)?))
                }
                (None, Some((stored, fact))) => (
                    Some(fact.tags.clone()),
                    Some(stored_pictures(stored, fact, file, &mut distinct)?),
                ),
                (Some((tags, None)), None) => (Some(tags), None),
                (None, None) => (None, None),
            };
            let (observation, tags, pictures) = match (tags, pictures) {
                (Some(tags), Some(pictures)) => (observation, tags, pictures),
                _ => {
                    if self.stop.is_cancelled() {
                        return Err(ImportError::Stopped);
                    }
                    let place = self
                        .place()
                        .map_err(|error| ImportError::FileTags { detail: error.to_string() })?;
                    let (observation, read) =
                        crate::file_tag_snapshot::read_observed(file, self.tags.as_ref(), place)?;
                    let version = FileVersion {
                        path: file.version.path.clone(),
                        size: observation.size,
                        modified_at_ns: observation.modified_at_ns,
                    };
                    let (tags, pictures) = match &read {
                        Ok(read) => {
                            let places = read
                                .pictures
                                .iter()
                                .map(|read| {
                                    distinct.add(&read.picture);
                                    read.in_file()
                                })
                                .collect();
                            (TagReading::Stated(read.tags.clone()), places)
                        }
                        Err(reason) => (TagReading::Unparseable(reason.clone()), Vec::new()),
                    };
                    self.with_known(|known| known.remember_tags(&version, read));
                    (observation, tags, pictures)
                }
            };
            files.push(FileTagFact { observation, tags, pictures });
        }
        Ok(FileTagSnapshot { files, pictures: distinct.into_pictures() })
    }

    /// Whether the image at `version` decodes as the picture its name says:
    /// what is known, or a check of its header now. `Err` is a real I/O
    /// fault, never a damaged image.
    pub(super) fn image_decodes(&self, version: FileVersion) -> Result<bool, FolderScanError> {
        if let Some(decodes) = self.with_known(|known| match known.files.get(&version) {
            Some(FileRead::Image { decodes }) => Some(*decodes),
            _ => None,
        }) {
            return Ok(decodes);
        }
        let decodes =
            image_header::is_valid_image(&version.path, self.place()?).map_err(|error| {
                FolderScanError::Other(format!(
                    "Failed to validate image file {:?}: {error}",
                    version.path
                ))
            })?;
        self.with_known(|known| known.files.insert(version, FileRead::Image { decodes }));
        Ok(decodes)
    }

    /// The sheet the CUE file `file` parses to — what is known, or a parse of
    /// it now — or `None` when it does not parse. `Err` is a failure to take
    /// a place of the budget, never a sheet that does not parse.
    pub(super) fn sheet(&self, file: &ScannedFile) -> Result<Option<CueSheet>, FolderScanError> {
        if let Some(sheet) = self.with_known(|known| match known.files.get(&file.version) {
            Some(FileRead::Sheet(sheet)) => Some(sheet.clone()),
            _ => None,
        }) {
            return Ok(sheet);
        }
        let sheet = match parse_cue_sheet(&file.version.path, self.place()?) {
            Ok(sheet) => Some(sheet),
            Err(error) => {
                info!("CUE {:?} does not parse: {error}", file.version.path);
                None
            }
        };
        self.with_known(|known| {
            known.files.insert(file.version.clone(), FileRead::Sheet(sheet.clone()))
        });
        Ok(sheet)
    }

    /// The document `file` of `kind`, with what matching takes of it: what is
    /// known, or a read of it now. `Err` is a failure to take a place of the
    /// budget, never a file that can't be used, which the reading says.
    pub(super) fn document(
        &self,
        file: &ScannedFile,
        kind: DocumentKind,
    ) -> Result<Document, FolderScanError> {
        if let Some(document) = self.with_known(|known| match known.files.get(&file.version) {
            Some(FileRead::Document(document)) => Some(document.clone()),
            _ => None,
        }) {
            return Ok(document);
        }
        let document =
            crate::document_reading::read(kind, &file.version.path, self.place()?, &self.inputs);
        if document.is_read() {
            self.with_known(|known| {
                known.files.insert(file.version.clone(), FileRead::Document(document.clone()))
            });
        }
        Ok(document)
    }

    /// What the tags of a folder that can't be imported call the release,
    /// for one whose playable tracks are `playable`, in name order: what is
    /// known for exactly those files, or `read` of them now.
    pub(super) fn skipped_tags(
        &self,
        playable: &[&ScannedFile],
        read: impl FnOnce() -> Result<Option<SkippedTags>, FolderScanError>,
    ) -> Result<Option<SkippedTags>, FolderScanError> {
        let key: Vec<FileVersion> = playable.iter().map(|file| file.version.clone()).collect();
        if let Some(tags) = self.with_known(|known| known.skipped_tags.get(&key).cloned()) {
            return Ok(tags);
        }
        let tags = read()?;
        self.with_known(|known| known.skipped_tags.insert(key, tags.clone()));
        Ok(tags)
    }
}

/// The pictures `stored` says `file` embeds, by its reading `fact` of it, their
/// bytes added to `distinct`.
fn stored_pictures(
    stored: &FileTagSnapshot,
    fact: &FileTagFact,
    file: &ScannedFile,
    distinct: &mut DistinctPictures,
) -> Result<Vec<FilePictureFact>, ImportError> {
    for place in &fact.pictures {
        let picture = stored.picture(&place.hash).ok_or_else(|| {
            bae_store::DbError::unreadable(
                format!(
                    "the picture list of the stored tag reading of {}",
                    file.version.path.display()
                ),
                &place.hash,
            )
        })?;
        distinct.add(picture);
    }
    Ok(fact.pictures.clone())
}

impl Known {
    fn track(&self, version: &FileVersion) -> Option<&TrackRead> {
        match self.files.get(version) {
            Some(FileRead::Track(track)) => Some(track),
            _ => None,
        }
    }

    fn track_mut(&mut self, version: &FileVersion) -> &mut TrackRead {
        let entry = self
            .files
            .entry(version.clone())
            .or_insert(FileRead::Track(TrackRead { stream: None, tags: None }));
        let FileRead::Track(track) = entry else {
            unreachable!("a file named as audio is only ever read as a track");
        };
        track
    }

    /// Keep what one read of the track at `version`'s tags gave, with the
    /// pictures they embed, or why they do not parse.
    fn remember_tags(&mut self, version: &FileVersion, read: Result<FileTagRead, String>) {
        let read = match read {
            Ok(FileTagRead { tags, pictures }) => {
                if !pictures.is_empty() {
                    self.pictured.insert(version.clone());
                }
                TagRead::Read { tags, pictures: Some(self.covers.keep(pictures)) }
            }
            Err(reason) => TagRead::Unparseable(reason),
        };
        if let Some(TagRead::Read { pictures: Some(replaced), .. }) =
            self.track_mut(version).tags.replace(read)
        {
            self.covers.release(&replaced);
        }
    }

    /// Keep the pictures of the track at `version` no longer. A track known to
    /// embed none stays known so.
    fn forget_pictures(&mut self, version: &FileVersion) {
        self.pictured.remove(version);
        let Some(FileRead::Track(TrackRead { tags: Some(TagRead::Read { pictures, .. }), .. })) =
            self.files.get_mut(version)
        else {
            return;
        };
        if pictures.as_ref().is_some_and(|kept| !kept.is_empty()) {
            let kept = pictures.take().expect("it keeps some");
            self.covers.release(&kept);
        }
    }

    /// Take `read` for `version`, beside what is known of it.
    fn learn(&mut self, version: FileVersion, read: FileRead) -> Result<(), FolderScanError> {
        use std::collections::hash_map::Entry;
        match self.files.entry(version) {
            Entry::Vacant(entry) => {
                entry.insert(read);
            }
            Entry::Occupied(mut entry) => {
                let merged = merged(entry.get(), &read).ok_or_else(|| {
                    FolderScanError::Other(format!(
                        "the stored scan says two things about {}: {:?} and {read:?}",
                        entry.key().path.display(),
                        entry.get()
                    ))
                })?;
                entry.insert(merged);
            }
        }
        Ok(())
    }

    /// What one file of a release says its pass read.
    fn learn_release_file(&mut self, entry: &CandidateFile) -> Result<(), FolderScanError> {
        let file = &entry.file;
        let read = match &entry.role {
            FileRole::Audio => {
                let audio = file.source_audio.clone().ok_or_else(|| {
                    FolderScanError::Other(format!(
                        "{} is stored as a release's audio without its measurements",
                        file.version.path.display()
                    ))
                })?;
                FileRead::Track(TrackRead {
                    stream: Some(Playability::Measured(audio)),
                    tags: None,
                })
            }
            FileRole::TrackSheet { sheet, .. } => FileRead::Sheet(Some(sheet.clone())),
            // A CUE sheet a release carries as a document did not parse.
            FileRole::Document(Document::CueSheet) => FileRead::Sheet(None),
            // A read that failed said nothing of the file, so it is read
            // again.
            FileRole::Document(document) if document.is_read() && !document.read_failed() => {
                FileRead::Document(document.clone())
            }
            FileRole::Artwork => FileRead::Image { decodes: true },
            // A zero-byte image is damaged before its bytes are looked at.
            FileRole::DamagedImage if file.version.size > 0 => FileRead::Image { decodes: false },
            FileRole::DamagedImage | FileRole::Document(_) | FileRole::Other => return Ok(()),
        };
        self.learn(file.version.clone(), read)
    }

    /// What one file of a folder that can't be imported says its pass read.
    fn learn_skipped_file(&mut self, file: &SkippedFile) -> Result<(), FolderScanError> {
        let read = match file.role {
            ProposedRole::Audio => {
                FileRead::Track(TrackRead { stream: Some(Playability::Playable), tags: None })
            }
            ProposedRole::DamagedAudio { damage: AudioDamage::Unreadable } => {
                FileRead::Track(TrackRead {
                    stream: Some(Playability::Refused(Refusal::Unplayable)),
                    tags: None,
                })
            }
            ProposedRole::DeepAudio { bits } => FileRead::Track(TrackRead {
                stream: Some(Playability::Refused(Refusal::TooDeep { bits })),
                tags: None,
            }),
            ProposedRole::Image => FileRead::Image { decodes: true },
            ProposedRole::DamagedImage if file.file.size > 0 => FileRead::Image { decodes: false },
            // An empty track or image is damaged before its bytes are looked
            // at, and a folder that can't be imported parses no sheet.
            ProposedRole::DamagedAudio { damage: AudioDamage::Empty }
            | ProposedRole::DamagedImage
            | ProposedRole::Cue
            | ProposedRole::Document { .. }
            | ProposedRole::Other => return Ok(()),
        };
        self.learn(file.file.clone(), read)
    }

    fn learn_skipped_tags(
        &mut self,
        playable: Vec<FileVersion>,
        tags: Option<SkippedTags>,
    ) -> Result<(), FolderScanError> {
        use std::collections::hash_map::Entry;
        match self.skipped_tags.entry(playable) {
            Entry::Vacant(entry) => {
                entry.insert(tags);
            }
            Entry::Occupied(entry) if *entry.get() == tags => {}
            Entry::Occupied(entry) => {
                return Err(FolderScanError::Other(format!(
                    "the stored scan says two things about the tags of {:?}: {:?} and {tags:?}",
                    entry.key().iter().map(|file| &file.path).collect::<Vec<_>>(),
                    entry.get()
                )))
            }
        }
        Ok(())
    }
}

/// One reading of a file beside another of the same version, or `None` when
/// they disagree.
fn merged(known: &FileRead, other: &FileRead) -> Option<FileRead> {
    match (known, other) {
        (FileRead::Track(known), FileRead::Track(other)) => Some(FileRead::Track(TrackRead {
            stream: match (&known.stream, &other.stream) {
                (None, stream) | (stream, None) => stream.clone(),
                (Some(Playability::Measured(audio)), Some(Playability::Playable))
                | (Some(Playability::Playable), Some(Playability::Measured(audio))) => {
                    Some(Playability::Measured(audio.clone()))
                }
                (Some(known), Some(other)) if known == other => Some(known.clone()),
                (Some(_), Some(_)) => return None,
            },
            tags: match (&known.tags, &other.tags) {
                (None, tags) | (tags, None) => tags.clone(),
                (Some(known), Some(other)) if known == other => Some(known.clone()),
                (Some(_), Some(_)) => return None,
            },
        })),
        (known, other) if known == other => Some(known.clone()),
        _ => None,
    }
}

/// What one read of a track's tags gave: its tags, or why they do not parse.
/// A read that failed at the file itself says nothing of the file, so it fails
/// the pass rather than be kept.
fn parsed(
    read: Result<FileTagRead, TagReadFailure>,
) -> Result<Result<FileTagRead, String>, FolderScanError> {
    match read {
        Ok(read) => Ok(Ok(read)),
        Err(TagReadFailure::Unparseable(reason)) => Ok(Err(reason)),
        Err(TagReadFailure::Fault { detail, .. }) => Err(FolderScanError::Other(detail)),
    }
}

/// Fail unless `file` is still the version the listing found.
#[expect(
    clippy::disallowed_methods,
    reason = "file system: reads the person's folder before coven records its files"
)]
fn unchanged(file: &ScannedFile, what: &str) -> Result<(), FolderScanError> {
    let metadata = std::fs::metadata(&file.version.path)
        .map_err(|source| FolderScanError::io(&file.version.path, source))?;
    let modified_at_ns = super::scan::file_modified_at_ns(&file.version.path, &metadata)?;
    if metadata.len() != file.version.size || modified_at_ns != file.version.modified_at_ns {
        return Err(FolderScanError::Other(format!("{} {what}", file.version.path.display())));
    }
    Ok(())
}

/// The track `file`'s stream as FFmpeg probes it now, and — when it plays and
/// a `reader` is given — its tags as `reader` reads them, both from one open
/// of the version the listing found.
#[expect(
    clippy::disallowed_methods,
    reason = "file system: opens a file of the person's folder before coven records it, for the probe"
)]
fn probe(
    file: &ScannedFile,
    reader: Option<&dyn FileTagReader>,
    lease: &FileLease,
) -> Result<(Playability, Option<Result<FileTagRead, TagReadFailure>>), FolderScanError> {
    unchanged(file, "changed before its audio facts could be read")?;
    #[cfg(any(test, feature = "test-instrumentation"))]
    crate::test_reads::record(crate::test_reads::FileRead::SongOpen, &file.version.path);
    let probed = lease
        .place_blocking()
        .open(&file.version.path)
        .map_err(bae_audio::ProbeError::Io)
        .and_then(|mut opened| {
            let probe = bae_audio::probe_audio(&mut opened, &file.version.path);
            probe.map(|probe| (probe, opened))
        });
    // A file that plays stays open for its tags.
    let (stream, playing) = match probed {
        // A failed read says nothing of the file's audio: the pass fails, and
        // nothing is stored for the file.
        Err(bae_audio::ProbeError::Io(source)) => {
            return Err(FolderScanError::io(&file.version.path, source));
        }
        Err(bae_audio::ProbeError::NotAudio(reason)) => {
            info!("Invalid candidate: {} is no audio: {reason}", file.relative_path);
            (Playability::Refused(Refusal::Unplayable), None)
        }
        Ok((probe, opened)) => match (scanned_audio(&probe), probe.bits_per_sample) {
            (Some(_), Some(bits)) if bits > bae_records::stated_format::MAX_BIT_DEPTH => {
                info!("Invalid candidate: {} is {bits}-bit audio", file.relative_path);
                (Playability::Refused(Refusal::TooDeep { bits }), None)
            }
            (Some(audio), _) => (Playability::Measured(audio), Some(opened)),
            (None, _) => {
                info!("Invalid candidate: {} is no audio stream bae plays", file.relative_path);
                (Playability::Refused(Refusal::Unplayable), None)
            }
        },
    };
    let read = reader
        .zip(playing)
        .map(|(reader, mut opened)| reader.read(&file.version.path, &mut *opened));
    unchanged(file, "changed while its audio facts were being read")?;
    Ok((stream, read))
}

#[cfg(test)]
#[path = "file_reads_tests.rs"]
mod tests;
