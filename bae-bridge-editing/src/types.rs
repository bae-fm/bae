//! The records of a release editor's head, images and save, and of the check
//! of a raw edit form.

use bae_bridge_shared::{
    BridgeAudioFile, BridgeCredited, BridgePressingFacts, BridgeTrackPersonAssignments,
    BridgeValidationReason,
};
#[cfg(desktop)]
use bae_bridge_shared::{
    BridgeCoverKey, BridgeGallerySource, BridgeImageRef, BridgeReleaseRecord,
    BridgeSourceAudioSummary,
};

// The editor's head contains a type that the shared crate declares for uniffi.
#[cfg(desktop)]
uniffi::use_remote_type!(bae_bridge_shared::BridgeImageRef);

/// One label a release is on, with its catalog number. Mirrors
/// `bae_types::pressing::ReleaseLabel`.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BridgeReleaseLabel {
    pub name: Option<String>,
    pub catalog_number: Option<String>,
}

impl BridgeReleaseLabel {
    #[cfg(desktop)]
    pub(crate) fn from_core(label: bae_types::pressing::ReleaseLabel) -> Self {
        Self {
            name: label.name().map(str::to_string),
            catalog_number: label.catalog_number().map(str::to_string),
        }
    }
}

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

#[cfg(desktop)]
impl BridgePressingEdit {
    pub(crate) fn from_core(pressing: bae_types::pressing::Pressing) -> Self {
        let bae_types::pressing::Pressing { typed, facts } = pressing;
        let bae_types::pressing::TypedPressing { year, labels, barcodes } = typed;
        Self {
            year,
            labels: labels.into_iter().map(BridgeReleaseLabel::from_core).collect(),
            barcodes,
            facts: BridgePressingFacts::from_core(facts),
        }
    }
}

mirror_struct! {
    #[cfg(desktop)]
    BridgeTrackUserEdit = bae_import::TrackUserEdit,
    from_core: pub(crate) fn,
    fields: {
        title,
        person_assignments: (BridgeTrackPersonAssignments),
        file: (opt BridgeAudioFile),
    },
}

/// Not a `mirror_struct`: the app reads the pressing as one record, which
/// core keeps as what is typed beside what the pressing is.
#[cfg(desktop)]
impl BridgeReleaseUserEdit {
    pub(crate) fn from_core(edit: bae_import::ReleaseUserEdit) -> Self {
        let pressing = edit.pressing();
        let metadata = edit.metadata;
        Self {
            album_title: metadata.album_title,
            album_person_assignments: metadata
                .album_person_assignments
                .into_iter()
                .map(BridgeCredited::from_core)
                .collect(),
            album_year: metadata.album_year,
            pressing: BridgePressingEdit::from_core(pressing),
            tracks: metadata.tracks.into_iter().map(BridgeTrackUserEdit::from_core).collect(),
        }
    }
}

mirror_struct! {
    #[cfg(desktop)]
    BridgeReleaseImage = bae_import::ReleaseImage,
    from_core: pub(crate) fn,
    fields: { file_id, name, source: (BridgeGallerySource), key: (BridgeCoverKey) },
}

mirror_struct! {
    #[cfg(desktop)]
    BridgeReleaseEditHead = bae_import::ReleaseEditHead,
    from_core: pub(crate) fn,
    fields: {
        cover,
        source_audio: (opt BridgeSourceAudioSummary),
        records: (opt each BridgeReleaseRecord),
    },
}
