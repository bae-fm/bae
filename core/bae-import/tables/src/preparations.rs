//! A candidate's stored state, as one value ([`CandidatePreparation`]), and the
//! [`ImportTables`] methods that change it.
//!
//! Every change to what a candidate is — identification's conclusion, a
//! source a person applied, a field they typed, a file decision — comes
//! through here. Each operation loads the candidate whole, applies the rule
//! that governs it in Rust, and saves it whole against the revisions it
//! loaded. The store beneath knows how to store the value and nothing
//! about when it may change.

pub mod pane_edits;
pub mod preparation;

use bae_import_base::candidate_standing::{CandidateStateRefusal, MetadataAuthor};
use bae_import_base::cover_art::PreparedCover;
pub use preparation::{stored_of, stored_preparation, StoredPreparation};
pub use preparation::{CandidateAsRead, CandidatePreparation, CoverAsRead};

use crate::{
    AnswerPictures, DbCandidateIdentifyResult, EarlierState, ImportTables,
    NewImportCandidateVerdict, PictureCheck,
};
use crate::{
    CandidateSaveExpectation, CandidateSaveExtras, CandidateSaved, PickCoverChange,
    PictureCheckChange, PictureCheckWrite,
};
use bae_import_base::folder_scanner::CandidateFileEdits;
use bae_import_base::ImportError;

impl ImportTables {
    /// One candidate's whole stored state, or `None` for a hash no scan has
    /// stored a candidate under. A candidate whose files this device imported
    /// holds no draft, so loading it fails as an import of those files does.
    async fn load_stored(
        &self,
        content_hash: &str,
    ) -> Result<Option<CandidatePreparation>, ImportError> {
        stored_preparation(self, content_hash).await
    }

    /// Record one candidate's terminal verdict under its content hash, stamped
    /// from the injected clock. A verdict that picked one release unattended
    /// links the candidate to it and replaces the draft; one that picked none
    /// leaves the link and the draft alone.
    ///
    /// Nothing lands when the row's file decisions moved past the ones the
    /// verdict answers, no row holds the candidate, or identification may no
    /// longer answer it with these files. A draft edited since
    /// the run began is replaced like any other: the later write wins.
    ///
    /// A verdict `run` reached that lands ends that run's identification of
    /// the candidate at `candidate_key` in its own transaction, and returns
    /// what that did, with the cover its pick is still to get: no read sees
    /// the verdict with the run still going, or the run ended without the
    /// verdict. `None` when the verdict did not land, which ends nothing.
    pub async fn store_run_verdict(
        &self,
        verdict: &NewImportCandidateVerdict,
        candidate_key: &bae_import_base::CandidateKey,
        run: bae_import_base::IdentifyRunId,
        ids: &dyn coven::IdSource,
    ) -> Result<Option<crate::RunVerdictLanded>, ImportError> {
        let Some((prep, expected, extras)) = self.verdict_save(verdict, ids).await? else {
            return Ok(None);
        };
        Ok(
            match self.save_run_verdict(prep, expected, extras, candidate_key.clone(), run).await? {
                crate::RunVerdictSaved::Landed(landed) => Some(landed),
                crate::RunVerdictSaved::Superseded => None,
            },
        )
    }

    /// Store the verdict of a check of `candidate_key`'s stored answer
    /// against its pictures; `None` when it was refused: the check is owed no
    /// more, or the candidate can no longer be answered as these files.
    pub async fn store_check_verdict(
        &self,
        verdict: &NewImportCandidateVerdict,
        candidate_key: &bae_import_base::CandidateKey,
        ids: &dyn coven::IdSource,
    ) -> Result<Option<crate::CheckVerdictLanded>, ImportError> {
        let Some((prep, expected, extras)) = self.verdict_save(verdict, ids).await? else {
            return Ok(None);
        };
        self.save_check_verdict(prep, expected, extras, candidate_key.clone()).await
    }

    /// Record a verdict no run of this process reached, as a seeded library
    /// or a test stores one: there is no run for its write to end.
    #[cfg(any(test, feature = "test-utils", debug_assertions))]
    pub async fn store_verdict(
        &self,
        verdict: &NewImportCandidateVerdict,
        ids: &dyn coven::IdSource,
    ) -> Result<bool, ImportError> {
        let Some((prep, expected, extras)) = self.verdict_save(verdict, ids).await? else {
            return Ok(false);
        };
        Ok(matches!(
            self.save_candidate_preparation(prep, expected, extras).await?,
            CandidateSaved::Landed { .. }
        ))
    }

