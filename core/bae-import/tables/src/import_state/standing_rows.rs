//! Where each candidate something is running for stands right now
//! (`import_candidate_standing`), the only place it is held. The import list,
//! the pane and the runtime stream read it; the owners of each part change it,
//! each change decided from the row inside the write that stores it. No row
//! outlives the process, so the table is emptied as the library opens.
//!
//! A row's identification is of the files it names. Each scan write that
//! removes a candidate or reads it with other files — a pass pruning what it
//! no longer finds, an entry rewritten, a folder's reading replacing its
//! releases, a sidecar taking a folder's files, a file decision, a grouping
//! or a watched folder removed — ends the identification and the typed
//! search of each candidate it changes, by key, inside itself, and keeps one
//! that waits on the queue for its new files where it can still be identified
//! ([`super::queue_rows::follow_scan_on`]), so no read sees a candidate with an
//! identification or a search of files it does not have, and a candidate
//! removed and found again starts with neither. Its import outlives it: only
//! that import's own ending ends a claim.
//!
//! The rows that wait are the identification queue, whose order, requests and
//! runs taken are in [`super::queue_rows`].
//!
//! The identification batch is held beside it (`import_identification_batch`)
//! and moved by each change to an identification in that change's own write;
//! its triggers keep the batch's count (`import_identification_count`) in the
//! same write, so the count reads one row however many folders the batch
//! holds. Its tables are `standing_rows.sql`.

use super::*;
use bae_import_base::candidate_standing::{
    IdentificationChange, IdentificationMove, IdentificationStage, QueuePlace,
    StoredIdentification, StoredImport, StoredStanding,
};
use bae_import_base::triage::TriageRuntimeFacts;
use bae_import_base::Admission;
use bae_import_base::CandidateFiles;
use bae_import_base::IdentifyRunId;
use bae_import_base::ImportPhase;
use bae_import_base::ImportStep;
use bae_import_base::PrepareStep;
use bae_import_base::SaveFailure;
use bae_store::WriteStatements as _;

/// One row's columns as SQLite holds them.
pub struct StandingColumns {
    identification: Option<String>,
    content_hash: Option<String>,
    file_edit_revision: Option<i64>,
    admission: Option<String>,
    queue_place: Option<i64>,
    identify_run: Option<i64>,
    import_asked: Option<bool>,
    save_failure_error: Option<String>,
    import_step: Option<String>,
    import_id: Option<String>,
}

impl StandingColumns {
    /// The columns of a pane's read, which
    /// [`super::fragments::Standing`] names.
    pub fn of(standing: super::fragments::Standing) -> Self {
        Self {
            identification: standing.identification,
            content_hash: standing.standing_content_hash,
            file_edit_revision: standing.standing_file_edit_revision,
            admission: standing.admission,
            queue_place: standing.queue_place,
            identify_run: standing.identify_run,
            import_asked: standing.import_asked,
            save_failure_error: standing.save_failure_error,
            import_step: standing.import_step,
            import_id: standing.import_id,
        }
    }

    /// The standing these columns hold for `key`. The table's checks hold
    /// every column a stage needs, so one missing is a row the checks let
    /// through, which is refused here as broken.
    pub fn standing(self, key: &CandidateKey) -> Result<StoredStanding, DbError> {
        let broken =
            |what: &str| DbError::unreadable(format!("import_candidate_standing of {key}"), what);
        let identification = match self.identification.as_deref() {
            None => None,
            Some(stage) => {
                let run = || {
                    self.identify_run
                        .map(|run| IdentifyRunId::of_number(run as u64))
                        .ok_or_else(|| broken("names no run"))
                };
                let error =
                    || self.save_failure_error.clone().ok_or_else(|| broken("names no failure"));
                let stage = match stage {
                    "queued" => IdentificationStage::Queued {
                        admission: admission_of(
                            self.admission
                                .as_deref()
                                .ok_or_else(|| broken("names no admission"))?,
                        )?,
                        place: QueuePlace::of_number(
                            self.queue_place
                                .ok_or_else(|| broken("names no place in the queue"))?,
                        ),
                        run: self.identify_run.map(|run| IdentifyRunId::of_number(run as u64)),
                    },
                    "running" => IdentificationStage::Running { run: run()? },
                    "finalizing" => IdentificationStage::Finalizing { run: run()? },
                    "reading_pick" => IdentificationStage::ReadingPick {
                        run: run()?,
                        import_asked: self
                            .import_asked
                            .ok_or_else(|| broken("names no import ask"))?,
                    },
                    "not_written" => IdentificationStage::Failed {
                        failure: SaveFailure::NotWritten { error: error()? },
                    },
                    "inapplicable" => IdentificationStage::Failed {
                        failure: SaveFailure::Inapplicable { error: error()? },
                    },
                    other => {
                        return Err(broken(&format!("names an unknown identification {other}")))
                    }
                };
                Some(StoredIdentification {
                    files: CandidateFiles {
                        content_hash: self.content_hash.ok_or_else(|| broken("names no files"))?,
                        file_edit_revision: self
                            .file_edit_revision
                            .ok_or_else(|| broken("names no file revision"))?
                            as u64,
                    },
                    stage,
                })
            }
        };
        let import = match (self.import_step.as_deref(), self.import_id) {
            (None, None) => None,
            (Some(step), Some(import_id)) => Some(StoredImport {
                import_id,
                step: import_step(step).map_err(|unknown| broken(&unknown))?,
            }),
            (Some(_), None) | (None, Some(_)) => {
                return Err(broken("names an import without its id, or an id without it"))
            }
        };
        Ok(StoredStanding { identification, import })
    }
}

