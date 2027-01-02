//! One person's library whose copy on a device another device outdated, and
//! a reset or a restore of a copy that stops partway.

use crate::{restore_from_code, BootstrapStatus};
use bae_app_dir::AppDir;
use bae_store::configure_store;
use coven::Storage as _;
use tokio::sync::watch;

/// A library with S3 storage set up on `installation`, closed, with the
/// restore code its setup returned.
pub async fn connected_library(
    installation: &coven::Coven,
    storage: &std::sync::Arc<coven::MemoryStorage>,
    name: &str,
) -> (coven::StoreId, coven::DeviceId, String) {
    let handle = bae_store::test_devices::create_test_store(
        bae_store::test_devices::test_builder(installation).storage_connector(storage.clone()),
        crate::SCHEMA,
        name,
        "Test Device",
    )
    .await
    .unwrap();
    let setup = handle
        .setup_s3_storage(
            storage.config(),
            "owner-key".into(),
            coven::SecretText::new("owner-secret".into()),
            &|_| (),
        )
        .await
        .unwrap();
    let ids = (handle.store_id(), handle.device_id());
    handle.close().await.unwrap();
    (ids.0, ids.1, setup.restore_code.as_str().to_string())
}

/// The S3 key that [`connected_library`] set its library up with.
pub fn owner_key() -> coven::S3Credentials {
    coven::S3Credentials {
        access_key_id: "owner-key".into(),
        secret_access_key: coven::SecretText::new("owner-secret".into()),
    }
}

/// One person's library on S3, held by two of their devices: this device's
/// copy, and their phone, which then replaced their keys. This copy has synced
/// since and still holds the keys the phone replaced, so it can no longer
/// send; it is closed.
///
/// Building it takes over a second: a library that sets up S3 storage and
/// closes (about 0.5 s), the phone's restore from the code and its key
/// replacement (about 0.6 s), and the laptop's sync until it learns of the
/// replacement (about 0.2 s). A test process builds it once, and each test
/// that starts from it gets its own copy of the closed library's files, its
/// keychain and the storage's objects, so a restore over one copy changes no
/// other test's.
#[derive(Clone)]
pub struct KeysReplacedElsewhere {
    pub store: coven::StoreId,
    /// This device's id in its copy.
    pub device: coven::DeviceId,
    /// The restore code this copy was made with, which no longer restores.
    pub stale_code: String,
    /// The person's current restore code, from the phone.
    pub current_code: String,
}

/// A starting state that a test process builds once, as plain data: the files
/// and the keychain of a device whose libraries are closed, the objects of the
/// storage it syncs with, and the facts a test reads. Each test that starts
/// from it copies it into its own installation and storage.
struct Template<T> {
    installation: coven::InstallationCopy,
    storage: coven::MemoryLocationsCopy,
    /// Where the storage is, so a copy of it is found at the same place.
    config: coven::StorageConfig,
    state: T,
}

impl<T: Clone> Template<T> {
    /// The state that `build` leaves in an empty installation and storage.
    async fn built(
        build: impl AsyncFnOnce(&coven::Coven, &std::sync::Arc<coven::MemoryStorage>) -> T,
    ) -> Self {
        let app_dir = AppDir::temporary().unwrap();
        let installation = coven::Coven::in_memory(app_dir.coven_app_dir());
        let locations = coven::MemoryLocations::new(std::sync::Arc::new(coven::SystemClock));
        let config = coven::MemoryStorage::builder().build().unwrap().config();
        let storage = std::sync::Arc::new(locations.storage(&config).unwrap());
        let state = build(&installation, &storage).await;
        Self {
            installation: installation.copy().await.unwrap(),
            storage: locations.copy().await,
            config,
            state,
        }
    }

    /// This state in `installation`, which is empty, and the storage it syncs
    /// with.
    fn given_to(&self, installation: &coven::Coven) -> (std::sync::Arc<coven::MemoryStorage>, T) {
        installation.add_copy(&self.installation).unwrap();
        let locations = coven::MemoryLocations::new(std::sync::Arc::new(coven::SystemClock));
        locations.add_copy(&self.storage).unwrap();
        let storage = std::sync::Arc::new(locations.storage(&self.config).unwrap());
        (storage, self.state.clone())
    }
}