    /// The candidate's whole state with `verdict` recorded, ready to save
    /// against the revisions it was loaded at; `None` when no row holds the
    /// candidate, its files were imported, its file decisions moved past the
    /// ones the verdict answers, or the check the verdict is of is owed no
    /// more.
    ///
    /// A verdict reached without the folder's pictures stores, beside what it
    /// writes, what the candidate had before it: the earlier state. While one
    /// is stored, a verdict's pick builds on it, and a verdict that picks
    /// none goes back to it, with the pictures or without them: the draft and
    /// link of a release the folder no longer matches are not what an Import
    /// takes. bae's own failure is no answer about the folder, so it leaves
    /// the owed check and its earlier state as they are.
    async fn verdict_save(
        &self,
        verdict: &NewImportCandidateVerdict,
        ids: &dyn coven::IdSource,
    ) -> Result<
        Option<(CandidatePreparation, CandidateSaveExpectation, CandidateSaveExtras)>,
        ImportError,
    > {
        let Some(crate::CandidatePreparationRead::Stored(stored)) =
            self.load_candidate_preparation(&verdict.content_hash).await?
        else {
            return Ok(None);
        };
        // A fetch of a pick's cover is under way, or failed and waits for the
        // person's retry.
        let fetch_stored = stored.pick_cover.is_some();
        let stored_pick_cover = stored.pick_cover;
        let mut prep = stored.preparation;
        if !prep.file_edits.is_at_revision(verdict.file_edit_revision) {
            return Ok(None);
        }
        let owed = self.load_picture_check(&verdict.content_hash).await?;
        if let AnswerPictures::Check { check_id } = &verdict.pictures {
            if owed.as_ref().is_none_or(|owed| owed.check_id != *check_id) {
                return Ok(None);
            }
        }
        let expected = CandidateSaveExpectation {
            edit_revision: prep.file_edits.revision,
            metadata_revision: prep.metadata_revision,
            editing: None,
        };
        prep.candidate_key = verdict.candidate_key.clone();
        prep.identification = Some(DbCandidateIdentifyResult {
            verdict: verdict.verdict.clone(),
            kept_own_draft: false,
        });
        prep.signals = Some(verdict.signals.clone());
        let owed_by = owed.as_ref().map(|owed| owed.check_id.clone());
        // The pick of the answer the check is owed for, and what the candidate
        // had before that answer.
        let (owed_pick, earlier) = match owed {
            Some(owed) => (owed.pick, owed.earlier),
            None => (
                None,
                EarlierState {
                    metadata: prep.metadata.clone(),
                    author: prep.author,
                    link: prep.link.clone(),
                    pick_cover: stored_pick_cover.clone(),
                },
            ),
        };
        let before = (prep.metadata.clone(), prep.author);
        let unread = matches!(verdict.pictures, AnswerPictures::Unread(_));
        let broke = matches!(verdict.verdict, bae_identify::TerminalVerdict::Error { .. });
        let mut pick_cover = None;
        let mut cover_fetch_ended = false;
        if let Some(pick) = &verdict.pick {
            let mut metadata = pick.metadata.clone();
            name_pressing_rows(&mut metadata, &prep.metadata, ids);
            // Whether the owed answer picked these covers, and their fetch
            // ended, or is stored and this is that answer's check: the
            // candidate then has its cover or is getting it. A later run
            // fetches again, and the fetch it replaces goes on beside its own.
            let checks = matches!(verdict.pictures, AnswerPictures::Check { .. });
            let same_covers = owed_pick.is_some_and(|owed| {
                cover_fetch_ended = owed.cover_fetch_ended && owed.covers == pick.covers;
                owed.covers == pick.covers && (owed.cover_fetch_ended || (checks && fetch_stored))
            });
            // A picture that a fetch brought for an entry of this list too is
            // the pick's, whichever answer's fetch it was.
            let brought = prep.metadata.cover.as_ref().and_then(PreparedCover::pick_fetch);
            let kept = brought.is_some_and(|brought| {
                pick.covers.iter().any(|entry| entry.is_same_picture(&brought.entry))
            });
            metadata.cover = if same_covers || kept {
                prep.metadata.cover.clone()
            } else {
                // Without the picture of another release's pick.
                earlier.metadata.cover.clone().filter(|cover| {
                    cover.pick_fetch().is_none_or(|brought| {
                        pick.covers.iter().any(|entry| entry.is_same_picture(&brought.entry))
                    })
                })
            };
            if same_covers {
                pick_cover = (!unread).then_some(PickCoverChange::Checked);
            } else if pick.covers.is_empty() {
                pick_cover = Some(PickCoverChange::End);
            } else {
                pick_cover = Some(PickCoverChange::Fetch(crate::PickCover {
                    fetch_id: ids.new_id().to_string(),
                    candidate_key: verdict.candidate_key.clone(),
                    covers: pick.covers.clone(),
                    replaced: Vec::new(),
                    state: crate::PickCoverState::ToFetch { import_asked: false },
                    automatic_import: !unread,
                }));
            }
            prep.author = MetadataAuthor::Identification;
            prep.link = Some(bae_import_base::ReleaseLink::Pressing(pick.link.clone()));
            prep.metadata = metadata;
            // A check that changes nothing leaves the revision as it is.
            if owed_by.is_none() || before != (prep.metadata.clone(), prep.author) {
                prep.metadata_revision += 1;
            }
        } else if owed_pick.is_some() && !broke {
            // The draft goes back to what it was before the owed answer's pick.
            let current = prep.metadata.cover.take();
            prep.metadata = earlier.metadata.clone();
            prep.author = earlier.author;
            prep.link = earlier.link.clone();
            pick_cover = match &earlier.pick_cover {
                // It had its cover, or none, and no fetch of one.
                None => Some(PickCoverChange::End),
                // It was still to get the cover of its pick, whose fetch goes
                // on where nothing replaced it.
                Some(was)
                    if stored_pick_cover
                        .as_ref()
                        .is_some_and(|now| now.fetch_id == was.fetch_id) =>
                {
                    let arrived = current.filter(|cover| cover.pick_fetch().is_some());
                    prep.metadata.cover = arrived.or(prep.metadata.cover);
                    None
                }
                // Another replaced it: keep a picture of its list that arrived
                // since, or else fetch its covers again.
                Some(was) => {
                    let arrived = current.filter(|cover| {
                        cover.pick_fetch().is_some_and(|brought| {
                            was.covers.iter().any(|entry| entry.is_same_picture(&brought.entry))
                        })
                    });
                    if arrived.is_some() {
                        prep.metadata.cover = arrived;
                        Some(PickCoverChange::End)
                    } else {
                        Some(PickCoverChange::Fetch(crate::PickCover {
                            fetch_id: ids.new_id().to_string(),
                            candidate_key: verdict.candidate_key.clone(),
                            replaced: Vec::new(),
                            state: match &was.state {
                                crate::PickCoverState::ToFetch { .. } => {
                                    crate::PickCoverState::ToFetch { import_asked: false }
                                }
                                failed @ crate::PickCoverState::Failed { .. } => failed.clone(),
                            },
                            automatic_import: false,
                            covers: was.covers.clone(),
                        }))
                    }
                }
            };
            if before != (prep.metadata.clone(), prep.author) {
                prep.metadata_revision += 1;
            }
        }
        let change = match &verdict.pictures {
            _ if broke => None,
            AnswerPictures::Unread(asked) => Some(PictureCheckChange::Owe(PictureCheck {
                check_id: ids.new_id().to_string(),
                pick: verdict
                    .pick
                    .as_ref()
                    .map(|pick| crate::OwedPick { covers: pick.covers.clone(), cover_fetch_ended }),
                earlier,
                asked: asked.as_ref().clone(),
            })),
            AnswerPictures::Read | AnswerPictures::Check { .. } => {
                Some(PictureCheckChange::Answered)
            }
        };
        let extras = CandidateSaveExtras {
            releases: verdict.releases.clone(),
            pick_cover,
            picture_check: change.map(|change| PictureCheckWrite { against: owed_by, change }),
            signals_without_pictures: unread || verdict.signals.failure().is_some(),
            ..CandidateSaveExtras::default()
        };
        Ok(Some((prep, expected, extras)))
    }

