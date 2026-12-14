//! A candidate's typed search as the apps read it.

use super::{subscribe_search_cards, subscribe_search_head, subscribe_search_sources};
use bae_import::CandidateKey;

/// A key that holds no typed search has a head with none, no source and no
/// card.
#[tokio::test]
async fn a_key_with_no_search_reads_an_empty_one() {
    let (store, _temp, _bugs) =
        bae_store::test_fixtures::temp_db_hearing_bugs(bae_app_base::SCHEMA).await;
    let key = CandidateKey::folder(std::path::Path::new("/music/Album Title"));

    let head = subscribe_search_head(&store, &key).next_inline().await.unwrap().unwrap();
    let sources = subscribe_search_sources(&store, &key).next_inline().await.unwrap().unwrap();
    let cards = subscribe_search_cards(&store, &key).next_inline().await.unwrap().unwrap();

    assert_eq!((head.typed, head.signals), (None, None));
    assert!(sources.is_empty());
    assert!(cards.is_empty());
}
