//! One candidate's whole stored state, loaded and saved as a unit.
//!
//! Every row group under a content hash — the candidate row, its verdict with
//! the matches beneath it, its signals, its draft with its provenance and its
//! cover with the bytes prepared for it, its file decisions — is read into one
//! [`CandidatePreparation`] and written back from one, in one transaction
//! guarded by the revisions the caller loaded. The rules about what a
//! candidate may hold live on the value, not here.

use super::rows::full_state_of;
use super::shared_album_rows::SharedAlbumOfParams;
use super::*;
use crate::preparations::{CandidatePreparation, StoredPreparation};
use crate::release_groupings::{load_candidate_entry_on, require_editable_files_on};
use bae_identify::signals::SettledSignals;
use bae_import_base::cover_art::PreparedCover;
use bae_import_base::folder_scanner::CategorizedFiles;
use bae_import_base::folder_scanner::FolderCandidate;
use bae_store::statement_optional;
use bae_store::WriteStatements as _;

/// The revisions a save was prepared against, and — for a person's write —
/// the candidate it edits.
#[derive(Debug, Clone)]
pub struct CandidateSaveExpectation {
    pub edit_revision: u64,
    pub metadata_revision: u64,
    /// The key of the candidate the save edits. The save reads its entry and
    /// standing inside its transaction, and is refused unless the scan lists
    /// it with the files the save was prepared against, and it may still be
    /// edited. `None` for a save that edits no listed candidate.
    pub editing: Option<bae_import_base::CandidateKey>,
}

/// Rows a candidate save carries in its transaction beside the candidate's
/// own: the scan-side rows that describe the same file shape the save is
/// checked against, and — for a reset — the lookup choices it clears.
#[derive(Debug, Clone, Default)]
pub struct CandidateSaveExtras {
    /// The file metadata reading the draft was projected from, stored under the
    /// scan stamp the save was prepared against.
    pub file_tag_snapshot: Option<bae_import_base::file_tag_snapshot::FileTagSnapshot>,
    /// Every folder candidate sharing the hash, with its files settled to
    /// the saved file decisions. Their scan rows are rewritten to this shape
    /// and stamped with the saved file revision.
    pub reshaped_files: Option<Vec<(bae_import_base::CandidateKey, CategorizedFiles)>>,
    /// The save is a person's decision about what the candidate's files are,
    /// which ends the identification of each candidate that has them in the
    /// same write: no read sees the decision beside an identification it
    /// answers.
    pub ends_identification: bool,
    /// The catalog releases the save's rows may name, as they were read:
    /// each one a row names once the save's rows are written is stored in
    /// the same write, and the rest are not (a release is stored only while
    /// something names it).
    pub releases: Vec<bae_catalogs::source_release::SourceRelease>,
    /// What the save does with the cover of identification's pick. A save
    /// that says nothing leaves it as it is, so that it cannot store again
    /// one that a decision deleted since the save's load.
    pub pick_cover: Option<PickCoverChange>,
    /// What a verdict's save does with the check the candidate is owed. A
    /// person's save says nothing here: it ends an owed check.
    pub picture_check: Option<PictureCheckWrite>,
    /// The signals this save stores say nothing of the folder's pictures: they
    /// were reached without them, or bae failed reading.
    pub signals_without_pictures: bool,
}

/// What a verdict's save does with the check the candidate is owed.
#[derive(Debug, Clone)]
pub struct PictureCheckWrite {
    /// The name of the mark the save was prepared against, or `None` for none.
    /// The save is superseded when the stored one differs.
    pub against: Option<String>,
    pub change: PictureCheckChange,
}

#[derive(Debug, Clone)]
pub enum PictureCheckChange {
    /// The answer was reached without the folder's pictures.
    Owe(super::PictureCheck),
    /// The answer is of the pictures too: no check is owed.
    Answered,
}

/// What a save that decides about the cover of identification's pick does
/// with it.
#[derive(Debug, Clone, PartialEq)]
pub enum PickCoverChange {
    /// The save ends the fetch, or clears a failed one.
    End,
    /// The save stores an identification's pick, whose cover is to fetch.
    /// The write names the fetches it replaces.
    Fetch(crate::PickCover),
    /// The save's check picked the covers already recorded, fetched or not:
    /// the record stays, and its fetch may start an automatic import.
    Checked,
}

