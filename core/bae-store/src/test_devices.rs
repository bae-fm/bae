//! Isolated installations of one person's library over shared memory
//! storage, at the store level: making the first device's store, restoring
//! another of the person's devices from its code, and running two devices'
//! sync until they agree. Nothing a crate above uses holds a device's store;
//! the harness a test runs on holds each device and passes its parts in.

use std::sync::Arc;

use bae_util::test_channels::HANG_GUARD;
use coven::Storage;
use futures_util::FutureExt;

use crate::Store;

/// A builder over `installation` on the system clock and the ids it times,
/// for a test that opens no library services over what it builds.
pub fn test_builder(installation: &coven::Coven) -> coven::CovenBuilder {
    crate::TestSources::system().builder(installation)
}

/// The name of the person who creates a test store.
pub const TEST_CREATOR: &str = "Test Creator";

/// Create a store named `name` on `builder` configured as bae's store on
/// `schema`, registering this device as `device_name`, with
/// [`TEST_CREATOR`] as its first member: coven records their name and a
/// private circle for them as it creates the store, a schema's joining
/// write gives them their profile from those facts, and the schema's first
/// write writes the rows every library starts with.
pub async fn create_test_store(
    builder: coven::CovenBuilder,
    schema: &'static crate::Schema,
    name: &str,
    device_name: &str,
) -> Result<coven::CovenHandle, coven::StoreCreationError> {
    crate::configure_store(builder, schema)
        .create_store(
            name,
            device_name,
            TEST_CREATOR,
            |member| format!("test-creator:{member}"),
            &[],
            schema.first_write(),
        )
        .await
}

/// The S3 key the library's storage is reached with on every device.
pub fn owner_credentials() -> coven::S3Credentials {
    coven::S3Credentials {
        access_key_id: "owner-key".into(),
        secret_access_key: coven::SecretText::new("owner-secret".into()),
    }
}

/// The library's store on `schema` as its first device has it, in a new
/// installation at `coven_app_dir`: a copy of the blank store
/// ([`crate::test_fixtures::kept_store::blank_store_in`]) with its storage set
/// up on `storage`, once it has synced.
pub async fn create_first_store(
    schema: &'static crate::Schema,
    coven_app_dir: &std::path::Path,
    sources: &crate::TestSources,
    storage: Arc<coven::MemoryStorage>,
) -> (coven::Coven, coven::CovenHandle) {
    let (installation, handle) = crate::test_fixtures::kept_store::blank_store_in(
        schema,
        coven_app_dir,
        sources,
        |builder| builder.storage_connector(storage.clone()),
    )
    .await;
    let credentials = owner_credentials();
    handle
        .setup_s3_storage(
            storage.config(),
            credentials.access_key_id,
            credentials.secret_access_key,
            &|_| (),
        )
        .await
        .unwrap();
    handle.test_sync_status().wait_for(|status| status.state == coven::SyncState::Synced).await;
    (installation, handle)
}

/// Restore another of the person's devices into `installation` from `code`,
/// a restore code the first device showed, as the app restores one, on
/// `schema` over `storage`, that device's own connection to the library's
/// storage.
pub async fn restore_store(
    schema: &'static crate::Schema,
    installation: &coven::Coven,
    sources: &crate::TestSources,
    storage: Arc<coven::MemoryStorage>,
    code: &str,
    name: &str,
) -> coven::CovenHandle {
    let builder =
        crate::configure_store(sources.builder(installation), schema).storage_connector(storage);
    let (_sender, cancel) = tokio::sync::watch::channel(false);
    coven::restore_from_code(builder, code, Some(owner_credentials()), name, |_| {}, &cancel)
        .await
        .unwrap()
}

/// Pair another of the person's devices into `installation` with `code`, a
/// pairing code the first device showed, on `schema` over `storage`, with
/// `credentials` when the code carries no key. It returns once the showing
/// device has approved the request, or `None` when the pairing ended first.
pub async fn pair_store(
    schema: &'static crate::Schema,
    installation: &coven::Coven,
    sources: &crate::TestSources,
    storage: Arc<coven::MemoryStorage>,
    code: &str,
    credentials: Option<coven::S3Credentials>,
    name: &str,
) -> Option<coven::CovenHandle> {
    let builder =
        crate::configure_store(sources.builder(installation), schema).storage_connector(storage);
    let control = coven::JoinControl::new();
    let _checking = control.check_often(SYNC_OFTEN);
    coven::join_with_pairing(builder, code, credentials, name, |_| {}, &control).await.unwrap()
}