    /// Record one candidate's user-set file decisions, **and clear whatever
    /// identification had concluded about it**, in one transaction.
    ///
    /// The two are one operation, not two: binding a sheet or taking a file out
    /// of the tracklist changes what the folder is — a one-track image becomes
    /// a twelve-track disc, and its disc ID becomes computable — so the stored
    /// verdict was derived from a shape that no longer exists. Writing the
    /// decision without clearing it would leave the queue believing an answer
    /// to a question that changed.
    ///
    /// Applied metadata, its provenance, its author and the release link
    /// remain. The caller's `draft` replaces only tracks whose audio changed,
    /// from the folder's file tags: which tracks exist is the decision, not
    /// what the release is called; unaffected tracks keep their identities
    /// and metadata. A draft identification wrote stays identification's, so with
    /// its verdict cleared it waits for the next run's checks rather than
    /// passing as the person's answer.
    ///
    /// The content hash covers files, never decisions, so this addresses
    /// the same row the verdict lived in rather than orphaning it — and the
    /// scanned candidates that share the hash have their file rows rewritten
    /// to the settled shape in the same transaction.
    pub async fn store_file_decisions(
        &self,
        read: &CandidateAsRead,
        candidate_key: &bae_import_base::CandidateKey,
        edits: &CandidateFileEdits,
        settled_candidates: &[(
            bae_import_base::CandidateKey,
            bae_import_base::folder_scanner::CategorizedFiles,
        )],
        draft: bae_import_base::CandidateDraft,
    ) -> Result<(u64, Vec<bae_import_base::folder_scanner::FolderCandidate>), ImportError> {
        let next_revision = read.file_edit_revision + 1;
        let mut prep = self.load_stored(&read.content_hash).await?.ok_or_else(|| {
            CandidateAsRead::files_moved(&read.content_hash, read.file_edit_revision)
        })?;
        read.verify(&prep)?;
        let expected = CandidateSaveExpectation {
            edit_revision: read.file_edit_revision,
            metadata_revision: read.metadata_revision,
            editing: Some(candidate_key.clone()),
        };
        prep.candidate_key = candidate_key.clone();
        prep.file_edits = edits.clone();
        prep.file_edits.revision = next_revision;
        // Identification and signals described the prior audio shape. The
        // applied metadata and its source are independent of that verdict.
        prep.identification = None;
        prep.signals = None;
        prep.metadata.draft = draft;
        let extras = CandidateSaveExtras {
            reshaped_files: Some(settled_candidates.to_vec()),
            pick_cover: Some(PickCoverChange::End),
            ..CandidateSaveExtras::default()
        };
        match self.save_candidate_preparation(prep, expected, extras).await? {
            CandidateSaved::Landed { reshaped, .. } => Ok((next_revision, reshaped)),
            CandidateSaved::Superseded => {
                Err(CandidateAsRead::files_moved(&read.content_hash, read.file_edit_revision))
            }
            CandidateSaved::CoverRefused(refusal) => Err(refusal.into()),
        }
    }