/// The admission the `admission` column holds.
pub(super) fn admission_of(column: &str) -> Result<Admission, DbError> {
    match column {
        "automatic" => Ok(Admission::Automatic),
        "requested" => Ok(Admission::Requested),
        other => Err(DbError::unreadable("import_candidate_standing.admission", other)),
    }
}

/// The standing that a pane's read selects for `key`: what is running for the
/// candidate, or nothing when it has no standing row.
pub fn standing_of(
    standing: Option<super::fragments::Standing>,
    key: &CandidateKey,
) -> Result<StoredStanding, DbError> {
    match standing {
        None => Ok(StoredStanding { identification: None, import: None }),
        Some(standing) => StandingColumns::of(standing).standing(key),
    }
}

/// The step an import is at, as the `import_step` column holds it; what is
/// wrong with the column otherwise.
fn import_step(column: &str) -> Result<ImportStep, String> {
    match column {
        "queued" => Ok(ImportStep::Preparing(PrepareStep::Queued)),
        "validating_source_files" => Ok(ImportStep::Preparing(PrepareStep::ValidatingSourceFiles)),
        "reading_files" => Ok(ImportStep::Running(ImportPhase::ReadingFiles)),
        "measuring_loudness" => Ok(ImportStep::Running(ImportPhase::MeasuringLoudness)),
        "finalizing" => Ok(ImportStep::Running(ImportPhase::Finalizing)),
        other => Err(format!("names an unknown import step {other}")),
    }
}

/// `step` as the `import_step` column holds it.
fn import_step_column(step: ImportStep) -> &'static str {
    match step {
        ImportStep::Preparing(PrepareStep::Queued) => "queued",
        ImportStep::Preparing(PrepareStep::ValidatingSourceFiles) => "validating_source_files",
        ImportStep::Running(ImportPhase::ReadingFiles) => "reading_files",
        ImportStep::Running(ImportPhase::MeasuringLoudness) => "measuring_loudness",
        ImportStep::Running(ImportPhase::Finalizing) => "finalizing",
    }
}

/// The columns of a standing that say what is running for its candidate, as
/// SQLite holds them: all `NULL` for a candidate with no standing.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct RuntimeFactColumns {
    identification: Option<String>,
    import_asked: Option<bool>,
    save_failure_error: Option<String>,
    import_step: Option<String>,
}

impl RuntimeFactColumns {
    pub fn new(
        identification: Option<String>,
        import_asked: Option<bool>,
        save_failure_error: Option<String>,
        import_step: Option<String>,
    ) -> Self {
        Self { identification, import_asked, save_failure_error, import_step }
    }