/// How far apart a device's idle sync passes, and a join's checks for approval,
/// run in a test that waits for a change another device made: coven's idle pass
/// comes every 30 seconds and the app's waiting screens check every 5, and each
/// such wait would last that long. A test holds a pass this often with
/// `Store::sync_often`.
pub const SYNC_OFTEN: std::time::Duration = std::time::Duration::from_millis(100);

/// Open the device's store `store` again on `schema`, as the app opens a
/// library: a schema `Schema::raised_by` raised is an update of the app that
/// brings a new schema.
pub async fn reopen_store(
    schema: &'static crate::Schema,
    installation: &coven::Coven,
    sources: &crate::TestSources,
    storage: Arc<coven::MemoryStorage>,
    store: coven::StoreId,
) -> coven::CovenHandle {
    crate::configure_store(sources.builder(installation), schema)
        .storage_connector(storage)
        .open(store, |_| ())
        .await
        .expect("open the device's store again")
}

/// The store over `handle`, stamping its writes by `clock`, for a test that
/// opens no library services over it: it carries no [`crate::TestSources`]
/// (use [`crate::TestSources::store`] for one a library opens over). A bug
/// one of its calls carries back fails the test as the store drops.
pub fn store_under(handle: coven::CovenHandle, clock: coven::ClockRef) -> Store {
    Store::new(handle, clock, coven::task::HeardBugs::shared())
}

/// How `store`'s last pass ended and when a pass last reached the end
/// of the sequence, as coven's sync status row keeps them, live: a pass
/// that ends synced moves the time, and one that fails changes how it
/// ended.
fn pass_ends(
    store: &Store,
) -> coven::LiveQuery<(Option<coven::LastPass>, Option<i64>), crate::DbError> {
    store.subscribe_row(PassEndParams {}).process(|end| Ok((end.last_pass, end.last_synced)))
}

// How the device's last sync pass ended, and when sync last finished.
coven::read!(
    PassEnd { last_pass: Option<coven::LastPass> },
    r#"
    SELECT status.last_pass AS last_pass, status.last_synced AS last_synced
    FROM coven_sync_status AS status
"#
);

/// Stop the device's sync loop: the pass running ends first, and once this
/// returns no pass or upload runs until sync starts again.
pub async fn stop_sync(store: &Store) {
    store.stop_sync().await.unwrap();
}

/// What a device's sync did and is doing, for as long as the record lives:
/// what a test that never got where it waited for names.
pub struct SyncCycles {
    store: Store,
    heard: tokio::sync::watch::Receiver<Heard>,
    /// How the last pass stood as the record began.
    standing: String,
    _watcher: tokio::task::JoinHandle<()>,
}

/// The sync status row's last pass and last synced time.
type PassEnds = (Option<coven::LastPass>, Option<i64>);

/// What a [`SyncCycles`] has heard since it began.
struct Heard {
    /// The row as the last read that succeeded gave it.
    row: PassEnds,
    /// How the latest pass to end ended.
    ended: Option<String>,
    /// Why the latest read of the row failed, until one succeeds.
    unread: Option<String>,
}

impl Heard {
    /// Nothing heard, over `row` as the record begins.
    fn new(row: PassEnds) -> Self {
        Self { row, ended: None, unread: None }
    }

    /// Take one result of the live query of the row. After a failed read the
    /// query gives the next row even when the row has not changed, which is no
    /// pass's end.
    fn hear(&mut self, read: Result<PassEnds, crate::DbError>) {
        match read {
            Ok(row) => {
                if row != self.row {
                    self.ended = Some(end_text(&row));
                    self.row = row;
                }
                self.unread = None;
            }
            Err(error) => self.unread = Some(error.to_string()),
        }
    }
}

