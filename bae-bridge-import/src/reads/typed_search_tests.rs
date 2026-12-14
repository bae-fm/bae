//! A candidate's typed search as the apps read it.

use super::{subscribe_search_cards, subscribe_search_head, subscribe_search_sources};
use bae_catalogs::catalog::LookupCatalog;
use bae_catalogs::search::MetadataResult;
use bae_import::tables::ImportTables;
use bae_import::test_fixtures::scanned::scanned_candidates;
use bae_import::test_searches::{start_typed_search, typed_query};
use bae_import::{CandidateKey, SearchStatus, SourceSearch};
use bae_util::test_channels::HANG_GUARD;

/// A library whose scan holds one folder candidate, that candidate's key, and
/// the folder that holds the library.
async fn scanned() -> (bae_store::Store, CandidateKey, bae_util::test_files::TestFolder) {
    let (store, temp, _bugs) =
        bae_store::test_fixtures::temp_db_hearing_bugs(bae_app_base::SCHEMA).await;
    let candidates = scanned_candidates(&store, &temp.path().join("watched"), &["Album"]).await;
    let key = candidates[0].key();
    (store, key, temp)
}

/// The next value `query` delivers; the test fails with a message if none
/// comes within the guard.
async fn next_of<T: Clone + PartialEq + Send + 'static>(
    query: &mut coven::LiveQuery<T, bae_store::DbError>,
    what: &str,
) -> T {
    tokio::time::timeout(HANG_GUARD, query.next_inline())
        .await
        .unwrap_or_else(|_| panic!("{what}: no value was delivered"))
        .expect("the query stays open")
        .expect("the query reads")
}

/// The MusicBrainz release `release_id` of the album `group_id`, of `year`.
fn found(release_id: &str, group_id: &str, year: i32) -> MetadataResult {
    MetadataResult {
        source_group_id: Some(group_id.to_string()),
        year: Some(year),
        ..MetadataResult::for_test(LookupCatalog::MusicBrainz, release_id, None)
    }
}

/// A key that holds no typed search has a head with none, no source and no
/// card.
#[tokio::test]
async fn a_key_with_no_search_reads_an_empty_one() {
    let (store, key, _temp) = scanned().await;

    let head = subscribe_search_head(&store, &key).next_inline().await.unwrap().unwrap();
    let sources = subscribe_search_sources(&store, &key).next_inline().await.unwrap().unwrap();
    let cards = subscribe_search_cards(&store, &key).next_inline().await.unwrap().unwrap();

    assert_eq!((head.typed, head.signals), (None, None));
    assert!(sources.is_empty());
    assert!(cards.is_empty());
}

/// The search head is one row for every key: it holds no typed search before
/// one starts, so the form still has its place for the clues, and holds the
/// query and its status once it does.
#[tokio::test]
async fn the_search_head_exists_before_a_search_starts() {
    let (store, key, _temp) = scanned().await;
    let mut head = subscribe_search_head(&store, &key);
    let before = next_of(&mut head, "the head before a search").await;
    assert_eq!(before.typed, None);

    start_typed_search(&ImportTables::new(store.clone()), &key).await;

    let after = next_of(&mut head, "the head after a search starts").await;
    let typed = after.typed.expect("the head holds the typed search");
    assert_eq!(typed.query, typed_query());
    assert_eq!(typed.status, SearchStatus::Searching);
}

/// One source's answer reruns the read of that source's part and the cards
/// read, which each deliver the new value.
#[tokio::test]
async fn one_source_s_answer_reaches_its_part_and_the_cards() {
    let (store, key, _temp) = scanned().await;
    let tables = ImportTables::new(store.clone());
    let search = start_typed_search(&tables, &key).await;
    let mut sources = subscribe_search_sources(&store, &key);
    let mut cards = subscribe_search_cards(&store, &key);
    let waiting = next_of(&mut sources, "the sources' first value").await;
    assert!(waiting.iter().all(|(_, part)| *part == SourceSearch::Searching));
    assert!(next_of(&mut cards, "the cards' first value").await.is_empty());

    search.land(&tables, LookupCatalog::MusicBrainz, vec![found("mb-1", "group", 1992)]).await;

    assert_eq!(
        next_of(&mut sources, "the sources after the answer").await,
        [
            (LookupCatalog::MusicBrainz, SourceSearch::Done { found: 1 }),
            (LookupCatalog::Discogs, SourceSearch::Searching),
        ],
        "the other source's part still waits"
    );
    let found = next_of(&mut cards, "the cards after the answer").await;
    assert_eq!(found.iter().flat_map(|group| group.pressings()).count(), 1);
}

/// The sources come in the library's order whichever answers first, and the
/// cards in the order the pane draws them: the cards as the answer lists their
/// releases, and a card's rows by year.
#[tokio::test]
async fn the_sources_and_cards_come_in_the_order_the_pane_draws_them() {
    let (store, key, _temp) = scanned().await;
    let tables = ImportTables::new(store.clone());
    let search = start_typed_search(&tables, &key).await;
    search.land(&tables, LookupCatalog::Discogs, Vec::new()).await;
    search
        .land(
            &tables,
            LookupCatalog::MusicBrainz,
            vec![
                found("z", "group-z", 2001),
                found("late", "group-a", 1999),
                found("early", "group-a", 1990),
            ],
        )
        .await;

    let sources = subscribe_search_sources(&store, &key).next_inline().await.unwrap().unwrap();
    let cards = subscribe_search_cards(&store, &key).next_inline().await.unwrap().unwrap();

    assert_eq!(
        sources,
        [
            (LookupCatalog::MusicBrainz, SourceSearch::Done { found: 3 }),
            (LookupCatalog::Discogs, SourceSearch::Done { found: 0 }),
        ]
    );
    let rows: Vec<Vec<&str>> = cards
        .iter()
        .map(|group| group.pressings().map(|row| row.lead().release_id.as_str()).collect())
        .collect();
    assert_eq!(rows, [vec!["z"], vec!["early", "late"]]);
}