/// What a run's verdict save did.
#[derive(Debug)]
pub enum RunVerdictSaved {
    /// The verdict landed.
    Landed(RunVerdictLanded),
    /// The stored revisions had moved past the expectation, or the candidate
    /// is no longer one identification may answer with these files; nothing
    /// was written.
    Superseded,
}

/// What a run's verdict did as it landed.
#[derive(Debug)]
pub struct RunVerdictLanded {
    /// What it did to the run's identification of the candidate.
    pub ended: bae_import_base::candidate_standing::IdentificationMove,
    /// The candidates with the same files that it answered too.
    pub copies: Vec<bae_import_base::CandidateKey>,
    /// The cover its pick is still to get.
    pub cover: Option<crate::PickCoverFetch>,
}

/// What the verdict of a check against the pictures did as it landed.
#[derive(Debug)]
pub struct CheckVerdictLanded {
    /// The cover its pick is to get, for a fetch to start.
    pub cover: Option<crate::PickCoverFetch>,
    /// The fetch of the candidate's cover still recorded as to fetch once the
    /// write lands, this one's or an earlier answer's.
    pub to_fetch: Option<String>,
}

/// What a save did.
#[derive(Debug)]
pub enum CandidateSaved {
    /// Every row landed.
    Landed {
        /// The scanned candidates a reshape rewrote.
        reshaped: Vec<FolderCandidate>,
        /// What the fetch that the save ended leaves to decide; `None` when
        /// it ended no cover still to fetch.
        ended_fetch: Option<crate::EndedPickCover>,
    },
    /// The stored revisions had moved past the expectation between the load
    /// and this write; nothing was written.
    Superseded,
    /// The cover names a file or tag artwork the candidate's scan did not
    /// store; nothing was written.
    CoverRefused(bae_import_base::CoverRefusal),
}

/// What one read of a candidate's whole stored state found: the state, or
/// the release this device already imported from its files, once the
/// candidate holds no draft.
#[derive(Debug)]
pub enum CandidatePreparationRead {
    Stored(Box<StoredPreparation>),
    Imported { release_id: String },
}

#[cfg(any(test, feature = "test-utils"))]
impl CandidatePreparationRead {
    /// The stored state; `None` for an imported candidate.
    pub fn stored(self) -> Option<CandidatePreparation> {
        match self {
            Self::Stored(stored) => Some(stored.preparation),
            Self::Imported { .. } => None,
        }
    }
}

// Everything stored under `content_hash` when a candidate holds a state row
// there: the state with its verdict, signals, file decisions, link and lookup
// choices, the release this device imported from its files, its draft, its
// cover with the bytes prepared for it, and the album picked for it.
coven::fragment!(
    Preparation(content_hash: String) {},
    r#"
    SELECT state.*, lines.*, origin.*, draft.*, cover.*, pick.*
    FROM @crate::import_state::state_fragments::CurrentState(owner: (
        SELECT stored.content_hash AS content_hash, NULL AS identify_run
        FROM import_candidate_state AS stored
        WHERE stored.content_hash = :content_hash), cell_cards_of: (
        SELECT stored.content_hash AS content_hash, NULL AS identify_run
        FROM import_candidate_state AS stored
        WHERE stored.content_hash = :content_hash)) AS state
    LEFT JOIN @crate::import_state::state_fragments::SignalTextPool(owner: (
        SELECT stored.content_hash AS content_hash, NULL AS identify_run
        FROM import_candidate_state AS stored
        WHERE stored.content_hash = :content_hash)) AS lines
        ON lines.owner_row = state.owner_row
    LEFT JOIN @crate::import_origin::fragments::ReleaseOrigin AS origin
        ON origin.origin_hash = :content_hash
    LEFT JOIN @crate::import_state::fragments::DraftRows(
        candidate: (SELECT :content_hash AS content_hash)) AS draft ON 1
    LEFT JOIN @crate::import_state::cover_rows::ChosenCover AS cover
        ON cover.prepared_hash = :content_hash
    LEFT JOIN @crate::import_state::album_pick_rows::AlbumPickRow AS pick
        ON pick.pick_hash = :content_hash
"#
);

coven::read!(
    PreparationOf(content_hash: String),
    r#"
    SELECT preparation.*
    FROM @crate::import_state::preparation_rows::Preparation(
        content_hash: :content_hash) AS preparation
"#
);

