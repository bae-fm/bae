use super::BridgeLookupCatalog;

// Gated on the target: only the desktop's file reads answer files.
#[cfg(desktop)]
impl BridgeFile {
    pub fn from_core(f: bae_views::album_detail::FileDetail) -> Self {
        let bae_views::album_detail::FileDetail {
            id,
            original_filename,
            place,
            kind,
            file_size,
            is_image,
            content_type,
            source_audio,
        } = f;
        BridgeFile {
            id,
            original_filename,
            name: place.name,
            folder: place.folder,
            kind: crate::BridgeFileKind::from_core(kind),
            file_size,
            is_image,
            content_type,
            audio_format: source_audio
                .map(|audio| crate::BridgeAudioFormat::from_core(audio.format)),
        }
    }
}

impl crate::BridgeReleaseUpload {
    pub fn from_core(upload: bae_views::album_detail::ReleaseUpload) -> Self {
        Self {
            summary: upload
                .summary
                .into_iter()
                .map(crate::BridgeTransferCount::from_core)
                .collect(),
            step: crate::BridgeUploadStep::from_core(upload.step),
        }
    }
}

/// A service that publishes descriptions of releases. Mirrors
/// `bae_catalogs::catalog::Catalog`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeCatalog {
    MusicBrainz,
    Discogs,
    AllMusic,
    AppleMusic,
    Bandcamp,
    Deezer,
    Genius,
    MusikSammler,
    RateYourMusic,
    Spotify,
    Wikidata,
}

impl BridgeCatalog {
    /// The catalog's own name, for a surface that says where a description
    /// came from.
    ///
    /// A brand, so it is the same in every language and carries no catalog
    /// key — and the service's full name rather than a code, because the name
    /// is what the person recognises.
    pub fn name(self) -> &'static str {
        self.into_core().display_name()
    }
}

/// The name of the catalog a description came from — "MusicBrainz",
/// "Discogs", "Rate Your Music".
///
/// A catalog's name is a brand, so the apps show it untranslated and it needs
/// no catalog key.
#[uniffi::export]
pub fn bridge_catalog_name(catalog: crate::BridgeCatalog) -> String {
    catalog.name().to_string()
}

/// The notice about Discogs' API that each app's About page shows.
///
/// Discogs' terms give its words, so the apps show it in English in each
/// language and it needs no catalog key.
#[uniffi::export]
pub fn bridge_discogs_api_notice() -> String {
    bae_catalogs::discogs::API_NOTICE.to_string()
}

/// The notice that each app shows next to data from Discogs, as a link to the
/// Discogs page that has it.
///
/// Discogs' terms give its words, so the apps show it in English in each
/// language and it needs no catalog key.
#[uniffi::export]
pub fn bridge_discogs_data_notice() -> String {
    bae_catalogs::discogs::DATA_NOTICE.to_string()
}

mirror_enum! {
    BridgeCatalog = bae_catalogs::catalog::Catalog,
    from_core: pub fn,
    into_core: pub fn,
    variants: {
        MusicBrainz,
        Discogs,
        AllMusic,
        AppleMusic,
        Bandcamp,
        Deezer,
        Genius,
        MusikSammler,
        RateYourMusic,
        Spotify,
        Wikidata,
    },
}

/// A release on a catalog that answers lookups: one bae can fetch and pick.
/// Mirrors `bae_catalogs::records::LookupRef`.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BridgeLookupRef {
    pub catalog: BridgeLookupCatalog,
    pub key: String,
}

#[cfg(desktop)]
impl BridgeLookupRef {
    pub fn from_core(release: bae_catalogs::records::LookupRef) -> Self {
        Self {
            catalog: BridgeLookupCatalog::from_core(release.catalog()),
            key: release.key().to_string(),
        }
    }

    pub fn into_core(self) -> bae_catalogs::records::LookupRef {
        bae_catalogs::records::LookupRef::new(self.catalog.into_core(), self.key)
    }
}

/// A catalog link displayed by the native UI. Core resolves whether its page
/// names a pressing or an album before projecting the URL, and hands it over
/// parsed.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BridgeReleaseRecord {
    pub catalog: BridgeCatalog,
    pub url: url::Url,
}