impl SyncCycles {
    /// Record how each pass of `store` ends once this returns: the last pass
    /// as it stands is no cycle.
    pub async fn follow(store: &Store) -> Self {
        let mut ends = pass_ends(store);
        let standing = ends
            .next_inline()
            .await
            .expect("the live query of the last pass is open")
            .expect("read how the last pass ended");
        let began = end_text(&standing);
        let (record, heard) = tokio::sync::watch::channel(Heard::new(standing));
        #[expect(
            clippy::disallowed_methods,
            reason = "test support: the watcher ends with its test"
        )]
        let watcher = tokio::spawn(async move {
            while let Some(read) = ends.next_inline().await {
                record.send_modify(|heard| heard.hear(read));
            }
        });
        Self { store: store.clone(), heard, standing: began, _watcher: watcher }
    }

    /// How the latest pass to end ended, and whether a pass is running or
    /// owed now: a loop that starts no pass and a pass that never ends read
    /// differently. It reads nothing from the store's database.
    pub fn summary(&self) -> String {
        let heard = self.heard.borrow();
        let mut ended = match &heard.ended {
            Some(end) => format!("the last pass to end: {end}"),
            // A pass that ends as the one before it did changes no row.
            None => format!(
                "no pass has ended since this record began, unless one ended as the one before \
                 it: {}",
                self.standing
            ),
        };
        if let Some(error) = &heard.unread {
            ended = format!("{ended} (a later read of how passes end failed: {error})");
        }
        format!("{ended}; {}", pass_now(&self.store))
    }

    /// What coven's database says now: what the person's retry would do, which
    /// tells a failure that holds every pass from a loop that would run one,
    /// and the pending records. The reads are given [`HANG_GUARD`], so that a
    /// store that answers nothing still lets its test fail.
    pub async fn retry_and_pending(&self) -> String {
        let read = async {
            let retry = self.store.retry_effect().await?;
            let pending = self.store.pending().await?;
            Ok::<_, crate::DbError>(format!("a retry would be: {retry:?}; pending: {pending:?}"))
        };
        match tokio::time::timeout(HANG_GUARD, read).await {
            Ok(Ok(read)) => read,
            Ok(Err(error)) => format!("coven's database can't be read: {error}"),
            Err(_) => format!("coven's database did not answer in {HANG_GUARD:?}"),
        }
    }
}

/// How the pass that left the sync status row as `end` ended.
fn end_text((last_pass, last_synced): &(Option<coven::LastPass>, Option<i64>)) -> String {
    match last_pass {
        None => "no pass has ended on this device".to_string(),
        Some(coven::LastPass::Synced) => format!("synced, last synced at {last_synced:?}"),
        Some(coven::LastPass::Offline { error, .. }) => format!("offline: {error}"),
        Some(coven::LastPass::Blocked { slot, reason, error }) => {
            format!("blocked at {slot:?}: {reason:?}, {error:?}")
        }
        Some(coven::LastPass::Failed { error, .. }) => format!("failed: {error}"),
    }
}

/// Whether a pass of `store` is running or owed, which coven tells a build
/// with debug assertions. A pass that a retry's wait or a cooldown holds is not
/// owed, and the attempt that connects before a loop runs is no pass.
fn pass_now(store: &Store) -> &'static str {
    #[cfg(debug_assertions)]
    {
        if store.sync_pass_owed() {
            "a pass is running or owed now"
        } else {
            "no pass is running or may begin now: sync is idle, stopped or paused, or a retry's \
             wait or a cooldown holds the next pass"
        }
    }
    #[cfg(not(debug_assertions))]
    {
        let _ = store;
        "this build can't tell whether a pass is running or owed"
    }
}

/// Run `running`, catching its panic, so that what sync was doing can print
/// before the panic goes on ([`value_or_report`]).
pub async fn catching<T>(running: impl std::future::Future<Output = T>) -> std::thread::Result<T> {
    std::panic::AssertUnwindSafe(running).catch_unwind().await
}

/// What a test's body or wait, `ran` ([`catching`]), returned. When it
/// panicked, print what the sync of each of `devices`, named, did and is doing,
/// then let the panic go on.
pub async fn value_or_report<T>(ran: std::thread::Result<T>, devices: &[(&str, &SyncCycles)]) -> T {
    let panic = match ran {
        Ok(value) => return value,
        Err(panic) => panic,
    };
    // What needs no read of a database prints first.
    for (device, cycles) in devices {
        eprintln!("The sync of {device}: {}", cycles.summary());
    }
    for (device, cycles) in devices {
        let read = cycles.retry_and_pending().await;
        eprintln!("On {device}, {read}");
    }
    std::panic::resume_unwind(panic)
}

/// Ask `store` for a pass and wait for the pass that answers it: one that
/// began after the asking, so it read what storage held then.
async fn pass(store: &Store) {
    let answer = store.retry_now().await.expect("a device's sync takes a retry");
    // A failed pass is one more cycle; the caller's condition is the verdict.
    answer.await;
}

/// Run `store`'s passes until `condition` holds, or fail naming `what`.
/// It runs passes of this device only, so another device runs only the
/// passes its own work starts.
pub async fn wait_until<F, Fut>(store: &Store, cycles: &SyncCycles, what: &str, condition: F)
where
    F: Fn() -> Fut,
    Fut: std::future::Future<Output = bool>,
{
    let reached = tokio::time::timeout(HANG_GUARD, async {
        while !condition().await {
            pass(store).await;
        }
    })
    .await;
    if reached.is_err() {
        panic!("{what} never came. Sync: {}", cycles.summary());
    }
}

