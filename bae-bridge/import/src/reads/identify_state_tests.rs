//! A candidate's identify state and match cards as the apps read them.

use super::{subscribe_runtime_view, subscribe_shown_cards};
use crate::reads::test_support::next_of;
use bae_identify::MatchCards;
use bae_import::folder_scanner::FolderCandidate;
use bae_import::tables::ImportTables;
use bae_import::test_fixtures::scanned::scanned_candidates;
use bae_import::test_verdicts::{found_release, found_release_of_year, store_found_releases};
use bae_import::{CandidateKey, ShownIdentifyState};

/// A library's store, and the folder that holds it.
async fn library() -> (bae_store::Store, bae_util::test_files::TestFolder) {
    let (store, temp, _bugs) =
        bae_store::test_fixtures::temp_db_hearing_bugs(bae_app_base::SCHEMA).await;
    (store, temp)
}

/// Each card's rows, each as its lead release and whether the pick is it, in
/// the order `cards` lists them.
fn rows_of(cards: &MatchCards) -> Vec<Vec<(String, bool)>> {
    cards
        .groups
        .iter()
        .map(|group| {
            group
                .pressings()
                .map(|row| (row.lead().release_id.clone(), row.choice().chosen))
                .collect()
        })
        .collect()
}

/// Store on `candidate` a verdict that found releases `a` and `b`, each of an
/// album of its own.
async fn found_two_albums(tables: &ImportTables, candidate: &FolderCandidate) {
    store_found_releases(
        tables,
        candidate,
        vec![found_release("a", "group-a"), found_release("b", "group-b")],
    )
    .await;
}

/// A key bae stores nothing for reads as idle, with no card.
#[tokio::test]
async fn a_key_with_nothing_stored_reads_idle_with_no_card() {
    let (store, _temp) = library().await;
    let key = CandidateKey::folder(std::path::Path::new("/music/Album Title"));

    let runtime = subscribe_runtime_view(&store, &key).next_inline().await.unwrap().unwrap();
    let cards = subscribe_shown_cards(&store, &key).next_inline().await.unwrap().unwrap();

    assert!(matches!(runtime.identify_state, ShownIdentifyState::State(_)));
    assert!(!runtime.has_cards);
    assert!(cards.groups.is_empty());
}

/// The cards of a key's stored verdict come in the order the pane draws them:
/// the cards as the verdict lists their releases, and a card's rows by year.
#[tokio::test]
async fn the_shown_cards_come_in_the_order_the_pane_draws_them() {
    let (store, temp) = library().await;
    let tables = ImportTables::new(store.clone());
    let candidates = scanned_candidates(&store, &temp.path().join("watched"), &["Album"]).await;
    store_found_releases(
        &tables,
        &candidates[0],
        vec![
            found_release_of_year("z", "group-z", 2001),
            found_release_of_year("late", "group-a", 1999),
            found_release_of_year("early", "group-a", 1990),
        ],
    )
    .await;
    let key = candidates[0].key();

    let cards = subscribe_shown_cards(&store, &key).next_inline().await.unwrap().unwrap();

    let unchosen = |release_id: &str| (release_id.to_string(), false);
    assert_eq!(rows_of(&cards), [vec![unchosen("z")], vec![unchosen("early"), unchosen("late")]]);
    let runtime = subscribe_runtime_view(&store, &key).next_inline().await.unwrap().unwrap();
    assert!(runtime.has_cards, "the runtime read says the key has cards");
}

/// A pick changes the cards read of its own key and no other key's: the other
/// key's next cards are the ones its own pick makes.
#[tokio::test]
async fn a_pick_reruns_the_cards_read_of_its_key_only() {
    let (store, temp) = library().await;
    let tables = ImportTables::new(store.clone());
    let candidates =
        scanned_candidates(&store, &temp.path().join("watched"), &["First", "Second"]).await;
    let (first, second) = (&candidates[0], &candidates[1]);
    found_two_albums(&tables, first).await;
    found_two_albums(&tables, second).await;
    let mut first_cards = subscribe_shown_cards(&store, &first.key());
    let mut second_cards = subscribe_shown_cards(&store, &second.key());
    let rows = |a: bool, b: bool| [vec![("a".to_string(), a)], vec![("b".to_string(), b)]];
    assert_eq!(
        rows_of(&next_of(&mut first_cards, "the first key's first cards").await),
        rows(false, false)
    );
    next_of(&mut second_cards, "the second key's first cards").await;

    tables.pick_release_for_test(&first.files.content_hash(), "a").await;
    tables.pick_release_for_test(&second.files.content_hash(), "b").await;

    assert_eq!(
        rows_of(&next_of(&mut first_cards, "the first key's pick").await),
        rows(true, false),
        "the first key's cards read hears its own pick"
    );
    assert_eq!(
        rows_of(&next_of(&mut second_cards, "the second key's pick").await),
        rows(false, true),
        "the second key's next cards are the ones its own pick makes"
    );
}
