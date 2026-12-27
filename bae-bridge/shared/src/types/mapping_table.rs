//! The track table and the file rows that an import's pane and a library
//! release's editor both show: what each file is, the CUE sheets with their
//! binding choices, and the tracks on each side or disc.

#[cfg(desktop)]
use super::{
    BridgeArtistField, BridgeDurationClock, BridgeFileVersion, BridgeMediumSide,
    BridgePreviewTarget, BridgeRawTrackEdit, BridgeTrackSide,
};

/// One side or disc a CUE sheet can be put on, and the heading the release's
/// screens name it by ("Side B", "Disc 2"), which the sheet's place pop-up
/// names it by. Mirror of bae-records' `DbSheetSideChoice`.
#[cfg(desktop)]
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BridgeSheetSideChoice {
    pub side: BridgeMediumSide,
    pub heading: BridgeTrackSide,
}

/// What one of a release's files is, as a row of the mapping table or of a
/// library release's files. Mirror of bae-import's `MappingRole`.
///
/// Narrower than the role the scan proposes: a folder's track sheet is not a
/// row here — it heads a group of rows — and a folder's images live in the
/// table's gallery instead.
#[cfg(desktop)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeMappingRole {
    Audio,
    /// Read as text in the document viewer.
    Document,
    /// An image a library release carries, which has no gallery of its own.
    Image,
    /// Named as an image, but its bytes do not decode as one; carried, never
    /// in the gallery.
    DamagedImage,
    /// Named as audio, and bae can't play it: only a folder that failed
    /// validation holds one.
    DamagedAudio {
        damage: BridgeAudioDamage,
    },
    Other,
}

/// A file of the folder, as the mapping table's left half shows it, or a
/// file of a library release, as its editor lists it. Mirror of bae-import's
/// `MappingFile`.
#[cfg(desktop)]
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct BridgeMappingFile {
    /// The id the file is read by: in a folder, its relative path, which the
    /// sheet bindings take; in the library, its release file's id.
    pub file_id: String,
    /// The file's path within the release.
    pub name: String,
    pub size: u64,
    /// The whole-file audition when this file currently supplies audio.
    pub audition: Option<BridgeFileAudition>,
    pub role: BridgeMappingRole,
}

/// A stretch of a folder's file that the preview player can play. Mirror of
/// bae-import's `FileAudition`.
#[cfg(desktop)]
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct BridgeFileAudition {
    pub target: BridgePreviewTarget,
    /// Whether the preview player holds this stretch, playing or paused.
    pub previewing: bool,
}

/// One of a release's audio files, by its id and the name the screens show.
/// Mirror of bae-import's `MappingContainer`.
#[cfg(desktop)]
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BridgeMappingContainer {
    pub file_id: String,
    pub name: String,
}

/// A track sheet, as the caption over the rows it carves, or as a line of
/// the Files list when it carves none. Mirror of bae-import's `SheetGroup`.
#[cfg(desktop)]
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct BridgeSheetGroup {
    /// The sheet's file id: the id the commands that bind its lines and
    /// place it take.
    pub sheet_id: String,
    pub name: String,
    pub bound: BridgeSheetBound,
    /// The sheet's FILE lines that play audio, as the caption's Audio file
    /// pop-up offers them.
    pub bound_audio: BridgeSheetLines,
    /// The sheet's FILE lines that play no audio, as the caption's pop-up
    /// for them offers them.
    pub unbound_references: BridgeSheetLines,
    /// The side or disc the sheet's first track is on, with its heading,
    /// which the caption's place pop-up names; `None` where the sheet is
    /// ignored, or an import leaves its tracks out.
    pub assigned: Option<BridgeSheetSideChoice>,
    /// The sides and discs this sheet can be put on, in order: those of the
    /// mediums the release's source gives it.
    pub side_choices: Vec<BridgeSheetSideChoice>,
}

/// Some of a track sheet's FILE lines, those that play audio or those that
/// play none, by how a caption's pop-up offers them. Mirror of bae-import's
/// `SheetLines`.
#[cfg(desktop)]
#[derive(Debug, Clone, PartialEq, uniffi::Enum)]
pub enum BridgeSheetLines {
    /// No line, so the caption has no pop-up for them.
    None,
    /// One line: the pop-up lists its choices directly.
    One { line: BridgeSheetLine },
    /// Several lines: the pop-up has a submenu per line, in the sheet's
    /// order.
    Several { lines: Vec<BridgeSheetLine> },
}

