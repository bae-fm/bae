#[cfg(desktop)]
use super::*;
use super::{BridgeCreditLine, BridgeImageRef, BridgePressingFacts, BridgeReleaseLabel};
use bae_bridge_shared::{
    BridgeAudioFile, BridgeCredited, BridgeExistingPerson, BridgeTrackPersonAssignments,
    BridgeValidationReason,
};

/// Mirror of `bae_import::ReleaseUserEdit` — a normalized, validated
/// metadata edit ready to apply.
///
/// `tracks` MUST line up with the release's existing tracks in order; edits
/// cannot add or remove tracks. `album_person_assignments` is the album's
/// credit list in order; element *n* is the `album_people` row at position *n*.
#[derive(Debug, Clone, uniffi::Record)]
pub struct BridgeReleaseUserEdit {
    pub album_title: String,
    pub album_person_assignments: Vec<BridgeCredited>,
    pub album_year: Option<i32>,
    pub pressing: BridgePressingEdit,
    pub tracks: Vec<BridgeTrackUserEdit>,
}

/// Mirror of `bae_types::pressing::Pressing` as an edit claims it: a
/// release's identifiers and year, and what it is. Per-field `None` means
/// "this field isn't set"; no labels means none is.
#[derive(Debug, Clone, uniffi::Record)]
pub struct BridgePressingEdit {
    pub year: Option<i32>,
    pub labels: Vec<BridgeReleaseLabel>,
    /// Every barcode the pressing is printed with, in order.
    pub barcodes: Vec<String>,
    pub facts: BridgePressingFacts,
}

/// One per existing track, in track order.
#[derive(Debug, Clone, uniffi::Record)]
pub struct BridgeTrackUserEdit {
    pub title: String,
    pub person_assignments: BridgeTrackPersonAssignments,
    /// Which of the folder's audio holds this track's samples. An import's rows
    /// are its track slots, so this is the pairing the user left and the one the
    /// commit writes; a row with no audio is a slot nobody answered and does not
    /// become a track. The library's metadata editor never re-binds files, so
    /// its rows carry `None`.
    pub file: Option<BridgeAudioFile>,
}

/// How one assigned artist stands to the library: what its badge says.
/// Mirror of `bae_import::PersonStanding`.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum BridgePersonStanding {
    /// `image` is the library artist's picture.
    Library { image: Option<BridgeImageRef> },
    /// A new artist; `suggested` are the library artists that go by its name,
    /// which the person may pick instead, none when no library artist does.
    New { suggested: Option<Vec<BridgeSuggestedPerson>> },
}

/// One library artist a new credit suggests, with its picture. Mirror of
/// `bae_import::SuggestedPerson`.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BridgeSuggestedPerson {
    pub artist: BridgeExistingPerson,
    pub image: Option<BridgeImageRef>,
}

/// How a whole artist field stands to the library. Mirror of
/// `bae_import::PeopleStanding`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum BridgePeopleStanding {
    Library,
    New,
    SomeNew { count: u32 },
}

/// One artist field (an album's artists, or a track's own) as the read that
/// returned it found it: each credit with its badge, in the field's order,
/// and the whole field's badge. Mirror of `bae_import::ArtistField`.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BridgeArtistField {
    pub standing: BridgePeopleStanding,
    pub credits: Vec<BridgeStandingCredit>,
}

/// One credit of an artist field with how it stands to the library: what its
/// badge says. Mirror of `bae_import::StandingCredit`.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BridgeStandingCredit {
    pub credited: BridgeCredited,
    pub standing: BridgePersonStanding,
}

/// One side or disc a CUE sheet can be put on, and the heading the release's
/// screens name it by ("Side B", "Disc 2"), which the sheet's place pop-up
/// names it by. Mirror of bae-records' `DbSheetSideChoice`.
#[cfg(desktop)]
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BridgeSheetSideChoice {
    pub side: BridgeMediumSide,
    pub heading: bae_bridge_shared::BridgeTrackSide,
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
        damage: crate::types::BridgeAudioDamage,
    },
    Other,
}

