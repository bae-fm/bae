use super::*;

/// Where a restore, a join or a device reset stands: what the screen shows,
/// and what it observes. The counts of a step that counts, opening or
/// loading, are the setup's stream's [`BridgeBootstrapStep`], which core
/// sends at most four times a second.
#[derive(Debug, Clone, PartialEq, uniffi::Enum)]
pub enum BridgeBootstrapStatus {
    /// Waiting for the person to sign in on `provider`'s page, before the
    /// call's first step.
    SigningIn {
        provider: BridgeCloudProvider,
    },
    /// A new installation's database opening, which runs every migration,
    /// before it connects.
    Opening,
    Connecting,
    /// The request is sent. `confirmation` is the number the admin compares
    /// before approving, as coven writes it (`041 778`).
    WaitingForApproval {
        confirmation: String,
    },
    /// Loading the library from storage. A join reports it for the check
    /// that finds its approval, then, after `Committing`, for loading the
    /// library it published.
    Loading,
    /// Registering this device with the library once it is loaded, in a
    /// restore or a reset; a join's approval registered its device. No count:
    /// how much the registration reads isn't known until it has read it.
    Registering,
    /// Keeping this device's keys and publishing the library, the last work
    /// before it opens; a join loads the library after it. No count.
    Committing,
    Pending {
        records: Vec<BridgePendingRecord>,
    },
}

/// Where a restore, a join or a reset stands, and whether Cancel can still
/// stop it.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct BridgeBootstrapState {
    pub status: BridgeBootstrapStatus,
    /// Whether the call can still be cancelled: a restore until it ends, a
    /// join while it signs in, opens or connects, a device reset only while
    /// it signs in. A join that has found its approval opens the library
    /// whatever a cancel says.
    pub cancellable: bool,
    /// The computer that keeps the library does not answer, and a join goes on
    /// trying to reach it: `status` is the step it reached, and an approval it
    /// waited for is still to come under the same number.
    #[uniffi(default = false)]
    pub unanswered: bool,
}

/// The counted step a restore, a join or a device reset runs while it opens
/// the new installation's database or loads the library: its setup's
/// stream's one key, `""`, holds it while the step runs.
#[derive(Debug, Clone, PartialEq, uniffi::Enum)]
pub enum BridgeBootstrapStep {
    Opening { progress: BridgeOpenProgress },
    Loading { progress: BridgeLoadProgress },
}

impl BridgeBootstrapStatus {
    /// Where the call stands, and the counted step it runs, if one.
    pub fn from_core(value: coven::BootstrapStatus) -> (Self, Option<BridgeBootstrapStep>) {
        let status = match value {
            coven::BootstrapStatus::Loading(progress) => {
                let progress = BridgeLoadProgress::from_core(progress);
                return (Self::Loading, Some(BridgeBootstrapStep::Loading { progress }));
            }
            coven::BootstrapStatus::Opening(progress) => {
                let progress = BridgeOpenProgress::from_core(progress);
                return (Self::Opening, Some(BridgeBootstrapStep::Opening { progress }));
            }
            coven::BootstrapStatus::Connecting => Self::Connecting,
            coven::BootstrapStatus::WaitingForApproval { confirmation } => {
                Self::WaitingForApproval { confirmation: confirmation.to_string() }
            }
            coven::BootstrapStatus::Registering => Self::Registering,
            coven::BootstrapStatus::Committing => Self::Committing,
            coven::BootstrapStatus::Pending(records) => Self::Pending {
                records: records
                    .into_iter()
                    .map(|record| {
                        BridgePendingRecord::from_core(bae_sync_status::PendingItem::before_open(
                            record,
                        ))
                    })
                    .collect(),
            },
        };
        (status, None)
    }
}

/// A step of opening a library, in the order they run. Mirrors
/// `coven::OpenStep`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeOpenStep {
    /// Rebuilding the library's indexes after a new version of SQLite or of
    /// one of bae's orders or functions.
    Rebuilding,
    /// Running the migrations the library hasn't run yet.
    Migrating,
}

/// How far an open has come: its step, how many of the step's units are
/// done out of its total, and the share of them done that its bar fills to.
/// Its stream's one key, `""`, holds it while a step runs.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct BridgeOpenProgress {
    pub step: BridgeOpenStep,
    /// The `Core` table key of the step's line, over the progress bar.
    pub key: String,
    pub done: u64,
    pub total: u64,
    /// The share of the step's units done, from 0 to 1; `None` for a step
    /// with nothing to count, whose bar moves without a count.
    pub fraction: Option<f64>,
}

impl BridgeOpenStep {
    fn key(self) -> &'static str {
        match self {
            Self::Rebuilding => "core.library.open_step.rebuilding",
            Self::Migrating => "core.library.open_step.migrating",
        }
    }
}

impl BridgeOpenProgress {
    pub fn new(step: BridgeOpenStep, done: u64, total: u64) -> Self {
        Self {
            step,
            key: step.key().to_string(),
            done,
            total,
            fraction: bae_types::progress::step_share(done, total),
        }
    }

    pub fn from_core(value: coven::Progress<coven::OpenStep>) -> Self {
        Self::new(
            match value.step {
                coven::OpenStep::Rebuilding => BridgeOpenStep::Rebuilding,
                coven::OpenStep::Migrating => BridgeOpenStep::Migrating,
            },
            value.done,
            value.total,
        )
    }
}

