mod activity_bars;
mod album_selection;
mod assembly;
mod bootstrap;
mod closing_step;
mod detail;
#[cfg(all(feature = "dev-reset", unix))]
pub mod dev_reset;
mod file_transfers;
#[cfg(any(test, feature = "test-utils"))]
pub mod followed;
pub mod keys;
pub mod library_name;
mod library_standing;
mod local_lifecycle;
pub mod manager;
pub mod members;
mod open_library;
mod opening;
mod outbox_watch;
#[cfg(desktop)]
pub mod save;
mod saved_restore_codes;
mod schema;
pub mod storage;
pub mod sync;
#[cfg(all(desktop, any(test, feature = "test-utils")))]
pub mod test_libraries;
mod track_decode;
mod upload_progress;
mod upload_throughput;
pub use activity_bars::{
    ActivityBarChange, ActivityBarsWatch, ActivityLine, DownloadBarWatch, UploadBarWatch,
};
pub use album_selection::{AlbumSelectionSnapshot, LiveAlbumSelection};
pub use assembly::{
    open_library_manager, start_library_services, PlaybackOutput, ServicesStartError,
};
pub use bootstrap::{
    create_library, discard_unfinished_installation, finish_reset_signed_in, join_cancellable,
    join_with_invite, join_with_pairing, replacement_cancellable, reset_device, restore_from_code,
    restore_from_saved_code, restore_replacing_device, resume_join, resume_replacement,
    resume_restore, unfinished_join_for, unfinished_joins, unfinished_restores, JoinControl,
    JoinedLibrary, RestoreFromCodeError,
};
pub use closing_step::ClosingStep;
pub use library_standing::{closed_library_standing, LibraryStanding, StandingState};
pub use track_decode::TrackDecode;

pub use bae_store::StorageSetupSteps;
pub use detail::{DetailSnapshot, LiveDetail};
pub use file_transfers::{FileTransferChange, FileTransfersWatch};
pub use local_lifecycle::{
    finish_deletion, finish_removals, remove_unopenable_library, unsent_before_removal,
    LibraryRemovalError, UnfinishedRemoval,
};
pub use manager::*;
pub use open_library::OpenLibrary;
#[cfg(any(test, feature = "test-utils", debug_assertions))]
pub use opening::bootstrap_on_fixture;
pub use opening::{bootstrap, bootstrap_prepared, BootstrapError, OpenFailure};
pub use outbox_watch::{
    OutboxTransfers, OutboxTransfersWatch, ReleaseUploadTransfer, UploadTransfer,
};
pub use saved_restore_codes::{saved_restore_codes, SavedRestoreCodesError};
pub use schema::SCHEMA;
pub use upload_progress::UploadBar;

pub use tokio_util::sync::CancellationToken;

/// One track of a save: its tags, its stored audio, and which of its audio
/// the saved file carries. Holds no open source; a save opens the files a
/// plan reads only while that track is being saved.
#[cfg(desktop)]
pub(crate) struct SaveTrackPlan {
    resolved: manager::ResolvedSaveTags,
    audio: bae_records::ResolvedTrackAudio,
    window: manager::SaveWindow,
    /// The ReplayGain tags the saved file carries; `None` when the save
    /// writes no loudness tags.
    replay_gain: Option<save::ReplayGainTags>,
}

/// Why the folder for SQLite's temporary tables couldn't be named.
#[cfg(any(target_os = "android", bae_phone))]
#[derive(Debug, thiserror::Error)]
#[error(transparent)]
pub struct TemporaryDirectoryError(#[from] coven::TemporaryDirectoryError);

#[cfg(any(target_os = "android", bae_phone))]
impl TemporaryDirectoryError {
    pub fn category(&self) -> bae_diagnostics::UiErrorCategory {
        bae_diagnostics::UiErrorCategory::Config
    }
}

/// Keep SQLite's temporary tables in `directory`, the app's cache folder, for
/// every library this process opens. SQLite finds no such folder on Android
/// by itself, and a temporary table that outgrows its connection's cache, as
/// a staged snapshot does, fails without one. Called at launch, before the
/// first library opens. The phones' build on a desktop host (`bae_phone`)
/// has it too, as the Android build's exports do.
#[cfg(any(target_os = "android", bae_phone))]
pub fn set_temporary_directory(directory: &std::path::Path) -> Result<(), TemporaryDirectoryError> {
    Ok(coven::Coven::set_temporary_directory(directory)?)
}
