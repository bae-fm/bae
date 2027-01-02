//! What is in flight for one candidate key, as values: the snapshot a read of
//! the standings table composes ([`compose`]) and the shapes a pane and the
//! list show of it.

use super::stored_standing::{Admission, SaveFailure};
use super::{IdentificationStage, StoredRuntime};
use crate::types::ImportStep;
use crate::CandidateKey;
use bae_identify::PublishedRun;

/// `key`'s snapshot from its stored runtime; `None` when nothing is in
/// flight for it.
pub fn compose(key: &CandidateKey, stored: &StoredRuntime) -> Option<CandidateRuntimeSnapshot> {
    let identification = match stored.standing.identification.as_ref() {
        Some(identification) => stored_identification(key, &identification.stage, stored),
        None => release_run(stored),
    };
    let import = stored.standing.import.as_ref().map(|import| ImportInFlight { step: import.step });
    if identification.is_none() && import.is_none() {
        return None;
    }
    Some(CandidateRuntimeSnapshot { identification, import })
}

/// A folder candidate's identification as the table holds it, with the
/// state its run last published.
fn stored_identification(
    key: &CandidateKey,
    stage: &IdentificationStage,
    stored: &StoredRuntime,
) -> Option<IdentificationRuntime> {
    let published = |run| {
        // The statement joins the run the standing names.
        let state = stored.run.as_ref().map(|(_, state)| state.clone());
        if state.is_none() {
            // A run's first state is stored in the write that starts it, and
            // goes in the write that moves the standing off it.
            tracing::error!(
                "candidate runtime: {key}'s run {run:?} is stored with nothing it published"
            );
        }
        state
    };
    match stage {
        IdentificationStage::Queued { admission, .. } => {
            Some(IdentificationRuntime::Queued(*admission))
        }
        IdentificationStage::Running { run } => published(*run).map(IdentificationRuntime::Running),
        IdentificationStage::Finalizing { run } => published(*run).map(|state| {
            IdentificationRuntime::Saving(SavingAnswer { state, import_asked: false })
        }),
        IdentificationStage::ReadingPick { run, import_asked } => published(*run).map(|state| {
            IdentificationRuntime::Saving(SavingAnswer { state, import_asked: *import_asked })
        }),
        IdentificationStage::Failed { failure } => {
            Some(IdentificationRuntime::SaveFailed(failure.clone()))
        }
    }
}

/// A library release's re-identify run, which the statement picks: its
/// latest run in flight, else its latest answer. A key with no
/// identification standing has rows only of a release's runs: a folder
/// candidate's run has its row only while the standing names it.
fn release_run(stored: &StoredRuntime) -> Option<IdentificationRuntime> {
    let (_, state) = stored.run.clone()?;
    Some(if state.outcome.is_answered() {
        IdentificationRuntime::Saving(SavingAnswer { state, import_asked: false })
    } else {
        IdentificationRuntime::Running(state)
    })
}

/// What is in flight for one key. An entry exists only while one of its
/// parts is `Some`; all of them `None` is the absence of an entry, not a
/// value.
///
/// Where a folder candidate's identification and import stand is read from
/// the standings table, the only place it is held; the state a run published,
/// a library release's re-identify run included, from the runs table beside
/// it.
#[derive(Debug, Clone, PartialEq)]
pub struct CandidateRuntimeSnapshot {
    pub identification: Option<IdentificationRuntime>,
    /// The running import: claimed, preparing, or partway through a phase.
    pub import: Option<ImportInFlight>,
}

impl CandidateRuntimeSnapshot {
    /// What identification is doing for the key, as its pane shows it: the
    /// run in flight or the answer being written, else the wait for a run.
    /// `None` when nothing is identifying the key, and its pane shows the
    /// stored verdict; a write that failed reaches the pane through the row.
    pub fn identification_in_flight(&self) -> Option<IdentificationInFlight> {
        match self.identification.as_ref()? {
            IdentificationRuntime::Queued(_) => Some(IdentificationInFlight::Queued),
            IdentificationRuntime::Running(state) => {
                Some(IdentificationInFlight::Run(state.clone()))
            }
            IdentificationRuntime::Saving(answer) => {
                Some(IdentificationInFlight::Run(answer.state.clone()))
            }
            IdentificationRuntime::SaveFailed(_) => None,
        }
    }
}

/// The identify state one key's pane shows.
#[derive(Debug, Clone, PartialEq)]
pub struct CandidateRuntimeView {
    pub identify_state: ShownIdentifyState,
    /// Whether the shown verdict has any card, offered or set aside: whether
    /// the key's cards read returns any.
    pub has_cards: bool,
    /// Whether MusicBrainz keeps the key's identification run, its typed search
    /// or the release reads of a link to its album waiting by turning everyone
    /// away.
    pub musicbrainz_busy: bool,
}

/// The identify state a key's pane shows.
#[derive(Debug, Clone, PartialEq)]
pub enum ShownIdentifyState {
    /// On the identification queue, its run not started.
    Queued,
    /// The state of the run identification does something for the key with
    /// (or, for a library release's re-identify session, its latest run in
    /// flight, else its latest answer), else of the verdict stored for the
    /// key's files, else `Idle`. The state carries no cards: the key's cards
    /// are their own read.
    State(ShownState),
}

/// An identify state a pane draws, without its cards.
#[derive(Debug, Clone, PartialEq)]
pub struct ShownState {
    pub view: bae_identify::IdentifyStateView<bae_identify::view::NoCards>,
    /// The sample rate the state's signals say rules out a CD.
    pub not_cd_rate: Option<u32>,
}

impl ShownState {
    /// Nothing identifies the key and nothing is stored for its files.
    pub fn idle() -> Self {
        Self { view: bae_identify::IdentifyStateView::Idle, not_cd_rate: None }
    }
}

/// Where one key's identification stands right now.
#[derive(Debug, Clone, PartialEq)]
pub enum IdentificationRuntime {
    /// Planned for this key and not started.
    Queued(Admission),
    /// The latest state the run in flight published — its answer, once it
    /// reaches one, until the standings table says the answer is being
    /// written.
    Running(PublishedRun),
    /// The answer a run reached, while it is being written.
    Saving(SavingAnswer),
    /// Why the last write of an answer did not land. Cleared by the next run
    /// of this key.
    SaveFailed(SaveFailure),
}

/// A run's answer while it is being written, and what was asked of it.
#[derive(Debug, Clone, PartialEq)]
pub struct SavingAnswer {
    /// Always answered.
    pub state: PublishedRun,
    /// A person asked, while the release this answer picks unattended was
    /// being read, for the candidate to be imported once the answer stores
    /// it. Only an answer that picks unattended carries the ask, and it goes
    /// with the answer.
    pub import_asked: bool,
}

/// What identification is doing for a key right now.
#[derive(Debug, Clone, PartialEq)]
pub enum IdentificationInFlight {
    /// On the identification queue, its run not started.
    Queued,
    /// The latest state a run published: in flight, or the answer being
    /// written.
    Run(PublishedRun),
}

/// The step a running import is at. It ends with the import: a finished one
/// leaves the runtime and reads back off the release row it wrote, or the
/// failure row it wrote. How far through the step it is moves many times a
/// second, so it is the key's percent in
/// `CandidateRuntime::watch_import_percents`.
#[derive(Debug, Clone, PartialEq)]
pub struct ImportInFlight {
    pub step: ImportStep,
}
