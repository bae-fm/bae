//! What the Activity panel counts of the downloads: the batch's people and how
//! many of them are done.

use super::*;
use crate::records::identity_merges::{merge_person_on, PersonMerge};
use crate::records::Records;
use crate::test_fixtures::library::RecordsFixture;
use bae_catalogs::person_fill::{FetchedPerson, PersonRecords};

const FIRST: &str = "1a000000-0000-4000-8000-000000000001";
const SECOND: &str = "2b000000-0000-4000-8000-000000000002";
const THIRD: &str = "3c000000-0000-4000-8000-000000000003";
const ALBUM: &str = "4d000000-0000-4000-8000-000000000004";
const RELEASE: &str = "5e000000-0000-4000-8000-000000000005";

struct Library {
    store: bae_store::Store,
    records: Records,
    _folder: bae_util::test_files::TestFolder,
}

impl Library {
    /// Three artists, none queued: an album credits the third alone.
    async fn new() -> Self {
        let (store, folder) =
            bae_store::test_fixtures::temp_db(crate::test_fixtures::TEST_SCHEMA).await;
        let records = crate::test_fixtures::test_records(&store);
        RecordsFixture::new()
            .artist(FIRST, "First")
            .artist(SECOND, "Second")
            .artist(THIRD, "Third")
            .album(ALBUM, "Album Title", None, &[THIRD])
            .release(ALBUM, RELEASE)
            .write(&records)
            .await;
        Self { store, records, _folder: folder }
    }

    /// Queue `people`, as an import that credits them does.
    async fn queue(&self, people: &[&str]) {
        let people = people.iter().map(ToString::to_string).collect::<Vec<_>>();
        self.records.queue_people_for_test(&people).await;
    }

    /// Store the download of `person`, the sources having given everything.
    async fn download(&self, person: &str) {
        let records = PersonRecords { musicbrainz: None, discogs: None };
        self.records.store_download_for_test(person, records, FetchedPerson::default()).await;
    }

    async fn merge(&self, survivor: &'static str, absorbed: &'static str) {
        self.records
            .store
            .call(move |sql| {
                merge_person_on(
                    sql,
                    &PersonMerge {
                        survivor,
                        absorbed,
                        discogs_artist_id: None,
                        musicbrainz_artist_id: None,
                        sort_name: None,
                    },
                )
            })
            .await
            .unwrap();
    }

    /// The people done and the batch's total.
    async fn count(&self) -> (u32, u32) {
        let mut activity = self.store.results(follow_person_download_activity(&self.store));
        let event = activity.next().await.expect("the activity is followed");
        let read = event.expect("the activity reads");
        (read.done, read.total)
    }
}

/// People a second write queues join the batch, and the count of those done
/// only grows.
#[tokio::test]
async fn a_second_import_adds_to_the_batch() {
    let library = Library::new().await;
    library.queue(&[FIRST]).await;
    assert_eq!(library.count().await, (0, 1));
    library.queue(&[SECOND]).await;
    assert_eq!(library.count().await, (0, 2));
    library.download(FIRST).await;
    assert_eq!(library.count().await, (1, 2));
    library.queue(&[THIRD]).await;
    assert_eq!(library.count().await, (1, 3));
}

/// The batch ends once nobody is left to download, and the next one counts
/// from nothing.
#[tokio::test]
async fn the_batch_starts_over_once_nobody_is_left() {
    let library = Library::new().await;
    library.queue(&[FIRST, SECOND]).await;
    library.download(FIRST).await;
    library.download(SECOND).await;
    assert_eq!(library.count().await, (0, 0));

    library.queue(&[THIRD]).await;
    assert_eq!(library.count().await, (0, 1));
}

/// A person removed from the library leaves the batch.
#[tokio::test]
async fn a_removed_person_leaves_the_batch() {
    let library = Library::new().await;
    library.queue(&[FIRST, THIRD]).await;
    assert_eq!(library.count().await, (0, 2));

    crate::test_fixtures::delete_release(&library.records, RELEASE).await;

    assert_eq!(library.count().await, (0, 1));
}

/// A person merged into another leaves the batch, whether they were done or
/// not.
#[tokio::test]
async fn a_merged_person_counts_as_the_one_they_show_as() {
    let library = Library::new().await;
    library.queue(&[FIRST, SECOND, THIRD]).await;
    library.download(FIRST).await;

    library.merge(SECOND, FIRST).await;
    assert_eq!(library.count().await, (0, 2));
    library.merge(SECOND, THIRD).await;
    assert_eq!(library.count().await, (0, 1));
}

/// A queued person merged into one the batch lacks is that person's download,
/// which counts once it is done.
#[tokio::test]
async fn the_survivor_of_a_queued_person_is_counted() {
    let library = Library::new().await;
    library.queue(&[FIRST, THIRD]).await;

    library.merge(SECOND, FIRST).await;
    assert_eq!(library.count().await, (0, 2));
    library.download(SECOND).await;
    assert_eq!(library.count().await, (1, 2));
}