impl BridgeReleaseRecord {
    /// Native surfaces render catalog links; identity matching remains in core.
    pub fn from_core(record: bae_catalogs::records::ReleaseRecord) -> Self {
        Self { catalog: BridgeCatalog::from_core(record.catalog()), url: record.page() }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeCloudProvider {
    S3,
    Dropbox,
    OneDrive,
    CloudKit,
    /// One of the person's own computers, which keeps the library.
    OwnComputer,
    /// bae cloud, the storage service that bae's makers run.
    StorageService,
}

/// The call that began replacing this device's copy of a library, and the
/// only one of the two that finishes it: `Reset` is `reset_device`,
/// `Restore` is `restore_replacing_device` with the person's current restore
/// code. Opening the library finishes either without the code. Mirrors
/// coven's `ReplacedBy`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeReplacedBy {
    Reset,
    Restore,
}

mirror_enum! {
    BridgeReplacedBy = coven::ReplacedBy,
    from_core: pub fn,
    into_core: pub fn,
    variants: { Reset, Restore },
}

/// The kind of a curated library image. Declares
/// `bae_records::LibraryImageType`.
pub type BridgeLibraryImageType = bae_records::LibraryImageType;

#[uniffi::remote(Enum)]
pub enum BridgeLibraryImageType {
    Cover,
    Artist,
    PersonPicture,
}

/// A reference to a curated library image (a release cover or an artist
/// portrait): the image kind, subject id, and content version. The UI passes the
/// whole ref to `fetch_library_image`, so core dispatches to the known
/// image namespace.
/// `version` is the coven file the image's row names, with the device that has
/// the file while it is on one device only, so it moves whenever the bytes do
/// and again when such a file is stored. Declares `bae_records::ImageRef`.
pub type BridgeImageRef = bae_records::ImageRef;

#[uniffi::remote(Record)]
pub struct BridgeImageRef {
    pub id: String,
    pub version: String,
    pub image_type: BridgeLibraryImageType,
}

/// A release's files in this device's upload queue: their counts and the step
/// the upload is at. Mirrors `ReleaseUpload`; how far and how fast they go is
/// the release's upload transfer.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BridgeReleaseUpload {
    /// How many of the release's files are uploading, queued and stored,
    /// each left out at zero.
    pub summary: Vec<crate::BridgeTransferCount>,
    /// Whether its files are being sent, wait their turn, or wait for a
    /// missing original.
    pub step: crate::BridgeUploadStep,
}

/// The heading that names a side or disc on every screen, prompt and error:
/// a record's or cassette's lettered side ("Side A"), or a disc of a
/// release of several mediums ("Disc 2"). Each app words it from the
/// catalog's `core.track.side`, which takes the side's letters as `letter`,
/// and `core.track.disc`, which takes the disc's number as `disc`.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeSideHeading {
    Sided { side_letter: String },
    Disc { disc: u32 },
}

mirror_enum! {
    BridgeSideHeading = bae_types::mediums::SideHeading,
    from_core: pub fn,
    into_core: pub fn,
    variants: { Sided { side_letter }, Disc { disc } },
}

/// The fields a clock label shows, for every place a duration reads as
/// "3:07" / "1:12:34" / "-0:42": a track's length, the elapsed position, the
/// remaining countdown. Declares `bae_util::duration::DurationClock`.
///
/// The UI renders these numbers and nothing else: `:` between the fields, every
/// field after the first zero-padded to two digits, a leading `-` when
/// `negative`. It never decides which fields to show — `hours` being `Some` is
/// core's answer, as is `bridge_clock` returning `None` (nothing to label).
/// Digits are the UI's because the locale never crosses the bridge.
pub type BridgeDurationClock = bae_util::duration::DurationClock;

#[uniffi::remote(Record)]
pub struct BridgeDurationClock {
    pub negative: bool,
    /// Set from one hour up, and only then.
    pub hours: Option<u64>,
    pub minutes: u32,
    pub seconds: u32,
}

