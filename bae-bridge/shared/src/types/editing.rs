#[cfg(desktop)]
use super::BridgeCreditLine;
use super::{
    BridgeDiscogsDetail, BridgeMediaCount, BridgeMedium, BridgePackaging, BridgePressingFacts,
    BridgeReleaseArea, BridgeReleaseStatus,
};

/// One artist credited on an album or track. Mirror of
/// `bae_import::PersonAssignment`: a library artist the person picked,
/// or a credit — what a source or the person's typing said, which claims
/// nothing about the library. How a credit stands to the library comes with
/// the credit in the field that holds it ([`BridgeArtistField`]).
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum BridgePersonAssignment {
    /// A library artist, printed by `credit_name` (one of its other printed
    /// names) where the person picked one, else by its own name.
    Picked {
        artist: BridgeExistingPerson,
        credit_name: Option<BridgeOtherName>,
    },
    Credit {
        credit: BridgeArtistCredit,
    },
}

/// One place in an album's or track's credit list. Mirror of
/// `bae_import::Credited`: who is credited, and what is printed after
/// it when another credit follows (`None`: ", ").
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BridgeCredited {
    pub artist: BridgePersonAssignment,
    pub join: Option<String>,
}

/// One of an artist's other names. Mirror of
/// `bae_records::credits::OtherName`: its folded key and the name as printed.
#[derive(Debug, Clone, PartialEq, Eq, Hash, uniffi::Record)]
pub struct BridgeOtherName {
    pub key: String,
    pub name: String,
}

/// One selected artist already in the library. The assignment carries the
/// fields the editor renders; candidate storage keeps only `person_id` and
/// resolves these fields again when it is read.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BridgeExistingPerson {
    pub person_id: String,
    pub name: String,
    pub sort_name: Option<String>,
    pub musicbrainz_artist_id: Option<String>,
    pub discogs_artist_id: Option<String>,
}

mirror_struct! {
    BridgeOtherName = bae_records::credits::OtherName,
    from_core: pub fn,
    #[cfg(desktop)]
    into_core: pub fn,
    fields: { key, name },
}

mirror_struct! {
    BridgeExistingPerson = bae_records::ExistingPerson,
    from_core: pub fn,
    #[cfg(desktop)]
    into_core: pub fn,
    fields: {
        person_id,
        name,
        sort_name,
        musicbrainz_artist_id,
        discogs_artist_id,
    },
}

/// What a source or a person said about an artist. Mirror of
/// `bae_catalogs::credits::ArtistCredit`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, uniffi::Record)]
pub struct BridgeArtistCredit {
    pub name: String,
    pub sort_name: Option<String>,
    pub musicbrainz_artist_id: Option<String>,
    pub discogs_artist_id: Option<String>,
    /// The name the source printed for the artist, where it is another.
    pub credited_as: Option<String>,
}

mirror_struct! {
    BridgeArtistCredit = bae_catalogs::credits::ArtistCredit,
    from_core: pub fn,
    #[cfg(desktop)]
    into_core: pub fn,
    fields: { name, sort_name, musicbrainz_artist_id, discogs_artist_id, credited_as },
}

/// A credit the person acted on: its place among the credits they saw, and
/// who it credits. Mirror of `bae_import::CreditPlace`.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BridgeCreditPlace {
    pub at: u32,
    pub artist: BridgePersonAssignment,
}

/// What the person does to one artist field. Mirror of
/// `bae_import::CreditsEdit`.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeCreditsEdit {
    /// Credit someone after the field's credits.
    Add { credit: BridgeCredited },
    /// Credit a library artist in place of one of the field's credits.
    Replace { credit: BridgeCreditPlace, artist: BridgeExistingPerson },
    /// Take a credit out of the field.
    Remove { credit: BridgeCreditPlace },
}

/// What the person does to one track's row. Mirror of
/// `bae_import::TrackChange`.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeTrackChange {
    Title { title: String },
    Artists { edit: BridgeCreditsEdit },
}

/// What the person does to the label rows. Mirror of
/// `bae_import::LabelChange`.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeLabelChange {
    /// Put a blank label after the rows.
    Add,
    /// Type a row's label name.
    Name { id: String, name: String },
    /// Type a row's catalog number.
    CatalogNumber { id: String, catalog_number: String },
    /// Take a row out.
    Remove { id: String },
}

