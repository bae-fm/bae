//! Resolved types for the album path — what the library's views return and
//! what events carry across the bridge.
//!
//! They carry **formatted labels, resolved paths, derived flags, and pre-computed
//! totals**. The library's views produce them by combining raw DB aggregates (from
//! `bae_records`) with the position formatters of `bae_types::mediums`; the bridge is
//! then a field-by-field copy to UniFFI types. That split is the invariant: once a
//! caller holds a resolved type, derivation has already happened, and no consumer
//! downstream re-computes anything.
//!
//! ## Summary / detail composition
//!
//! A list row and a detail view need different projections of one entity, so albums
//! and releases each have two types: a slim `AlbumSummary` / `ReleaseSummary` that
//! renders a row, and a fat `ReleaseDetail` that adds files and gallery. The detail *embeds* its summary rather than duplicating its fields,
//! so a consumer holding a detail can treat it as a superset — and a UI reducer can
//! intern the summary half and the detail half from one event payload.
//!
//! Tracks carry a core-rendered position string plus a structured `TrackPosition`
//! for grouping. A *side* is one contiguous playback unit — a CD disc, a vinyl face,
//! a cassette face — and which it is depends on the release's format. The side
//! letter, the disc-vs-side decision, and the position text are domain logic and
//! live here; only the words "Side" and "Disc" belong to the UI.
//!
//! ## Projection constructors
//!
//! Each resolved type owns its projection from the raw `Db*` aggregate as a
//! `from_raw`. The library's views gather what the DB and coven's cache can tell
//! them (covers, pin state, whether the library syncs) and hand that in, so the derivation
//! lives with the type it produces.

use bae_records::source_audio::SourceAudioFile;
use bae_records::{cover_ref, ImageRef};
use bae_types::release_storage::ReleaseStorageAction;

mod album;
mod artist;
mod composer;
mod file_kind;
mod playability;
mod release;
mod search;
mod storage;
mod track;

pub use album::*;
pub use artist::*;
pub use bae_members::collections::Stars;
pub use bae_members::profiles::ListedTrack;
pub use bae_records::{storage_state, GalleryItem, GalleryLabel, ReleaseName, ReleaseStorageState};
pub use composer::*;
pub use file_kind::{FileKind, FilePlace};
pub use playability::ReleasePlayability;
pub use release::*;
pub use search::*;
pub use storage::*;
pub use track::{revealed_track, RevealedTrack, TrackDetail, TrackGroup, TrackRating};

/// What a list of an album's releases calls one of them, as the apps show it:
/// [`ReleaseName`] with its media worded. Each app words the rest in the
/// reader's language.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WordedReleaseName {
    /// The name the person gave it.
    Named { name: String },
    /// No name: its year and media, whichever it states. The media arrive
    /// worded, and the app joins them after the year.
    Described { year: Option<i32>, media: Vec<bae_types::pressing::FactTerm> },
    /// No name and nothing to describe it by: its place among the album's
    /// releases, counted from one, which the app words with
    /// `core.release.numbered`.
    Numbered { number: i64 },
}

impl From<ReleaseName> for WordedReleaseName {
    fn from(name: ReleaseName) -> Self {
        match name {
            ReleaseName::Named(name) => Self::Named { name },
            ReleaseName::Described { year, media } => {
                Self::Described { year, media: bae_types::pressing::media_terms(&media) }
            }
            ReleaseName::Numbered(number) => Self::Numbered { number },
        }
    }
}

/// A file with pre-computed display fields.
#[derive(Debug, Clone, PartialEq)]
pub struct FileDetail {
    pub id: String,
    pub original_filename: String,
    /// Its name and folder within the release's folder.
    pub place: FilePlace,
    pub kind: FileKind,
    pub file_size: u64,
    pub is_image: bool,
    pub content_type: String,
    /// The scan's facts for this physical source file. `None` for non-audio.
    pub source_audio: Option<SourceAudioFile>,
}

impl FileDetail {
    /// The release file `f` as a list of the release's files shows it.
    pub fn from_raw(f: bae_records::DbFile) -> Self {
        FileDetail {
            place: FilePlace::of(&f.original_filename),
            kind: FileKind::of(f.role, &f.content_type),
            is_image: f.content_type.is_image(),
            content_type: f.content_type.to_string(),
            source_audio: f.source_audio,
            id: f.id,
            original_filename: f.original_filename,
            file_size: f.file_size,
        }
    }
}

#[cfg(test)]
#[path = "mod_tests.rs"]
mod tests;
