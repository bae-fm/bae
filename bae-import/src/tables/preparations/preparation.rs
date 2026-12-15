//! Everything stored about one import candidate under its content hash, as
//! one value.
//!
//! The database loads and saves this whole. A writer loads it, changes what
//! its operation changes, and saves it back against the revisions it loaded,
//! so no two writers ever disagree about which rows belong together and no
//! rule about the candidate has to be stated in SQL. `CandidateAsRead` is
//! what a writer names those revisions with, and it owns every refusal for a
//! candidate that moved between the read and the write.

use crate::candidate_standing::MetadataAuthor;
use crate::folder_scanner::CandidateFileEdits;
use crate::tables::DbCandidateIdentifyResult;
use crate::CandidateMetadataDraft;
use bae_identify::signals::Signals;

/// One candidate as a caller last read it: which candidate it is, and the two
/// revisions it stood at.
///
/// Every write composed against what its caller read carries this, and is
/// refused when either revision has moved. The two are never one number:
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
    pub(crate) fn verify(&self, prep: &CandidatePreparation) -> Result<(), crate::ImportError> {
        if !prep.file_edits.is_at_revision(self.file_edit_revision) {
            return Err(Self::files_moved(&self.content_hash, self.file_edit_revision));
        }
        if prep.metadata_revision != self.metadata_revision {
            return Err(Self::metadata_moved(&self.content_hash, self.metadata_revision));
        }
        Ok(())
    }

    /// The refusal for a candidate whose file decisions moved past `revision`.
    pub(crate) fn files_moved(content_hash: &str, revision: u64) -> crate::ImportError {
        crate::candidate_standing::CandidateStateRefusal::FilesChanged {
            content_hash: content_hash.to_string(),
            revision,
        }
        .into()
    }

    /// The refusal for a candidate whose metadata moved past `revision`.
    pub(crate) fn metadata_moved(content_hash: &str, revision: u64) -> crate::ImportError {
        crate::candidate_standing::CandidateStateRefusal::MetadataChanged {
            content_hash: content_hash.to_string(),
            revision,
        }
        .into()
    }
}

/// One candidate's stored state.
#[derive(Debug, Clone, PartialEq)]
pub struct CandidatePreparation {
    /// `CategorizedFiles::content_hash` — the row's identity.
    pub content_hash: String,
    /// Where the candidate was last seen on disk. Not identity — the hash is.
    pub candidate_key: crate::CandidateKey,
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
    pub link: Option<crate::ReleaseLink>,
    /// What identification concluded, or `None` when nothing has — including
    /// after a file decision cleared a verdict about a shape that is gone.
    pub identification: Option<DbCandidateIdentifyResult>,
    /// The signals identification settled on, or `None` when nothing has
    /// extracted them.
    pub signals: Option<Signals>,
}

impl CandidatePreparation {
    /// The contradictions no stored candidate may hold, named so a save can
    /// refuse them before any row moves.
    pub fn validate(&self) -> Result<(), crate::ImportError> {
        self.author.check_provenance(self.metadata.provenance.as_ref()).map_err(|contradiction| {
            crate::ImportError::Provenance {
                content_hash: self.content_hash.clone(),
                contradiction,
            }
        })
    }
}

/// A candidate's preparation as one statement reads it, with what is stored
/// under the same hash that a preparation's save leaves alone.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct StoredPreparation {
    pub preparation: CandidatePreparation,
    /// What a person decided its identification asks about, which only a
    /// change of those choices writes.
    pub lookup_choices: bae_identify::LookupChoices,
    /// The album a person picked for it to join, which only a pick writes.
    pub album_pick: crate::AlbumPick,
}

/// The candidate `content_hash`'s whole stored state, or `None` for a hash no
/// scan stored a candidate under. A candidate whose files this device already
/// imported holds no draft, so reading it fails as an import of those files
/// does.
pub(crate) async fn stored_preparation(
    tables: &crate::tables::ImportTables,
    content_hash: &str,
) -> Result<Option<CandidatePreparation>, crate::ImportError> {
    Ok(tables
        .load_candidate_preparation(content_hash)
        .await?
        .map(stored_of)
        .transpose()?
        .map(|stored| stored.preparation))
}

/// The state `read` found, refused for a candidate this device imported.
pub(crate) fn stored_of(
    read: crate::tables::CandidatePreparationRead,
) -> Result<StoredPreparation, crate::ImportError> {
    match read {
        crate::tables::CandidatePreparationRead::Stored(stored) => Ok(*stored),
        crate::tables::CandidatePreparationRead::Imported { release_id } => {
            Err(crate::ImportError::FilesAlreadyImported { release_id })
        }
    }
}
