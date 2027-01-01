//! Readers for a release file: the coven file its row references, read
//! through coven from wherever coven has it.
use super::*;
use bae_store::live_results::LiveResults;

/// The release files' streams and the device that holds a file this device
/// can't read, for the readers of a track's bytes, which hold this and never
/// the records or the store.
#[async_trait::async_trait]
impl bae_store::ReleaseFileSource for Records {
    async fn open(
        &self,
        file: coven::FileId,
        lease: &coven::FileLease,
    ) -> Result<bae_store::FileStream, DbError> {
        let file = self.store.file_ref(file).await?;
        Ok(self.store.open_file_stream(&file, lease).await?)
    }

    async fn other_device(
        &self,
        device: coven::DeviceId,
    ) -> Result<bae_store::OtherDevice, bae_store::OtherDeviceError> {
        self.store.registered_other_device(device).await
    }

    fn way_to_storage(
        &self,
    ) -> LiveResults<coven::LiveQuery<bae_store::network::WayToStorage, DbError>> {
        self.store.results(bae_store::network::subscribe_way_to_storage(&self.store))
    }

    fn storage_needed(&self) {
        self.store.computer_needed();
    }

    fn clock(&self) -> coven::ClockRef {
        self.store.clock()
    }
}

impl Records {
    /// The bytes of the release file whose row references the coven file
    /// `file`, read in one place of `lease`.
    pub async fn read_release_file(
        &self,
        file: coven::FileId,
        lease: &coven::FileLease,
    ) -> Result<Vec<u8>, DbError> {
        let file = self.store.file_ref(file).await?;
        Ok(self.read_whole_file(&file, lease).await?)
    }
}