/// A file of the folder, as the mapping table's left half shows it, or a
/// file of a library release, as its editor lists it. Mirror of bae-import's
/// `MappingFile`.
#[cfg(desktop)]
#[derive(Debug, Clone, uniffi::Record)]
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
#[derive(Debug, Clone, uniffi::Record)]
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
#[derive(Debug, Clone, uniffi::Record)]
pub struct BridgeSheetGroup {
    /// The sheet's file id: the id the commands that bind its lines and
    /// place it take.
    pub sheet_id: String,
    pub name: String,
    pub bound: BridgeSheetBound,
    /// The sheet's FILE lines that play audio, as the caption's Audio file
    /// pop-up offers them.
    pub bound_audio: BridgeSheetBoundAudio,
    /// The sheet's FILE lines that play no audio, in the sheet's order, each
    /// offered from a menu of its own; `None` where every line plays audio.
    pub unbound_references: Option<Vec<BridgeSheetReferenceOptions>>,
    /// The side or disc the sheet's first track is on, with its heading,
    /// which the caption's place pop-up names; `None` where the sheet is
    /// ignored, or an import leaves its tracks out.
    pub assigned: Option<BridgeSheetSideChoice>,
    /// The sides and discs this sheet can be put on, in order: those of the
    /// mediums the release's source gives it.
    pub side_choices: Vec<BridgeSheetSideChoice>,
}

/// The FILE lines of a track sheet that play audio, by how the caption's
/// Audio file pop-up offers them. Mirror of bae-import's `SheetBoundAudio`.
#[cfg(desktop)]
#[derive(Debug, Clone, uniffi::Enum)]
pub enum BridgeSheetBoundAudio {
    /// No line plays audio, so the caption names what the sheet describes
    /// as text.
    None,
    /// One line plays audio: its choices sit directly in the pop-up.
    One { reference: BridgeSheetReferenceOptions },
    /// Several lines play audio: the pop-up has a submenu per line, in the
    /// sheet's order.
    Several { references: Vec<BridgeSheetReferenceOptions> },
}

/// What a track sheet describes, with the facts its header shows about it.
/// Mirror of bae-import's `SheetBound`.
///
/// Core's sheet binding enriched with the container facts its header renders.
#[cfg(desktop)]
#[derive(Debug, Clone, uniffi::Enum)]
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
#[derive(Debug, Clone, uniffi::Record)]
pub struct BridgeMappingImage {
    /// The file's identity within the release (its relative path).
    pub file_id: String,
    /// The file's own name, without its directory prefix.
    pub name: String,
    /// The version the scan read — what a thumbnail and the lightbox draw.
    pub file: BridgeFileVersion,
}

/// One image bae can show among a library release's files. Mirror of
/// `bae_import::ReleaseImage`.
#[cfg(desktop)]
#[derive(Debug, Clone, uniffi::Record)]
pub struct BridgeReleaseImage {
    /// The id the library reads the file by.
    pub file_id: String,
    /// The file's own name, past the folders above it.
    pub name: String,
    /// Where the library reads the image's bytes from.
    pub source: BridgeGallerySource,
    /// What names the image in the Change cover picker, which opens at it.
    pub key: BridgeCoverKey,
}

/// One side or disc of a release's track table and the runs of rows on it,
/// headed once: the one shape the import pane's track table and a library
/// release's editor's tracks hand the app. Mirror of bae-import's
/// `TrackTableSide`.
#[cfg(desktop)]
#[derive(Debug, Clone, uniffi::Record)]
pub struct BridgeTrackTableSide {
    pub side: BridgeTrackSide,
    pub runs: Vec<BridgeTrackTableRun>,
}

/// Consecutive rows of one side that the table draws together. Mirror of
/// bae-import's `TrackTableRun`.
#[cfg(desktop)]
#[derive(Debug, Clone, uniffi::Enum)]
pub enum BridgeTrackTableRun {
    /// A track that plays a whole file, which its row names.
    Track { row: BridgeTrackTableRow },
    /// The tracks one CUE sheet carves on this side, under the sheet's
    /// caption, each row giving where it starts.
    Sheet { sheet: BridgeSheetGroup, rows: Vec<BridgeTrackTableRow> },
}

