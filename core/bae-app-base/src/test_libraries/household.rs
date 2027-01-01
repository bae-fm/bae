//! A household of two people over in-memory storage: its owner Robin, whose
//! library the tests open, and the people Robin invites, who join from devices
//! of their own.

use super::own_profile;
use bae_store::test_devices::{self as stores, SyncCycles};
use bae_util::test_channels::HANG_GUARD;
use std::future::Future;

/// The diagnostics the household's bootstrap calls report to: none.
static NO_DIAGNOSTICS: std::sync::LazyLock<bae_diagnostics::Diagnostics> =
    std::sync::LazyLock::new(bae_diagnostics::Diagnostics::noop);

/// A joined library that loaded: its handle.
pub fn loaded(joined: crate::JoinedLibrary) -> coven::CovenHandle {
    match joined {
        crate::JoinedLibrary::Loaded(handle) => handle,
        crate::JoinedLibrary::Published { failure, .. } => {
            panic!("the joined library failed once published: {failure:?}")
        }
    }
}

/// Run a test body on the worker stack the app gives native invite and
/// bootstrap futures.
pub fn on_app_runtime(body: impl std::future::Future<Output = ()> + Send + 'static) {
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .thread_stack_size(16 * 1024 * 1024)
        .enable_all()
        .build()
        .unwrap();
    #[expect(
        clippy::disallowed_methods,
        reason = "test code: joined at once, so a panic fails the test"
    )]
    let task = runtime.spawn(body);
    runtime.block_on(task).unwrap();
}

/// An owner's library on shared S3 or Dropbox storage, with Robin's profile.
pub struct Household {
    _dir: bae_util::test_files::TestFolder,
    pub owner: coven::CovenHandle,
    pub storage: std::sync::Arc<coven::MemoryStorage>,
    pub sources: crate::test_libraries::TestSources,
    pub robin: bae_members::profiles::Profile,
    /// The record of the owner's sync, for a wait on it that panics.
    owners_sync: SyncCycles,
}

/// The Dropbox account a household on Dropbox invites.
pub const GUEST_ACCOUNT: &str = "guest@example.com";

impl Household {
    pub async fn new() -> Self {
        Self::on(coven::CloudProvider::S3, |builder| builder).await
    }

    /// The household on `provider`'s storage, whose owner's store `configure`
    /// sets up, as with the provider's sign-in.
    pub async fn on(
        provider: coven::CloudProvider,
        configure: impl FnOnce(coven::CovenBuilder) -> coven::CovenBuilder,
    ) -> Self {
        use coven::Storage;
        let dir = bae_util::test_files::TestFolder::new();
        let installation =
            coven::Coven::in_memory(bae_app_dir::AppDir::at(dir.path()).unwrap().coven_app_dir());
        let sources = crate::test_libraries::TestSources::system();
        let storage = std::sync::Arc::new(
            coven::MemoryStorage::builder()
                .provider(provider)
                .clock(sources.clock().clone())
                .build()
                .unwrap(),
        );
        let builder = sources.builder(&installation).storage_connector(storage.clone());
        let owner = crate::create_library(
            configure(builder),
            bae_store::EnteredName::parse("Household").unwrap(),
            bae_store::EnteredName::parse("Robin").unwrap(),
            "Owner Device",
            &NO_DIAGNOSTICS,
        )
        .await
        .unwrap();
        match storage.config().oauth_access() {
            Some(access) => {
                owner.authenticate(access).await.unwrap();
                Box::pin(owner.setup_oauth_storage(storage.config(), &|_| ())).await.unwrap();
            }
            None => {
                Box::pin(owner.setup_s3_storage(
                    storage.config(),
                    "owner-key".into(),
                    coven::SecretText::new("owner-secret".into()),
                    &|_| (),
                ))
                .await
                .unwrap();
            }
        }
        let store = stores::store_under(owner.clone(), sources.clock().clone());
        let robin =
            own_profile(&bae_members::Profiles::new(store.clone(), sources.files().clone())).await;
        let owners_sync = SyncCycles::follow(&store).await;
        Self { _dir: dir, owner, storage, sources, robin, owners_sync }
    }