/// What the person does to the barcode rows. Mirror of
/// `bae_import::BarcodeChange`.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeBarcodeChange {
    /// Put a blank barcode after the rows.
    Add,
    /// Type a row's barcode.
    Code { id: String, code: String },
    /// Take a row out.
    Remove { id: String },
}

/// An id for a row a fake of core adds.
#[cfg(all(desktop, feature = "test-hooks"))]
fn new_row_id() -> String {
    coven::IdSource::new_id(&coven::UuidIds).to_string()
}

/// `labels` with `changes` made to them, as core makes them to the rows it
/// stores, or core's refusal of them. An app's fake of core answers a change
/// with this.
#[cfg(all(desktop, feature = "test-hooks"))]
#[uniffi::export]
pub fn bridge_labels_after(
    labels: Vec<BridgeRawLabelEdit>,
    changes: Vec<BridgeLabelChange>,
) -> Result<Vec<BridgeRawLabelEdit>, crate::BridgeError> {
    let mut labels: Vec<_> = labels.into_iter().map(BridgeRawLabelEdit::into_core).collect();
    let changes = changes.into_iter().map(BridgeLabelChange::into_core).collect();
    bae_import::LabelChange::apply_all(changes, &mut labels, &mut new_row_id)
        .map_err(bae_import::ImportError::from)
        .map_err(bae_app_base::LibraryError::from)?;
    Ok(labels.into_iter().map(BridgeRawLabelEdit::from_core).collect())
}

/// `barcodes` with `changes` made to them, as `bridge_labels_after` answers
/// for the labels.
#[cfg(all(desktop, feature = "test-hooks"))]
#[uniffi::export]
pub fn bridge_barcodes_after(
    barcodes: Vec<BridgeRawBarcodeEdit>,
    changes: Vec<BridgeBarcodeChange>,
) -> Result<Vec<BridgeRawBarcodeEdit>, crate::BridgeError> {
    let mut barcodes: Vec<_> = barcodes.into_iter().map(BridgeRawBarcodeEdit::into_core).collect();
    let changes = changes.into_iter().map(BridgeBarcodeChange::into_core).collect();
    bae_import::BarcodeChange::apply_all(changes, &mut barcodes, &mut new_row_id)
        .map_err(bae_import::ImportError::from)
        .map_err(bae_app_base::LibraryError::from)?;
    Ok(barcodes.into_iter().map(BridgeRawBarcodeEdit::from_core).collect())
}

/// `credits` with `edit` made to them, as core makes it to the credits it
/// stores. An app's fake of core answers an edit with this.
#[cfg(all(desktop, feature = "test-hooks"))]
#[uniffi::export]
pub fn bridge_credits_after(
    credits: Vec<BridgeCredited>,
    edit: BridgeCreditsEdit,
) -> Vec<BridgeCredited> {
    let mut credits: Vec<_> = credits.into_iter().map(BridgeCredited::into_core).collect();
    edit.into_core().apply(&mut credits);
    credits.into_iter().map(BridgeCredited::from_core).collect()
}

/// The line a credit list prints: each credit's printed name, with its join,
/// the last credit's join never kept.
#[cfg(desktop)]
#[uniffi::export]
pub fn bridge_credit_line(credits: Vec<BridgeCredited>) -> BridgeCreditLine {
    let credits: Vec<_> = credits.into_iter().map(BridgeCredited::into_core).collect();
    bae_import::credited_line(&credits)
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeTrackPersonAssignments {
    AlbumPeople,
    Explicit { assignments: Vec<BridgeCredited> },
}

/// The audio a track's samples come from. Mirrors
/// `bae_import::AudioFile`. `file_id` is the file's identity within the
/// release (its relative path), the same id the sheet bindings use.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeAudioFile {
    /// The whole file holds this one track.
    Standalone { file_id: String },
    /// One of several tracks the track sheet `sheet_id` carves out of
    /// `file_id`. `index` counts that sheet's playable tracks from zero.
    SheetSlice { file_id: String, sheet_id: String, index: u32 },
}

