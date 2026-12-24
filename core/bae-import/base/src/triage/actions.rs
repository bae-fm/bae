use super::{
    IdentificationStatus, NeedsYouReason, PendingStanding, TriagePlacement, TriageRuntimeFacts,
};

/// Commands offered for a candidate at its current lifecycle position —
/// every one a candidate can take, so every surface that acts on candidates
/// offers them from this one list.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CandidateAction {
    /// Import the candidate from its draft, wherever Pending places it.
    Import,
    Identify,
    /// Stop the identification that is waiting, running, or being written.
    CancelIdentification,
    /// Stop the import that is waiting for the worker or running.
    CancelImport,
    RetryIdentification,
    ResetToFileMetadata,
    ClearMetadata,
    /// Read this folder together with others as one release. Offered by each
    /// candidate that could join one; a selection offers it once, over every
    /// member, and only when it holds two or more.
    Combine,
    /// Read this release as the folders it is made of.
    Separate,
    Skip,
    Restore,
    /// Show the candidate's folders where the platform keeps files.
    RevealFolder,
}

impl CandidateAction {
    /// Every action, in the order a surface lists them: each group's together.
    pub const ALL: [CandidateAction; 12] = [
        CandidateAction::Import,
        CandidateAction::CancelImport,
        CandidateAction::Combine,
        CandidateAction::Separate,
        CandidateAction::Identify,
        CandidateAction::CancelIdentification,
        CandidateAction::RetryIdentification,
        CandidateAction::ResetToFileMetadata,
        CandidateAction::ClearMetadata,
        CandidateAction::Skip,
        CandidateAction::Restore,
        CandidateAction::RevealFolder,
    ];

    /// Every action one row offers by itself, in [`Self::ALL`]'s order:
    /// every action but Combine. Combine makes several rows one release, so
    /// only a selection of several rows offers it.
    pub const ROW: [CandidateAction; Self::ALL.len() - 1] = {
        let mut row = [CandidateAction::Import; Self::ALL.len() - 1];
        let mut from = 0;
        let mut to = 0;
        while from < Self::ALL.len() {
            if !matches!(Self::ALL[from], CandidateAction::Combine) {
                row[to] = Self::ALL[from];
                to += 1;
            }
            from += 1;
        }
        assert!(to == row.len(), "ALL holds Combine exactly once");
        row
    };

    /// The group a surface lists the action in.
    pub fn group(self) -> CandidateActionGroup {
        match self {
            Self::Import | Self::CancelImport | Self::Combine | Self::Separate => {
                CandidateActionGroup::Importing
            }
            Self::Identify
            | Self::CancelIdentification
            | Self::RetryIdentification
            | Self::ResetToFileMetadata
            | Self::ClearMetadata => CandidateActionGroup::Metadata,
            Self::Skip | Self::Restore => CandidateActionGroup::Placement,
            Self::RevealFolder => CandidateActionGroup::Folder,
        }
    }
}

/// The groups a surface lists actions in, apart from each other, in their order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CandidateActionGroup {
    /// Importing the folders, and which folders each release is read from.
    Importing,
    /// Looking releases up, and what their drafts say.
    Metadata,
    /// Which tab the folders are on.
    Placement,
    /// The folders as the platform keeps them.
    Folder,
}

/// What the list's placement (`import_list_placement`) says of a candidate
/// beside its commands: whether it can be acted on at all, and where it is
/// placed.
///
/// The placement's columns decide the commands themselves, in SQL, with what
/// is running for the candidate right now, its standing: the read that places
/// the row composes the two into the row's [`CandidateLiveState`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CandidateActionBasis {
    pub actionable: bool,
    pub placement: TriagePlacement,
}

/// The commands and standing of a candidate, as its placement and work decide them.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct CandidateRowState {
    /// The commands one row offers, from [`CandidateAction::ROW`].
    pub actions: Vec<CandidateAction>,
    /// Where the row stands among Found's states; `None` off Found.
    pub standing: Option<PendingStanding>,
}

impl CandidateRowState {
    /// Why the candidate is waiting for the person, when it is in Needs you.
    pub fn needs_you(&self) -> Option<NeedsYouReason> {
        match &self.standing {
            Some(PendingStanding::NeedsYou { reason }) => Some(*reason),
            _ => None,
        }
    }

    /// The row's own menu: each command the row offers, able to run.
    pub fn offers(&self) -> Vec<super::SelectionOffer> {
        self.actions.iter().map(|&action| super::SelectionOffer::new(action, 1, true)).collect()
    }
}

/// The candidate's commands and standing, and the work the pane shows.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct CandidateLiveState {
    pub facts: TriageRuntimeFacts,
    pub row: CandidateRowState,
}

/// The candidate's commands and standing, and the status the list shows.
#[derive(Debug, Clone, PartialEq)]
pub struct TriageListLiveState {
    pub identification: Option<IdentificationStatus>,
    pub row: CandidateRowState,
    pub status: Option<super::TriageRowStatus>,
}

impl TriageListLiveState {
    /// Only rows counted as Identifying show lookup work.
    pub fn identifying(&self) -> Option<IdentifyingStep> {
        IdentifyingStep::of(self.row.standing.as_ref(), self.identification.as_ref())
    }

    #[cfg(any(test, feature = "test-utils"))]
    pub fn import_step(&self) -> Option<crate::ImportStep> {
        match self.status {
            Some(super::TriageRowStatus::QueuedToImport) => {
                Some(crate::ImportStep::Preparing(crate::PrepareStep::Queued))
            }
            Some(super::TriageRowStatus::Line {
                line: super::TriageStateLine::Importing { step },
            }) => Some(step),
            _ => None,
        }
    }
}

/// How far the lookup of a row whose state is Identifying has got, which the
/// row shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IdentifyingStep {
    /// Waiting for its run to start.
    Queued,
    /// Its run is going, or writing an answer that picks no release.
    Running,
}

impl IdentifyingStep {
    pub fn of(
        standing: Option<&PendingStanding>,
        identification: Option<&IdentificationStatus>,
    ) -> Option<Self> {
        if standing != Some(&PendingStanding::Identifying) {
            return None;
        }
        Some(if identification == Some(&IdentificationStatus::Queued) {
            Self::Queued
        } else {
            Self::Running
        })
    }
}