    /// An invite giving S3 storage's `key`, or the Dropbox guest's account,
    /// once the owner's sync has granted its access and fixed its code.
    pub async fn invite(&self, key: &str) -> Invited {
        use coven::Storage;
        let access = match self.storage.config().provider() {
            coven::CloudProvider::S3 => coven::InviteAccess::S3AccessKey {
                access_key_id: key.into(),
                secret_access_key: coven::SecretText::new("guest-secret".into()),
            },
            _ => coven::InviteAccess::ProviderAccount { email: GUEST_ACCOUNT.into() },
        };
        let (id, member, _operation) = Box::pin(self.owner.create_invite(
            coven::MemberRole::Member,
            access,
            coven::InviteLifetime::SevenDays,
            "Ana".into(),
        ))
        .await
        .unwrap();
        let mut invites = self.owner.subscribe::<_, coven::CovenError>(coven::Invite::live());
        let granted = |invite: &coven::Invite| match bae_members::membership::invite_shown(invite) {
            bae_members::membership::InviteShown::Code { code, .. } if invite.id == id => {
                Some(code)
            }
            bae_members::membership::InviteShown::Code { .. }
            | bae_members::membership::InviteShown::Granting => None,
        };
        let waiting = crate::followed::query_matching(&mut invites, |invites| {
            invites.iter().any(|invite| granted(invite).is_some())
        });
        let code = self.reporting_sync(waiting).await.iter().find_map(granted).unwrap();
        Invited { code, member }
    }

    /// A device of its own, `installation`, reaching the household's
    /// storage: with S3's key, or as the Dropbox guest's account.
    pub fn device(&self, installation: &coven::Coven) -> coven::CovenBuilder {
        use coven::Storage;
        let storage = match self.storage.config().provider() {
            coven::CloudProvider::S3 => self.storage.for_device(),
            _ => coven::MemoryStorage::for_recipient(&self.storage, GUEST_ACCOUNT).unwrap(),
        };
        self.sources.builder(installation).storage_connector(std::sync::Arc::new(storage))
    }

    /// A library over the owner's store, in `dir`.
    pub async fn owners_library(
        &self,
        dir: &std::path::Path,
    ) -> crate::test_libraries::TestLibrary {
        self.library(self.owner.clone(), dir).await
    }

    /// A library over `handle`, a store of the household on one of its
    /// devices, in `dir`, opened as the app opens one.
    pub async fn library(
        &self,
        handle: coven::CovenHandle,
        dir: &std::path::Path,
    ) -> crate::test_libraries::TestLibrary {
        crate::test_libraries::test_library_from_handle(
            handle,
            dir,
            bae_catalogs::fake_catalogs::FakeCatalogs::offline().providers(),
            bae_util::http::Http::for_test(),
            &self.sources,
        )
        .await
    }

    /// Join as Rowan with `code` from a device of its own, named Guest Device.
    pub async fn join(
        &self,
        code: &str,
        installation: &coven::Coven,
        control: &crate::JoinControl,
    ) -> Result<Option<crate::JoinedLibrary>, crate::RestoreFromCodeError> {
        self.join_as("Rowan", code, installation, control).await
    }

    /// [`Self::join`], as `name`.
    async fn join_as(
        &self,
        name: &str,
        code: &str,
        installation: &coven::Coven,
        control: &crate::JoinControl,
    ) -> Result<Option<crate::JoinedLibrary>, crate::RestoreFromCodeError> {
        crate::join_with_invite(
            || self.device(installation),
            code,
            bae_store::EnteredName::parse(name).unwrap(),
            "Guest Device",
            self.sources.clock().clone(),
            |_| {},
            control,
            bae_own_computer::LocalNetwork::empty(bae_diagnostics::Diagnostics::noop()),
            &NO_DIAGNOSTICS,
        )
        .await
    }