/// A closed library with S3 storage in `installation`, which is empty, and the
/// storage it syncs with, each a copy of the state this process built once.
pub async fn connected_copy(
    installation: &coven::Coven,
) -> (std::sync::Arc<coven::MemoryStorage>, coven::StoreId) {
    static TEMPLATE: tokio::sync::OnceCell<Template<coven::StoreId>> =
        tokio::sync::OnceCell::const_new();
    TEMPLATE
        .get_or_init(|| {
            Template::built(async |installation, storage| {
                connected_library(installation, storage, "Household").await.0
            })
        })
        .await
        .given_to(installation)
}

/// [`connected_copy`], whose reset on this device stopped once coven recorded
/// it. Each test stops its own, as coven copies no library whose replacement
/// is unfinished.
pub async fn stopped_reset(
    installation: &coven::Coven,
) -> (std::sync::Arc<coven::MemoryStorage>, coven::StoreId) {
    let (storage, store) = connected_copy(installation).await;
    let builder = bae_store::test_devices::test_builder(installation)
        .storage_connector(std::sync::Arc::new(storage.for_device()));
    stop_reset(installation, builder, store).await;
    (storage, store)
}

/// Reset `store` of `installation` through `builder`, stopping once coven
/// recorded the reset.
pub async fn stop_reset(
    installation: &coven::Coven,
    builder: coven::CovenBuilder,
    store: coven::StoreId,
) {
    let registering = RegisteringSeen::default();
    let diagnostics = bae_diagnostics::Diagnostics::noop();
    let reset = crate::reset_device(
        builder,
        store,
        "Laptop",
        |status| registering.watch(status),
        &diagnostics,
    );
    stop_once_recorded(installation, &registering, reset).await;
}

/// [`KeysReplacedElsewhere`] in `installation`, which is empty, and the
/// storage it syncs with, each a copy of the state this process built once.
pub async fn keys_replaced_elsewhere(
    installation: &coven::Coven,
) -> (std::sync::Arc<coven::MemoryStorage>, KeysReplacedElsewhere) {
    static TEMPLATE: tokio::sync::OnceCell<Template<KeysReplacedElsewhere>> =
        tokio::sync::OnceCell::const_new();
    TEMPLATE
        .get_or_init(|| Template::built(build_keys_replaced_elsewhere))
        .await
        .given_to(installation)
}

/// [`keys_replaced_elsewhere`], where a restore of the library over this
/// device's copy with the person's current code stopped after coven recorded
/// it and before this device registered: the device goes offline as the
/// restore starts to register it. Each test stops its own, as
/// [`stopped_reset`] says.
pub async fn stopped_restore(
    installation: &coven::Coven,
) -> (std::sync::Arc<coven::MemoryStorage>, coven::StoreId) {
    let (storage, replaced) = keys_replaced_elsewhere(installation).await;
    let device = std::sync::Arc::new(storage.for_device());
    let (_sender, cancel) = watch::channel(false);
    let stopped = crate::restore_replacing_device(
        bae_store::test_devices::test_builder(installation).storage_connector(device.clone()),
        replaced.store,
        &replaced.current_code,
        Some(owner_key()),
        "Laptop",
        |status| {
            if status == coven::BootstrapStatus::Registering.into() {
                device.set_online(false);
            }
        },
        |_| {},
        &cancel,
        &bae_diagnostics::Diagnostics::noop(),
    )
    .await;
    let Err(stopped) = stopped else {
        panic!("the restore registered a device that is offline");
    };
    assert!(replacement_recorded(installation).await, "coven recorded no restore: {stopped:?}");
    (storage, replaced.store)
}

