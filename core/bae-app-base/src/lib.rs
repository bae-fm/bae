mod activity_bars;
mod assembly;
mod bootstrap;
mod closing_step;
#[cfg(all(feature = "dev-reset", unix))]
pub mod dev_reset;
#[cfg(any(test, bae_phone))]
mod device_copy;
mod download_sources;
#[cfg(any(test, feature = "test-utils"))]
pub mod followed;
pub mod library_name;
mod library_standing;
mod local_lifecycle;
pub mod manager;
#[cfg(feature = "memory-storage")]
mod memory_storage;
mod open_library;
mod opening;
mod saved_restore_codes;
mod schema;
mod startup;
pub mod sync;
#[cfg(all(desktop, any(test, feature = "test-utils")))]
pub mod test_libraries;
pub use activity_bars::{
    ActivityBarChange, ActivityBarsWatch, ActivityLine, DownloadBarWatch, SyncingBarWatch,
    UploadBarWatch,
};
#[cfg(any(test, feature = "test-utils"))]
pub use assembly::ServicesStartError;
pub use assembly::{open_library_manager, start_library_services, PlaybackOutput};
#[cfg(any(test, bae_phone))]
pub use bae_store::StorageSetupSteps;
pub use bootstrap::{
    create_library, discard_unfinished_installation, finish_reset_signed_in, invited_library,
    join_cancellable, join_with_invite, join_with_pairing, replacement_cancellable,
    reset_cancellable, reset_device, reset_device_signed_in, restore_from_code,
    restore_from_saved_code, restore_replacing_device, resume_join, resume_replacement,
    resume_restore, unfinished_join_for, unfinished_setup, BootstrapStatus, JoinControl,
    JoinedLibrary, RestoreFromCodeError, UnfinishedSetup,
};
pub use closing_step::ClosingStep;
#[cfg(any(test, bae_phone))]
pub use device_copy::{DeviceCopy, DeviceCopyError};
pub use library_standing::{closed_library_standing, LibraryStanding, StandingState};
pub use local_lifecycle::{
    before_removal, finish_deletion, finish_removals, remove_unopenable_library, BeforeRemoval,
    LibraryRemovalError, UnfinishedRemoval,
};
pub use manager::*;
#[cfg(feature = "memory-storage")]
pub use memory_storage::MemoryStorage;
pub use open_library::OpenLibrary;
pub use opening::{
    bootstrap, BootstrapError, LibrarySource, OpenFailure, OpenProgressReport, ReceiverDiscovery,
    RegisteredLibrary,
};
pub use saved_restore_codes::saved_restore_codes;
pub use schema::SCHEMA;
pub use startup::{LibraryOpener, LibraryStart, OpenOutcome, StartWork, Startup, StartupAnswer};

pub use tokio_util::sync::CancellationToken;

/// Why the folder for SQLite's temporary tables couldn't be named.
#[cfg(any(target_os = "android", bae_phone))]
#[derive(Debug, thiserror::Error)]
#[error(transparent)]
pub struct TemporaryDirectoryError(#[from] coven::TemporaryDirectoryError);

#[cfg(any(target_os = "android", bae_phone))]
impl bae_diagnostics::TypedError for TemporaryDirectoryError {
    fn record(&self, fields: &mut bae_diagnostics::ErrorFields) {
        fields.kind(bae_diagnostics::error_kind!(name TemporaryDirectoryError));
        fields.cause(&self.0);
    }
}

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