    /// Replace the candidate's draft and its provenance as one transaction,
    /// laying the new tracks over the stored rows' audio, and storing the
    /// release the provenance names from `releases`. File decisions about the
    /// folder itself and the release link are untouched.
    #[cfg(any(test, feature = "test-utils", debug_assertions))]
    pub async fn replace_metadata(
        &self,
        content_hash: &str,
        candidate_key: &bae_import_base::CandidateKey,
        draft: &bae_import_base::RawReleaseEdit,
        provenance: Option<&bae_import_base::MetadataProvenance>,
        releases: &[bae_catalogs::source_release::SourceRelease],
    ) -> Result<u64, ImportError> {
        let prep = self
            .load_stored(content_hash)
            .await?
            .ok_or_else(|| CandidateStateRefusal::NoState(content_hash.to_string()))?;
        let draft = bae_import_base::pane::edit_over_audio(draft.clone(), &prep.metadata.draft)?;
        let metadata = bae_import_base::CandidateMetadataDraft {
            draft,
            provenance: provenance.cloned(),
            cover: None,
        };
        self.apply_metadata(prep, None, candidate_key, metadata, None, releases.to_vec()).await
    }

    /// Link the candidate to `link`, or to nothing, leaving everything else
    /// as it is: the state a pick or an unlink leaves the link in, without
    /// fetching or reading any release. The releases the link names come
    /// from `releases` where nothing stores them yet.
    #[cfg(any(test, feature = "test-utils", debug_assertions))]
    pub async fn replace_link(
        &self,
        content_hash: &str,
        link: Option<&bae_import_base::ReleaseLink>,
        releases: &[bae_catalogs::source_release::SourceRelease],
    ) -> Result<(), ImportError> {
        let mut prep = self
            .load_stored(content_hash)
            .await?
            .ok_or_else(|| CandidateStateRefusal::NoState(content_hash.to_string()))?;
        prep.link = link.cloned();
        let expected = CandidateSaveExpectation {
            edit_revision: prep.file_edits.revision,
            metadata_revision: prep.metadata_revision,
            editing: None,
        };
        let extras =
            CandidateSaveExtras { releases: releases.to_vec(), ..CandidateSaveExtras::default() };
        match self.save_candidate_preparation(prep, expected, extras).await? {
            CandidateSaved::Landed { .. } => Ok(()),
            CandidateSaved::Superseded => {
                Err(CandidateStateRefusal::Superseded(content_hash.to_string()).into())
            }
            CandidateSaved::CoverRefused(refusal) => Err(refusal.into()),
        }
    }

