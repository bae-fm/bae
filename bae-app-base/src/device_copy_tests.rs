use super::*;
use std::sync::Arc;

/// A device of the phones' build on a desktop host: its app directory, its
/// installation over it and the storage its libraries sync with.
struct Device {
    app_dir: bae_app_dir::AppDir,
    installation: coven::Coven,
    storage: coven::MemoryLocations,
}

impl Device {
    fn new() -> Self {
        let app_dir = bae_app_dir::AppDir::temporary().unwrap();
        let installation = coven::Coven::in_memory(app_dir.coven_app_dir());
        Self { app_dir, installation, storage: coven::MemoryLocations::new(clock()) }
    }

    async fn copy(&self) -> DeviceCopy {
        DeviceCopy::take(&self.app_dir, &self.installation, &self.storage, clock()).await.unwrap()
    }

    async fn write(&self, copy: &DeviceCopy) -> Result<(), DeviceCopyError> {
        copy.write_into(&self.app_dir, &self.installation, &self.storage).await
    }
}

fn clock() -> coven::ClockRef {
    Arc::new(coven::SystemClock)
}

/// A library of the device a copy was taken of opens on the device the copy
/// is written into, which names it as the library last opened.
#[tokio::test]
async fn a_copy_s_library_opens_on_the_device_it_is_written_into() {
    let source = Device::new();
    let store = source
        .installation
        .create_closed_store("Household", Arc::new(coven::UuidIds))
        .await
        .unwrap();
    source.app_dir.save_active_library(store.id()).unwrap();
    let device = Device::new();

    device.write(&source.copy().await).await.unwrap();

    assert_eq!(device.app_dir.active_library_id().unwrap(), Some(store.id().to_string()));
    let handle = device
        .installation
        .builder()
        .synced_tables(Vec::new())
        .migrations(Vec::new())
        .open(store.id(), |_| ())
        .await
        .unwrap();
    handle.close().await.unwrap();
}

#[tokio::test]
async fn a_copy_refuses_a_device_that_holds_its_library() {
    let source = Device::new();
    source.installation.create_closed_store("Household", Arc::new(coven::UuidIds)).await.unwrap();
    let copy = source.copy().await;
    let device = Device::new();
    device.write(&copy).await.unwrap();

    let refused = device.write(&copy).await.unwrap_err();

    assert!(matches!(refused, DeviceCopyError::Installation(_)), "{refused}");
}