/// What a track sheet describes, with the facts its header shows about it.
/// Mirror of bae-import's `SheetBound`.
///
/// Core's sheet binding enriched with the container facts its header renders.
#[cfg(desktop)]
#[derive(Debug, Clone, PartialEq, uniffi::Enum)]
pub enum BridgeSheetBound {
    /// The sheet describes this audio.
    Describes {
        container: BridgeMappingContainer,
    },
    /// The sheet describes several audio files. Each track row names its own
    /// physical file, so the group header has no single container.
    DescribesFiles {
        audio_file_count: u32,
    },
    /// The sheet describes no audio, and has no `FILE` line that asks for
    /// some.
    DescribesNothing,
    /// It describes nothing: the directive named audio that is not in the
    /// folder, named several and only some are here, or the user cleared the
    /// binding. `requested` is what the directive asked for, so the header can
    /// say what the sheet was looking for while it offers the folder's own
    /// audio instead.
    Unresolved {
        requested: Vec<String>,
    },
    /// The directive resolved, but bae cannot carve tracks out of that codec.
    /// The physical audio files import independently.
    /// The UI localizes `codec` through `bridge_sheet_refused_codec_key`.
    RefusedCodec {
        codec: String,
    },
    RefusedTiming,
}

/// One of the folder's images, as the gallery shows it. Mirror of bae-import's
/// `MappingImage`.
#[cfg(desktop)]
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct BridgeMappingImage {
    /// The file's identity within the release (its relative path).
    pub file_id: String,
    /// The file's own name, without its directory prefix.
    pub name: String,
    /// The version the scan read — what a thumbnail and the lightbox draw.
    pub file: BridgeFileVersion,
}

/// One side or disc of a release's track table and the runs of rows on it,
/// headed once: the one shape the import pane's track table and a library
/// release's editor's tracks hand the app. Mirror of bae-import's
/// `TrackTableSide`.
#[cfg(desktop)]
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct BridgeTrackTableSide {
    pub side: BridgeTrackSide,
    pub runs: Vec<BridgeTrackTableRun>,
}

/// Consecutive rows of one side that the table draws together. Mirror of
/// bae-import's `TrackTableRun`.
#[cfg(desktop)]
#[derive(Debug, Clone, PartialEq, uniffi::Enum)]
pub enum BridgeTrackTableRun {
    /// A track that plays a whole file, which its row names.
    Track { row: BridgeTrackTableRow },
    /// The tracks one CUE sheet carves on this side, under the sheet's
    /// caption, each row giving where it starts.
    Sheet { sheet: BridgeSheetGroup, rows: Vec<BridgeTrackTableRow> },
}

/// One track of the table. Mirror of bae-import's `TrackTableRow`.
#[cfg(desktop)]
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct BridgeTrackTableRow {
    /// The track as the draft holds it. The row edits it in place.
    pub track: BridgeRawTrackEdit,
    pub source: BridgeTrackSource,
    pub audition: BridgeTrackAudition,
    /// How the track's place reads, rendered by core from the track's own
    /// side and number and the release's format: `8`, `A1`, or `3` beneath
    /// a `Disc 2` heading. The table shows it and never edits it.
    pub position: String,
    /// The length the track's audio measures.
    pub length: BridgeDurationClock,
    /// The length the track's source lists, present only when more than three
    /// seconds from the measured one: core's judgement, so every surface
    /// marks the same rows. The listed length marks a row and disables
    /// nothing.
    pub listed_length: Option<BridgeDurationClock>,
    pub artist: BridgeTrackArtistDisplay,
    /// Whether the row's artist field takes artists. A track a save adds
    /// takes only its title until the save makes it.
    pub artist_editable: bool,
}

/// What the track's artist field shows. Mirror of bae-import's `TrackArtistDisplay`.
#[cfg(desktop)]
#[derive(Debug, Clone, PartialEq, uniffi::Enum)]
pub enum BridgeTrackArtistDisplay {
    Own { field: BridgeArtistField },
    AlbumArtist,
    Empty,
}

/// What a row's source cell names. Mirror of bae-import's `TrackSource`.
#[cfg(desktop)]
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeTrackSource {
    /// The file the track plays whole.
    File { name: String },
    /// Where the track starts, as a clock label's fields ("10:22"), in the
    /// file its sheet's caption names.
    SheetSlice { start: BridgeDurationClock },
}

/// What playing a row plays. Mirror of bae-import's `TrackAudition`.
#[cfg(desktop)]
#[derive(Debug, Clone, PartialEq, uniffi::Enum)]
pub enum BridgeTrackAudition {
    /// The preview player plays this window of one of the folder's files.
    Preview { audition: BridgeFileAudition },
    /// The library plays the release from the row's track, the library
    /// track the row's `track.id` names.
    LibraryTrack,
    /// The row is a track a save of the editor adds, which the library does
    /// not hold yet, so nothing plays it.
    Unsaved,
}

/// One row in the files section. Mirror of bae-import's `MappingFileRow`.
#[cfg(desktop)]
#[derive(Debug, Clone, PartialEq, uniffi::Enum)]
pub enum BridgeMappingFileRow {
    File {
        file: BridgeMappingFile,
    },
    /// A sheet that currently carves no track rows and can be assigned audio.
    Sheet {
        sheet: BridgeSheetGroup,
    },
}