/// What an import reads of its candidate as it starts, in one snapshot.
#[derive(Debug)]
pub struct ImportPreparationRead {
    pub preparation: CandidatePreparationRead,
    /// The paths of the audio files the draft leaves out.
    pub left_out_audio: Vec<String>,
    /// The records the candidate's link claims, as stored.
    pub claimed_records: Vec<bae_catalogs::records::ReleaseRecord>,
}

coven::read!(
    LeftOutAudioOf(key: bae_import_base::CandidateKey),
    r#"
    SELECT unread.*
    FROM @crate::import_state::row_fragments::LeftOutAudio(
        keys: (SELECT :key AS candidate_key)) AS unread
"#
);

// The first draft track that plays no audio unit of the folder, if any.
coven::read!(
    DraftTrackWithoutUnit(key: bae_import_base::CandidateKey),
    r#"
    SELECT played.*
    FROM @crate::import_state::row_fragments::DraftUnits(
        keys: (SELECT :key AS candidate_key)) AS played
    WHERE played.draft_unit_position IS NULL
    ORDER BY played.draft_track_id
    LIMIT 1
"#
);

/// [`PreparationOf`] on the connection the caller holds, a read's or a
/// write's; `None` for a hash no candidate holds state under.
pub(super) fn load_preparation_on(
    sql: &impl bae_store::ReadStatements,
    content_hash: &str,
) -> Result<Option<CandidatePreparationRead>, DbError> {
    let request = PreparationOfParams { content_hash: content_hash.to_string() };
    statement_optional(sql, &request)?.map(|row| preparation_of(row.preparation)).transpose()
}

/// What the row of a read of [`Preparation`] holds. Every state of a
/// candidate this device did not import holds a draft row (the scan seeds it,
/// and deleting the release it imported seeds it again), so a state with none
/// is a damaged one and the read fails.
fn preparation_of(row: Preparation) -> Result<CandidatePreparationRead, DbError> {
    let Preparation { state, lines, origin, draft, cover, pick } = row;
    let state = full_state_of(state, lines)?;
    if let Some(origin) = origin {
        return Ok(CandidatePreparationRead::Imported { release_id: origin.origin_release_id });
    }
    let draft = draft.ok_or_else(|| {
        DbError::unreadable(
            "import_candidate_edit of a candidate not imported here",
            &state.content_hash,
        )
    })?;
    let signals = match state.signals {
        None => None,
        Some(signals) => Some(SettledSignals::of(signals).ok_or_else(|| {
            DbError::unreadable("a candidate's signals still scanning", &state.content_hash)
        })?),
    };
    Ok(CandidatePreparationRead::Stored(Box::new(StoredPreparation {
        preparation: CandidatePreparation {
            content_hash: state.content_hash,
            candidate_key: state.candidate_key,
            file_edits: state.file_edits,
            metadata_revision: state.metadata_revision,
            author: state.metadata_author,
            metadata: bae_import_base::CandidateMetadataDraft {
                draft: super::pane_rows::draft_of(&draft)?,
                provenance: state.metadata_provenance,
                cover: cover.map(super::cover_rows::ChosenCover::prepared).transpose()?,
            },
            link: state.release_link,
            identification: state.identify,
            signals,
        },
        lookup_choices: state.lookup_choices,
        album_pick: super::album_pick_rows::album_pick_of(pick),
        pick_cover: state.pick_cover,
    })))
}

/// Whether identification may still answer the candidate at `key` with the
/// verdict `prep` holds: a release that may be worked on, not set aside,
/// imported or claimed by an import, with the files the verdict answers.
fn answers_on(
    sql: &WriteContext<'_>,
    key: &bae_import_base::CandidateKey,
    prep: &CandidatePreparation,
) -> Result<bool, DbError> {
    Ok(load_candidate_entry_on(sql, key)?.is_some_and(|entry| {
        entry.identifiable()
            && entry.candidate.file_edit_revision == prep.file_edits.revision
            && entry.candidate.files.content_hash() == prep.content_hash
    }))
}

coven::write!(
    AdvanceCandidateRevisions(
        content_hash: &'p str,
        candidate_key: &'p bae_import_base::CandidateKey,
        next_edit: i64,
        next_metadata: i64,
        expected_edit: i64,
        expected_metadata: i64,
    ),
    r#"
    UPDATE import_candidate_state SET
        candidate_key = :candidate_key,
        edit_revision = :next_edit, metadata_revision = :next_metadata
    WHERE content_hash = :content_hash
        AND edit_revision = :expected_edit AND metadata_revision = :expected_metadata
"#
);