    /// What these columns say is running for `key`'s candidate.
    pub fn facts(&self, key: &CandidateKey) -> Result<TriageRuntimeFacts, DbError> {
        use bae_import_base::IdentificationStatus as S;
        let broken =
            |what: &str| DbError::unreadable(format!("import_candidate_standing of {key}"), what);
        let error = || self.save_failure_error.clone().ok_or_else(|| broken("names no failure"));
        Ok(TriageRuntimeFacts {
            identification: match self.identification.as_deref() {
                None => None,
                Some("queued") => Some(S::Queued),
                Some("running") => Some(S::Running),
                Some("finalizing") => Some(S::Finalizing),
                Some("reading_pick") => Some(S::ReadingPick {
                    import_asked: self.import_asked.ok_or_else(|| broken("names no import ask"))?,
                }),
                Some("not_written") => Some(S::FinalizationFailed {
                    failure: SaveFailure::NotWritten { error: error()? },
                }),
                Some("inapplicable") => Some(S::FinalizationFailed {
                    failure: SaveFailure::Inapplicable { error: error()? },
                }),
                Some(other) => {
                    return Err(broken(&format!("names an unknown identification {other}")))
                }
            },
            import: self
                .import_step
                .as_deref()
                .map(import_step)
                .transpose()
                .map_err(|unknown| broken(&unknown))?,
        })
    }
}

// Where the candidate `candidate_key` stands.
coven::read!(
    CandidateStanding(candidate_key: CandidateKey),
    r#"
    SELECT standing.*
    FROM @crate::import_state::fragments::Standing(
        keys: (SELECT :candidate_key AS candidate_key)) AS standing
"#
);

/// Where `candidate_key` stands, as its row says, inside a write or outside
/// one; nothing running when it has no row.
pub fn load_standing_on(
    sql: &impl bae_store::ReadStatements,
    candidate_key: &CandidateKey,
) -> Result<StoredStanding, DbError> {
    let stored = CandidateStandingParams { candidate_key: candidate_key.clone() };
    standing_of(bae_store::statement_optional(sql, &stored)?.map(|row| row.standing), candidate_key)
}

// The import's progress as it stands, for tests.
#[cfg(any(test, feature = "test-utils"))]
coven::read!(
    ImportProgressNow { identified: u32, admitted: u32, imports_in_flight: u32 },
    r#"
    SELECT progress.identified, progress.admitted, progress.imports_in_flight
    FROM @crate::import_state::row_fragments::ImportProgress AS progress
"#
);