/// One track of the table. Mirror of bae-import's `TrackTableRow`.
#[cfg(desktop)]
#[derive(Debug, Clone, uniffi::Record)]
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
}

/// What the track's artist field shows. Mirror of bae-import's `TrackArtistDisplay`.
#[cfg(desktop)]
#[derive(Debug, Clone, uniffi::Enum)]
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
#[derive(Debug, Clone, uniffi::Enum)]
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
#[derive(Debug, Clone, uniffi::Enum)]
pub enum BridgeMappingFileRow {
    File {
        file: BridgeMappingFile,
    },
    /// A sheet that currently carves no track rows and can be assigned audio.
    Sheet {
        sheet: BridgeSheetGroup,
    },
}

/// The library album a draft files under when it is written: an import's, or
/// a library release's editor's. Mirrors `bae_import::DraftAlbum`.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeDraftAlbum {
    /// A new album, because the person picked none and the draft's records
    /// name none the library holds.
    New,
    /// A new album the person picked, over what the records name.
    PickedNew,
    /// The album the draft's records name; for a library release with no
    /// catalog applied, the album it is in.
    Named { album_id: String, line: BridgeAlbumLine },
    /// The album the person picked, over what the records name.
    Picked { album_id: String, line: BridgeAlbumLine },
}

/// How the album pick names a library album: its title, then its credit
/// line when the album credits anyone. Mirrors `bae_import::AlbumLine`.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeAlbumLine {
    Untitled {
        artist_line: Option<BridgeCreditLine>,
    },
    /// The album credits no one, so its title names it alone.
    TitleAlone {
        title: String,
    },
    TitleAndPeople {
        title: String,
        artist_line: BridgeCreditLine,
    },
}

#[cfg(desktop)]
mirror_enum! {
    BridgeAlbumLine = bae_import::AlbumLine,
    from_core: pub(crate) fn,
    variants: {
        Untitled { artist_line },
        TitleAlone { title },
        TitleAndPeople { title, artist_line },
    },
}

mirror_enum! {
    #[cfg(desktop)]
    BridgeDraftAlbum = bae_import::DraftAlbum,
    from_core: pub(crate) fn,
    variants: {
        New,
        PickedNew,
        Named { album_id, line: (BridgeAlbumLine) },
        Picked { album_id, line: (BridgeAlbumLine) },
    },
}

/// What a release editor's save returns: the album the release is on after
/// the save, and the form opened on what the save wrote, which the editor
/// holds from then on.
#[cfg(desktop)]
#[derive(uniffi::Record)]
pub struct BridgeReleaseEditSaved {
    pub album_id: String,
    pub form: std::sync::Arc<crate::BridgeReleaseEditForm>,
}

/// The head of a library release's editor, beside the form it holds, which the
/// editor draws itself (`BridgeReleaseEditForm::edit`): the release's cover as
/// it is now, the summary of its audio as the form lays it out and the
/// catalogs that describe the release the form holds. Mirrors
/// `bae_import::ReleaseEditHead`.
#[cfg(desktop)]
#[derive(Debug, Clone, uniffi::Record)]
pub struct BridgeReleaseEditHead {
    pub cover: Option<BridgeImageRef>,
    pub source_audio: Option<BridgeSourceAudioSummary>,
    /// The catalogs that describe the release the form holds, the applied
    /// one first; `None` when none does.
    pub records: Option<Vec<BridgeReleaseRecord>>,
}

/// Outcome of shaping a raw edit form (`shape_release_edit`). `Valid` carries
/// the savable wire edit; `Invalid` carries the typed reason it can't be saved.
/// The editor enables Save on `Valid` and renders the localized reason on
/// `Invalid` — the core decides which reason, the UI localizes it.
#[derive(Debug, Clone, uniffi::Enum)]
pub enum BridgeShapeResult {
    Valid { edit: BridgeReleaseUserEdit },
    Invalid { reason: BridgeValidationReason },
}