coven::read!(
    CandidateStateHeld(content_hash: String) { held: bool },
    r#"
    SELECT EXISTS (
        SELECT 1 FROM import_candidate_state AS state WHERE state.content_hash = :content_hash
    ) AS held
"#
);

/// Write `prep` over what is stored, provided the stored revisions still
/// match `expected`: every row that differs, and no other.
pub(super) fn save_preparation_on(
    sql: &WriteContext<'_>,
    prep: &CandidatePreparation,
    expected: &CandidateSaveExpectation,
    extras: &CandidateSaveExtras,
) -> Result<CandidateSaved, bae_import_base::ImportError> {
    prep.validate()?;
    let content_hash = prep.content_hash.as_str();
    let edited = expected
        .editing
        .as_ref()
        .map(|key| require_editable_files_on(sql, key, content_hash, expected.edit_revision))
        .transpose()?;
    if let Some(check) = &extras.picture_check {
        let owed = super::picture_check_rows::load_picture_check_on(sql, content_hash)?;
        if owed.map(|owed| owed.check_id) != check.against {
            return Ok(CandidateSaved::Superseded);
        }
    }
    // Before any write, so a refused cover leaves everything as it was.
    if let Some(cover) = &prep.metadata.cover {
        let in_saved_snapshot = match (cover, &extras.file_tag_snapshot) {
            (PreparedCover::Embedded(hash), Some(snapshot)) => Some(snapshot.holds_picture(hash)),
            _ => None,
        };
        if let Some(refusal) =
            folder_scans::cover_refusal(sql, content_hash, cover, in_saved_snapshot)?
        {
            return Ok(CandidateSaved::CoverRefused(refusal));
        }
    }
    let expected_edit = to_i64(expected.edit_revision, "candidate edit revision")?;
    let expected_metadata = to_i64(expected.metadata_revision, "candidate metadata revision")?;
    let next_edit = to_i64(prep.file_edits.revision, "candidate edit revision")?;
    let next_metadata = to_i64(prep.metadata_revision, "candidate metadata revision")?;

    let changed = sql.run(&AdvanceCandidateRevisionsParams {
        content_hash,
        candidate_key: &prep.candidate_key,
        next_edit,
        next_metadata,
        expected_edit,
        expected_metadata,
    })?;
    if changed != 1 {
        let exists = bae_store::statement_row(
            sql,
            &CandidateStateHeldParams { content_hash: content_hash.to_owned() },
        )?
        .held;
        if !exists {
            return Err(PreparationRefusal::NoState(content_hash.to_string()).into());
        }
        return Ok(CandidateSaved::Superseded);
    }

    // What is stored now, which each row group is written over: a group the
    // save leaves as it is writes nothing, and the rows the import list's
    // placement reads (the verdict and its matches, the link, the draft row,
    // its album artists, its provenance) are changed in place, so no
    // statement shows the list the candidate as something it is not.
    let stored = match load_preparation_on(sql, content_hash)? {
        Some(CandidatePreparationRead::Stored(stored)) => stored.preparation,
        Some(CandidatePreparationRead::Imported { .. }) => {
            return Err(PreparationRefusal::Imported(content_hash.to_string()).into())
        }
        None => return Err(PreparationRefusal::NoState(content_hash.to_string()).into()),
    };
    // Store the signals first, because the verdict write checks its rows
    // against their text.
    if stored.signals != prep.signals {
        match &prep.signals {
            Some(signals) => store_candidate_signals(sql, content_hash, signals)?,
            // The values hang off the header, so this clears them too.
            None => delete_signals(sql, content_hash)?,
        }
    }
    // The mark says whether the stored signals include what the pictures say.
    if prep.signals.is_none() || extras.signals_without_pictures {
        super::picture_check_rows::mark_pictures_read_on(sql, content_hash, false)?;
    }
    if stored.identification != prep.identification {
        match &prep.identification {
            Some(identification) => store_verdict(sql, content_hash, identification)?,
            // Deleting the verdict row also deletes the matches that
            // reference it.
            None => delete_verdict(sql, content_hash)?,
        }
    }
    // The earlier state keeps the releases the stored link and provenance
    // name, so it is stored before either is rewritten.
    if let Some(PictureCheckChange::Owe(owed)) = extras.picture_check.as_ref().map(|c| &c.change) {
        super::picture_check_rows::store_picture_check_on(sql, content_hash, owed)?;
    }
    if stored.link != prep.link {
        super::release_link_rows::store_release_link(sql, content_hash, prep.link.as_ref())?;
    }
    let ended_fetch = match &extras.pick_cover {
        None => None,
        Some(PickCoverChange::Checked) => {
            super::pick_cover_rows::mark_pick_cover_checked(sql, content_hash)?;
            None
        }
        Some(PickCoverChange::End) => super::pick_cover_rows::end_pick_cover_on(sql, content_hash)?,
        Some(PickCoverChange::Fetch(pick)) => {
            super::pick_cover_rows::replace_pick_cover(sql, content_hash, pick)?;
            None
        }
    };
    // `validate` has already refused an author the provenance cannot have.
    super::draft_store::store_draft(
        sql,
        content_hash,
        (&stored.metadata.draft, stored.author),
        (&prep.metadata.draft, prep.author),
    )?;
    if stored.metadata.provenance != prep.metadata.provenance {
        pane_rows::store_provenance(sql, content_hash, prep.metadata.provenance.as_ref())?;
    }
    if stored.metadata.cover != prep.metadata.cover {
        match &prep.metadata.cover {
            Some(cover) => cover_rows::save_cover(sql, content_hash, cover)?,
            None => cover_rows::delete_cover(sql, content_hash)?,
        }
    }
    if (&stored.file_edits.sheet_bindings, &stored.file_edits.sheet_places)
        != (&prep.file_edits.sheet_bindings, &prep.file_edits.sheet_places)
    {
        delete_file_edits(sql, content_hash)?;
        insert_file_edits(sql, content_hash, &prep.file_edits)?;
    }
    let reshaped = match &extras.reshaped_files {
        None => Vec::new(),
        Some(settled_candidates) => {
            let settled_by_key: HashMap<_, _> = settled_candidates.iter().cloned().collect();
            if settled_by_key.len() != settled_candidates.len() {
                return Err(PreparationRefusal::DuplicateScanKeys.into());
            }
            settle_scanned_candidates(sql, content_hash, expected_edit, next_edit, &settled_by_key)?
        }
    };
    // The draft's tracks play the folder's audio units, each once and in the
    // folder's order, so a reshape lands only with a draft redrawn over the
    // files it produced.
    for candidate in &reshaped {
        let units = bae_import_base::audio_layout::audio_units(&candidate.files);
        let mut units = units.iter();
        let mut drawn = prep.metadata.draft.tracks.iter().map(|track| &track.edit.file);
        if !drawn.all(|file| units.any(|unit| unit == file)) {
            return Err(PreparationRefusal::DraftNotOverAudio(candidate.key()).into());
        }
    }
    if let Some(snapshot) = &extras.file_tag_snapshot {
        let (key, entry) = expected
            .editing
            .as_ref()
            .zip(edited.as_ref())
            .ok_or(PreparationRefusal::SnapshotOfUnscanned)?;
        if !super::folder_scans::tag_snapshot::replace_candidate_file_tag_snapshot_on(
            sql,
            &entry.candidate.watched_folder_path,
            key,
            snapshot,
        )? {
            return Err(PreparationRefusal::TagsChanged(key.clone()).into());
        }
    }
    // The verdict, link and provenance written above name these, or some
    // of them; the rows naming a release that are gone took it with them.
    crate::source_releases::store_named_releases_on(sql, &extras.releases)?;
    // What the link claims comes from the releases it names, which this
    // write stored above.
    if stored.link != prep.link {
        super::claim_rows::store_claims_on(sql, content_hash)?;
    }
    match extras.picture_check.as_ref().map(|check| &check.change) {
        Some(PictureCheckChange::Answered) => {
            super::picture_check_rows::delete_picture_check_on(sql, content_hash)?;
            super::picture_check_rows::mark_pictures_read_on(sql, content_hash, true)?;
        }
        Some(PictureCheckChange::Owe(_)) => {}
        // A person's write is their decision about the candidate.
        None if expected.editing.is_some() => {
            super::picture_check_rows::delete_picture_check_on(sql, content_hash)?;
        }
        None => {}
    }
    if extras.ends_identification {
        super::end_identification_of_files_on(sql, &prep.candidate_key, &prep.content_hash)?;
    }
    Ok(CandidateSaved::Landed { reshaped, ended_fetch })
}

