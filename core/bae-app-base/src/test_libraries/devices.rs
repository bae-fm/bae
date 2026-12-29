//! Isolated installations of one person's library over shared memory
//! storage, each running the library: the device that created it, and
//! devices restored from its code. The stores under them are made, synced
//! and compared by `bae_store::test_devices`.
use std::sync::Arc;

use crate::LibraryManager;
use bae_app_dir::AppDir;
use bae_store::test_devices::{self as stores, SyncCycles};
use bae_store::Store;

pub struct TestDevice {
    library: RunningLibrary,
    /// What opening the device's store again needs: its installation, its
    /// app directory and its connection to the shared storage.
    installation: coven::Coven,
    app: AppDir,
    storage: Arc<coven::MemoryStorage>,
    /// The clock and ids every device of the library runs on.
    sources: super::TestSources,
}

/// The library a device runs over its open store, with the record of its
/// sync cycles.
struct RunningLibrary {
    manager: LibraryManager,
    transfers: bae_transfers::Transfers,
    store: Store,
    records: bae_records::Records,
    membership: bae_members::Membership,
    profiles: bae_members::Profiles,
    cycles: SyncCycles,
}

impl TestDevice {
    pub fn manager(&self) -> &LibraryManager {
        &self.library.manager
    }

    pub fn store(&self) -> &Store {
        &self.library.store
    }

    /// The device's transfers.
    pub fn transfers(&self) -> &bae_transfers::Transfers {
        &self.library.transfers
    }

    pub fn records(&self) -> &bae_records::Records {
        &self.library.records
    }

    pub fn membership(&self) -> &bae_members::Membership {
        &self.library.membership
    }

    /// The library's people.
    pub fn profiles(&self) -> &bae_members::Profiles {
        &self.library.profiles
    }

    /// How many operations of the kind `kind` coven lists on this device.
    pub async fn operations_of_kind(&self, kind: &str) -> i64 {
        self.store()
            .read_row(OperationCountOfKindParams { kind: kind.into() })
            .await
            .expect("read the operations coven lists")
            .listed
    }

    /// Idle sync passes of this device at most [`stores::SYNC_OFTEN`] apart
    /// until the guard drops, for a test that waits for a change another
    /// device made.
    pub fn sync_often(&self) -> coven::SyncOftenGuard {
        self.store().sync_often(stores::SYNC_OFTEN)
    }

    /// Stop the device's sync loop: the pass running ends first, and once
    /// this returns no pass or upload runs until sync starts again.
    pub async fn stop_sync(&self) {
        stores::stop_sync(self.store()).await;
    }

    /// This device's connection to the shared storage; taking it offline
    /// leaves the other device's online.
    pub fn storage(&self) -> &coven::MemoryStorage {
        &self.storage
    }

    /// Run this device's cycles until `condition` holds, or fail naming
    /// `what`. It requests passes of this device only, so the other device
    /// runs only the passes its own work starts.
    pub async fn wait_until<F, Fut>(&self, what: &str, condition: F)
    where
        F: Fn() -> Fut,
        Fut: std::future::Future<Output = bool>,
    {
        stores::wait_until(self.store(), &self.library.cycles, what, condition).await;
    }
}

/// A library on S3 memory storage, created and connected by its first device,
/// which has synced. More of the person's devices restore from its code.
pub struct DeviceLibrary {
    first: TestDevice,
    storage: Arc<coven::MemoryStorage>,
    sources: super::TestSources,
}

pub struct TwoDevices {
    library: DeviceLibrary,
    b: TestDevice,
}

/// Run `test` over a library's first device on a runtime with a deep stack:
/// restoration and snapshot installation recurse further than a default test
/// thread allows. The first device is closed before the runtime ends, as
/// closing a library in the bridge does: a device still syncing as its runtime
/// shuts down has its next database call cancelled, which coven reports as a
/// panic. The test closes each device it restores the same way. A test that
/// panics prints what the first device's sync was doing.
pub fn run_library_test<F>(test: F)
where
    F: AsyncFnOnce(&DeviceLibrary) + Send + 'static,
{
    stores::on_device_runtime(async move || {
        let library = DeviceLibrary::new().await;
        let ran = stores::catching(test(&library)).await;
        if let Err(panic) = ran {
            stores::resume_after_report(panic, &[library.first.named_sync("the first device")])
                .await;
        }
        library.first.close().await;
    });
}

/// [`run_library_test`] giving the test the library's first device to change,
/// as a test of one device that reopens its own store needs.
#[cfg(test)]
pub(crate) fn run_first_device_test<F>(test: F)
where
    F: AsyncFnOnce(&mut TestDevice) + Send + 'static,
{
    stores::on_device_runtime(async move || {
        let mut library = DeviceLibrary::new().await;
        let ran = stores::catching(test(&mut library.first)).await;
        if let Err(panic) = ran {
            stores::resume_after_report(panic, &[library.first.named_sync("the first device")])
                .await;
        }
        library.first.close().await;
    });
}