coven::write!(
    JoinIdentificationBatch(candidate_key: &'p bae_import_base::CandidateKey),
    r#"
    INSERT INTO import_identification_batch (candidate_key, ended) VALUES (:candidate_key, 0)
    ON CONFLICT (candidate_key) DO UPDATE SET ended = 0
"#
);

coven::write!(
    EndBatchIdentification(candidate_key: &'p bae_import_base::CandidateKey),
    r#"
    UPDATE import_identification_batch SET ended = 1 WHERE candidate_key = :candidate_key
"#
);

coven::write!(
    ClearIdentificationBatch,
    r#"
    DELETE FROM import_identification_batch
"#
);

/// Move the identification count by what one change did to `candidate_key`:
/// a candidate whose identification starts (an admission with none in
/// flight) joins the batch, or rejoins it when its last one ended; an ending
/// counts as ended; and the batch is over once every identification it
/// admitted has ended. The batch's count follows its rows by their triggers.
fn count_on(
    sql: &WriteContext<'_>,
    candidate_key: &CandidateKey,
    moved: &IdentificationMove,
) -> Result<(), DbError> {
    let in_flight = |stored: Option<&StoredIdentification>| {
        stored.is_some_and(|stored| stored.stage.in_flight())
    };
    match (in_flight(moved.before.as_ref()), in_flight(moved.after.as_ref())) {
        (false, true) => {
            sql.run(&JoinIdentificationBatchParams { candidate_key })?;
        }
        (true, false) => {
            let counted = sql.run(&EndBatchIdentificationParams { candidate_key })?;
            // Every identification in flight joined the batch as it started.
            if counted == 0 {
                return Err(DbError::unreadable(
                    format!("import_identification_batch as {candidate_key}'s identification ends"),
                    "no row of it",
                ));
            }
            let over = bae_store::statement_row(sql, &IdentificationBatchOverParams {})?.over;
            if over {
                sql.run(&ClearIdentificationBatchParams {})?;
            }
        }
        (false, false) | (true, true) => {}
    }
    Ok(())
}

// Whether every identification the batch admitted has ended.
coven::read!(
    IdentificationBatchOver { over: bool },
    r#"
    SELECT count.ended = count.admitted AS over
    FROM import_identification_count AS count
    WHERE count.singleton = 1
"#
);

coven::write!(
    DeleteStanding(candidate_key: &'p bae_import_base::CandidateKey),
    r#"
    DELETE FROM import_candidate_standing WHERE candidate_key = :candidate_key
"#
);

coven::write!(
    UpsertStanding(
        candidate_key: &'p bae_import_base::CandidateKey,
        identification: Option<&'static str>,
        content_hash: Option<&'p str>,
        file_edit_revision: Option<i64>,
        admission: Option<&'static str>,
        queue_place: Option<i64>,
        identify_run: Option<i64>,
        import_asked: Option<bool>,
        save_failure_error: Option<&'p str>,
        import_step: Option<&'static str>,
        import_id: Option<&'p str>,
    ),
    r#"
    INSERT INTO import_candidate_standing
        (candidate_key, identification, content_hash, file_edit_revision, admission,
        queue_place, identify_run, import_asked, save_failure_error, import_step, import_id)
    VALUES (:candidate_key, :identification, :content_hash, :file_edit_revision, :admission,
        :queue_place, :identify_run, :import_asked, :save_failure_error, :import_step, :import_id)
    ON CONFLICT (candidate_key) DO UPDATE SET
        identification = excluded.identification, content_hash = excluded.content_hash,
        file_edit_revision = excluded.file_edit_revision, admission = excluded.admission,
        queue_place = excluded.queue_place, identify_run = excluded.identify_run,
        import_asked = excluded.import_asked,
        save_failure_error = excluded.save_failure_error, import_step = excluded.import_step,
        import_id = excluded.import_id
"#
);

coven::write!(
    ClearStandings,
    r#"
    DELETE FROM import_candidate_standing
"#
);

/// Store `standing` as `candidate_key`'s row, or remove the row when nothing
/// is running for it.
fn write_on(
    sql: &WriteContext<'_>,
    candidate_key: &CandidateKey,
    standing: &StoredStanding,
) -> Result<(), DbError> {
    if standing == &StoredStanding::default() {
        sql.run(&DeleteStandingParams { candidate_key })?;
        return Ok(());
    }
    let mut identification = None;
    let mut content_hash = None;
    let mut file_edit_revision = None;
    let mut admission = None;
    let mut queue_place = None;
    let mut identify_run = None;
    let mut import_asked = None;
    let mut save_failure_error = None;
    if let Some(stored) = &standing.identification {
        content_hash = Some(stored.files.content_hash.as_str());
        file_edit_revision =
            Some(to_i64(stored.files.file_edit_revision, "a standing's file edit revision")?);
        identify_run =
            stored.stage.run().map(|run| to_i64(run.number(), "a standing's run")).transpose()?;
        identification = Some(match &stored.stage {
            IdentificationStage::Queued { admission: queued, place, run: _ } => {
                queue_place = Some(place.number());
                admission = Some(match queued {
                    Admission::Automatic => "automatic",
                    Admission::Requested => "requested",
                });
                "queued"
            }
            IdentificationStage::Running { .. } => "running",
            IdentificationStage::Finalizing { .. } => "finalizing",
            IdentificationStage::ReadingPick { import_asked: asked, .. } => {
                import_asked = Some(*asked);
                "reading_pick"
            }
            IdentificationStage::Failed { failure } => {
                save_failure_error = Some(failure.error());
                match failure {
                    SaveFailure::NotWritten { .. } => "not_written",
                    SaveFailure::Inapplicable { .. } => "inapplicable",
                }
            }
        });
    }
    let (import_step, import_id) = match &standing.import {
        None => (None, None),
        Some(stored) => (Some(import_step_column(stored.step)), Some(stored.import_id.as_str())),
    };
    sql.run(&UpsertStandingParams {
        candidate_key,
        identification,
        content_hash,
        file_edit_revision,
        admission,
        queue_place,
        identify_run,
        import_asked,
        save_failure_error,
        import_step,
        import_id,
    })?;
    Ok(())
}

/// Store a standing for `candidate_key` that says `facts` are running for
/// it, for a test of what those facts offer: the files and the run it names
/// stand for any.
#[cfg(any(test, feature = "test-utils"))]
pub fn plant_facts_on(
    sql: &WriteContext<'_>,
    candidate_key: &CandidateKey,
    facts: &TriageRuntimeFacts,
) -> Result<(), DbError> {
    use bae_import_base::IdentificationStatus as S;
    let run = IdentifyRunId::of_number(1);
    let identification = facts.identification.as_ref().map(|status| StoredIdentification {
        files: CandidateFiles { content_hash: "planted".to_string(), file_edit_revision: 0 },
        stage: match status {
            S::Queued => IdentificationStage::Queued {
                admission: Admission::Requested,
                place: QueuePlace::of_number(1),
                run: None,
            },
            S::Running => IdentificationStage::Running { run },
            S::Finalizing => IdentificationStage::Finalizing { run },
            S::ReadingPick { import_asked } => {
                IdentificationStage::ReadingPick { run, import_asked: *import_asked }
            }
            S::FinalizationFailed { failure } => {
                IdentificationStage::Failed { failure: failure.clone() }
            }
        },
    });
    let import = facts.import.map(|step| StoredImport { import_id: "planted".to_string(), step });
    write_on(sql, candidate_key, &StoredStanding { identification, import })
}

/// What one change did: to its candidate's identification, and to those of
/// the candidates that waited for the answer of the run it ended.
#[derive(Debug, Clone, PartialEq)]
pub struct IdentificationMoves {
    pub own: IdentificationMove,
    pub copies: Vec<CandidateKey>,
}

/// Apply `change` to `candidate_key`'s identification as stored, inside the
/// caller's write, with what it does to the candidates that waited for the
/// answer of the run it ended.
pub fn change_identification_on(
    sql: &WriteContext<'_>,
    candidate_key: &CandidateKey,
    change: &IdentificationChange,
) -> Result<IdentificationMoves, DbError> {
    let own = change_own_identification_on(sql, candidate_key, change)?;
    let copies = super::queue_rows::follow_run_s_end_on(sql, candidate_key, change, &own)?;
    Ok(IdentificationMoves { own, copies })
}

/// [`change_identification_on`] for the candidate alone.
pub(super) fn change_own_identification_on(
    sql: &WriteContext<'_>,
    candidate_key: &CandidateKey,
    change: &IdentificationChange,
) -> Result<IdentificationMove, DbError> {
    // A new identification of the files keeps the pick they have, and its
    // cover's fetch, which now starts no import: only the new run's answer
    // does.
    if let IdentificationChange::Admit { files, .. } = change {
        super::pick_cover_rows::hold_pick_cover_import(sql, &files.content_hash)?;
    }
    // A decision that ends the candidate's identification ends the check its
    // answer is owed too, and refuses the answer of each run that started.
    if let IdentificationChange::Ended = change {
        super::picture_check_rows::delete_picture_check_of_candidate_on(sql, candidate_key)?;
        super::run_rows::refuse_runs_of_on(sql, candidate_key)?;
    }
    let mut standing = load_standing_on(sql, candidate_key)?;
    let before = standing.identification.take();
    let after = change.applied(before.as_ref());
    let moved = IdentificationMove { before, after };
    if moved.after != moved.before {
        standing.identification = moved.after.clone();
        write_on(sql, candidate_key, &standing)?;
        count_on(sql, candidate_key, &moved)?;
    }
    Ok(moved)
}

coven::read!(
    StandingKeysOfFiles(content_hash: &'p str) { candidate_key: CandidateKey },
    r#"
    SELECT candidate_key FROM import_candidate_standing WHERE content_hash = :content_hash
"#
);

/// End the identification of each candidate that has the files
/// `content_hash`, and refuse the answer of each run of them, inside the write
/// of a person's decision at `candidate_key` about what those files are: the
/// draft and link that the write stores are stored for the files.
pub(super) fn end_identification_of_files_on(
    sql: &WriteContext<'_>,
    candidate_key: &CandidateKey,
    content_hash: &str,
) -> Result<(), DbError> {
    super::run_rows::refuse_runs_of_files_on(sql, content_hash)?;
    let identified = bae_store::statement_rows(sql, &StandingKeysOfFilesParams { content_hash })?;
    // The candidate the decision is made at, whether or not a standing names
    // these files for it.
    change_identification_on(sql, candidate_key, &IdentificationChange::Ended)?;
    for row in identified {
        if row.candidate_key != *candidate_key {
            change_identification_on(sql, &row.candidate_key, &IdentificationChange::Ended)?;
        }
    }
    Ok(())
}

/// Claim `candidate_key` for `import_id`, queued. `false`, changing nothing,
/// when an import already owns it: one import of a candidate at a time.
fn claim_import_on(
    sql: &WriteContext<'_>,
    candidate_key: &CandidateKey,
    import_id: &str,
) -> Result<bool, DbError> {
    let mut standing = load_standing_on(sql, candidate_key)?;
    if standing.import.is_some() {
        return Ok(false);
    }
    standing.import = Some(StoredImport {
        import_id: import_id.to_string(),
        step: ImportStep::Preparing(PrepareStep::Queued),
    });
    write_on(sql, candidate_key, &standing)?;
    super::pick_cover_rows::delete_pick_cover_to_fetch_of_candidate(sql, candidate_key)?;
    Ok(true)
}

/// The step the import `import_id` that owns `candidate_key` is at now, or
/// its end with `None`, inside the caller's write; whether it moved. Only the
/// import holding a claim moves or ends it, so it moves nothing when that
/// import does not own the candidate.
pub fn move_import_on(
    sql: &WriteContext<'_>,
    candidate_key: &CandidateKey,
    import_id: &str,
    next: Option<ImportStep>,
) -> Result<bool, DbError> {
    let mut standing = load_standing_on(sql, candidate_key)?;
    if standing.import.as_ref().is_none_or(|import| import.import_id != import_id) {
        return Ok(false);
    }
    standing.import = next.map(|step| StoredImport { import_id: import_id.to_string(), step });
    write_on(sql, candidate_key, &standing)?;
    Ok(true)
}

/// What a test's claim of a candidate for an import did.
#[cfg(any(test, feature = "test-utils"))]
#[derive(Debug, Clone, PartialEq)]
pub enum ImportClaim {
    /// The import owns the candidate, and the identification change the
    /// claim made with it, when it was asked to make one, did this.
    Claimed { identification: Option<IdentificationMove> },
    /// Another import owns it; nothing changed.
    Refused,
}

impl ImportTables {
    /// Remove every candidate's standing, every run's published state and
    /// every typed search: what the library opens with, since nothing they
    /// describe outlives the process that wrote it.
    pub async fn clear_candidate_standings(&self) -> Result<(), DbError> {
        self.store
            .call(|sql| {
                sql.run(&ClearStandingsParams {})?;
                sql.run(&ClearIdentificationBatchParams {})?;
                super::run_rows::delete_every_run_on(sql)?;
                super::search_rows::delete_every_search_on(sql)?;
                Ok(())
            })
            .await
    }

    /// Where `candidate_key` stands, for a test.
    #[cfg(any(test, feature = "test-utils"))]
    pub async fn load_candidate_standing(
        &self,
        candidate_key: &CandidateKey,
    ) -> Result<StoredStanding, DbError> {
        let candidate_key = candidate_key.clone();
        self.store.read(move |sql| load_standing_on(&sql, &candidate_key)).await
    }

    /// How many identifications of the batch have ended, how many it holds
    /// and how many imports are in flight, for a test; the live read carries
    /// them to everyone else.
    #[cfg(any(test, feature = "test-utils"))]
    pub async fn load_import_progress(&self) -> Result<(u32, u32, u32), DbError> {
        let row = self.store.read_row(ImportProgressNowParams {}).await?;
        Ok((row.identified, row.admitted, row.imports_in_flight))
    }

    /// How many identifications of the batch have ended, how many it holds
    /// and how many imports are in flight, live, for tests.
    #[cfg(any(test, feature = "test-utils"))]
    pub fn subscribe_import_progress(
        &self,
    ) -> coven::LiveQuery<(u32, u32, u32), bae_store::DbError> {
        self.store
            .subscribe_row(ImportProgressNowParams {})
            .process(|row| Ok((row.identified, row.admitted, row.imports_in_flight)))
    }

    /// Apply each change to its candidate's identification, in one write.
    pub async fn change_candidate_identifications(
        &self,
        changes: Vec<(CandidateKey, IdentificationChange)>,
    ) -> Result<Vec<(CandidateKey, IdentificationMoves)>, DbError> {
        self.store
            .call(move |sql| {
                changes
                    .into_iter()
                    .map(|(key, change)| {
                        let moved = change_identification_on(sql, &key, &change)?;
                        Ok((key, moved))
                    })
                    .collect()
            })
            .await
    }

    /// Record that the answer of `run` did not land for `key` and for the
    /// candidates that waited for it, with `failure`. A candidate put on the
    /// queue again since keeps its wait. Returns the keys it may have moved, or
    /// `None`, having changed nothing, when the run's answer is refused.
    pub async fn record_answer_failure(
        &self,
        run: IdentifyRunId,
        key: CandidateKey,
        files: CandidateFiles,
        failure: SaveFailure,
    ) -> Result<Option<Vec<CandidateKey>>, DbError> {
        self.store
            .call(move |sql| {
                if super::run_rows::run_refused_on(sql, run)? {
                    return Ok(None);
                }
                let failed = IdentificationChange::AnswerFailed { files, run, failure };
                let mut moved = change_identification_on(sql, &key, &failed)?.copies;
                moved.push(key);
                Ok(Some(moved))
            })
            .await
    }

    /// Claim `candidate_key` for `import_id` whatever the scan holds at it,
    /// for a test, and, when the claim lands, make `identification` to the
    /// candidate's identification in the same write.
    #[cfg(any(test, feature = "test-utils"))]
    pub async fn claim_candidate_import(
        &self,
        candidate_key: &CandidateKey,
        import_id: &str,
        identification: Option<IdentificationChange>,
    ) -> Result<ImportClaim, DbError> {
        let candidate_key = candidate_key.clone();
        let import_id = import_id.to_string();
        self.store
            .call(move |sql| {
                if !claim_import_on(sql, &candidate_key, &import_id)? {
                    return Ok(ImportClaim::Refused);
                }
                let identification = identification
                    .map(|change| change_identification_on(sql, &candidate_key, &change))
                    .transpose()?
                    .map(|moves| moves.own);
                Ok(ImportClaim::Claimed { identification })
            })
            .await
    }

    /// Claim the scanned candidate at `candidate_key`, prepared from the
    /// files `files` names, for `import_id`, ending its identification in
    /// the same write. The write reads the candidate's entry and standing
    /// itself, and is refused unless the scan lists it with those files and
    /// it may still be edited — and, with `refuse_identifying`, while it is
    /// being identified.
    pub async fn claim_scanned_candidate_import(
        &self,
        candidate_key: &CandidateKey,
        files: &bae_import_base::CandidateFiles,
        import_id: &str,
        refuse_identifying: bool,
    ) -> Result<(), bae_import_base::ImportError> {
        let candidate_key = candidate_key.clone();
        let files = files.clone();
        let import_id = import_id.to_string();
        self.store
            .write(move |sql| {
                let sql = &sql;
                let entry = crate::release_groupings::require_editable_files_on(
                    sql,
                    &candidate_key,
                    &files.content_hash,
                    files.file_edit_revision,
                )?;
                if refuse_identifying && entry.runtime.identifying() {
                    return Err(bae_import_base::ImportError::CandidateBeingIdentified);
                }
                // The standing the gate just read, in this write, holds no
                // import.
                assert!(
                    claim_import_on(sql, &candidate_key, &import_id)?,
                    "the unclaimed candidate {candidate_key} refused a claim"
                );
                change_identification_on(sql, &candidate_key, &IdentificationChange::Ended)?;
                Ok(())
            })
            .await
    }

    /// The step the import `import_id` that owns `candidate_key` is at now,
    /// or its end with `None`.
    pub async fn move_candidate_import(
        &self,
        candidate_key: &CandidateKey,
        import_id: &str,
        next: Option<ImportStep>,
    ) -> Result<(), bae_import_base::ImportError> {
        let candidate_key = candidate_key.clone();
        let import_id = import_id.to_string();
        let moved = {
            let (candidate_key, import_id) = (candidate_key.clone(), import_id.clone());
            self.store
                .call(move |sql| move_import_on(sql, &candidate_key, &import_id, next))
                .await?
        };
        match moved {
            true => Ok(()),
            false => Err(CandidateStateRefusal::NotOwner { import_id, candidate_key }.into()),
        }
    }
}

/// A column of a candidate's standing a planted write failure keys on.
#[cfg(any(test, feature = "test-utils"))]
#[derive(Debug, Clone, Copy)]
pub enum StandingColumn {
    Identification,
    ImportStep,
}

#[cfg(any(test, feature = "test-utils"))]
impl StandingColumn {
    pub fn name(self) -> &'static str {
        match self {
            Self::Identification => "identification",
            Self::ImportStep => "import_step",
        }
    }
}

#[cfg(any(test, feature = "test-utils"))]
impl ImportTables {
    /// Plant damage for a test: every write of a candidate's standing, in
    /// the library under `directory`, that stores `value` in `column` (an
    /// insert or update whose new row holds it) fails, as a full disk fails
    /// it.
    pub async fn fail_standing_writes_storing_for_test(
        directory: &std::path::Path,
        column: StandingColumn,
        value: &str,
    ) {
        Self::fail_standing_writes_for_test(directory, column, value, "NEW", ["INSERT", "UPDATE"])
            .await;
    }

    /// Plant damage for a test: every write of a candidate's standing, in
    /// the library under `directory`, that leaves `value` in `column` (a
    /// delete or update of a row that held it) fails, as a full disk fails
    /// it.
    pub async fn fail_standing_writes_leaving_for_test(
        directory: &std::path::Path,
        column: StandingColumn,
        value: &str,
    ) {
        Self::fail_standing_writes_for_test(directory, column, value, "OLD", ["DELETE", "UPDATE"])
            .await;
    }

    /// Undo [`Self::fail_standing_writes_storing_for_test`] of the same
    /// `column` and `value`, as a disk that has room again.
    pub async fn allow_standing_writes_storing_for_test(
        directory: &std::path::Path,
        column: StandingColumn,
        value: &str,
    ) {
        let column = column.name();
        let repair = ["INSERT", "UPDATE"].map(|statement| {
            format!("DROP TRIGGER fail_standing_{statement}_NEW_{column}_{value};")
        });
        let (directory, repair) = (directory.to_path_buf(), repair.concat());
        bae_util::test_spawn::on_blocking_pool(move || {
            bae_store::test_fixtures::planted_damage::plant_in_library_file(
                &directory,
                "import_candidate_standing",
                &repair,
            )
        })
        .await;
    }

    pub async fn fail_standing_writes_for_test(
        directory: &std::path::Path,
        column: StandingColumn,
        value: &str,
        row: &str,
        statements: [&str; 2],
    ) {
        let column = column.name();
        let triggers: String = statements
            .iter()
            .map(|statement| {
                format!(
                    "CREATE TRIGGER fail_standing_{statement}_{row}_{column}_{value} \
                     BEFORE {statement} ON import_candidate_standing \
                     WHEN {row}.{column} = '{value}' \
                     BEGIN SELECT RAISE(ABORT, 'the disk is full'); END;"
                )
            })
            .collect();
        let directory = directory.to_path_buf();
        bae_util::test_spawn::on_blocking_pool(move || {
            bae_store::test_fixtures::planted_damage::plant_in_library_file(
                &directory,
                "import_candidate_standing",
                &triggers,
            )
        })
        .await;
    }
}

// Where every candidate something is running for stands.
#[cfg(any(test, feature = "test-utils"))]
coven::read!(
    EveryStanding { key: bae_import_base::CandidateKey },
    r#"
    SELECT standing.standing_key AS key, standing.*
    FROM @crate::import_state::fragments::Standing(
        keys: (SELECT every.candidate_key FROM import_candidate_standing AS every)) AS standing
"#
);

#[cfg(any(test, feature = "test-utils"))]
/// Where every candidate something is running for stands, by key. A key with
/// no entry has nothing running.
fn standings_of(
    rows: Vec<EveryStandingRow>,
) -> Result<HashMap<CandidateKey, StoredStanding>, DbError> {
    rows.into_iter()
        .map(|row| {
            let key = row.key;
            let standing = StandingColumns::of(row.standing).standing(&key)?;
            Ok((key, standing))
        })
        .collect()
}

#[cfg(any(test, feature = "test-utils"))]
impl ImportTables {
    /// Where every candidate something is running for stands, by key, for a
    /// test.
    pub async fn load_candidate_standings(
        &self,
    ) -> Result<HashMap<CandidateKey, StoredStanding>, DbError> {
        standings_of(self.store.read_rows(EveryStandingParams {}).await?)
    }

    /// Follows every candidate's standing, so a test waits for the write that
    /// changes a standing instead of reading the table again until the change
    /// appears.
    pub fn subscribe_candidate_facts(
        &self,
    ) -> coven::LiveQuery<HashMap<CandidateKey, TriageRuntimeFacts>, bae_store::DbError> {
        self.store.subscribe(EveryStandingParams {}).process(|rows| {
            let standings = standings_of(rows)?;
            Ok(standings.into_iter().map(|(key, standing)| (key, standing.facts())).collect())
        })
    }
}

#[cfg(test)]
#[path = "standing_rows_tests.rs"]
pub mod tests;
