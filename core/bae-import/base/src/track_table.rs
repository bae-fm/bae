//! A release's track table, as the release editor draws it in the import
//! pane and in the Edit release sheet: one heading per side or disc, and on
//! it the tracks that play a whole file, each naming its file, and the
//! tracks a CUE sheet carves, under the sheet's caption. The import pane's
//! draft and a library release's editor's draft each hand the app this one
//! shape, so a release reads the same before and after it is imported.

use crate::folder_scanner::SheetBindingOption;
use crate::types::RawTrackEdit;

/// One side of the track table (a disc of a multi-disc set, a side of a
/// record, or the one flat side) and the runs of rows on it, in table
/// order, under one heading however many runs it holds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TrackTableSide {
    pub side: bae_types::mediums::TrackSide,
    pub runs: Vec<TrackTableRun>,
}

impl TrackTableSide {
    /// The rows on this side, in table order.
    #[cfg(any(test, feature = "test-utils"))]
    pub fn rows(&self) -> impl Iterator<Item = &TrackTableRow> {
        self.runs.iter().flat_map(TrackTableRun::rows)
    }
}

/// Consecutive rows of one side that the table draws together.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TrackTableRun {
    /// A track that plays a whole file, which its row names.
    Track(TrackTableRow),
    /// The tracks one CUE sheet carves on this side, under the sheet's
    /// caption, each row giving where it starts; a sheet the release splits
    /// across sides heads its tracks again on the next side.
    Sheet { sheet: SheetGroup, rows: Vec<TrackTableRow> },
}

impl TrackTableRun {
    /// The rows this run draws, in table order.
    pub fn rows(&self) -> &[TrackTableRow] {
        match self {
            Self::Track(row) => std::slice::from_ref(row),
            Self::Sheet { rows, .. } => rows,
        }
    }
}

/// One track of the table: the form row that edits its title and artists,
/// what its source cell names, what playing the row plays, its place, its
/// lengths and its own artists.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TrackTableRow {
    /// The track as the draft holds it. The row edits it in place.
    pub track: RawTrackEdit,
    pub source: TrackSource,
    pub audition: TrackAudition,
    /// How the track's place reads (`8`, `A1`, or `3` under a `Disc 2`
    /// heading), which the table shows and never edits.
    pub position: String,
    /// The length the track's audio measures: the length the library
    /// stores for it, or will store once the import writes it.
    pub length_ms: u64,
    /// The length the track's source lists, kept only when it is more than
    /// [`bae_catalogs::track_lengths::LENGTH_DISAGREEMENT_MS`] from
    /// `length_ms`.
    pub listed_length_ms: Option<u64>,
    pub artist: TrackArtistDisplay,
    /// Whether the row's artist field takes artists. A track a save adds
    /// takes only its title until the save makes it.
    pub artist_editable: bool,
}

/// What the track's artist field shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TrackArtistDisplay {
    Own(crate::ArtistField),
    AlbumArtist,
    Empty,
}

impl TrackArtistDisplay {
    pub fn of(
        track: &crate::RawTrackEdit,
        own: Option<crate::ArtistField>,
        has_album_people: bool,
    ) -> Result<Self, bae_store::DbError> {
        use crate::TrackPersonAssignments::{AlbumPeople, Explicit};
        match &track.person_assignments {
            AlbumPeople if has_album_people => Ok(Self::AlbumArtist),
            AlbumPeople => Ok(Self::Empty),
            Explicit(credits) if credits.is_empty() => Ok(Self::Empty),
            Explicit(_) => own.map(Self::Own).ok_or_else(|| {
                bae_store::DbError::unreadable(
                    format!("the artists of track {}", track.id),
                    "the track names artists but the read returned no artist field",
                )
            }),
        }
    }
}

/// What a row's source cell names.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TrackSource {
    /// The file the track plays whole.
    File { name: String },
    /// Where the track's body starts, in milliseconds, in the file its
    /// sheet's caption names: its INDEX 01.
    SheetSlice { start_ms: u64 },
}