    pub async fn apply_source(
        &self,
        read: &CandidateAsRead,
        candidate_key: &bae_import_base::CandidateKey,
        metadata: &bae_import_base::CandidateMetadataDraft,
        ids: &dyn coven::IdSource,
    ) -> Result<u64, ImportError> {
        let prep = self.loaded_at(read).await?;
        let editing = Some(candidate_key.clone());
        let mut metadata = metadata.clone();
        name_pressing_rows(&mut metadata, &prep.metadata, ids);
        self.apply_metadata(prep, editing, candidate_key, metadata, None, Vec::new()).await
    }

    /// A person's pick: the candidate is linked to `link`, the draft read
    /// from it becomes the candidate's metadata, and — where the candidate
    /// has no result yet — `settled_by_choice` becomes its result, in the
    /// same write.
    ///
    /// A person's chosen release is stored as a result like a run's, unless a
    /// run's result already stands. The read and the write share this load.
    /// `releases` are the pick's releases as read, primary and partners,
    /// stored in the same write.
    pub async fn apply_pick(
        &self,
        read: &CandidateAsRead,
        candidate_key: &bae_import_base::CandidateKey,
        link: &bae_identify::PressingLink,
        metadata: &bae_import_base::CandidateMetadataDraft,
        settled_by_choice: bae_identify::TerminalVerdict,
        releases: Vec<bae_catalogs::source_release::SourceRelease>,
        ids: &dyn coven::IdSource,
    ) -> Result<u64, ImportError> {
        let mut prep = self.loaded_at(read).await?;
        prep.link = Some(bae_import_base::ReleaseLink::Pressing(link.clone()));
        // A pick answers the folder, so the person keeping their own draft
        // over the verdict stands no more.
        match &mut prep.identification {
            Some(identification) => identification.kept_own_draft = false,
            None => {
                prep.identification = Some(DbCandidateIdentifyResult {
                    verdict: settled_by_choice,
                    kept_own_draft: false,
                })
            }
        }
        let editing = Some(candidate_key.clone());
        let mut metadata = metadata.clone();
        name_pressing_rows(&mut metadata, &prep.metadata, ids);
        self.apply_metadata(prep, editing, candidate_key, metadata, None, releases).await
    }