/// [`run_library_test`] over the library's first device and one device
/// restored from it; both are closed before the runtime ends. The test may
/// open either device's store again (`TestDevice::reopen_with`).
///
/// Making the two takes about 1 s, half for each: coven creates a store with
/// its keys, sets up S3 storage and syncs, and the second device restores
/// from the first's code. A test of this takes at least that. A test that
/// panics prints what each device's sync was doing.
pub fn run_two_device_test<F>(test: F)
where
    F: AsyncFnOnce(&mut TwoDevices) + Send + 'static,
{
    stores::on_device_runtime(async move || {
        let mut devices = TwoDevices::new().await;
        let ran = stores::catching(test(&mut devices)).await;
        if let Err(panic) = ran {
            stores::resume_after_report(
                panic,
                &[devices.a().named_sync("device A"), devices.b().named_sync("device B")],
            )
            .await;
        }
        devices.close().await;
    });
}

impl DeviceLibrary {
    /// Another of the person's devices, paired with `code`, a pairing code
    /// the first device showed, as the app pairs one, and syncing. It
    /// returns once the first device approved the request; `None` when the
    /// pairing ended first.
    pub async fn pair(
        &self,
        code: &str,
        credentials: Option<coven::S3Credentials>,
        name: &str,
    ) -> Option<TestDevice> {
        let app = AppDir::temporary().unwrap();
        let installation = self.sources.installation(app.coven_app_dir());
        let storage = Arc::new(self.storage.for_device());
        let code = bae_members::membership::entered(code);
        let handle = stores::pair_store(
            crate::SCHEMA,
            &installation,
            &self.sources,
            storage.clone(),
            &code,
            credentials,
            name,
        )
        .await?;
        let device = device(app, handle, installation, storage, self.sources.clone()).await;
        device.store().start_sync().await.unwrap();
        Some(device)
    }
}

impl TwoDevices {
    pub fn a(&self) -> &TestDevice {
        &self.library.first
    }

    pub fn b(&self) -> &TestDevice {
        &self.b
    }

    pub fn a_mut(&mut self) -> &mut TestDevice {
        &mut self.library.first
    }

    pub fn b_mut(&mut self) -> &mut TestDevice {
        &mut self.b
    }
}

impl DeviceLibrary {
    async fn new() -> Self {
        let sources = super::TestSources::system();
        let storage = Arc::new(
            coven::MemoryStorage::builder().clock(sources.clock().clone()).build().unwrap(),
        );
        let app = AppDir::temporary().unwrap();
        let (installation, handle) = stores::create_first_store(
            crate::SCHEMA,
            &app.coven_app_dir(),
            &sources,
            storage.clone(),
        )
        .await;
        let first = device(app, handle, installation, storage.clone(), sources.clone()).await;
        Self { first, storage, sources }
    }

    /// The device that created the library.
    pub fn first(&self) -> &TestDevice {
        &self.first
    }

    /// Another of the person's devices, restored from `code`, a restore code
    /// the first device showed, as the app restores one: read back as a
    /// person enters it, in its groups or not, and syncing.
    pub(crate) async fn restore(&self, code: &str, name: &str) -> TestDevice {
        let app = AppDir::temporary().unwrap();
        let installation = self.sources.installation(app.coven_app_dir());
        let storage = Arc::new(self.storage.for_device());
        let code = bae_members::membership::entered(code);
        let handle = stores::restore_store(
            crate::SCHEMA,
            &installation,
            &self.sources,
            storage.clone(),
            &code,
            name,
        )
        .await;
        let device = device(app, handle, installation, storage, self.sources.clone()).await;
        device.store().start_sync().await.unwrap();
        device
    }
}

impl TwoDevices {
    async fn new() -> Self {
        let library = DeviceLibrary::new().await;
        let code = library.first.store().generate_restore_code().await.unwrap();
        let b = library.restore(&code, "Device B").await;
        Self { library, b }
    }

    /// Close both devices' libraries.
    async fn close(&self) {
        for device in [self.a(), &self.b] {
            device.close().await;
        }
    }

    /// Stop both loops before making concurrent offline edits.
    pub async fn pause(&self) {
        for device in [self.a(), &self.b] {
            device.stop_sync().await;
        }
    }

    pub async fn resume(&self) {
        for device in [self.a(), &self.b] {
            device.store().start_sync().await.unwrap();
        }
    }

