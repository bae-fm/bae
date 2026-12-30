//! Everything stored about one import candidate under its content hash, as
//! one value.
//!
//! The database loads and saves this whole. A writer loads it, changes what
//! its operation changes, and saves it back against the revisions it loaded,
//! so no two writers ever disagree about which rows belong together and no
//! rule about the candidate has to be stated in SQL. `CandidateAsRead` is
//! what a writer names those revisions with, and it builds the refusal for a
//! candidate whose revision moved between the read and the write. A cover pick
//! names what it replaces with `CoverAsRead` instead.

use crate::{DbCandidateIdentifyResult, PickCover, PickCoverState};
use bae_identify::signals::SettledSignals;
use bae_import_base::candidate_standing::MetadataAuthor;
use bae_import_base::cover_art::{CoverSelection, PreparedCover};
use bae_import_base::folder_scanner::CandidateFileEdits;
use bae_import_base::{CandidateMetadataDraft, MetadataProvenance};

/// One candidate as a caller last read it: which candidate it is, and the two
/// revisions it stood at.
///
/// A write composed against the whole draft its caller read carries this, and
/// is refused when either revision has moved. The two are never one number:
/// `file_edit_revision` is the folder's file shape, which the scan rows carry
/// and the list and pane queries join on, while `metadata_revision` counts
/// writes to the draft.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CandidateAsRead {
    /// `CategorizedFiles::content_hash` — which candidate this is, and the row
    /// every write against it addresses. Adding, removing, or resizing a file
    /// changes this, which orphans the old row rather than updating it.
    pub content_hash: String,
    /// The file-decision revision the caller read.
    pub file_edit_revision: u64,
    /// The metadata revision the caller read.
    pub metadata_revision: u64,
}

impl CandidateAsRead {
    /// `Ok` while the stored candidate still stands at both revisions this
    /// read, otherwise the refusal naming which one moved.
    pub(crate) fn verify(
        &self,
        prep: &CandidatePreparation,
    ) -> Result<(), bae_import_base::ImportError> {
        if !prep.file_edits.is_at_revision(self.file_edit_revision) {
            return Err(Self::files_moved(&self.content_hash, self.file_edit_revision));
        }
        if prep.metadata_revision != self.metadata_revision {
            return Err(Self::metadata_moved(&self.content_hash, self.metadata_revision));
        }
        Ok(())
    }

    /// The refusal for a candidate whose file decisions moved past `revision`.
    pub fn files_moved(content_hash: &str, revision: u64) -> bae_import_base::ImportError {
        bae_import_base::candidate_standing::CandidateStateRefusal::FilesChanged {
            content_hash: content_hash.to_string(),
            revision,
        }
        .into()
    }

    /// The refusal for a candidate whose metadata moved past `revision`.
    pub(crate) fn metadata_moved(
        content_hash: &str,
        revision: u64,
    ) -> bae_import_base::ImportError {
        bae_import_base::candidate_standing::CandidateStateRefusal::MetadataChanged {
            content_hash: content_hash.to_string(),
            revision,
        }
        .into()
    }
}

/// What a cover pick replaces, as its caller read it before fetching the
/// picture. A pick depends on the candidate's files, on the cover it replaces
/// and on where the draft was read from, and on no other part of the draft, so
/// it is stored over edits made while the picture downloaded. A cleared draft
/// keeps its cover and is read from nowhere, so a clear refuses no pick.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CoverAsRead {
    /// Which candidate this is, as in [`CandidateAsRead`].
    pub content_hash: String,
    /// The file-decision revision the caller read.
    pub file_edit_revision: u64,
    /// The cover the draft had. A remote one is named without its bytes.
    pub cover: Option<CoverSelection>,
    /// What the draft was read from.
    pub provenance: Option<MetadataProvenance>,
    /// The fetches of identification's pick that were still running, whose
    /// picture may be put in the draft meanwhile: a pick replaces it as it
    /// does the cover it read. Which picture that is, the fetch finds out.
    pub fetching: Vec<String>,
}

impl CoverAsRead {
    /// The cover of `stored`, over the files at `file_edit_revision`.
    pub fn of(stored: &StoredPreparation, file_edit_revision: u64) -> Self {
        Self {
            fetching: stored
                .pick_cover
                .as_ref()
                .filter(|pick| matches!(pick.state, PickCoverState::ToFetch { .. }))
                .map(|pick| {
                    let replaced = pick.replaced.iter().map(|replaced| replaced.fetch_id.clone());
                    replaced.chain(std::iter::once(pick.fetch_id.clone())).collect()
                })
                .unwrap_or_default(),
            ..Self::of_draft(&stored.preparation, file_edit_revision)
        }
    }

