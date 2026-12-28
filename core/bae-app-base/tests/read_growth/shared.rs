//! A library that two people share through cloud storage: its owner, whose
//! device the reads run on, and a person who asked to join.

use crate::library::{GrownLibrary, Holds};
use bae_app_base::test_libraries::{installation_in, Household};
use bae_app_base::JoinControl;
use bae_sync_status::sync_status::listed_setups_for_test;
use bae_util::test_files::TestFolder;

/// What a library that two people share has and one person's has not.
pub(crate) struct Shares {
    /// The id of the invite whose guest waits for the owner's answer.
    pub(crate) invite: String,
    /// The number that coven gave the setup of the library's storage.
    pub(crate) setup: i64,
}

/// The shared library, open.
pub(crate) struct Shared {
    pub(crate) library: GrownLibrary,
    _household: Household,
}

impl Shared {
    /// A library on cloud storage that keeps its uploads waiting, with an
    /// invite that a guest answered and the owner did not.
    pub(crate) async fn new() -> Self {
        let household = Household::new().await;
        let store = household.sources.store(household.owner.clone());
        store.set_uploads_paused(true).await.unwrap();
        let invited = household.invite("guest-key").await;
        let guest = TestFolder::new();
        let (installation, control) = (installation_in(&guest), JoinControl::checking_often());
        let request = tokio::select! {
            request = household.join_request() => request,
            _joined = household.join(&invited.code, &installation, &control) => {
                panic!("the guest joined before the owner answered")
            }
        };
        // The sync loop runs on other threads and writes rows that the reads
        // read, so it ends before the library is filled.
        bae_store::test_devices::stop_sync(&store).await;
        let setup = listed_setups_for_test(&store).await[0].0;
        let mut library = GrownLibrary::filled(store, TestFolder::new(), Holds::FEW).await;
        library.shares = Some(Shares { invite: request.invite.to_string(), setup });
        Self { library, _household: household }
    }
}