    /// The person could not tell which of the pressings the stored verdict
    /// offered their copy is: the candidate is linked to the album those
    /// pressings are of, and `draft` — the draft with what they agree on in
    /// it — replaces the draft, in one write. What the draft was read from
    /// stays as it is: the fields the pressings disagree on are still read
    /// from there. `releases` are the pressings as the person's choice read
    /// them, which replace the copies stored for the verdict's rows where
    /// they read more.
    pub async fn apply_shared_album(
        &self,
        read: &CandidateAsRead,
        candidate_key: &bae_import_base::CandidateKey,
        link: &bae_identify::AlbumLink,
        draft: bae_import_base::CandidateDraft,
        releases: Vec<bae_catalogs::source_release::SourceRelease>,
    ) -> Result<u64, ImportError> {
        let mut prep = self.loaded_at(read).await?;
        // Linking the album answers the folder, so the person keeping their
        // own draft over the verdict stands no more.
        let identification = prep
            .identification
            .as_mut()
            .ok_or_else(|| CandidateStateRefusal::NoLookup(read.content_hash.clone()))?;
        identification.kept_own_draft = false;
        let expected = CandidateSaveExpectation {
            edit_revision: prep.file_edits.revision,
            metadata_revision: prep.metadata_revision,
            editing: Some(candidate_key.clone()),
        };
        prep.link = Some(bae_import_base::ReleaseLink::Album(link.clone()));
        prep.candidate_key = candidate_key.clone();
        prep.author = MetadataAuthor::Person;
        prep.metadata.draft = draft;
        prep.metadata_revision += 1;
        let revision = prep.metadata_revision;
        // Linking the album is the person's answer: the candidate's
        // identification ends in the same write.
        let extras = CandidateSaveExtras {
            ends_identification: true,
            releases,
            pick_cover: Some(PickCoverChange::End),
            ..CandidateSaveExtras::default()
        };
        match self.save_candidate_preparation(prep, expected, extras).await? {
            CandidateSaved::Landed { .. } => Ok(revision),
            CandidateSaved::Superseded => {
                Err(CandidateStateRefusal::Superseded(read.content_hash.clone()).into())
            }
            CandidateSaved::CoverRefused(refusal) => Err(refusal.into()),
        }
    }

    /// The person keeps their own draft over what the stored verdict offered:
    /// none of its releases is the folder's, or it found none. The candidate
    /// is linked to no release; the draft stays as it is.
    pub async fn keep_own_draft(
        &self,
        candidate_key: &bae_import_base::CandidateKey,
        read: &CandidateAsRead,
    ) -> Result<u64, ImportError> {
        let prep = self.loaded_at(read).await?;
        if prep.identification.is_none() {
            return Err(CandidateStateRefusal::NoLookup(read.content_hash.clone()).into());
        }
        self.set_link_aside(candidate_key, prep, read).await
    }

    /// The person unlinks the candidate from its release. The draft stays as
    /// it is, and a stored lookup stands set aside, so the candidate is
    /// unmatched rather than waiting on the lookup's offer again.
    pub async fn unlink(
        &self,
        candidate_key: &bae_import_base::CandidateKey,
        read: &CandidateAsRead,
    ) -> Result<u64, ImportError> {
        let prep = self.loaded_at(read).await?;
        self.set_link_aside(candidate_key, prep, read).await
    }

    pub async fn set_link_aside(
        &self,
        candidate_key: &bae_import_base::CandidateKey,
        mut prep: CandidatePreparation,
        read: &CandidateAsRead,
    ) -> Result<u64, ImportError> {
        prep.link = None;
        if let Some(identification) = prep.identification.as_mut() {
            identification.kept_own_draft = true;
        }
        let expected = CandidateSaveExpectation {
            edit_revision: prep.file_edits.revision,
            metadata_revision: prep.metadata_revision,
            editing: Some(candidate_key.clone()),
        };
        let revision = prep.metadata_revision;
        match self
            .save_candidate_preparation(
                prep,
                expected,
                CandidateSaveExtras {
                    pick_cover: Some(PickCoverChange::End),
                    ..CandidateSaveExtras::default()
                },
            )
            .await?
        {
            CandidateSaved::Landed { .. } => Ok(revision),
            CandidateSaved::Superseded => {
                Err(CandidateStateRefusal::Superseded(read.content_hash.clone()).into())
            }
            CandidateSaved::CoverRefused(refusal) => Err(refusal.into()),
        }
    }

