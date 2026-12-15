//! What crosses the views: no trigger of theirs waits for a parent row.

/// Coven applies a write's rows parents first, so a row is never there before
/// a row it references and no trigger of the views waits for a parent: none
/// gives an arriving artist the listing row or the album refresh that links
/// to it made earlier, or an arriving track the rewrite of a release whose
/// links came first.
#[tokio::test]
async fn no_trigger_of_the_views_waits_for_a_parent_row() {
    let waiting: Vec<String> =
        bae_store::test_fixtures::schema_checks::tables_and_triggers(crate::TEST_SCHEMA)
            .into_iter()
            .filter(|name| {
                ["artist_listing_added", "album_credit_shown_added", "track_added"]
                    .contains(&name.as_str())
            })
            .collect();
    assert!(waiting.is_empty(), "triggers waiting for a parent: {waiting:?}");
}
