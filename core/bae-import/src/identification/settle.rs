//! Turning one run's terminal answer into a stored row: the documents of the
//! pressing it matched, the draft they project into, and the write.

use super::*;

/// What became of one run's answer.
#[derive(Debug)]
pub(super) enum Settled {
    /// The row landed.
    Stored {
        /// Whether the verdict picked its release unattended, which
        /// automatic import takes.
        picked_unattended: bool,
        /// Whether a person asked for the candidate to be imported while the
        /// release was read.
        import_asked: bool,
        /// The pick's cover, still to fetch: the import waits for it.
        cover: Option<crate::pick_cover_fetches::RunningPickCover>,
        /// The answer was reached without the folder's pictures and is to be
        /// checked against them: the check decides the automatic import.
        check_owed: bool,
    },
    /// The write ran and refused the answer: the candidate can no longer be
    /// answered, or its files are not the ones the run read.
    Refused,
    /// The write ran and did not land.
    WriteFailed { error: String },
    /// The run's answer is refused, as after a combine or a separation
    /// replaced its release, or a person's Import: nothing of it is stored,
    /// and whatever stopped the settle is no failure.
    RunEnded,
    /// No write was asked for.
    NoWrite(NoWrite),
}

/// Why no write was asked for an answer.
#[derive(Debug)]
pub(super) enum NoWrite {
    /// The answer was given up.
    Abandoned,
    /// What the row is made from, the run's signals or the folder's draft, is
    /// not stored.
    Missing { error: String },
    /// The answer could not be turned into a row.
    Unwritable { error: String },
    /// The release the verdict picks could not be read into the folder's
    /// draft, which another run would fail the same way.
    Inapplicable { error: String },
}

impl Settled {
    /// The failure that the identification of the answer's job stands on,
    /// where the answer did not land.
    pub(super) fn save_failure(&self) -> Option<crate::SaveFailure> {
        match self {
            Self::WriteFailed { error }
            | Self::NoWrite(NoWrite::Missing { error } | NoWrite::Unwritable { error }) => {
                Some(crate::SaveFailure::NotWritten { error: error.clone() })
            }
            Self::NoWrite(NoWrite::Inapplicable { error }) => {
                Some(crate::SaveFailure::Inapplicable { error: error.clone() })
            }
            Self::Stored { .. }
            | Self::Refused
            | Self::RunEnded
            | Self::NoWrite(NoWrite::Abandoned) => None,
        }
    }
}

/// What became of the answer of a check against a folder's pictures.
#[derive(Debug)]
pub(super) enum CheckSettled {
    /// The row landed.
    Stored {
        /// Whether the verdict picked its release unattended.
        picked_unattended: bool,
        /// The pick's cover, for the queue to fetch.
        cover: Option<crate::pick_cover_fetches::RunningPickCover>,
        /// Whether a fetch of the candidate's cover is under way, whose end
        /// decides the automatic import.
        cover_under_way: bool,
    },
    /// The write ran and refused the answer: the check is owed no more, or the
    /// candidate can no longer be answered as these files.
    Refused,
    /// The answer was given up with no write asked for.
    Abandoned,
    /// bae failed, as the candidate's identification shows it.
    Failed(crate::SaveFailure),
}

/// The run whose answer is settled, and the job that it answers.
pub(super) struct AnsweredRun {
    /// The identity of the job.
    pub(super) identity: CandidateFiles,
    pub(super) representative_key: crate::CandidateKey,
    pub(super) run: IdentifyRunId,
}

enum SettledLead {
    NoExternalRelease,
    ExternalRelease {
        link: bae_identify::PressingLink,
        release: bae_catalogs::source_release::SourceRelease,
        partners: Vec<bae_catalogs::source_release::SourceRelease>,
        /// The primary and the partners as their read stores them, which the
        /// verdict's write stores beside the link naming them.
        stored: Vec<bae_catalogs::source_release::SourceRelease>,
        /// The year the draft's pressing takes where the release states none.
        pressing_year: Option<i32>,
    },
}

/// One settle of an answer, as its failure names it.
pub(super) const SETTLE_ANSWER: &str = "settle an identification answer";