    /// Store the exact file metadata reading and replace the candidate metadata it
    /// projects in one transaction. The scan stamp is checked inside that
    /// transaction, so no draft can be committed from facts about an older
    /// candidate shape.
    pub async fn apply_file_metadata(
        &self,
        candidate_path: &bae_import_base::CandidateKey,
        read: &CandidateAsRead,
        snapshot: &bae_import_base::file_tag_snapshot::FileTagSnapshot,
        draft: &bae_import_base::CandidateDraft,
        cover: Option<&PreparedCover>,
        ids: &dyn coven::IdSource,
    ) -> Result<u64, ImportError> {
        let prep = self.loaded_at(read).await?;
        let mut metadata = bae_import_base::CandidateMetadataDraft {
            draft: draft.clone(),
            provenance: Some(bae_import_base::MetadataProvenance::FileMetadata),
            cover: cover.cloned(),
        };
        name_pressing_rows(&mut metadata, &prep.metadata, ids);
        self.apply_metadata(
            prep,
            Some(candidate_path.clone()),
            candidate_path,
            metadata,
            Some(snapshot.clone()),
            Vec::new(),
        )
        .await
    }

    /// The candidate at exactly the revisions a source projection was
    /// prepared against, or the refusal naming which one moved.
    async fn loaded_at(&self, read: &CandidateAsRead) -> Result<CandidatePreparation, ImportError> {
        let prep = self
            .load_stored(&read.content_hash)
            .await?
            .ok_or_else(|| CandidateStateRefusal::NoState(read.content_hash.clone()))?;
        read.verify(&prep)?;
        Ok(prep)
    }

    /// A source's projection becomes the candidate's metadata: the person
    /// applied it — a pick, their files' tags, or a cleared draft — so they
    /// are its author. The release link is the caller's to set; the draft
    /// never changes it. `releases` are the catalog releases the link and the
    /// provenance may name, as read, stored in the same write.
    async fn apply_metadata(
        &self,
        mut prep: CandidatePreparation,
        editing: Option<bae_import_base::CandidateKey>,
        candidate_key: &bae_import_base::CandidateKey,
        mut metadata: bae_import_base::CandidateMetadataDraft,
        file_tag_snapshot: Option<bae_import_base::file_tag_snapshot::FileTagSnapshot>,
        releases: Vec<bae_catalogs::source_release::SourceRelease>,
    ) -> Result<u64, ImportError> {
        settle_cover(&mut metadata, &mut prep.metadata);
        let content_hash = prep.content_hash.clone();
        let expected = CandidateSaveExpectation {
            edit_revision: prep.file_edits.revision,
            metadata_revision: prep.metadata_revision,
            editing,
        };
        prep.candidate_key = candidate_key.clone();
        prep.author = MetadataAuthor::Person;
        prep.metadata = metadata;
        prep.metadata_revision += 1;
        let revision = prep.metadata_revision;
        // The person's source is their answer: the candidate's
        // identification ends in the same write.
        let extras = CandidateSaveExtras {
            file_tag_snapshot,
            reshaped_files: None,
            ends_identification: true,
            releases,
            pick_cover: Some(PickCoverChange::End),
            picture_check: None,
            signals_without_pictures: false,
        };
        match self.save_candidate_preparation(prep, expected, extras).await? {
            CandidateSaved::Landed { .. } => Ok(revision),
            CandidateSaved::Superseded => {
                Err(CandidateStateRefusal::Superseded(content_hash).into())
            }
            CandidateSaved::CoverRefused(refusal) => Err(refusal.into()),
        }
    }
}

/// Name the label and barcode rows of `metadata`, what a source's reading
/// wrote, against `replaced`, the metadata it replaces.
fn name_pressing_rows(
    metadata: &mut bae_import_base::CandidateMetadataDraft,
    replaced: &bae_import_base::CandidateMetadataDraft,
    ids: &dyn coven::IdSource,
) {
    bae_import_base::pane::keep_pressing_row_identities(
        &mut metadata.draft.pressing,
        &replaced.draft.pressing,
        &mut || ids.new_id().to_string(),
    );
}

/// Settle the cover a metadata application leaves the candidate with.
///
/// `metadata`'s cover is the image the source itself brought. A source that
/// brought none says nothing about the cover, so the candidate keeps the one
/// `stored` has, whatever it is: the `cover.jpg` beside the audio, the
/// artwork its tags embed, or the image an earlier pick fetched, with the
/// bytes it was fetched with.
fn settle_cover(
    metadata: &mut bae_import_base::CandidateMetadataDraft,
    stored: &mut bae_import_base::CandidateMetadataDraft,
) {
    if metadata.cover.is_none() {
        metadata.cover = stored.cover.take();
    }
}

#[cfg(test)]
#[path = "preparations_tests.rs"]
pub mod tests;
