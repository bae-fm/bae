//! Where a candidate something is running for stands, as the standings table
//! (`import_candidate_standing`) holds it, and the change each owner of it
//! makes.
//!
//! The table is the only place a candidate's standing is held. Each change
//! below is decided from the row as it stands, inside the write that stores
//! its result, so a guard and the write it guards are one: no change is
//! applied to a standing it did not read.

use crate::folder_scanner::FolderCandidate;
use crate::triage::{IdentificationStatus, TriageRuntimeFacts};
use crate::IdentifyRunId;
use crate::ImportStep;

/// One candidate's row: its identification and its import, each absent when
/// nothing of that kind is going for it.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct StoredStanding {
    pub identification: Option<StoredIdentification>,
    pub import: Option<StoredImport>,
}

impl StoredStanding {
    /// Where the candidate stands as its row and the list read it.
    pub fn facts(&self) -> TriageRuntimeFacts {
        TriageRuntimeFacts {
            identification: self
                .identification
                .as_ref()
                .map(|identification| identification.stage.status()),
            import: self.import.as_ref().map(|import| import.step),
        }
    }
}

/// One key's standing, what the run its runtime shows last published
/// (`import_identify_run`), and its typed search (`import_candidate_search`).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct StoredRuntime {
    pub standing: StoredStanding,
    /// The run the key's identification standing names, or, for a key with
    /// no identification standing (a library release's re-identify session),
    /// its latest run in flight, else its latest answer.
    pub run: Option<(IdentifyRunId, bae_identify::PublishedRun)>,
}

/// An identification of the files it names.
#[derive(Debug, Clone, PartialEq)]
pub struct StoredIdentification {
    pub files: CandidateFiles,
    pub stage: IdentificationStage,
}

/// How far one identification has got.
#[derive(Debug, Clone, PartialEq)]
pub enum IdentificationStage {
    /// On the identification queue, at `place`: waiting, or with `run` taken
    /// from it, which has published nothing yet.
    Queued { admission: Admission, place: QueuePlace, run: Option<IdentifyRunId> },
    /// `run` is in flight.
    Running { run: IdentifyRunId },
    /// `run` answered, and its answer is being written.
    Finalizing { run: IdentifyRunId },
    /// `run` answered with a release it picks unattended, which is read in
    /// full before the answer is written; `import_asked` is a person asking
    /// for the candidate to be imported once it is.
    ReadingPick { run: IdentifyRunId, import_asked: bool },
    /// The last answer's write failed.
    Failed { failure: SaveFailure },
}

impl IdentificationStage {
    /// The run this stage is of; none while waiting or after a failed write.
    pub fn run(&self) -> Option<IdentifyRunId> {
        match self {
            Self::Queued { run, .. } => *run,
            Self::Running { run } | Self::Finalizing { run } | Self::ReadingPick { run, .. } => {
                Some(*run)
            }
            Self::Failed { .. } => None,
        }
    }

    /// Whether the identification batch waits on this stage: waiting,
    /// running, or having its answer written. A failed write is over.
    pub fn in_flight(&self) -> bool {
        match self {
            Self::Queued { .. }
            | Self::Running { .. }
            | Self::Finalizing { .. }
            | Self::ReadingPick { .. } => true,
            Self::Failed { .. } => false,
        }
    }

    pub fn status(&self) -> IdentificationStatus {
        match self {
            Self::Queued { .. } => IdentificationStatus::Queued,
            Self::Running { .. } => IdentificationStatus::Running,
            Self::Finalizing { .. } => IdentificationStatus::Finalizing,
            Self::ReadingPick { import_asked, .. } => {
                IdentificationStatus::ReadingPick { import_asked: *import_asked }
            }
            Self::Failed { failure } => {
                IdentificationStatus::FinalizationFailed { failure: failure.clone() }
            }
        }
    }
}

/// The import that owns a candidate, and the step it is at.
#[derive(Debug, Clone, PartialEq)]
pub struct StoredImport {
    pub import_id: String,
    pub step: ImportStep,
}