async fn build_keys_replaced_elsewhere(
    installation: &coven::Coven,
    storage: &std::sync::Arc<coven::MemoryStorage>,
) -> KeysReplacedElsewhere {
    let (store, device, stale_code) = connected_library(installation, storage, "Household").await;
    let phone_app_dir = AppDir::temporary().unwrap();
    let (_sender, cancel) = watch::channel(false);
    let phone = restore_from_code(
        bae_store::test_devices::test_builder(
            &installation.another_device(phone_app_dir.coven_app_dir()),
        )
        .storage_connector(std::sync::Arc::new(storage.for_device())),
        &stale_code,
        Some(owner_key()),
        "Phone",
        |_| {},
        &cancel,
        &bae_diagnostics::Diagnostics::noop(),
    )
    .await
    .unwrap();
    let current_code = phone.replace_member_keys().await.unwrap();
    phone.close().await.unwrap();
    // This copy learns of the replacement the way the app does, from sync.
    let laptop =
        configure_store(bae_store::test_devices::test_builder(installation), crate::SCHEMA)
            .storage_connector(std::sync::Arc::new(storage.for_device()))
            .open(store, |_| ())
            .await
            .unwrap();
    laptop.start_sync().await.unwrap();
    tokio::time::timeout(bae_util::test_channels::HANG_GUARD, async {
        let mut status = laptop.test_sync_status();
        while !matches!(
            laptop.restore_code().await,
            Err(coven::SyncError::MemberKeysReplaced { .. })
        ) {
            laptop.sync_now();
            status.next().await;
        }
    })
    .await
    .unwrap();
    laptop.close().await.unwrap();
    KeysReplacedElsewhere {
        store,
        device,
        stale_code,
        current_code: current_code.as_str().to_string(),
    }
}

/// Poll `work` one step at a time and drop it at the first step after which
/// `stopped` holds, as when the app quits there.
pub async fn stop_once<T, Stopped: std::future::Future<Output = bool>>(
    work: impl std::future::Future<Output = T>,
    stopped: impl Fn() -> Stopped,
) {
    let mut work = std::pin::pin!(work);
    loop {
        let step = std::future::poll_fn(|cx| {
            std::task::Poll::Ready(std::future::Future::poll(work.as_mut(), cx))
        })
        .await;
        assert!(step.is_pending(), "the work finished before it was seen to stop");
        if stopped().await {
            return;
        }
        tokio::task::yield_now().await;
    }
}

/// Whether a restore or a reset has reported that it registers the device.
/// Coven records the replacement only after that report, so a test that
/// stops the work at its record lists the installation's stores only from
/// then on, not at each of the work's earlier steps.
#[derive(Default)]
pub struct RegisteringSeen(std::sync::atomic::AtomicBool);

impl RegisteringSeen {
    pub fn seen(&self) -> bool {
        self.0.load(std::sync::atomic::Ordering::Relaxed)
    }

    /// The work's `on_status`.
    pub fn watch(&self, status: impl Into<BootstrapStatus>) {
        if status.into() == coven::BootstrapStatus::Registering.into() {
            self.0.store(true, std::sync::atomic::Ordering::Relaxed);
        }
    }
}

/// Drop `replacing` at the first step after which coven lists its
/// replacement as unfinished: its record. `registering` is the status
/// watcher that `replacing` reports to. Coven registers the device in a task
/// of its own, which that step may have started and which then goes on, so
/// the device may register or not.
pub async fn stop_once_recorded<T>(
    installation: &coven::Coven,
    registering: &RegisteringSeen,
    replacing: impl std::future::Future<Output = T>,
) {
    stop_once(replacing, || async {
        registering.seen() && replacement_recorded(installation).await
    })
    .await;
}

/// Whether coven lists a store of `installation` whose replacement is
/// unfinished.
async fn replacement_recorded(installation: &coven::Coven) -> bool {
    installation.stores().await.unwrap().iter().any(|listed| {
        matches!(
            listed,
            coven::ListedStore::Readable(coven::StoreInfo {
                unfinished: Some(coven::Unfinished::Replacement(_)),
                ..
            })
        )
    })
}