/// Wait until `condition` holds and neither device has a write left to
/// send, then for two more passes on each device — so the verdict is a pass
/// that began after every write either device made was in storage — and
/// require all of it still holds and nothing is held back. A device's write
/// leaves its queue only once its slot is in storage, so a condition can
/// hold on one device while the other's write that changes the outcome is
/// still on its way out.
pub async fn settle<F, Fut>(
    (a, a_cycles): (&Store, &SyncCycles),
    (b, b_cycles): (&Store, &SyncCycles),
    what: &str,
    condition: F,
) where
    F: Fn() -> Fut,
    Fut: std::future::Future<Output = bool>,
{
    let quiet = || async {
        a.unsent_writes_for_test().await.unwrap() == 0
            && b.unsent_writes_for_test().await.unwrap() == 0
            && condition().await
    };
    let settled = tokio::time::timeout(HANG_GUARD, async {
        loop {
            if quiet().await {
                for _ in 0..2 {
                    pass(a).await;
                    pass(b).await;
                }
                if quiet().await
                    && a.pending().await.unwrap().is_empty()
                    && b.pending().await.unwrap().is_empty()
                {
                    return;
                }
            } else {
                pass(a).await;
                pass(b).await;
            }
        }
    })
    .await;
    if settled.is_err() {
        panic!(
            "{what} never settled.\nA held {:?} with {} unsent writes after {}\n\
             B held {:?} with {} unsent writes after {}",
            a.pending().await.unwrap(),
            a.unsent_writes_for_test().await.unwrap(),
            a_cycles.summary(),
            b.pending().await.unwrap(),
            b.unsent_writes_for_test().await.unwrap(),
            b_cycles.summary(),
        );
    }
}

/// A generated read whose rows two devices can compare.
pub trait ComparedStatement: coven::Read<Row: Send + 'static> + Send + 'static {}

impl<Q> ComparedStatement for Q where Q: coven::Read<Row: Send + 'static> + Send + 'static {}

/// A generated read whose rows two devices compare, with the value of each
/// row that they compare and print. A domain's test fixtures hand out a read
/// of the domain's rows as one, for another crate's tests to converge on.
pub struct ComparedRead<Q: coven::Read, V> {
    read: Q,
    value: fn(Q::Row) -> V,
}

impl<Q: coven::Read, V> ComparedRead<Q, V> {
    /// The rows of `read`, compared by the `value` of each.
    pub fn new(read: Q, value: fn(Q::Row) -> V) -> Self {
        Self { read, value }
    }
}

// Every coven file and where coven keeps it.
coven::read!(
    EveryCovenFile,
    r#"
    SELECT stored.id, stored.coordinates
    FROM coven_files AS stored
"#
);

/// Every coven file with its place.
pub fn every_coven_file() -> ComparedRead<EveryCovenFileParams, impl std::fmt::Debug> {
    ComparedRead::new(EveryCovenFileParams {}, |row| (row.id, row.coordinates))
}

/// Run sync on both devices until the read each `compared()` makes returns
/// the same values on both, in any order, and neither holds anything back:
/// each has pulled what the other wrote.
pub async fn converge_rows<Q, V>(
    a: (&Store, &SyncCycles),
    b: (&Store, &SyncCycles),
    compared: impl Fn() -> ComparedRead<Q, V>,
) where
    Q: ComparedStatement,
    V: std::fmt::Debug,
{
    settle(a, b, &format!("the rows of {}", std::any::type_name::<Q>()), || async {
        row_texts(a.0, compared()).await == row_texts(b.0, compared()).await
    })
    .await;
}

/// The values of the rows `compared` reads on `store`, each as its debug
/// text, sorted.
async fn row_texts<Q, V>(store: &Store, compared: ComparedRead<Q, V>) -> Vec<String>
where
    Q: ComparedStatement,
    V: std::fmt::Debug,
{
    let rows = store.read_rows(compared.read).await.expect("read the compared rows");
    let mut texts: Vec<String> =
        rows.into_iter().map(|row| format!("{:?}", (compared.value)(row))).collect();
    texts.sort();
    texts
}

/// Run `body` to its end on its own thread and multi-threaded runtime, both
/// with deep stacks: restoration and snapshot installation recurse further
/// than a default test thread allows.
pub fn on_device_runtime(body: impl AsyncFnOnce() + Send + 'static) {
    #[expect(
        clippy::disallowed_methods,
        reason = "test support: the thread is joined at once and its panic resumed on the test"
    )]
    std::thread::Builder::new()
        .name("device-test".to_string())
        .stack_size(64 * 1024 * 1024)
        .spawn(move || {
            tokio::runtime::Builder::new_multi_thread()
                .worker_threads(4)
                .thread_stack_size(16 * 1024 * 1024)
                .enable_all()
                .build()
                .expect("build the device test runtime")
                .block_on(body())
        })
        .expect("spawn the device test thread")
        .join()
        .unwrap_or_else(|panic| std::panic::resume_unwind(panic));
}