/// Mirror of bae-util's `DurationUnits` — a duration named in words ("39 min",
/// "3 hr", "3 hr, 42 min"), which is what a release's total playing time reads
/// as. Distinct from [`BridgeDurationClock`], which counts time rather than
/// naming an amount of it, and which always has minutes and seconds.
///
/// The variants are the label's shape: a component that would be zero does not
/// exist, so no UI has to filter one out. Each maps to the `core.duration.*`
/// catalog messages — the words and the join between them belong to the catalog.
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeDurationUnits {
    HoursOnly { hours: u64 },
    MinutesOnly { minutes: u64 },
    HoursAndMinutes { hours: u64, minutes: u64 },
}

mirror_enum! {
    BridgeDurationUnits = bae_util::duration::DurationUnits,
    from_core: pub fn,
    variants: {
        HoursOnly { hours },
        MinutesOnly { minutes },
        HoursAndMinutes { hours, minutes },
    },
}

/// The clock for a duration, or `None` when there is nothing to label — an
/// absent duration, or a negative one (a gap in the data, not a short track).
#[uniffi::export]
pub fn bridge_clock(ms: Option<i64>) -> Option<BridgeDurationClock> {
    BridgeDurationClock::from_millis(ms)
}

#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct BridgeFile {
    pub id: String,
    pub original_filename: String,
    /// The file's own name, past its folders.
    pub name: String,
    /// The folders above it in the release's folder ("Disc 1"); `None` at
    /// the folder's top.
    pub folder: Option<String>,
    pub kind: BridgeFileKind,
    pub file_size: u64,
    pub content_type: String,
    pub is_image: bool,
    /// Structured audio format; `None` for non-audio files. The UI composes the
    /// one-line descriptor from it.
    pub audio_format: Option<BridgeAudioFormat>,
}

/// What kind of file a release file is. Mirrors `FileKind`.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeFileKind {
    /// Audio, with its format's name ("FLAC").
    Audio {
        format: String,
    },
    /// An image, with its format's name ("JPEG").
    Image {
        format: String,
    },
    DamagedImage,
    CueSheet,
    RipLog,
    AccurateRipReport,
    Playlist,
    Text,
    Pdf,
    Other,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeSourceAudioLayout {
    File,
    Cue,
}

#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct BridgeSourceAudioDescriptor {
    pub layout: BridgeSourceAudioLayout,
    pub format: BridgeAudioFormat,
}

/// A release's audio: one format — a lossy one at the release's average
/// bitrate — or the facts its files disagree on.
#[derive(Debug, Clone, PartialEq, uniffi::Enum)]
pub enum BridgeSourceAudioSummary {
    Uniform { descriptor: BridgeSourceAudioDescriptor },
    Mixed { differences: Vec<BridgeSourceAudioDifference> },
}

/// One fact a release's files disagree on, and its values, each once. A
/// surface lists the values with its locale's list formatter.
#[derive(Debug, Clone, PartialEq, uniffi::Enum)]
pub enum BridgeSourceAudioDifference {
    Layout { layouts: Vec<BridgeSourceAudioLayout> },
    Codec { codecs: Vec<String> },
    SampleRate { sample_rates_hz: Vec<i64> },
    BitDepth { bits_per_sample: Vec<i64> },
    Channels { channels: Vec<i64> },
}

mirror_enum! {
    BridgeSourceAudioLayout = bae_records::source_audio::SourceAudioLayout,
    from_core: pub fn,
    variants: { File, Cue },
}

mirror_struct! {
    BridgeSourceAudioDescriptor = bae_records::source_audio::SourceAudioDescriptor,
    from_core: pub fn,
    fields: { layout: (BridgeSourceAudioLayout), format: (BridgeAudioFormat) },
}

mirror_enum! {
    BridgeSourceAudioSummary = bae_records::source_audio::SourceAudioSummary,
    from_core: pub fn,
    variants: {
        Uniform { descriptor: (BridgeSourceAudioDescriptor) },
        Mixed { differences: (each BridgeSourceAudioDifference) },
    },
}

mirror_enum! {
    BridgeSourceAudioDifference = bae_records::source_audio::SourceAudioDifference,
    from_core: pub fn,
    variants: {
        Layout { layouts: (each BridgeSourceAudioLayout) },
        Codec { codecs },
        SampleRate { sample_rates_hz },
        BitDepth { bits_per_sample },
        Channels { channels },
    },
}