    /// Approve the first request among the owner's open invites.
    pub async fn approve(&self) {
        let request = self.join_request().await;
        self.owner.approve_join_request(&request).await.unwrap();
    }

    /// The first join request among the owner's open invites, once one comes.
    pub async fn join_request(&self) -> coven::JoinRequest {
        let mut invites = self.owner.subscribe::<_, coven::CovenError>(coven::Invite::live());
        let deciding = |invite: &coven::Invite| match bae_members::membership::invite_shown(invite)
        {
            bae_members::membership::InviteShown::Code {
                progress: bae_members::membership::InviteProgress::Deciding(request),
                ..
            } => Some(request),
            bae_members::membership::InviteShown::Code { .. }
            | bae_members::membership::InviteShown::Granting => None,
        };
        let waiting = crate::followed::query_matching(&mut invites, |invites| {
            invites.iter().any(|invite| deciding(invite).is_some())
        });
        self.reporting_sync(waiting).await.iter().find_map(deciding).unwrap()
    }

    /// Run `joining`, a join of the household, together with `approving`, the
    /// owner's approval of it, and return what the join gave. Panic with the
    /// join's error when the join fails while `approving` still runs, and
    /// panic when the two outlast [`HANG_GUARD`]. Either panic first prints
    /// what the owner's sync was doing.
    pub async fn join_while_approving<T, E: std::fmt::Debug>(
        &self,
        joining: impl Future<Output = Result<T, E>>,
        approving: impl Future<Output = ()>,
    ) -> Result<T, E> {
        let both = async {
            let mut joining = std::pin::pin!(joining);
            let mut approving = std::pin::pin!(approving);
            tokio::select! {
                // An approval that has ended is seen before the join's end,
                // and then the caller gets what the join gave.
                biased;
                () = &mut approving => joining.await,
                joined = &mut joining => match joined {
                    // A join that failed may have sent no request, and then
                    // the approval waits for one that never comes.
                    Err(error) => panic!("the join failed while its approval ran: {error:?}"),
                    Ok(joined) => {
                        approving.await;
                        Ok(joined)
                    }
                },
            }
        };
        // This guard starts before a wait inside `approving` does, so it ends
        // first and drops that wait, and the report is printed here.
        self.reporting_sync(async { tokio::time::timeout(HANG_GUARD, both).await.unwrap() }).await
    }

    /// `waiting`, printing what the owner's sync was doing when it panics.
    async fn reporting_sync<T>(&self, waiting: impl Future<Output = T>) -> T {
        let ran = stores::catching(waiting).await;
        stores::value_or_report(ran, &[("the owner", &self.owners_sync)]).await
    }
}

/// An invite the owner's sync has granted: the code to join with, and the
/// member id it fixed.
pub struct Invited {
    pub code: String,
    pub member: coven::MemberId,
}

/// A device of its own whose stores live in `dir`, with its own keychain.
pub fn installation_in(dir: &bae_util::test_files::TestFolder) -> coven::Coven {
    coven::Coven::in_memory(bae_app_dir::AppDir::at(dir.path()).unwrap().coven_app_dir())
}

impl Household {
    /// Join from a device of `installation` under `name`, approved by the
    /// owner, and open the library in `dir` as the app opens one, with sync
    /// running.
    pub async fn joined_library(
        &self,
        key: &str,
        name: &str,
        installation: &coven::Coven,
        dir: &std::path::Path,
    ) -> super::TestLibrary {
        let invite = self.invite(key).await;
        let control = crate::JoinControl::checking_often();
        let joining = self.join_as(name, &invite.code, installation, &control);
        let joined = self.join_while_approving(joining, self.approve()).await;
        let library = self.library(loaded(joined.unwrap().unwrap()), dir).await;
        library.manager().attach_and_start_sync().await.unwrap();
        library
    }
}