/// One settle of a check's answer, as its failure names it.
pub(super) const SETTLE_CHECK: &str = "settle a check against a folder's pictures";

/// What `settle` says became of a run's answer. A settle that panics is
/// reported, and fails the job's identification as a write that did not land
/// does.
pub(super) async fn settled_or_failed(
    context: &Context,
    settle: impl std::future::Future<Output = Settled>,
) -> Settled {
    bae_util::task_failure::caught(SETTLE_ANSWER, settle).await.unwrap_or_else(|failed| {
        Settled::WriteFailed { error: context.diagnostics.panicked(failed).to_string() }
    })
}

/// Settle one run's terminal answer and say what became of it, ending the
/// runtime's pending save for an answer that never reached a write.
pub(super) async fn settle_answer(
    context: &Context,
    candidate: &FolderCandidate,
    run: IdentifyRunId,
    state: IdentifyState,
    token: &CancellationToken,
) -> Settled {
    let representative_key = candidate.key();
    let settled = settle_verdict(context, candidate, run, state, token).await;
    match &settled {
        // A stored answer was not refused: its write checks.
        Settled::Stored { .. } | Settled::RunEnded => settled,
        // A write that ran ended its own pending save.
        Settled::Refused | Settled::WriteFailed { .. } => {
            unless_run_ended(context, &representative_key, run, settled).await
        }
        Settled::NoWrite(NoWrite::Abandoned) => {
            super::queue::record(
                context,
                "End the identification of an answer that was given up",
                Some(&representative_key),
                context.import.end_identification_answer(&representative_key, run).await,
            );
            unless_run_ended(context, &representative_key, run, settled).await
        }
        Settled::NoWrite(
            NoWrite::Missing { .. } | NoWrite::Unwritable { .. } | NoWrite::Inapplicable { .. },
        ) => {
            let files = CandidateFiles::of(candidate);
            let failure = settled.save_failure().expect("no row was made of the answer");
            // The write of the failure is what finds the run ended.
            let written =
                context.import.fail_identification(&representative_key, run, &files, failure).await;
            match written {
                Ok(true) => settled,
                Ok(false) => run_ended(&representative_key, settled),
                Err(error) => {
                    super::queue::record(
                        context,
                        "Record that a representative candidate's answer could not be written",
                        Some(&representative_key),
                        Err(error),
                    );
                    settled
                }
            }
        }
    }
}

/// [`Settled::RunEnded`] in place of `settled`, whose answer is refused: a
/// combine or a separation replaced the run's release, or a person asked to
/// import it, so whatever stopped the settle is no failure and logs no error. What it was is logged all the
/// same, an error of the store's or of bae's own as a warning.
pub(super) fn run_ended(key: &crate::CandidateKey, settled: Settled) -> Settled {
    match settled {
        Settled::WriteFailed { error } | Settled::NoWrite(NoWrite::Unwritable { error }) => {
            warn!("identification: {key}'s run ended; its answer could not be written: {error}")
        }
        settled => info!("identification: {key}'s run ended, so nothing is stored: {settled:?}"),
    }
    Settled::RunEnded
}

/// `settled`, or [`run_ended`] when the answer of `run` is refused.
async fn unless_run_ended(
    context: &Context,
    key: &crate::CandidateKey,
    run: IdentifyRunId,
    settled: Settled,
) -> Settled {
    match context.import.identification_answer_refused(run).await {
        Ok(true) => run_ended(key, settled),
        Ok(false) => settled,
        Err(error) => {
            super::queue::record(
                context,
                "Read whether an identification run's answer is refused",
                Some(key),
                Err(error),
            );
            settled
        }
    }
}