/// One owner's change to a candidate's identification, decided from the one
/// it reads.
#[derive(Debug, Clone, PartialEq)]
pub enum IdentificationChange {
    /// The candidate's `files` were put on the queue at `place`: they wait
    /// for a run, over whatever its identification was.
    Admit { files: CandidateFiles, admission: Admission, place: QueuePlace },
    /// A candidate that waits goes on waiting at `place`.
    Move { place: QueuePlace },
    /// A candidate that waits waits no more.
    Withdraw,
    /// `run` is to identify the candidate, which waited.
    Taken { run: IdentifyRunId },
    /// `run`'s first report: it started, having been taken from the queue.
    RunStarted { run: IdentifyRunId },
    /// `run` reached its answer; `reads_pick` when the answer picks a release
    /// unattended, which is read before it is written.
    RunAnswered { run: IdentifyRunId, reads_pick: bool },
    /// `run` ended without an answer: it was cancelled.
    RunEnded { run: IdentifyRunId },
    /// `run`'s answer is disposed of: written, refused, or given up.
    AnswerEnded { run: IdentifyRunId },
    /// `run`'s answer for `files` could not be written.
    AnswerFailed { files: CandidateFiles, run: IdentifyRunId, failure: SaveFailure },
    /// `run`, taken from the queue, could not start: what it starts from could
    /// not be read.
    StartFailed { run: IdentifyRunId, failure: SaveFailure },
    /// The run of another candidate with these files failed, and this one
    /// waited for its answer.
    WaitFailed { failure: SaveFailure },
    /// The check of the answer stored for `files` against their pictures
    /// failed.
    CheckFailed { files: CandidateFiles, failure: SaveFailure },
    /// A person asked for the candidate to be imported once the answer being
    /// written stores the release it picks unattended.
    ImportAsked,
    /// The candidate's identification was cancelled: its wait, run or answer
    /// is over, and nothing will write what it found.
    Cancelled,
    /// The candidate's identification ends whatever it was: a person decided
    /// what the candidate is (a pick, its files' tags, a cleared draft, a
    /// linked album, a skip, a combine, a separation), or an import took it.
    /// No answer of a run started for it is stored, also once a candidate that
    /// the decision took away is back.
    Ended,
    /// The scan now holds the candidate with `files`, or not at all with
    /// `None`: an identification of other files ends.
    ScanHolds { files: Option<CandidateFiles> },
}

impl IdentificationChange {
    /// [`Self::Admit`] at a place that says nothing of the queue's order, for a
    /// test of what else an admission does.
    #[cfg(any(test, feature = "test-utils"))]
    pub fn admit_for_test(files: CandidateFiles, admission: Admission) -> Self {
        Self::Admit { files, admission, place: QueuePlace::of_number(1) }
    }

    /// The identification this change leaves, from the one stored.
    pub fn applied(&self, stored: Option<&StoredIdentification>) -> Option<StoredIdentification> {
        let stage = stored.map(|stored| &stored.stage);
        let unchanged = || stored.cloned();
        let failed = |files: &CandidateFiles, failure: &SaveFailure| {
            Some(StoredIdentification {
                files: files.clone(),
                stage: IdentificationStage::Failed { failure: failure.clone() },
            })
        };
        match self {
            Self::Admit { files, admission, place } => Some(StoredIdentification {
                files: files.clone(),
                stage: IdentificationStage::Queued {
                    admission: *admission,
                    place: *place,
                    run: None,
                },
            }),
            Self::Move { place } => match stored {
                Some(StoredIdentification {
                    files,
                    stage: IdentificationStage::Queued { admission, run, .. },
                }) => Some(StoredIdentification {
                    files: files.clone(),
                    stage: IdentificationStage::Queued {
                        admission: *admission,
                        place: *place,
                        run: *run,
                    },
                }),
                _ => unchanged(),
            },
            Self::Withdraw => match stage {
                Some(IdentificationStage::Queued { .. }) => None,
                _ => unchanged(),
            },
            Self::Taken { run } => match stored {
                Some(StoredIdentification {
                    files,
                    stage: IdentificationStage::Queued { admission, place, run: None },
                }) => Some(StoredIdentification {
                    files: files.clone(),
                    stage: IdentificationStage::Queued {
                        admission: *admission,
                        place: *place,
                        run: Some(*run),
                    },
                }),
                _ => unchanged(),
            },
            // A run starts only where it was taken from the queue: one whose
            // candidate was cancelled, decided about or put on the queue again
            // since reports into nothing.
            Self::RunStarted { run } => match stored {
                Some(StoredIdentification {
                    files,
                    stage: IdentificationStage::Queued { run: Some(taken), .. },
                }) if taken == run => Some(StoredIdentification {
                    files: files.clone(),
                    stage: IdentificationStage::Running { run: *run },
                }),
                _ => unchanged(),
            },
            Self::RunAnswered { run, reads_pick } => match stored {
                Some(StoredIdentification {
                    files,
                    stage: IdentificationStage::Running { run: running },
                }) if running == run => Some(StoredIdentification {
                    files: files.clone(),
                    stage: if *reads_pick {
                        IdentificationStage::ReadingPick { run: *run, import_asked: false }
                    } else {
                        IdentificationStage::Finalizing { run: *run }
                    },
                }),
                _ => unchanged(),
            },
            Self::RunEnded { run } => match stage {
                Some(
                    IdentificationStage::Running { run: of }
                    | IdentificationStage::Queued { run: Some(of), .. },
                ) if of == run => None,
                _ => unchanged(),
            },
            // The answer ends whether or not its stage was recorded: a run
            // whose answer's record did not land still ends with it.
            Self::AnswerEnded { run } => match stage {
                Some(stage) if stage.run() == Some(*run) => None,
                _ => unchanged(),
            },
            // A failure replaces this run's answer, an earlier failure, or
            // nothing; a candidate waiting for or running a later
            // identification keeps it.
            Self::AnswerFailed { files, run, failure } => match stored {
                None
                | Some(StoredIdentification {
                    stage: IdentificationStage::Failed { .. }, ..
                }) => failed(files, failure),
                Some(answered) if answered.stage.run() == Some(*run) => {
                    failed(&answered.files, failure)
                }
                Some(_) => unchanged(),
            },
            Self::StartFailed { run, failure } => match stored {
                Some(StoredIdentification {
                    files,
                    stage: IdentificationStage::Queued { run: Some(taken), .. },
                }) if taken == run => failed(files, failure),
                _ => unchanged(),
            },
            Self::WaitFailed { failure } => match stored {
                Some(StoredIdentification { files, stage: IdentificationStage::Queued { .. } }) => {
                    failed(files, failure)
                }
                _ => unchanged(),
            },
            // A check is of the answer stored: a candidate identified again
            // keeps its own stage.
            Self::CheckFailed { files, failure } => match stage {
                None | Some(IdentificationStage::Failed { .. }) => failed(files, failure),
                Some(_) => unchanged(),
            },
            Self::ImportAsked => match stored {
                Some(StoredIdentification {
                    files,
                    stage: IdentificationStage::ReadingPick { run, .. },
                }) => Some(StoredIdentification {
                    files: files.clone(),
                    stage: IdentificationStage::ReadingPick { run: *run, import_asked: true },
                }),
                _ => unchanged(),
            },
            Self::Cancelled => match stage {
                Some(stage) if stage.in_flight() => None,
                _ => unchanged(),
            },
            Self::Ended => None,
            Self::ScanHolds { files } => match stored {
                Some(stored) if Some(&stored.files) == files.as_ref() => unchanged(),
                _ => None,
            },
        }
    }
}

