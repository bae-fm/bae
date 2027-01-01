//! A library that one computer keeps and serves, and the other devices that
//! reach it over this machine's loopback.

use std::sync::Arc;

use super::{TestLibrary, TestSources};
use bae_catalogs::providers::Providers;
use bae_diagnostics::Diagnostics;
use bae_members::membership::{invite_shown, InviteProgress, InviteShown};
use bae_own_computer::test_fixtures::{keeping_on_loopback, TestMachine, TestPhone};
use bae_own_computer::{Keeping, LocalNetwork, PhoneKey};
use bae_util::test_channels::HANG_GUARD;
use bae_util::test_files::TestFolder;
use bae_util::test_ports::ReservedPort;

/// What a device's builder has to reach a computer through a relay.
#[derive(Clone, Default)]
struct AtRelay {
    relay: Option<coven::Relay>,
    /// The key that the libraries of a phone vouch with.
    phone_key: Option<Arc<PhoneKey>>,
}

impl AtRelay {
    fn builder(&self, sources: &TestSources, installation: &coven::Coven) -> coven::CovenBuilder {
        let builder = sources.builder(installation);
        let builder = match &self.relay {
            Some(relay) => builder.relay(relay.clone()),
            None => builder,
        };
        match &self.phone_key {
            Some(key) => builder.vouching_key(key.clone()),
            None => builder,
        }
    }
}

/// A device of a library that a computer keeps, with the library open.
pub struct KeptDevice {
    pub library: TestLibrary,
    installation: coven::Coven,
    sources: TestSources,
    at_relay: AtRelay,
    dir: Arc<TestFolder>,
    /// The catalogs the library asks.
    providers: Providers,
    /// Which says when the app comes to the front.
    local_network: LocalNetwork,
}

impl KeptDevice {
    async fn over(
        handle: coven::CovenHandle,
        installation: coven::Coven,
        sources: TestSources,
        at_relay: AtRelay,
        dir: Arc<TestFolder>,
        providers: Providers,
    ) -> Self {
        let library = super::test_library_from_handle(
            handle,
            dir.path(),
            providers.clone(),
            bae_util::http::Http::for_test(),
            &sources,
        )
        .await;
        library.manager().start().unwrap();
        let local_network = LocalNetwork::empty(Diagnostics::noop());
        library.manager().follow_local_network(&local_network).unwrap();
        Self { library, installation, sources, at_relay, dir, providers, local_network }
    }

    /// The app comes to the front on this device.
    pub fn comes_to_front(&self) {
        self.local_network.came_to_front();
    }

    /// The installation that runs the library.
    pub fn installation(&self) -> &coven::Coven {
        &self.installation
    }

    /// The device's app directory.
    pub fn app_dir(&self) -> bae_app_dir::AppDir {
        bae_app_dir::AppDir::under_home(self.dir.path()).unwrap()
    }

    /// Start sync, and wait until coven's state is synced. A device that was
    /// synced before the start is in that state already, so this can return
    /// before the device has connected to the computer.
    pub async fn sync(&self) {
        self.library.manager().attach_and_start_sync().await.unwrap();
        self.retry().await;
    }

    /// Ask for a pass of sync as the person's *Retry* does, which ends a wait of
    /// sync's, and wait until it ends well.
    pub async fn retry(&self) {
        // The state says how the last pass went, which can be one from before
        // the library opened.
        let passed = async { self.library.store().retry_now().await.unwrap().await };
        let pass = tokio::time::timeout(HANG_GUARD, passed).await.expect("a pass ends");
        assert!(matches!(pass, coven::RetryOutcome::Synced { .. }), "{pass:?}");
    }

    /// Wait until coven's state is synced, which it can be before the device
    /// has connected.
    pub async fn until_synced(&self) {
        self.until_state(|state| matches!(state, coven::SyncState::Synced)).await;
    }