/// Which side or disc of the release one track sheet's entries become.
/// Mirror of bae-import's `SheetPlace`.
///
/// Cue filenames are arbitrary — `CD1.cue` may hold disc two — so this is a
/// decision, set through `AppHandle::set_sheet_place`, and never something a
/// UI reads off a name.
#[cfg(desktop)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeSheetPlace {
    /// The sheet's entries are on this side of one of the release's mediums.
    On { side: BridgeMediumSide },
    /// The sheet contributes nothing to the tracklist. Its container is loose
    /// audio again.
    Ignored,
}

/// One side of one of a release's mediums, each counted from one. Mirror of
/// bae-types' `MediumSide`.
#[cfg(desktop)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Record)]
pub struct BridgeMediumSide {
    pub medium: u32,
    pub side: u32,
}

/// One album-level text field of the import pane's metadata form.
///
/// Each is written on its own as the user leaves it, so the pane holds no copy
/// of the form: the field commits, the per-candidate query redraws. What the
/// pressing is is chosen rather than typed: [`BridgePressingFactEdit`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeCandidateEditField {
    AlbumTitle,
    AlbumYear,
    PressingYear,
}

#[cfg(desktop)]
mirror_enum! {
    BridgeCandidateEditField = bae_import::CandidateEditField,
    from_core: pub fn,
    into_core: pub fn,
    variants: {
        AlbumTitle,
        AlbumYear,
        PressingYear,
    },
}

/// One choice of what the pressing is, made with a picker that offers only
/// the vocabulary's values. Mirrors `bae_import::PressingFactEdit`.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum BridgePressingFactEdit {
    Area {
        area: Option<BridgeReleaseArea>,
    },
    /// How many of one carrier the pressing holds: zero removes it, and a
    /// carrier the pressing lacks is added.
    MediumCount {
        media_count: BridgeMediaCount,
    },
    Status {
        status: Option<BridgeReleaseStatus>,
    },
    Packaging {
        packaging: Option<BridgePackaging>,
    },
    /// Add one Discogs detail; one the pressing holds stays where it is.
    AddDiscogsDetail {
        detail: BridgeDiscogsDetail,
    },
    /// Remove one Discogs detail.
    RemoveDiscogsDetail {
        detail: BridgeDiscogsDetail,
    },
}

#[cfg(desktop)]
impl BridgePressingFactEdit {
    pub fn into_core(self) -> bae_import::PressingFactEdit {
        use bae_import::PressingFactEdit;
        match self {
            Self::Area { area } => PressingFactEdit::Area(area.map(BridgeReleaseArea::into_core)),
            Self::MediumCount { media_count } => {
                PressingFactEdit::MediumCount(media_count.into_core())
            }
            Self::Status { status } => {
                PressingFactEdit::Status(status.map(BridgeReleaseStatus::into_core))
            }
            Self::Packaging { packaging } => {
                PressingFactEdit::Packaging(packaging.map(BridgePackaging::into_core))
            }
            Self::AddDiscogsDetail { detail } => {
                PressingFactEdit::AddDiscogsDetail(detail.into_core())
            }
            Self::RemoveDiscogsDetail { detail } => {
                PressingFactEdit::RemoveDiscogsDetail(detail.into_core())
            }
        }
    }
}

/// Raw edit-metadata form values, exactly as the editor shows them — text
/// as typed, not yet normalized. Mirrors `bae_import::RawReleaseEdit` without
/// its tracks, which the apps read from the track table, and its album artists,
/// which they read with each artist's standing.
#[derive(Debug, Clone, uniffi::Record)]
pub struct BridgeRawReleaseEdit {
    pub album_title: String,
    pub album_year: String,
    pub pressing: BridgeRawPressingEdit,
}

/// What a pressing's Add menus offer: the media and Discogs details its facts
/// do not hold yet. Mirrors `bae_import::PressingOffers`; the draft's read
/// hands it beside the edit, and the menus draw it as given.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BridgePressingOffers {
    pub media: Vec<BridgeMedium>,
    pub discogs_details: Vec<BridgeDiscogsDetail>,
}

/// What the person chose for the album a draft files under. Mirrors
/// `bae_import::AlbumPick`.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeAlbumPick {
    /// Nothing: the album the draft's records name, else the album the
    /// release is in, else a new album.
    Records,
    /// A new album, even where the records name one the library holds.
    New,
    /// This library album, over what the records name.
    Album { album_id: String },
}