/// Turn one candidate's terminal state into a write, or say why none ran.
async fn settle_verdict(
    context: &Context,
    candidate: &FolderCandidate,
    run: IdentifyRunId,
    state: IdentifyState,
    token: &CancellationToken,
) -> Settled {
    let pictures =
        if state.pictures_unread() { AnswerPictures::Unread } else { AnswerPictures::Read };
    // What comes before the write reads the store and writes nothing. A
    // cancel ends the settle there, as `save` ends one that reaches its write
    // cancelled.
    let read = token.run_until_cancelled(verdict_to_save(context, candidate, run, state)).await;
    let VerdictToSave { verdict, signals, pick, releases } = match read {
        None => return Settled::NoWrite(NoWrite::Abandoned),
        Some(Err(reason)) => return Settled::NoWrite(reason),
        Some(Ok(to_save)) => to_save,
    };
    save(context, token, run, candidate, &verdict, pictures, signals, pick, releases).await
}

/// Settle the answer of `run`, the check `check_id` of `candidate`'s stored
/// answer against its pictures, and delete what the run published. A check is
/// no identification, so nothing here moves where the candidate stands.
pub(super) async fn settle_check(
    context: &Context,
    candidate: &FolderCandidate,
    run: IdentifyRunId,
    check_id: String,
    state: IdentifyState,
    token: &CancellationToken,
) -> CheckSettled {
    let settled = bae_util::task_failure::caught(
        SETTLE_CHECK,
        save_check(context, candidate, run, check_id, state, token),
    )
    .await
    .unwrap_or_else(|failed| {
        CheckSettled::Failed(crate::SaveFailure::NotWritten {
            error: context.diagnostics.panicked(failed).to_string(),
        })
    });
    let key = candidate.key();
    super::queue::record(
        context,
        "Delete what a check against a folder's pictures published",
        Some(&key),
        context.tables.delete_run(&key, run).await.map_err(Into::into),
    );
    settled
}

async fn save_check(
    context: &Context,
    candidate: &FolderCandidate,
    run: IdentifyRunId,
    check_id: String,
    state: IdentifyState,
    token: &CancellationToken,
) -> CheckSettled {
    // bae broke, so there is no answer: the stored one stays, still to check.
    if let IdentifyState::Error { failure, .. } = &state {
        return CheckSettled::Failed(crate::SaveFailure::NotWritten {
            error: failure.detail.clone(),
        });
    }
    let read = token.run_until_cancelled(verdict_to_save(context, candidate, run, state)).await;
    let VerdictToSave { verdict, signals, pick, releases } = match read {
        None | Some(Err(NoWrite::Abandoned)) => return CheckSettled::Abandoned,
        Some(Err(NoWrite::Missing { error } | NoWrite::Unwritable { error })) => {
            return CheckSettled::Failed(crate::SaveFailure::NotWritten { error })
        }
        Some(Err(NoWrite::Inapplicable { error })) => {
            return CheckSettled::Failed(crate::SaveFailure::Inapplicable { error })
        }
        Some(Ok(to_save)) => to_save,
    };
    if token.is_cancelled() {
        return CheckSettled::Abandoned;
    }
    let picked_unattended = pick.is_some();
    let row = NewImportCandidateVerdict {
        content_hash: candidate.files.content_hash(),
        file_edit_revision: candidate.file_edit_revision,
        candidate_key: candidate.key(),
        verdict,
        signals,
        pick,
        releases,
        pictures: AnswerPictures::Check { check_id },
    };
    match context.import.save_check_verdict_if_current(&candidate.key(), &row).await {
        Ok(crate::CheckWrite::Stored { cover, cover_under_way }) => {
            CheckSettled::Stored { picked_unattended, cover, cover_under_way }
        }
        Ok(crate::CheckWrite::Refused) => CheckSettled::Refused,
        Err(error) => {
            CheckSettled::Failed(crate::SaveFailure::NotWritten { error: error.to_string() })
        }
    }
}

/// A terminal verdict with what its write stores beside it.
struct VerdictToSave {
    verdict: TerminalVerdict,
    signals: bae_identify::signals::Signals,
    pick: Option<crate::tables::VerdictPick>,
    releases: Vec<bae_catalogs::source_release::SourceRelease>,
}