impl BridgeSetupStep {
    fn key(self) -> &'static str {
        match self {
            Self::FinishingRemovals => "core.library.setup_step.finishing_removals",
            Self::RemovingLibraries => "core.library.setup_step.removing_libraries",
            Self::ForgettingRestoreCodes => "core.library.setup_step.forgetting_restore_codes",
            Self::ForgettingDeviceSecrets => "core.library.setup_step.forgetting_device_secrets",
            Self::ClearingAppData => "core.library.setup_step.clearing_app_data",
            Self::CreatingLibrary => "core.library.setup_step.creating_library",
            Self::SettingUpLibrary => "core.library.setup_step.setting_up_library",
            Self::ConnectingStorage => "core.library.setup_step.connecting_storage",
        }
    }
}

/// A step a setup call runs before a library is open, or while one is first
/// set up, in the order a dev reset runs them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeSetupStep {
    /// Finishing removals of libraries an earlier run left unfinished.
    FinishingRemovals,
    /// Removing libraries from this device, counted by library.
    RemovingLibraries,
    /// Deleting saved restore codes, counted by code.
    ForgettingRestoreCodes,
    /// Deleting this device's own secrets, its pairings with speakers.
    ForgettingDeviceSecrets,
    /// Deleting bae's own files on this device.
    ClearingAppData,
    /// Creating a library.
    CreatingLibrary,
    /// Starting a new library and setting its preferences.
    SettingUpLibrary,
    /// Connecting a library to its cloud storage.
    ConnectingStorage,
}

/// How far a setup step has come: the step, how many of its units are done
/// out of its total, and the share of them done that its bar fills to; a
/// total of 0 is a step with nothing to count. Its stream's one key, `""`,
/// holds it while the step runs.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct BridgeSetupProgress {
    pub step: BridgeSetupStep,
    /// The `Core` table key of the step's line, over the progress bar.
    pub key: String,
    pub done: u64,
    pub total: u64,
    /// The share of the step's units done, from 0 to 1; `None` for a step
    /// with nothing to count, whose bar moves without a count.
    pub fraction: Option<f64>,
}

impl BridgeSetupProgress {
    pub fn new(step: BridgeSetupStep, done: u64, total: u64) -> Self {
        Self {
            step,
            key: step.key().to_string(),
            done,
            total,
            fraction: bae_types::progress::step_share(done, total),
        }
    }
}

/// A step of loading a library from storage onto this device, in the order
/// they run; a step runs only when it has work. Mirrors `coven::LoadStep`.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeLoadStep {
    /// Reading the library's history for copies of the person's keys.
    FindingKeys,
    /// Downloading the saved copy of the data every member reads.
    StreamingLibrary,
    /// Downloading the saved copy of one circle's data.
    StreamingCircle,
    /// Writing the downloaded copies into the library here.
    Installing,
    /// Applying the changes saved with those copies.
    InstallingSlots,
    /// Downloading the changes made since.
    Reading,
    /// Applying those changes.
    Applying,
}

/// How far loading a library has come: its step, how many of the step's
/// units are done out of its total, which can grow while the step runs, and
/// the share of them done that its bar fills to.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct BridgeLoadProgress {
    pub step: BridgeLoadStep,
    /// The `Core` table key of the step's line, over the progress bar.
    pub key: String,
    pub done: u64,
    pub total: u64,
    /// The share of the step's units done, from 0 to 1; `None` for a step
    /// with nothing to count yet, whose bar moves without a count.
    pub fraction: Option<f64>,
}

impl BridgeLoadStep {
    pub fn from_core(step: coven::LoadStep) -> Self {
        match step {
            coven::LoadStep::FindingKeys => Self::FindingKeys,
            coven::LoadStep::Streaming(coven::Audience::Store) => Self::StreamingLibrary,
            coven::LoadStep::Streaming(coven::Audience::Circle(_)) => Self::StreamingCircle,
            coven::LoadStep::Installing => Self::Installing,
            coven::LoadStep::InstallingSlots => Self::InstallingSlots,
            coven::LoadStep::Reading => Self::Reading,
            coven::LoadStep::Applying => Self::Applying,
        }
    }
}

impl BridgeLoadStep {
    pub fn key(&self) -> &'static str {
        match self {
            Self::FindingKeys => "core.library.load_step.finding_keys",
            Self::StreamingLibrary => "core.library.load_step.streaming_library",
            Self::StreamingCircle => "core.library.load_step.streaming_circle",
            Self::Installing => "core.library.load_step.installing",
            Self::InstallingSlots => "core.library.load_step.installing_slots",
            Self::Reading => "core.library.load_step.reading",
            Self::Applying => "core.library.load_step.applying",
        }
    }
}

impl BridgeLoadProgress {
    pub fn new(step: BridgeLoadStep, done: u64, total: u64) -> Self {
        Self {
            key: step.key().to_string(),
            step,
            done,
            total,
            fraction: bae_types::progress::step_share(done, total),
        }
    }

    pub fn from_core(value: coven::Progress<coven::LoadStep>) -> Self {
        Self::new(BridgeLoadStep::from_core(value.step), value.done, value.total)
    }
}