/// Mirror of bae-types' `AudioFormat`. The UI composes "FLAC · 44.1 kHz ·
/// 16-bit · Stereo" from these parts: the codec is a proper noun, the channel
/// count maps to a localized word (`bridge_audio_channels_key`), and numbers
/// format per locale.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct BridgeAudioFormat {
    pub codec: String,
    pub sample_rate_hz: i64,
    pub bits_per_sample: Option<i64>,
    pub bitrate_kbps: Option<i64>,
    pub channels: i64,
}

mirror_struct! {
    BridgeAudioFormat = bae_types::audio_format::AudioFormat,
    from_core: pub fn,
    #[cfg(desktop)]
    into_core: pub fn,
    fields: { codec, sample_rate_hz, bits_per_sample, bitrate_kbps, channels },
}

/// Localization key for a cloud provider's display name, or `None` for the
/// brand-name providers the UI passes through verbatim (iCloud, Dropbox,
/// OneDrive, bae cloud). `None` provider means local-only. One source of these
/// keys for every platform; the UI resolves the key through its string catalog.
#[uniffi::export]
pub fn bridge_cloud_provider_label_key(provider: Option<BridgeCloudProvider>) -> Option<String> {
    match provider {
        None => Some("core.cloud.local_only".to_string()),
        Some(BridgeCloudProvider::S3) => Some("core.cloud.s3_compatible".to_string()),
        Some(BridgeCloudProvider::OwnComputer) => Some("core.cloud.own_computer".to_string()),
        Some(
            BridgeCloudProvider::CloudKit
            | BridgeCloudProvider::Dropbox
            | BridgeCloudProvider::OneDrive
            | BridgeCloudProvider::StorageService,
        ) => None,
    }
}

/// Which byte source a gallery slot is read from — each variant self-contained.
/// `Cover` carries the cover's `BridgeImageRef` (id + version); `ReleaseFile`
/// carries its file id and `EmbeddedPicture` its picture id. The UI passes the whole value to
/// `fetch_release_image` and never inspects it to pick a fetch.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeGallerySource {
    Cover { image: BridgeImageRef },
    ReleaseFile { file_id: String },
    EmbeddedPicture { picture_id: String },
}

mirror_enum! {
    BridgeGallerySource = bae_records::GallerySource,
    from_core: pub fn,
    into_core: pub fn,
    variants: {
        Cover(image),
        ReleaseFile { file_id },
        EmbeddedPicture { picture_id },
    },
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BridgeRemoteCoverSelection {
    pub image: BridgeRemoteImageSet,
    pub source: BridgeCatalog,
}

/// A catalog image: the original, and the downscaled copies the catalog serves
/// of it. A slot hands the whole set to the image fetch with its pixel size,
/// and core reads the copy that size needs — the UI never picks one.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BridgeRemoteImageSet {
    pub url: String,
    pub downscaled: Vec<BridgeDownscaledCopy>,
}

/// A copy whose longer side is at most `max_edge` pixels.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BridgeDownscaledCopy {
    pub url: String,
    pub max_edge: u32,
}

mirror_struct! {
    BridgeRemoteImageSet = bae_catalogs::remote_image::RemoteImageSet,
    from_core: pub fn,
    into_core: pub fn,
    fields: { url, downscaled: (each BridgeDownscaledCopy) },
}

mirror_struct! {
    BridgeDownscaledCopy = bae_catalogs::remote_image::DownscaledCopy,
    from_core: pub fn,
    into_core: pub fn,
    fields: { url, max_edge },
}

mirror_enum! {
    crate::BridgeFileKind = bae_views::album_detail::FileKind,
    from_core: pub fn,
    variants: {
        Audio { format },
        Image { format },
        DamagedImage,
        CueSheet,
        RipLog,
        AccurateRipReport,
        Playlist,
        Text,
        Pdf,
        Other,
    },
}

#[cfg(test)]
#[path = "library_playback_tests.rs"]
mod source_audio_bridge_tests;
