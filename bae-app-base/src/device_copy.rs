//! A copy of what a device of the phones' build on a desktop host holds, whose
//! keys and storage stay in memory: an Android interaction test's process
//! builds a device's libraries once and writes a copy into each test's device.

/// What a device holds: bae's own files under its app directory, its
/// installation's stores and keychain, and the in-memory storage its
/// libraries sync with.
pub struct DeviceCopy {
    files: bae_app_dir::AppDirFiles,
    installation: coven::InstallationCopy,
    storage: coven::MemoryLocations,
}

/// Why a device's copy could not be taken or written.
#[derive(Debug, thiserror::Error)]
pub enum DeviceCopyError {
    #[error(transparent)]
    AppDir(#[from] bae_app_dir::AppDirError),
    #[error(transparent)]
    Installation(#[from] coven::InstallationCopyError),
    #[error(transparent)]
    Storage(#[from] coven::StorageError),
}

impl DeviceCopy {
    /// A copy of what the device of `app_dir`, `installation` and `storage`
    /// holds, taken while none of its libraries is open. `clock` times the
    /// copy's storage.
    pub async fn take(
        app_dir: &bae_app_dir::AppDir,
        installation: &coven::Coven,
        storage: &coven::MemoryLocations,
        clock: coven::ClockRef,
    ) -> Result<Self, DeviceCopyError> {
        let copied = coven::MemoryLocations::new(clock);
        copied.add_copies(storage).await?;
        Ok(Self {
            files: app_dir.files()?,
            installation: installation.copy().await?,
            storage: copied,
        })
    }

    /// Write this copy into the device of `app_dir`, `installation` and
    /// `storage`, which holds none of its libraries yet: its libraries then
    /// open there as they did on the device the copy was taken of, and a
    /// write to either device's storage leaves the other's as it was.
    /// Refuses a library or a storage location the device holds already.
    pub async fn write_into(
        &self,
        app_dir: &bae_app_dir::AppDir,
        installation: &coven::Coven,
        storage: &coven::MemoryLocations,
    ) -> Result<(), DeviceCopyError> {
        storage.add_copies(&self.storage).await?;
        installation.add_copy(&self.installation)?;
        Ok(app_dir.add_files(&self.files)?)
    }
}

#[cfg(test)]
#[path = "device_copy_tests.rs"]
mod tests;
