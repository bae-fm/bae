//! A candidate's identify state and match cards as the apps read them.

use super::{subscribe_runtime_view, subscribe_shown_cards};
use bae_import::{CandidateKey, ShownIdentifyState};

/// A key bae stores nothing for reads as idle, with no card.
#[tokio::test]
async fn a_key_with_nothing_stored_reads_idle_with_no_card() {
    let (store, _temp, _bugs) =
        bae_store::test_fixtures::temp_db_hearing_bugs(bae_app_base::SCHEMA).await;
    let key = CandidateKey::folder(std::path::Path::new("/music/Album Title"));

    let runtime = subscribe_runtime_view(&store, &key).next_inline().await.unwrap().unwrap();
    let cards = subscribe_shown_cards(&store, &key).next_inline().await.unwrap().unwrap();

    assert!(matches!(runtime.identify_state, ShownIdentifyState::State(_)));
    assert!(!runtime.has_cards);
    assert!(cards.groups.is_empty());
}