/// The fetch that a verdict's save stored to run, for its caller to run.
fn stored_fetch_on(
    sql: &WriteContext<'_>,
    content_hash: &str,
    extras: &CandidateSaveExtras,
) -> Result<Option<crate::PickCoverFetch>, DbError> {
    if !matches!(extras.pick_cover, Some(PickCoverChange::Fetch(_))) {
        return Ok(None);
    }
    Ok(super::pick_cover_rows::load_pick_cover_on(sql, content_hash)?
        .filter(|pick| matches!(pick.state, crate::PickCoverState::ToFetch { .. }))
        .map(|pick| crate::PickCoverFetch { content_hash: content_hash.to_string(), pick }))
}

impl ImportTables {
    /// One candidate's whole stored state, or the release this device
    /// imported from its files, or `None` for a hash no scan has stored a
    /// candidate under.
    pub async fn load_candidate_preparation(
        &self,
        content_hash: &str,
    ) -> Result<Option<CandidatePreparationRead>, DbError> {
        let content_hash = content_hash.to_string();
        self.store.read(move |sql| load_preparation_on(&sql, &content_hash)).await
    }

    /// [`Self::load_candidate_preparation`] with what else an import of the
    /// draft of the candidate at `key` reads, in the same snapshot. Refuses a draft with a track that plays no audio
    /// unit of the folder, whose audio would count as left out.
    pub async fn load_import_preparation(
        &self,
        content_hash: &str,
        key: &bae_import_base::CandidateKey,
    ) -> Result<Option<ImportPreparationRead>, DbError> {
        let content_hash = content_hash.to_string();
        let key = key.clone();
        self.store
            .read(move |sql| {
                let Some(preparation) = load_preparation_on(&sql, &content_hash)? else {
                    return Ok(None);
                };
                let unplayed = DraftTrackWithoutUnitParams { key: key.clone() };
                if let Some(track) = statement_optional(&sql, &unplayed)? {
                    return Err(DbError::unreadable(
                        "the audio unit a draft track plays",
                        &track.played.draft_track_id,
                    ));
                }
                let left_out_audio =
                    statement_rows(&sql, &LeftOutAudioOfParams { key: key.clone() })?
                        .into_iter()
                        .map(|row| row.unread.relative_path)
                        .collect();
                let claimed_records =
                    super::claim_rows::load_claimed_records_on(&sql, &content_hash)?;
                Ok(Some(ImportPreparationRead { preparation, left_out_audio, claimed_records }))
            })
            .await
    }

