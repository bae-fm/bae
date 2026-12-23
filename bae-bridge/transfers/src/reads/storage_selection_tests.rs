//! The Storage Manager's selection read: which of the requested releases the
//! list holds, the one it holds when it holds only one of them, and the
//! actions all of them allow.

use super::subscribe_storage_selection;
use crate::reads::storage_list::order::StorageScope;
use crate::types::BridgeStorageFilter;
use bae_records::test_fixtures::storage_listing::{write_library, RELEASE_EARLY, RELEASE_LATE};
use bae_records::test_fixtures::test_records;
use bae_store::test_fixtures::temp_db;
use std::collections::BTreeSet;

/// The Storage Manager's selection query returns which of the requested
/// releases the list contains, whether the list holds all of a set, and the
/// one release the list holds when the list holds only one of them: the apps
/// read these and never search the rows.
#[tokio::test]
async fn a_storage_selection_answers_which_releases_the_list_holds() {
    let (db, _tmp) = temp_db(bae_app_base::SCHEMA).await;
    write_library(&test_records(&db)).await;
    let ids = |ids: &[&str]| ids.iter().map(|id| id.to_string()).collect::<BTreeSet<_>>();
    let answer = |filter: BridgeStorageFilter, asked: BTreeSet<String>| {
        let db = db.clone();
        async move {
            let scope = StorageScope::new(filter, "");
            let mut live = subscribe_storage_selection(&db, &scope, asked);
            live.next_inline().await.expect("the query stays open").result.unwrap()
        }
    };

    let both = answer(BridgeStorageFilter::All, ids(&[RELEASE_EARLY, RELEASE_LATE])).await;
    let both = both.expect("the list holds the asked releases");
    assert_eq!(both.release_ids.len(), 2);
    assert_eq!(both.release_count, 2);
    assert_eq!(both.sole, None, "two held releases have no sole one");

    let one = answer(BridgeStorageFilter::All, ids(&[RELEASE_EARLY])).await;
    let sole = one.and_then(|held| held.sole).expect("the list holds one of the asked releases");
    assert_eq!(sole.release_id, RELEASE_EARLY);
    assert_eq!(sole.album_title, "Album Title A", "the sole release carries its album's title");

    let unknown = answer(BridgeStorageFilter::All, ids(&[RELEASE_LATE, "no-such-release"])).await;
    assert_eq!(
        unknown.and_then(|held| held.sole).map(|sole| sole.release_id).as_deref(),
        Some(RELEASE_LATE),
        "the sole release leaves out an asked release the list does not show"
    );

    let filtered_out = answer(BridgeStorageFilter::Remote, ids(&[RELEASE_EARLY])).await;
    assert_eq!(filtered_out, None);

    let none = answer(BridgeStorageFilter::All, BTreeSet::new()).await;
    assert_eq!(none, None, "an empty selection holds nothing");
}