mirror_enum! {
    #[cfg(desktop)]
    BridgeAlbumPick = bae_import::AlbumPick,
    into_core: pub fn,
    variants: {
        Records,
        New,
        Album { album_id },
    },
}

/// Raw pressing fields as the editor draws them. Mirrors
/// `bae_import::RawPressingEdit`: each text field is the text the user
/// typed, empty meaning "not set"; `year` is text (parsed at shape time).
/// `labels` and `barcodes` are the rows the editor draws: one per label or
/// barcode, none when there is none. `facts` is what the person
/// chose with the form's pickers.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BridgeRawPressingEdit {
    pub year: String,
    pub labels: Vec<BridgeLabelRow>,
    pub barcodes: Vec<BridgeBarcodeRow>,
    pub facts: BridgePressingFacts,
    /// `facts` names no medium.
    pub media_is_empty: bool,
    /// `facts` holds no Discogs detail.
    pub discogs_details_are_empty: bool,
}

/// What a row of a list the editor draws carries: the list's heading on the
/// first row and the control that adds a row on the last. Mirrors the flags
/// of `bae_import::ListRow`.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BridgeListPlace {
    pub labelled: bool,
    pub adds_row: bool,
}

/// One label row the editor draws.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BridgeLabelRow {
    pub label: BridgeRawLabelEdit,
    pub place: BridgeListPlace,
    /// The name or catalog number the row's Remove button reads.
    pub removal_name: String,
}

/// One barcode row the editor draws.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BridgeBarcodeRow {
    pub barcode: BridgeRawBarcodeEdit,
    pub place: BridgeListPlace,
}

/// One barcode row of the editor. Mirrors `bae_import::RawBarcodeEdit`.
/// `id` names the row in a change to it.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BridgeRawBarcodeEdit {
    pub id: String,
    pub code: String,
}

/// One label row of the editor. Mirrors `bae_import::RawLabelEdit` but for
/// the catalog ids, which stay in the core. `id` names the row in a change to
/// it.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BridgeRawLabelEdit {
    pub id: String,
    pub name: String,
    pub catalog_number: String,
}

/// One raw track row from the editor, as `bae_import::RawTrackEdit` has it
/// but for the track's artists, which the apps read in the row's artist field.
/// `id` is the stable `ForEach` row identity.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BridgeRawTrackEdit {
    pub id: String,
    pub title: String,
    /// The audio bound to this row. An editor must carry it through untouched:
    /// dropping it when rebuilding a row from its text fields is what unpairs a
    /// track the user had already paired.
    pub file: Option<BridgeAudioFile>,
}

/// Why an edit can't be saved. An FFI mirror of bae-types'
/// `EditValidationError`; the UI renders each variant by resolving its
/// localization key — see `bridge_validation_reason_key`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeValidationReason {
    EmptyAlbumTitle,
    NoAlbumPerson,
    EmptyPersonName,
    InvalidYear,
}

impl BridgeValidationReason {
    /// The catalog key the UI resolves against the generated `Core` string
    /// table — the single source of the variant→key mapping for every platform.
    pub fn loc_key(self) -> &'static str {
        match self {
            Self::EmptyAlbumTitle => "core.import.validation.empty_album_title",
            Self::NoAlbumPerson => "core.import.validation.no_album_person",
            Self::EmptyPersonName => "core.import.validation.empty_person_name",
            Self::InvalidYear => "core.import.validation.invalid_year",
        }
    }
}

/// The localization key for a validation reason, resolved by the UI against the
/// generated `Core` string table. One exported mapping keeps every platform's
/// keys identical.
#[cfg(desktop)]
#[uniffi::export]
pub fn bridge_validation_reason_key(reason: BridgeValidationReason) -> String {
    reason.loc_key().to_string()
}

mirror_enum! {
    /// Kept here, not as a `From` in bae-types, so bae-types stays unaware of
    /// bridge types.
    BridgeValidationReason = bae_types::edit_validation::EditValidationError,
    from_core: pub fn,
    into_core: pub fn,
    variants: { EmptyAlbumTitle, NoAlbumPerson, EmptyPersonName, InvalidYear },
}