    /// [`Self::load_candidate_preparation`] with the shared album of the verdict
    /// stored under the same content hash, in one snapshot.
    pub async fn load_candidate_preparation_with_shared_album(
        &self,
        content_hash: &str,
    ) -> Result<Option<(CandidatePreparationRead, Option<bae_identify::SharedAlbum>)>, DbError>
    {
        let content_hash = content_hash.to_string();
        self.store
            .read(move |sql| {
                let preparation = statement_optional(
                    &sql,
                    &PreparationOfParams { content_hash: content_hash.clone() },
                )?;
                let shared =
                    bae_store::statement_rows(&sql, &SharedAlbumOfParams { content_hash })?;
                Ok((preparation, shared))
            })
            .process(|(preparation, shared)| {
                preparation
                    .map(|row| {
                        Ok((
                            preparation_of(row.preparation)?,
                            super::shared_album_rows::shared_album_of(shared)?,
                        ))
                    })
                    .transpose()
            })
            .await
    }

    /// Write one candidate's whole state, in one transaction, if its stored
    /// revisions still match what the caller loaded.
    pub(crate) async fn save_candidate_preparation(
        &self,
        prep: CandidatePreparation,
        expected: CandidateSaveExpectation,
        extras: CandidateSaveExtras,
    ) -> Result<CandidateSaved, bae_import_base::ImportError> {
        self.store.write(move |sql| save_preparation_on(&sql, &prep, &expected, &extras)).await
    }