/// Read what the write of one candidate's terminal state stores, or say why
/// no write runs.
async fn verdict_to_save(
    context: &Context,
    candidate: &FolderCandidate,
    run: IdentifyRunId,
    state: IdentifyState,
) -> Result<VerdictToSave, NoWrite> {
    let audio = state.read_audio();
    // The text the run judged its rows against, which the verdict does not
    // keep: what the pick's year falls back on.
    let text = state.candidate_text();
    // The releases the run read, which its verdict's rows name.
    let mut releases = state.read_releases();
    let verdict =
        TerminalVerdict::try_from(state).expect("the queue settles only terminal identify states");

    // This run's own signals, not another run's of the same candidate.
    let signals = match context.import.candidate_run_signals(&candidate.key(), run).await {
        Ok(Some(signals)) => signals,
        Ok(None) => {
            return Err(NoWrite::Missing {
                error: format!("{} reached a verdict with no settled signals", candidate.key()),
            })
        }
        Err(error) => return Err(NoWrite::Unwritable { error: error.to_string() }),
    };
    let settled_lead = settle_lead(context, &verdict, &releases, &text).await?;

    let pick = match settled_lead {
        SettledLead::NoExternalRelease => None,
        SettledLead::ExternalRelease { link, release, partners, stored, pressing_year } => {
            let metadata = lead_metadata(
                context,
                candidate,
                &audio.expect(
                    "a terminal state that offers a release read it against measured audio",
                ),
                &release,
                pressing_year,
            )
            .await?;
            // Read in full, so stored over the run's copies where those
            // stopped short.
            releases.extend(stored);
            // The cover is fetched once the match is stored.
            let covers = bae_catalogs::source_release::pick_covers(&release, &partners);
            Some(crate::tables::VerdictPick { link, metadata, covers })
        }
    };
    Ok(VerdictToSave { verdict, signals, pick, releases })
}

/// The draft the picked release reads into, or what becomes of the answer when
/// there is none to write.
async fn lead_metadata(
    context: &Context,
    candidate: &FolderCandidate,
    audio: &bae_catalogs::reading::ReadAudio,
    release: &bae_catalogs::source_release::SourceRelease,
    pressing_year: Option<i32>,
) -> Result<crate::CandidateMetadataDraft, NoWrite> {
    let current = match crate::tables::preparations::stored_preparation(
        &context.tables,
        &candidate.files.content_hash(),
    )
    .await
    {
        Ok(Some(current)) => current,
        Ok(None) => {
            return Err(NoWrite::Missing {
                error: format!("{} has no stored draft", candidate.key()),
            })
        }
        Err(error) => return Err(NoWrite::Unwritable { error: error.to_string() }),
    };
    // Files decided otherwise since the run read them make this an answer
    // for files the candidate no longer has.
    if !current.file_edits.is_at_revision(candidate.file_edit_revision) {
        return Err(NoWrite::Abandoned);
    }
    let reading = match release.read(audio) {
        Ok(values) => Ok(values),
        Err(refusal) => {
            Err(crate::ImportError::of_reading_refusal(&context.records, release, refusal).await)
        }
    };
    let base = super::admission::base_draft(
        context,
        &candidate.files.content_hash(),
        current.metadata.draft,
    )
    .await
    .map_err(|error| NoWrite::Unwritable { error: error.to_string() })?;
    let source_draft = reading
        .and_then(|values| {
            crate::pane::external_candidate_draft(
                values,
                crate::audio_layout::audio_units(&candidate.files),
                &base,
                pressing_year,
            )
        })
        .map_err(|error| {
            tracing::error!(
                "identification: {} matched a release its draft cannot be read from: {error}",
                candidate.key()
            );
            NoWrite::Inapplicable { error: error.to_string() }
        })?;
    Ok(crate::external_metadata_with_cover(source_draft, release, None))
}