    /// Wait until coven's state is one that `wanted` accepts.
    pub async fn until_state(&self, wanted: impl Fn(&coven::SyncState) -> bool) {
        let mut states = self.library.store().subscribe_coven_sync_status();
        let reached = crate::followed::query_matching(&mut states, |now| wanted(&now.state));
        tokio::time::timeout(HANG_GUARD, reached).await.expect("the device reaches the sync state");
    }

    /// A library to add to this device beside this one.
    pub fn another_library(&self) -> NewDevice {
        NewDevice {
            installation: self.installation.clone(),
            sources: self.sources.clone(),
            at_relay: self.at_relay.clone(),
            dir: self.dir.clone(),
        }
    }

    /// Close the library of this phone, and open it again in a new launch of
    /// `app_version` of bae on `phone`.
    pub async fn relaunched(mut self, phone: &Arc<TestPhone>, app_version: &str) -> Self {
        self.at_relay.phone_key =
            Some(phone_key(&self.installation, &self.sources, phone, app_version));
        self.reopened().await
    }

    /// The id of this phone's key at the relay, which has the key.
    pub async fn phone_id(&self) -> coven::PhoneId {
        let key = self.at_relay.phone_key.as_ref().expect("the device is a phone");
        match coven::VouchingKey::lend(key.as_ref()).await.state() {
            coven::VouchingKeyState::Enrolled(phone) => phone,
            state => panic!("the relay has the phone's key: {state:?}"),
        }
    }

    /// Close the library, and open it again on the same device.
    pub async fn reopened(self) -> Self {
        self.closed().await.opened().await
    }

    /// Close the library, as the app does when it quits.
    pub async fn closed(self) -> ClosedDevice {
        let Self { library, installation, sources, at_relay, dir, providers, local_network: _ } =
            self;
        let store = library.store().store_id();
        library.manager().close().await.unwrap();
        ClosedDevice { installation, sources, at_relay, dir, providers, store }
    }

    pub async fn close(self) {
        self.library.manager().close().await.unwrap();
    }
}

/// A device of a library that a computer keeps, with the library closed.
pub struct ClosedDevice {
    installation: coven::Coven,
    sources: TestSources,
    at_relay: AtRelay,
    dir: Arc<TestFolder>,
    providers: Providers,
    store: coven::StoreId,
}

impl ClosedDevice {
    /// Open the library again.
    pub async fn opened(self) -> KeptDevice {
        let handle = bae_store::configure_store(self.builder(), crate::SCHEMA)
            .open(self.store, |_| ())
            .await
            .expect("open the library again");
        let Self { installation, sources, at_relay, dir, providers, store: _ } = self;
        KeptDevice::over(handle, installation, sources, at_relay, dir, providers).await
    }

    /// What the person should know before removing the library.
    pub async fn before_removal(&self) -> crate::BeforeRemoval {
        let clock = self.sources.clock().clone();
        crate::before_removal(self.builder(), self.store, |_| (), clock, &Diagnostics::noop())
            .await
            .unwrap()
    }

    fn builder(&self) -> coven::CovenBuilder {
        self.at_relay.builder(&self.sources, &self.installation)
    }
}

/// The key that the libraries of `installation` vouch with, as a launch of
/// `app_version` of bae on `phone` has it.
#[expect(clippy::disallowed_methods, reason = "test code: it takes the runtime the test runs on")]
fn phone_key(
    installation: &coven::Coven,
    sources: &TestSources,
    phone: &Arc<TestPhone>,
    app_version: &str,
) -> Arc<PhoneKey> {
    Arc::new(PhoneKey::new(
        installation.clone(),
        phone.clone(),
        app_version.to_owned(),
        sources.clock().clone(),
        tokio::runtime::Handle::current(),
        Diagnostics::noop(),
    ))
}

/// The library on the computer that keeps it, serving, as the desktop app's
/// composition root has it.
pub struct KeepingComputer {
    pub device: KeptDevice,
    pub keeping: Keeping,
    machine: TestMachine,
    /// The port the computer serves on, which stays this test's.
    port: ReservedPort,
}