    /// Run cycles on both devices until `settled` holds for both and neither
    /// holds anything back, or fail with what each device's last cycle
    /// reported.
    pub async fn settle(&self, what: &str, settled: impl AsyncFn(&'static str, &Store) -> bool) {
        stores::settle(synced(self.a()), synced(&self.b), what, || async {
            settled("A", self.a().store()).await && settled("B", self.b.store()).await
        })
        .await;
    }

    /// Run cycles until the read each `compared()` makes returns the same
    /// values on both devices and neither holds anything back: each has
    /// pulled what the other wrote.
    pub async fn converge_rows<Q, V>(&self, compared: impl Fn() -> stores::ComparedRead<Q, V>)
    where
        Q: stores::ComparedStatement,
        V: std::fmt::Debug,
    {
        stores::converge_rows(synced(self.a()), synced(&self.b), compared).await;
    }
}

impl TestDevice {
    /// The record of the device's sync, under the name a failed test prints it
    /// by.
    fn named_sync<'a>(&'a self, name: &'a str) -> (&'a str, &'a SyncCycles) {
        (name, &self.library.cycles)
    }

    /// Close the device's library: stop its sync loop, end the manager's
    /// tasks and close its store.
    pub async fn close(&self) {
        self.library.manager.close().await.expect("close the device's library");
    }

    /// Close the device's library and open its store again on `schema` in
    /// place of bae's own, as an update of the app that brings a new schema
    /// does (`Schema::raised_by`), then sync again.
    pub async fn reopen_with(&mut self, schema: &'static bae_store::Schema) {
        self.close().await;
        self.open_again(schema).await;
        self.store().start_sync().await.unwrap();
    }

    /// Leave the device holding a copy of its store that is behind storage,
    /// as restoring a backup after the device uploaded more does: close the
    /// library and keep a copy of its store's folder, open it again and run
    /// `newer`, wait until the device has sent every write, then close it,
    /// put the kept copy back and open that. Sync stays stopped until the
    /// test starts it.
    pub async fn restore_backup_behind(&mut self, newer: impl AsyncFnOnce(&TestDevice)) {
        let store_dir = self.installation.store_dir(&self.store().store_id());
        let backup = bae_util::test_files::TestFolder::new();
        self.close().await;
        store_dir.copy_files(backup.path());
        self.open_again(crate::SCHEMA).await;
        self.store().start_sync().await.unwrap();
        newer(&*self).await;
        self.wait_until("the device has sent the newer writes", || async {
            self.store().unsent_before_removal().await.unwrap().writes == 0
        })
        .await;
        self.close().await;
        store_dir.restore_files(backup.path());
        self.open_again(crate::SCHEMA).await;
    }

    /// Open the device's closed store again on `schema`, then run its library
    /// over it.
    async fn open_again(&mut self, schema: &'static bae_store::Schema) {
        let handle = stores::reopen_store(
            schema,
            &self.installation,
            &self.sources,
            self.storage.clone(),
            self.store().store_id(),
        )
        .await;
        self.library = RunningLibrary::new(self.app.clone(), handle, &self.sources).await;
    }
}

/// The store a device runs and the record of its sync cycles, which the
/// stores' sync helpers read together.
fn synced(device: &TestDevice) -> (&Store, &SyncCycles) {
    (&device.library.store, &device.library.cycles)
}

async fn device(
    app: AppDir,
    handle: coven::CovenHandle,
    installation: coven::Coven,
    storage: Arc<coven::MemoryStorage>,
    sources: super::TestSources,
) -> TestDevice {
    TestDevice {
        library: RunningLibrary::new(app.clone(), handle, &sources).await,
        installation,
        app,
        storage,
        sources,
    }
}

impl RunningLibrary {
    async fn new(
        app_dir: AppDir,
        handle: coven::CovenHandle,
        sources: &super::TestSources,
    ) -> Self {
        let store = sources.store(handle);
        let library = crate::test_libraries::TestLibrary::open(
            store.clone(),
            app_dir,
            bae_catalogs::fake_catalogs::FakeCatalogs::offline().providers(),
            bae_util::http::Http::for_test(),
        )
        .await;
        let manager = LibraryManager::clone(library.manager());
        let cycles = SyncCycles::follow(&store).await;
        Self {
            manager,
            transfers: library.transfers().clone(),
            store,
            records: library.records().clone(),
            membership: library.membership().clone(),
            profiles: library.profiles().clone(),
            cycles,
        }
    }
}

#[cfg(test)]
#[path = "devices_tests.rs"]
mod tests;

// How many operations of the kind `kind` coven lists.
coven::read!(
    OperationCountOfKind(kind: String) { listed: i64 },
    r#"
    SELECT COUNT(*) AS listed
    FROM coven_operations AS operation
    WHERE operation.kind = :kind
"#
);