/// Write one row, with the catalog releases it may name, unless the answer
/// was given up right before the write.
#[expect(
    clippy::too_many_arguments,
    reason = "the parts of one verdict write, each from a different step of the settle"
)]
pub(super) async fn save(
    context: &Context,
    token: &CancellationToken,
    run: IdentifyRunId,
    candidate: &FolderCandidate,
    verdict: &TerminalVerdict,
    pictures: AnswerPictures,
    signals: bae_identify::signals::Signals,
    pick: Option<crate::tables::VerdictPick>,
    releases: Vec<bae_catalogs::source_release::SourceRelease>,
) -> Settled {
    if token.is_cancelled() {
        return Settled::NoWrite(NoWrite::Abandoned);
    }
    let candidate_key = candidate.key();
    // Only the verdict's unattended pick is ever applied, so an applied
    // release is that pick, which automatic import then takes.
    let picked_unattended = pick.is_some();
    let unread = pictures == AnswerPictures::Unread;
    let row = NewImportCandidateVerdict {
        content_hash: candidate.files.content_hash(),
        file_edit_revision: candidate.file_edit_revision,
        candidate_key: candidate_key.clone(),
        verdict: verdict.clone(),
        signals,
        pick,
        releases,
        pictures,
    };
    match context.import.save_candidate_verdict_if_current(&candidate_key, run, &row).await {
        // An Import asked of the answer is the person's decision, which ends
        // the check in the answer's own write.
        Ok(crate::VerdictWrite::Stored { import_asked, cover }) => Settled::Stored {
            picked_unattended,
            import_asked,
            cover,
            check_owed: unread && !import_asked,
        },
        Ok(crate::VerdictWrite::Refused) => {
            info!(
                "identification: refused the verdict for {candidate_key}: it can no longer be \
                 answered, its files are not the ones the run read, or a combine, a \
                 separation or an Import ended the run"
            );
            Settled::Refused
        }
        Err(e) => Settled::WriteFailed { error: e.to_string() },
    }
}

/// `release` as the run read it, which the verdict names: no catalog is asked.
/// A pick of the verdict's that its run did not read is a bug.
async fn prepared_by_run(
    context: &Context,
    run_reads: &[bae_catalogs::source_release::SourceRelease],
    release: &bae_catalogs::records::LookupRef,
) -> Result<bae_catalogs::source_release::PreparedRelease, NoWrite> {
    let Some(read) = run_reads.iter().find(|read| read.release == *release) else {
        return Err(NoWrite::Unwritable {
            error: format!(
                "the verdict picks {} release {} its run did not read",
                release.catalog().as_str(),
                release.key()
            ),
        });
    };
    context
        .tables
        .prepared_release(read.clone())
        .await
        .map_err(|error| NoWrite::Unwritable { error: error.to_string() })
}

/// Settle a candidate's lead: the releases of the pressing the verdict picks
/// unattended, primary and partners, as the run read them. A verdict that
/// picks none stands as the run found it, for the person to pick from or not.
async fn settle_lead(
    context: &Context,
    verdict: &TerminalVerdict,
    run_reads: &[bae_catalogs::source_release::SourceRelease],
    text: &bae_identify::CandidateText,
) -> Result<SettledLead, NoWrite> {
    let TerminalVerdict::Found { findings, track_count, .. } = verdict else {
        return Ok(SettledLead::NoExternalRelease);
    };
    let Ok(pick) = bae_identify::unattended_pick(
        &findings.matches,
        &findings.pressings,
        findings.medium_conflict,
        *track_count,
    ) else {
        return Ok(SettledLead::NoExternalRelease);
    };
    let pressing = pick.pressing();
    let (primary, partners) = pressing.claims();
    let pressing_year = bae_identify::row_facts::folder_pressing_year(text, &pressing.releases);

    // The run's own reads: an unattended pick drafts from what identification
    // read, and nothing reads these releases again to import them.
    let release = prepared_by_run(context, run_reads, &primary).await?;
    let mut prepared_partners = Vec::with_capacity(partners.len());
    for partner in &partners {
        prepared_partners.push(prepared_by_run(context, run_reads, partner).await?);
    }
    let stored = std::iter::once(release.stored)
        .chain(prepared_partners.iter().map(|partner| partner.stored.clone()))
        .collect();
    Ok(SettledLead::ExternalRelease {
        link: pressing.pick(),
        release: release.release,
        partners: prepared_partners.into_iter().map(|partner| partner.release).collect(),
        stored,
        pressing_year,
    })
}

#[cfg(test)]
#[path = "settle_tests.rs"]
mod tests;