impl KeepingComputer {
    /// A new library that this computer has come to keep. It serves on a port
    /// of its own and syncs.
    pub async fn new() -> Self {
        let computer = Self::before_setup(offline_providers()).await;
        computer.keep().await;
        computer
    }

    /// A new library, asking `providers`, that is only on this computer so
    /// far.
    pub async fn before_setup(providers: Providers) -> Self {
        Self::set_up_later(providers, TestSources::system(), None).await
    }

    /// [`Self::before_setup`] in a build whose relay is `relay`, where the
    /// computer's waits are on `clock`.
    pub async fn before_setup_at_relay(
        providers: Providers,
        relay: coven::Relay,
        clock: &coven::ClockRef,
    ) -> Self {
        Self::set_up_later(providers, TestSources::on(clock), Some(relay)).await
    }

    async fn set_up_later(
        providers: Providers,
        sources: TestSources,
        relay: Option<coven::Relay>,
    ) -> Self {
        bae_util::test_logs::install();
        let dir = Arc::new(TestFolder::new());
        let at_relay = AtRelay { relay, phone_key: None };
        let app_dir = bae_app_dir::AppDir::under_home(dir.path()).unwrap();
        let (installation, handle) = bae_store::test_fixtures::kept_store::blank_store_in(
            crate::SCHEMA,
            &app_dir.coven_app_dir(),
            &sources,
            |builder| match &at_relay.relay {
                Some(relay) => builder.relay(relay.clone()),
                None => builder,
            },
        )
        .await;
        Self::with(KeptDevice::over(handle, installation, sources, at_relay, dir, providers).await)
            .await
    }

    /// A computer with a library of its own, which no device has yet. Each other
    /// computer starts with the same library, and a device has a library once.
    pub async fn of_another_library(relay: coven::Relay, clock: &coven::ClockRef) -> Self {
        bae_util::test_logs::install();
        let sources = TestSources::on(clock);
        let dir = Arc::new(TestFolder::new());
        let at_relay = AtRelay { relay: Some(relay), phone_key: None };
        let app_dir = bae_app_dir::AppDir::under_home(dir.path()).unwrap();
        let installation = sources.installation(app_dir.coven_app_dir());
        let handle = bae_store::test_devices::create_test_store(
            at_relay.builder(&sources, &installation),
            crate::SCHEMA,
            "Another Library",
            "Another Computer",
        )
        .await
        .expect("create another library");
        let providers = offline_providers();
        Self::with(KeptDevice::over(handle, installation, sources, at_relay, dir, providers).await)
            .await
    }

    /// The computer that `device` is, serving on a port of its own once it comes
    /// to keep the library.
    async fn with(device: KeptDevice) -> Self {
        let computer = Self::serving(device, ReservedPort::reserve()).await;
        computer.keeping.set_port(computer.port.number()).await.unwrap();
        computer
    }

    /// Have this computer keep the library, and sync it.
    pub async fn keep(&self) {
        self.keeping.keep_library(&|_| ()).await.expect("this computer comes to keep the library");
        self.device.sync().await;
    }

    async fn serving(device: KeptDevice, port: ReservedPort) -> Self {
        let preferences =
            device.app_dir().serving_preferences(&device.library.store().store_id().to_string());
        let store = device.library.store().clone();
        let sync_status = device.library.sync_status().clone();
        let machine = TestMachine::new(device.at_relay.relay.is_some());
        let front = device.local_network.clone();
        let keeping = keeping_on_loopback(store, sync_status, preferences, front, &machine).await;
        Self { device, keeping, machine, port }
    }

    /// Have no address of this computer answer a device that connects once it
    /// heard of the change. The relay is then the devices' way to it. Returns once
    /// the computer's codes have the change.
    pub async fn move_away(&self) {
        self.machine.move_away();
        self.keeping.networks_changed();
        bae_own_computer::test_fixtures::served_away(&self.keeping, self.port.number()).await;
    }