/// Whether one of a candidate's audio files can back a sheet's binding. Mirror
/// of bae-import's `SheetBindingOffer`. Core decides from stored scan facts, so no
/// UI reads a codec to work out what it may offer.
#[cfg(desktop)]
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeSheetBindingOffer {
    /// The sheet can be bound to this audio.
    Offered,
    /// bae can't carve tracks out of that codec. The UI localizes `codec`
    /// through [`bridge_sheet_refused_codec_key`] — the same wording a sheet
    /// the scan already refused carries.
    RefusedCodec { codec: String },
    /// The sheet names boundaries outside this file's measured duration.
    RefusedTiming,
    /// bae can't read the file at all. Localized, like every other refusal,
    /// through [`bridge_sheet_binding_offer_key`].
    RefusedUnreadable,
}

#[cfg(desktop)]
impl BridgeSheetBindingOffer {
    pub fn loc_key(&self) -> Option<&'static str> {
        match self {
            Self::Offered => None,
            Self::RefusedCodec { .. } => Some(SHEET_REFUSED_CODEC_KEY),
            Self::RefusedTiming => Some(SHEET_REFUSED_TIMING_KEY),
            Self::RefusedUnreadable => Some(SHEET_REFUSED_UNREADABLE_KEY),
        }
    }
}

/// Localization key for why a file cannot back a sheet's binding — resolved by
/// the UI against the `Core` string table, interpolating `codec` where the
/// variant carries one. `None` for a file that *is* offerable: it needs no
/// reason, which is what makes an offer and a refusal distinguishable without a
/// UI reading the variant.
#[cfg(desktop)]
#[uniffi::export]
pub fn bridge_sheet_binding_offer_key(offer: BridgeSheetBindingOffer) -> Option<String> {
    offer.loc_key().map(str::to_string)
}

/// One of a release's audio files, as a choice for a sheet's binding. The set
/// crosses already filtered to what the sheet can use, each refusal carrying
/// its reason: offering a file the commit would reject is the failure the
/// editable binding exists to remove.
#[cfg(desktop)]
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BridgeSheetBindingOption {
    /// The id the binding commands take: in a folder, the audio file's
    /// release-relative path; in the library, its release file's id.
    pub file_id: String,
    /// The name the choice shows: in a folder, the audio file's
    /// release-relative path; in the library, its file name.
    pub name: String,
    pub offer: BridgeSheetBindingOffer,
}

/// One of a track sheet's FILE lines. Mirror of bae-import's `SheetLine`.
#[cfg(desktop)]
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BridgeSheetLine {
    pub file_reference: String,
    /// The audio file the line plays from; `None` when it plays none.
    pub bound: Option<BridgeMappingContainer>,
    pub choices: BridgeSheetLineChoices,
}

/// The audio files a FILE line can play from. Mirror of bae-import's
/// `SheetLineChoices`.
#[cfg(desktop)]
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeSheetLineChoices {
    /// The choices, which the release editor's form decides.
    Listed { options: Vec<BridgeSheetBindingOption> },
    /// The menu that lists them reads them when it opens, through
    /// `SheetLineChoicesSubscription`.
    ReadOnOpen,
}

/// Localization key for a refused sheet binding — resolved by the UI against the
/// `Core` string table, with the codec interpolated. One key, so the reason a
/// binding was refused reads the same on every surface.
#[cfg(desktop)]
#[uniffi::export]
pub fn bridge_sheet_refused_codec_key() -> String {
    SHEET_REFUSED_CODEC_KEY.to_string()
}

#[cfg(desktop)]
pub const SHEET_REFUSED_CODEC_KEY: &str = "core.import.sheet.refused_codec";
#[cfg(desktop)]
pub const SHEET_REFUSED_TIMING_KEY: &str = "core.import.sheet.refused_timing";
#[cfg(desktop)]
pub const SHEET_REFUSED_UNREADABLE_KEY: &str = "core.import.sheet.refused_unreadable";

/// Why one audio file can't be played; the UI localizes it through
/// `bridge_audio_damage_key`. Mirrors
/// `bae_import::folder_scanner::AudioDamage`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, uniffi::Enum)]
pub enum BridgeAudioDamage {
    /// It holds no bytes.
    Empty,
    /// It holds no stream bae plays.
    Unreadable,
}

impl BridgeAudioDamage {
    pub fn loc_key(self) -> &'static str {
        match self {
            Self::Empty => "core.import.audio_damage.empty",
            Self::Unreadable => "core.import.audio_damage.unreadable",
        }
    }
}

mirror_enum! {
    #[cfg(desktop)]
    BridgeAudioDamage = bae_import::folder_scanner::AudioDamage,
    from_core: pub fn,
    variants: { Empty, Unreadable },
}

/// The `Core` string table key for why an audio file can't be played.
#[uniffi::export]
pub fn bridge_audio_damage_key(damage: BridgeAudioDamage) -> String {
    damage.loc_key().to_string()
}