    /// What the draft of `preparation` says of its cover.
    fn of_draft(preparation: &CandidatePreparation, file_edit_revision: u64) -> Self {
        Self {
            content_hash: preparation.content_hash.clone(),
            file_edit_revision,
            cover: preparation.metadata.cover.as_ref().map(PreparedCover::selection),
            provenance: preparation.metadata.provenance.clone(),
            fetching: Vec::new(),
        }
    }

    /// `Ok` while `preparation` still has the cover this read and its draft was
    /// read from no new source since, otherwise the refusal for a cover pick
    /// composed against them.
    pub(crate) fn verify(
        &self,
        preparation: &CandidatePreparation,
    ) -> Result<(), bae_import_base::ImportError> {
        let stored = Self::of_draft(preparation, self.file_edit_revision);
        let new_source = stored.provenance.is_some() && stored.provenance != self.provenance;
        let fetched = preparation
            .metadata
            .cover
            .as_ref()
            .and_then(PreparedCover::pick_fetch)
            .is_some_and(|brought| self.fetching.contains(&brought.fetch_id));
        if (stored.cover != self.cover && !fetched) || new_source {
            return Err(bae_import_base::candidate_standing::CandidateStateRefusal::CoverChanged(
                self.content_hash.clone(),
            )
            .into());
        }
        Ok(())
    }
}

/// One candidate's stored state.
#[derive(Debug, Clone, PartialEq)]
pub struct CandidatePreparation {
    /// `CategorizedFiles::content_hash` — the row's identity.
    pub content_hash: String,
    /// Where the candidate was last seen on disk. Not identity — the hash is.
    pub candidate_key: bae_import_base::CandidateKey,
    /// The person's decisions about the folder's files, and the revision
    /// every write against this file shape is checked against.
    pub file_edits: CandidateFileEdits,
    /// Moves with every change to `metadata`, so a source projection cannot
    /// overwrite a newer edit.
    pub metadata_revision: u64,
    pub author: MetadataAuthor,
    /// The draft, its provenance, and its cover with the bytes prepared for
    /// it.
    pub metadata: CandidateMetadataDraft,
    /// What the candidate is linked to in the catalogs. Independent of
    /// `metadata`: no draft write changes it.
    pub link: Option<bae_import_base::ReleaseLink>,
    /// What identification concluded, or `None` when nothing has — including
    /// after a file decision cleared a verdict about a shape that is gone.
    pub identification: Option<DbCandidateIdentifyResult>,
    /// The signals identification settled on, or `None` when nothing has
    /// extracted them.
    pub signals: Option<SettledSignals>,
}

impl CandidatePreparation {
    /// The contradictions no stored candidate may hold, named so a save can
    /// refuse them before any row moves.
    pub fn validate(&self) -> Result<(), bae_import_base::ImportError> {
        self.author.check_provenance(self.metadata.provenance.as_ref()).map_err(|contradiction| {
            bae_import_base::ImportError::Provenance {
                content_hash: self.content_hash.clone(),
                contradiction,
            }
        })
    }
}

/// A candidate's preparation as one statement reads it, with what is stored
/// under the same hash that a preparation's save leaves alone.
#[derive(Debug, Clone, PartialEq)]
pub struct StoredPreparation {
    pub preparation: CandidatePreparation,
    /// What a person decided its identification asks about, which only a
    /// change of those choices writes.
    pub lookup_choices: bae_identify::LookupChoices,
    /// The album a person picked for it to join, which only a pick writes.
    pub album_pick: bae_import_base::AlbumPick,
    /// The cover of the picked pressing that the draft does not have, which a
    /// save writes only when it says what becomes of it.
    pub pick_cover: Option<PickCover>,
}

/// The candidate `content_hash`'s whole stored state, or `None` for a hash no
/// scan stored a candidate under. A candidate whose files this device already
/// imported holds no draft, so reading it fails as an import of those files
/// does.
pub async fn stored_preparation(
    tables: &crate::ImportTables,
    content_hash: &str,
) -> Result<Option<CandidatePreparation>, bae_import_base::ImportError> {
    Ok(tables
        .load_candidate_preparation(content_hash)
        .await?
        .map(stored_of)
        .transpose()?
        .map(|stored| stored.preparation))
}

/// The state `read` found, refused for a candidate this device imported.
pub fn stored_of(
    read: crate::CandidatePreparationRead,
) -> Result<StoredPreparation, bae_import_base::ImportError> {
    match read {
        crate::CandidatePreparationRead::Stored(stored) => Ok(*stored),
        crate::CandidatePreparationRead::Imported { release_id } => {
            Err(bae_import_base::ImportError::FilesAlreadyImported { release_id })
        }
    }
}
