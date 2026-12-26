//! Why a write about a candidate's stored state was refused, as the import
//! reports it: the candidate left the scan, was imported, or changed after
//! the request was made against it. Nothing of a refused write is stored.

use crate::CandidateKey;
use bae_diagnostics::kind_only_error;
use bae_records::IdentityRefusal;

/// Why a write about a candidate's state, or the read a run starts from, was
/// refused: the candidate left the scan, was imported, or changed under the
/// request. Nothing of it was written.
#[derive(Debug, thiserror::Error)]
pub enum CandidateStateRefusal {
    /// The files hashed so hold no state: the scan holds no copy of them.
    #[error("candidate {0} has no state row")]
    NoState(String),
    /// The candidate's file decisions moved past the revision the request
    /// was made against.
    #[error("candidate {content_hash}'s file decisions changed from revision {revision}")]
    FilesChanged { content_hash: String, revision: u64 },
    /// The candidate's metadata moved past the revision the request was made
    /// against.
    #[error("candidate {content_hash}'s metadata changed from revision {revision}")]
    MetadataChanged { content_hash: String, revision: u64 },
    /// Since the request was made, the candidate got another cover, or its
    /// draft was read from another source.
    #[error("candidate {0}'s cover, or the source of its draft, changed")]
    CoverChanged(String),
    /// Another write of the candidate landed while this one was being stored.
    #[error("candidate {0} changed while this write was being stored")]
    Superseded(String),
    /// The candidate holds no lookup for the answer to act on: its lookup
    /// ended meanwhile.
    #[error("candidate {0} holds no lookup")]
    NoLookup(String),
    /// The key names no release the scan holds.
    #[error("{0} is no candidate a search can be of")]
    NotScanned(CandidateKey),
    /// The import does not hold the candidate: it ended, or another holds it.
    #[error("import {import_id} does not own {candidate_key}")]
    NotOwner { import_id: String, candidate_key: CandidateKey },
    /// The candidate holds no draft to identify from: it left the scan or was
    /// imported.
    #[error("candidate {0} holds no draft")]
    NoDraft(String),
}

kind_only_error!(CandidateStateRefusal {
    NoState,
    FilesChanged,
    MetadataChanged,
    CoverChanged,
    Superseded,
    NoLookup,
    NotScanned,
    NotOwner,
    NoDraft,
});

/// Why a save of a candidate's whole state was refused. Nothing of it was
/// written.
#[derive(Debug, thiserror::Error)]
pub enum PreparationRefusal {
    /// The candidate holds no state to save over: it left the scan.
    #[error("candidate {0} has no state row to save into")]
    NoState(String),
    /// The candidate's files were imported, and it holds no draft.
    #[error("candidate {0} was imported, and holds no draft to save over")]
    Imported(String),
    /// The settled candidates a file decision hands the save name one scan
    /// entry twice.
    #[error("candidate file decision received duplicate scan entry keys")]
    DuplicateScanKeys,
    /// A reshape's draft is not drawn over the audio the reshape produced.
    #[error("the draft stored for candidate {0} is not drawn over its audio")]
    DraftNotOverAudio(crate::CandidateKey),
    /// A file-tag snapshot came with a save of a candidate no scan keys.
    #[error("a file-tag snapshot is stored under a scanned candidate key")]
    SnapshotOfUnscanned,
    /// The candidate changed after its file tags were read.
    #[error("candidate {0} changed before its file tags were stored")]
    TagsChanged(crate::CandidateKey),
    /// A release the scan holds reading the candidate's files changed, left
    /// or came, after the save was prepared against them.
    #[error("candidate {0} changed before its save was stored")]
    Changed(crate::CandidateKey),
}

kind_only_error!(PreparationRefusal {
    NoState,
    Imported,
    DuplicateScanKeys,
    DraftNotOverAudio,
    SnapshotOfUnscanned,
    TagsChanged,
    Changed,
});

/// Why an import's commit was refused. Nothing of it was written; the person
/// may ask for the import again.
#[derive(Debug, thiserror::Error)]
pub enum ImportCommitRefusal {
    /// Writing the release's rows was refused as any write that decides which
    /// library artists and labels it names is.
    #[error(transparent)]
    Write(#[from] IdentityRefusal),
    /// The library's people changed between preparing the commit and
    /// writing it in a way that makes what was prepared for them wrong: the
    /// import fetched the data of people who are no longer new, or not of
    /// ones who now are. Importing again fetches against the library as it
    /// now stands.
    #[error("the library's artists changed while this import was being written; import it again")]
    LibraryChanged,
    /// Another import of the same files landed first: this device already
    /// holds `release_id` for the folder hash, and one hash is one release
    /// here.
    #[error("this device already imported these files, as release {release_id}")]
    FilesAlreadyImported { release_id: String },
    /// The candidate is not the one the import was prepared from.
    #[error(transparent)]
    CandidateMoved(#[from] CandidateMoved),
    /// The existing album the release files under was deleted after the
    /// import was prepared, since a later write took its last release. The
    /// person picks another album, or New album.
    #[error(
        "the album {album_id} this import files under was deleted; pick another album or New album"
    )]
    AlbumGone { album_id: String },
}

/// How the candidate an import was prepared from is no longer the one its
/// commit finds. Nothing was written; importing again prepares from the
/// candidate as it now stands.
#[derive(Debug, thiserror::Error)]
pub enum CandidateMoved {
    /// No candidate the import can take stands at the key any more.
    #[error("{0} is no longer a valid import candidate")]
    Gone(crate::CandidateKey),
    /// The candidate at the key is another one, or its files changed.
    #[error("{0} changed before its import committed")]
    Changed(crate::CandidateKey),
    /// Its draft changed after the import was prepared from it.
    #[error("{0}'s prepared metadata changed before its import committed")]
    MetadataChanged(crate::CandidateKey),
    /// Its files' tags read otherwise than when the import was prepared.
    #[error("{0}'s file-tag reading changed before its import committed")]
    FileTagsChanged(crate::CandidateKey),
}

kind_only_error!(CandidateMoved { Gone, Changed, MetadataChanged, FileTagsChanged });

/// An import's commit that found the candidate moved did not land.
impl From<CandidateMoved> for bae_store::WriteError<ImportCommitRefusal> {
    fn from(moved: CandidateMoved) -> Self {
        Self::Refused(moved.into())
    }
}

/// Why a change of the artists of a draft's tracks was refused. A title for a
/// row that the draft lacks is refused as [`crate::types::TypedRowGone`].
#[derive(Debug, thiserror::Error)]
pub enum TrackEditRefusal {
    /// A fill of the tracks' artists named no track, which is bae's own fault.
    #[error("a track artist fill must name at least one track")]
    NoTrackNamed,
    /// The change names no row of the draft as the person saw it: another
    /// write removed the row, or put other audio on it.
    #[error("{0} is not a row of this draft")]
    NotARow(String),
}

kind_only_error!(TrackEditRefusal { NoTrackNamed, NotARow });