    /// The code that restores the library on another of the person's devices.
    pub async fn restore_code(&self) -> String {
        self.device.library.store().generate_restore_code().await.unwrap()
    }

    /// The key that the library's other devices know this computer by.
    pub async fn key(&self) -> coven::ComputerKey {
        let kept = self.device.library.sync_status().keeping_here().await.unwrap();
        kept.expect("this computer keeps the library").key
    }

    /// The code of an invite for `role`, once the computer has made it.
    pub async fn invite(&self, role: coven::MemberRole) -> String {
        let access = coven::InviteAccess::KeepingComputer;
        let lifetime = coven::InviteLifetime::SevenDays;
        self.device.library.membership().invite_member(role, access, lifetime).await.unwrap();
        self.in_an_invite(|invite| match invite_shown(invite) {
            InviteShown::Code { code, .. } => Some(code),
            InviteShown::Granting => None,
        })
        .await
    }

    /// Approve the request that waits at the computer, once one does.
    pub async fn approve(&self) {
        let request = self
            .in_an_invite(|invite| match invite_shown(invite) {
                InviteShown::Code { progress: InviteProgress::Deciding(request), .. } => {
                    Some(request)
                }
                _ => None,
            })
            .await;
        self.device.library.membership().approve_join_request(&request).await.unwrap();
    }

    /// What `read` finds in an open invite, once it finds something in one.
    async fn in_an_invite<T>(&self, read: impl Fn(&coven::Invite) -> Option<T>) -> T {
        let mut invites = self.device.library.store().subscribe(coven::Invite::live());
        let found = crate::followed::query_matching(&mut invites, |invites| {
            invites.iter().any(|invite| read(invite).is_some())
        });
        found.await.iter().find_map(&read).unwrap()
    }

    /// Rowan's device, which joined the library as a person with `role`.
    pub async fn joined_by_rowan(&self, role: coven::MemberRole) -> KeptDevice {
        let code = self.invite(role).await;
        let device = NewDevice::new();
        let joining = device.join(&code, LocalNetwork::empty(Diagnostics::noop()), |_| ());
        let (joined, ()) = tokio::join!(Box::pin(joining), self.approve());
        device.opened(super::loaded(joined.unwrap().unwrap())).await
    }

    /// Stop serving and close the library, as the app does when it quits. The
    /// other devices get no answer until [`Self::opened`].
    pub async fn closed(self) -> ClosedComputer {
        let Self { device, keeping, machine: _, port } = self;
        keeping.shutdown().await;
        ClosedComputer { device: device.closed().await, port }
    }

    pub async fn close(self) {
        drop(self.closed().await);
    }
}

/// The computer that keeps the library, with the library closed.
pub struct ClosedComputer {
    device: ClosedDevice,
    port: ReservedPort,
}

impl ClosedComputer {
    /// Open the library again: it serves where it did and syncs.
    pub async fn opened(self) -> KeepingComputer {
        let Self { device, port } = self;
        let computer = KeepingComputer::serving(device.opened().await, port).await;
        computer.device.sync().await;
        computer
    }

    /// Have this computer set the library up again from its shared copy, as a
    /// new device.
    pub async fn reset(self) -> Self {
        Box::pin(crate::reset_device(
            self.builder(),
            self.store(),
            "Second Setup",
            |_| {},
            &Diagnostics::noop(),
        ))
        .await
        .expect("the computer sets the library up again")
        .close()
        .await
        .unwrap();
        self
    }

    /// What opens the library on this computer.
    pub fn builder(&self) -> coven::CovenBuilder {
        self.device.builder()
    }

    /// The installation that the library is closed in.
    pub fn installation(&self) -> &coven::Coven {
        &self.device.installation
    }

    /// The file that says how the computer serves the library.
    pub fn serving_preferences(&self) -> String {
        let app_dir = bae_app_dir::AppDir::under_home(self.device.dir.path()).unwrap();
        self.device.dir.read_text(app_dir.serving_preferences(&self.store().to_string()))
    }