/// One device of a store-level test: its store's store, the record of its
/// sync cycles, and what keeps its installation alive.
#[cfg(any(test, feature = "test-utils"))]
struct StoreDevice {
    store: Store,
    cycles: SyncCycles,
    _installation: coven::Coven,
    _dir: bae_util::test_files::TestFolder,
}

#[cfg(any(test, feature = "test-utils"))]
impl StoreDevice {
    async fn new(
        handle: coven::CovenHandle,
        sources: &crate::TestSources,
        installation: coven::Coven,
        dir: bae_util::test_files::TestFolder,
    ) -> Self {
        let store = sources.store(handle);
        let cycles = SyncCycles::follow(&store).await;
        Self { store, cycles, _installation: installation, _dir: dir }
    }
}

/// The library's first device and one restored from it, both syncing over
/// shared memory storage, with no library running on either: what a test of
/// how db's rows sync between devices runs on.
#[cfg(any(test, feature = "test-utils"))]
pub struct TwoStores {
    a: StoreDevice,
    b: StoreDevice,
}

/// Run `test` over two stores on `schema`, each closed before the runtime
/// ends: a store still syncing as its runtime shuts down has its next
/// store call cancelled, which coven reports as a panic.
#[cfg(any(test, feature = "test-utils"))]
pub fn run_two_store_test<F>(schema: &'static crate::Schema, test: F)
where
    F: AsyncFnOnce(&TwoStores) + Send + 'static,
{
    on_device_runtime(async move || {
        let stores = TwoStores::new(schema).await;
        test(&stores).await;
        for store in [&stores.a, &stores.b] {
            store.store.close().await.expect("close the device's store");
        }
    });
}

#[cfg(any(test, feature = "test-utils"))]
impl TwoStores {
    async fn new(schema: &'static crate::Schema) -> Self {
        let sources = crate::TestSources::system();
        let storage = Arc::new(
            coven::MemoryStorage::builder().clock(sources.clock().clone()).build().unwrap(),
        );
        let dir = bae_util::test_files::TestFolder::new();
        let (installation, handle) =
            create_first_store(schema, dir.path(), &sources, storage.clone()).await;
        let a = StoreDevice::new(handle, &sources, installation, dir).await;
        let code = a.store.generate_restore_code().await.unwrap();
        let dir = bae_util::test_files::TestFolder::new();
        let installation = sources.installation(dir.path().to_path_buf());
        let handle = restore_store(
            schema,
            &installation,
            &sources,
            Arc::new(storage.for_device()),
            &code,
            "Device B",
        )
        .await;
        let b = StoreDevice::new(handle, &sources, installation, dir).await;
        b.store.start_sync().await.unwrap();
        Self { a, b }
    }

    /// The device that created the library.
    pub fn a(&self) -> &Store {
        &self.a.store
    }

    /// The device restored from the first one's code.
    pub fn b(&self) -> &Store {
        &self.b.store
    }

    /// Stop both sync loops, before making concurrent offline edits.
    pub async fn pause(&self) {
        for store in [&self.a, &self.b] {
            stop_sync(&store.store).await;
        }
    }

    pub async fn resume(&self) {
        for store in [&self.a, &self.b] {
            store.store.start_sync().await.unwrap();
        }
    }

    /// Run sync on both until the read each `compared()` makes returns the
    /// same values on both.
    pub async fn converge_rows<Q, V>(&self, compared: impl Fn() -> ComparedRead<Q, V>)
    where
        Q: ComparedStatement,
        V: std::fmt::Debug,
    {
        let (a, b) = ((&self.a.store, &self.a.cycles), (&self.b.store, &self.b.cycles));
        converge_rows(a, b, compared).await;
    }

    /// Run sync on both until `settled` holds on each, named by its letter,
    /// and neither holds anything back.
    pub async fn settle(&self, what: &str, settled: impl AsyncFn(&'static str, &Store) -> bool) {
        settle((&self.a.store, &self.a.cycles), (&self.b.store, &self.b.cycles), what, || async {
            settled("A", &self.a.store).await && settled("B", &self.b.store).await
        })
        .await;
    }
}

#[cfg(test)]
#[path = "test_devices_tests.rs"]
mod tests;