/// What a change did to a candidate's identification: the one it read and
/// the one it left.
#[derive(Debug, Clone, PartialEq)]
pub struct IdentificationMove {
    pub before: Option<StoredIdentification>,
    pub after: Option<StoredIdentification>,
}

impl IdentificationMove {
    /// Whether this move ended what `run` had going for the candidate.
    pub fn ended_run(&self, run: IdentifyRunId) -> bool {
        self.after.is_none()
            && self.before.as_ref().and_then(|before| before.stage.run()) == Some(run)
    }

    /// Whether a person asked for an Import of the answer this move ended.
    pub fn ended_with_import_asked(&self) -> bool {
        self.after.is_none()
            && matches!(
                self.before.as_ref().map(|before| &before.stage),
                Some(IdentificationStage::ReadingPick { import_asked: true, .. })
            )
    }
}

/// Why a run's answer did not land, which decides whether identifying the
/// candidate again can land it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SaveFailure {
    /// No answer was written, because its write failed or no run could
    /// start; another run may write it.
    NotWritten { error: String },
    /// The release the answer picks could not be read into the folder's
    /// draft. Another run reaches the same answer and fails the same way.
    Inapplicable { error: String },
}

impl SaveFailure {
    pub fn error(&self) -> &str {
        match self {
            Self::NotWritten { error } | Self::Inapplicable { error } => error,
        }
    }

    /// Whether identifying the candidate again can land what this run could
    /// not.
    #[cfg(any(test, feature = "test-utils"))]
    pub fn retryable(&self) -> bool {
        match self {
            Self::NotWritten { .. } => true,
            Self::Inapplicable { .. } => false,
        }
    }
}

/// The files an identification is of: a candidate's content hash and its
/// file-decision revision. Candidates sharing them are one
/// identification, since the answer is stored under them, and a standing recorded for
/// other files than a candidate has now is not that candidate's.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct CandidateFiles {
    pub content_hash: String,
    pub file_edit_revision: u64,
}

impl CandidateFiles {
    pub fn of(candidate: &FolderCandidate) -> Self {
        Self {
            content_hash: candidate.files.content_hash(),
            file_edit_revision: candidate.file_edit_revision,
        }
    }
}

/// Where a waiting candidate stands on the identification queue. Places at the
/// front come before the others, whatever their admission; among the others a
/// person's requests come before automatic admissions; and then the lower place
/// comes first.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct QueuePlace(i64);

impl QueuePlace {
    /// The place the number stored for it names: below zero at the front.
    pub fn of_number(number: i64) -> Self {
        Self(number)
    }

    pub fn number(self) -> i64 {
        self.0
    }
}

/// How a candidate got on the identification queue: found while
/// identification ran on its own, or asked for by a person.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Admission {
    Automatic,
    Requested,
}

#[cfg(test)]
#[path = "stored_standing_tests.rs"]
mod tests;