    pub fn store(&self) -> coven::StoreId {
        self.device.store
    }
}

/// A device that has no library yet, on which a person adds one.
pub struct NewDevice {
    pub installation: coven::Coven,
    sources: TestSources,
    at_relay: AtRelay,
    dir: Arc<TestFolder>,
}

impl NewDevice {
    pub fn new() -> Self {
        Self::on(TestSources::system(), None)
    }

    /// A device whose build has `relay`, and whose waits are on `clock`.
    pub fn at_relay(relay: coven::Relay, clock: &coven::ClockRef) -> Self {
        Self::on(TestSources::on(clock), Some(relay))
    }

    /// [`Self::at_relay`] for a phone, which vouches with the key in `phone`.
    pub fn phone(
        relay: coven::Relay,
        clock: &coven::ClockRef,
        phone: &Arc<TestPhone>,
        app_version: &str,
    ) -> Self {
        let mut device = Self::at_relay(relay, clock);
        let key = phone_key(&device.installation, &device.sources, phone, app_version);
        device.at_relay.phone_key = Some(key);
        device
    }

    fn on(sources: TestSources, relay: Option<coven::Relay>) -> Self {
        let dir = Arc::new(TestFolder::new());
        let app_dir = bae_app_dir::AppDir::under_home(dir.path()).unwrap();
        let installation = sources.installation(app_dir.coven_app_dir());
        Self { installation, sources, at_relay: AtRelay { relay, phone_key: None }, dir }
    }

    /// What opens a library on this device, which reaches the computer at the
    /// addresses of its code alone.
    pub fn builder(&self) -> coven::CovenBuilder {
        self.at_relay.builder(&self.sources, &self.installation)
    }

    pub fn clock(&self) -> coven::ClockRef {
        self.sources.clock().clone()
    }

    /// The library of `handle`, which came to this device, open and syncing.
    pub async fn opened(self, handle: coven::CovenHandle) -> KeptDevice {
        let Self { installation, sources, at_relay, dir } = self;
        let providers = offline_providers();
        let device =
            KeptDevice::over(handle, installation, sources, at_relay, dir, providers).await;
        device.sync().await;
        device
    }

    /// Restore the library with `code`, through `finder` where the device
    /// looks for the computer.
    pub async fn restore(
        &self,
        code: &str,
        finder: Option<Arc<dyn coven::ComputerFinder>>,
    ) -> Result<coven::CovenHandle, crate::RestoreFromCodeError> {
        let builder = match finder {
            Some(finder) => self.builder().computer_finder(finder),
            None => self.builder(),
        };
        let (_cancel, cancelled) = tokio::sync::watch::channel(false);
        Box::pin(crate::restore_from_code(
            builder,
            code,
            None,
            "Second Device",
            |_| {},
            &cancelled,
            &Diagnostics::noop(),
        ))
        .await
    }

    /// The library restored with `code`, open and syncing.
    pub async fn restored(self, code: &str) -> KeptDevice {
        let handle = self.restore(code, None).await.expect("the device restores the library");
        self.opened(handle).await
    }

    /// Join the library as Rowan with the invite `code`, on `local_network`,
    /// telling `on_status` each step.
    pub async fn join(
        &self,
        code: &str,
        local_network: LocalNetwork,
        on_status: impl Fn(crate::BootstrapStatus),
    ) -> Result<Option<crate::JoinedLibrary>, crate::RestoreFromCodeError> {
        crate::join_with_invite(
            || self.builder(),
            code,
            bae_store::EnteredName::parse("Rowan").unwrap(),
            "Guest Device",
            self.clock(),
            on_status,
            &crate::JoinControl::checking_often(),
            local_network,
            &Diagnostics::noop(),
        )
        .await
    }
}

impl Default for NewDevice {
    fn default() -> Self {
        Self::new()
    }
}

/// Catalogs that answer nothing.
fn offline_providers() -> Providers {
    bae_catalogs::fake_catalogs::FakeCatalogs::offline().providers()
}