/// What playing a row plays.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TrackAudition {
    /// The preview player plays this window of one of the folder's files,
    /// pausing the library's playback.
    Preview(crate::FileAudition),
    /// The library plays the release from the row's track, the library
    /// track the row's `track.id` names.
    LibraryTrack,
    /// The row is a track a save of the editor adds, which the library does
    /// not hold yet, so nothing plays it.
    Unsaved,
}

/// A track sheet, as the caption over the rows it carves, or as a line of
/// the Files list when it carves none.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SheetGroup {
    /// The sheet's file id: in a folder, its relative path; in the library,
    /// its release file's id.
    pub sheet_id: String,
    pub name: String,
    pub bound: SheetBound,
    /// The sheet's FILE lines that play audio, as the caption's Audio file
    /// pop-up offers them; independent of track inclusion.
    pub bound_audio: SheetLines,
    /// The sheet's FILE lines that play no audio, as the caption's pop-up
    /// for them offers them.
    pub unbound_references: SheetLines,
    /// The side or disc the sheet's first track is on, with its heading,
    /// which the caption's place pop-up names; `None` where the sheet is
    /// ignored, or an import leaves its tracks out.
    pub assigned: Option<bae_records::DbSheetSideChoice>,
    /// The sides and discs this sheet can be put on, in order.
    pub side_choices: Vec<bae_records::DbSheetSideChoice>,
}

/// Some of a track sheet's FILE lines, those that play audio or those that
/// play none, by how a caption's pop-up offers them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SheetLines {
    /// No line, so the caption has no pop-up for them.
    None,
    /// One line: the pop-up lists its choices directly.
    One(SheetLine),
    /// Several lines: the pop-up has a submenu per line, in the sheet's
    /// order.
    Several(Vec<SheetLine>),
}

/// One of a track sheet's FILE lines, as a caption states it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SheetLine {
    pub file_reference: String,
    /// The audio file the line plays from; `None` when it plays none.
    pub bound: Option<MappingContainer>,
    pub choices: SheetLineChoices,
}

/// The audio files a FILE line can play from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SheetLineChoices {
    /// The line's own file and the files no track plays from, which depend on
    /// the picks of the release editor's form.
    Listed(Vec<SheetBindingOption>),
    /// The scan stored them for the line of an import candidate's sheet. A
    /// folder has as many as its lines times its audio files, so the menu
    /// that lists a line's choices reads them when it opens.
    ReadOnOpen,
}

/// What a track sheet describes, with the facts its caption shows about it.
///
/// [`SheetBinding`](crate::folder_scanner::SheetBinding) enriched by the
/// container's name: a caption states both which audio a sheet is on and
/// why it is on none, and carrying the binding separately would be a second
/// way to say the first.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SheetBound {
    /// The sheet describes this audio.
    Describes(MappingContainer),
    /// The sheet describes several audio files, one per distinct `FILE`
    /// reference. The caption has no single container to name.
    DescribesFiles { audio_file_count: u32 },
    /// The sheet describes no audio, and has no `FILE` line that asks for
    /// some.
    DescribesNothing,
    /// It describes nothing: the directive named audio that is not in the
    /// folder, named several and only some are here, or the user cleared the
    /// binding. `requested` is what the directive asked for, so the caption
    /// can say what the sheet was looking for while it offers the folder's
    /// own audio instead.
    Unresolved { requested: Vec<String> },
    /// The directive resolved, but bae cannot carve tracks out of that codec.
    /// The physical audio files import independently.
    RefusedCodec { codec: String },
    /// All files are associated, but their lengths cannot contain the CUE
    /// boundaries.
    RefusedTiming,
}

/// One of a release's audio files, by its id and the name the screens show:
/// the audio a track sheet describes, the file a `FILE` line plays from, or
/// the file a library track plays.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct MappingContainer {
    pub file_id: String,
    pub name: String,
}
