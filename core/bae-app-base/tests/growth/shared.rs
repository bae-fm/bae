//! A library that two people share through cloud storage: its owner, whose
//! device the reads run on, and a person who asked to join. A picture reaches
//! storage from this library alone, so the removal of a release that empties the
//! batch of stored pictures runs on it.

use crate::library::{GrownLibrary, Holds};
use crate::StatementRun;
use bae_app_base::followed::query_matching;
use bae_app_base::test_libraries::{installation_in, Household};
use bae_app_base::JoinControl;
use bae_records::test_fixtures::{album_with_releases, delete_release, test_records, write_cover};
use bae_store::Store;
use bae_sync_status::sync_status::listed_setups_for_test;
use bae_util::test_files::TestFolder;
use bae_util::test_ids::test_uuid;
use coven::growth::DeclaredWrite;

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
    /// What each write took as a release was removed, before the library was
    /// filled, while the original of its cover waited to upload and storage had
    /// the cover's two copies.
    pub(crate) removal: StatementRun,
    _household: Household,
}

impl Shared {
    /// A library on cloud storage that keeps its uploads waiting, with an
    /// invite that a guest answered and the owner did not. Measures the removal
    /// of a release by `writes`.
    pub(crate) async fn new(writes: &[DeclaredWrite]) -> Self {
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
        let release = release_with_a_waiting_cover(&store).await;
        // The sync loop runs on other threads and writes rows that the reads
        // read, so it ends before the library is filled.
        bae_store::test_devices::stop_sync(&store).await;
        // The removal takes the original, which storage doesn't have, out of
        // the picture batch. That leaves no picture to store, so the removal
        // also empties the batch of the two stored copies. It runs before the
        // library is filled: with the sync ended, the covers that the fill
        // writes stay unstored, and one of those in the batch would keep the
        // copies in it.
        let records = test_records(&store);
        let removal = store
            .run_writes_for_test(writes, async {
                assert!(delete_release(&records, &release).await, "the album has one release");
            })
            .await
            .unwrap();
        let setup = listed_setups_for_test(&store).await[0].0;
        let mut library = GrownLibrary::filled(store, TestFolder::new(), Holds::FEW).await;
        library.shares = Some(Shares { invite: request.invite.to_string(), setup });
        Self { library, removal, _household: household }
    }
}

/// Write an album of one release with a cover, and wait until storage has the
/// cover's two copies while its original waits for the pause of the uploads.
/// Returns the release's id.
async fn release_with_a_waiting_cover(store: &Store) -> String {
    let records = test_records(store);
    let release = test_uuid("removed release");
    album_with_releases(&records, &test_uuid("removed album"), "Removed Album", &[&release]).await;
    write_cover(&records, &release, "abcd").await;
    // The original and each copy have the same 4 bytes: the two copies are 8 of
    // the picture batch's 12.
    let mut bar = bae_views::subscribe_picture_bar(store);
    query_matching(&mut bar, |bar| bar.done == 8.0 / 12.0).await;
    release
}