    /// [`Self::save_candidate_preparation`] for the verdict `run` reached:
    /// a save that lands ends that run's identification of the candidate at
    /// `candidate_key` in the same transaction, so no read sees the verdict
    /// beside the run still going, or the run ended without its verdict.
    /// Nothing lands unless that transaction reads the candidate as one
    /// identification may still answer, with the files the verdict answers,
    /// and the run's answer as one that is not refused.
    pub async fn save_run_verdict(
        &self,
        prep: CandidatePreparation,
        expected: CandidateSaveExpectation,
        extras: CandidateSaveExtras,
        candidate_key: bae_import_base::CandidateKey,
        run: bae_import_base::IdentifyRunId,
    ) -> Result<RunVerdictSaved, bae_import_base::ImportError> {
        self.store
            .write(move |sql| {
                if super::run_rows::run_refused_on(&sql, run)?
                    || !answers_on(&sql, &candidate_key, &prep)?
                {
                    return Ok(RunVerdictSaved::Superseded);
                }
                match save_preparation_on(&sql, &prep, &expected, &extras)? {
                    CandidateSaved::Landed { .. } => {
                        super::run_rows::forget_run_on(&sql, run)?;
                        let ended = super::change_identification_on(
                            &sql,
                            &candidate_key,
                            &bae_import_base::candidate_standing::IdentificationChange::AnswerEnded { run },
                        )?;
                        let (ended, copies) = (ended.own, ended.copies);
                        // The pick of a run that the candidate has moved off,
                        // by a new identification or a cancel, gets its cover
                        // and imports nothing.
                        if !ended.ended_run(run) {
                            super::pick_cover_rows::hold_pick_cover_import(&sql, &prep.content_hash)?;
                        }
                        let cover = stored_fetch_on(&sql, &prep.content_hash, &extras)?;
                        // An Import asked while the pick was read is the
                        // person's decision, which does not wait for the
                        // pictures.
                        if ended.ended_with_import_asked() {
                            super::picture_check_rows::delete_picture_check_on(
                                &sql,
                                &prep.content_hash,
                            )?;
                        }
                        // It waits on for the cover, when one is to fetch.
                        if ended.ended_with_import_asked() && cover.is_some() {
                            super::pick_cover_rows::ask_import_after_pick_cover_on(
                                &sql,
                                &prep.content_hash,
                                &candidate_key,
                            )?;
                        }
                        Ok(RunVerdictSaved::Landed(RunVerdictLanded { ended, copies, cover }))
                    }
                    CandidateSaved::Superseded => Ok(RunVerdictSaved::Superseded),
                    // A run's verdict brings a catalog's cover or keeps the
                    // one stored, which its own save checked.
                    CandidateSaved::CoverRefused(refusal) => Err(bae_import_base::ImportError::from(refusal)),
                }
            })
            .await
    }

    /// [`Self::save_run_verdict`] for the verdict of a check against the
    /// pictures, whose run no standing names: the save is superseded by the
    /// same reading of the candidate, and ends no identification. A cover
    /// still to fetch that it ends was asked no Import, which would have ended
    /// the check.
    pub(crate) async fn save_check_verdict(
        &self,
        prep: CandidatePreparation,
        expected: CandidateSaveExpectation,
        extras: CandidateSaveExtras,
        candidate_key: bae_import_base::CandidateKey,
    ) -> Result<Option<CheckVerdictLanded>, bae_import_base::ImportError> {
        self.store
            .write(move |sql| {
                if !answers_on(&sql, &candidate_key, &prep)? {
                    return Ok(None);
                }
                match save_preparation_on(&sql, &prep, &expected, &extras)? {
                    CandidateSaved::Landed { .. } => {
                        // A later run of the files admitted since the check
                        // started: the fetch starts no import.
                        super::pick_cover_rows::hold_pick_cover_import_while_identifying(
                            &sql,
                            &prep.content_hash,
                        )?;
                        let cover = stored_fetch_on(&sql, &prep.content_hash, &extras)?;
                        let to_fetch =
                            super::pick_cover_rows::load_pick_cover_on(&sql, &prep.content_hash)?
                                .filter(|pick| {
                                    matches!(pick.state, crate::PickCoverState::ToFetch { .. })
                                })
                                .map(|pick| pick.fetch_id);
                        Ok(Some(CheckVerdictLanded { cover, to_fetch }))
                    }
                    CandidateSaved::Superseded => Ok(None),
                    CandidateSaved::CoverRefused(refusal) => {
                        Err(bae_import_base::ImportError::from(refusal))
                    }
                }
            })
            .await
    }
}

#[cfg(test)]
#[path = "preparation_rows_tests.rs"]
pub mod tests;
