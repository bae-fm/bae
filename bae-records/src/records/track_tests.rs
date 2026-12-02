use crate::test_fixtures::chunked_tracks::*;

/// A list of more ids than SQLite binds parameters in one statement is
/// answered, leaving out the id of no track.
#[tokio::test]
async fn filter_existing_track_ids_answers_a_long_list() {
    let (db, _tmp, track_ids) = chunked_track_db(crate::test_fixtures::TEST_SCHEMA).await;
    let records = crate::test_fixtures::test_records(&db);
    let mut requested = track_ids.clone();
    requested.insert(requested.len() / 2, "missing-track".to_string());

    let mut existing = records.filter_existing_track_ids(&requested).await.unwrap();
    existing.sort();
    let mut expected_existing = track_ids;
    expected_existing.sort();
    assert_eq!(existing, expected_existing);
}

/// `track_ids_between` returns the tracks from the anchor to the target in
/// their release's order, whichever comes first; the target alone when the
/// library lacks the anchor, and nothing when it lacks the target.
#[tokio::test]
async fn track_ids_between_run_from_the_anchor_to_the_target_in_release_order() {
    let (db, _tmp) = bae_store::test_fixtures::temp_db(crate::test_fixtures::TEST_SCHEMA).await;
    let listed = crate::test_fixtures::chunked_tracks::track_ids(6);
    let seeded = listed.clone();
    db.write(move |sql| crate::test_fixtures::chunked_tracks::seed_release(&sql, &seeded))
        .await
        .unwrap();
    let records = crate::test_fixtures::test_records(&db);
    let between = |anchor: &str, target: &str| {
        records.track_ids_between(anchor.to_string(), target.to_string())
    };

    assert_eq!(between(&listed[1], &listed[4]).await.unwrap(), listed[1..=4]);
    assert_eq!(between(&listed[4], &listed[1]).await.unwrap(), listed[1..=4]);
    assert_eq!(between(&listed[2], &listed[2]).await.unwrap(), [listed[2].clone()]);
    assert_eq!(between("missing-track", &listed[3]).await.unwrap(), [listed[3].clone()]);
    assert!(between(&listed[3], "missing-track").await.unwrap().is_empty());
}

/// `tracks_in_order` returns each picked track once in its release's
/// order, whatever order the picks came in, with a pick the library lacks
/// first.
#[tokio::test]
async fn picked_tracks_follow_their_release_and_put_a_missing_pick_first() {
    let (db, _tmp) = bae_store::test_fixtures::temp_db(crate::test_fixtures::TEST_SCHEMA).await;
    let listed = crate::test_fixtures::chunked_tracks::track_ids(6);
    let seeded = listed.clone();
    db.write(move |sql| crate::test_fixtures::chunked_tracks::seed_release(&sql, &seeded))
        .await
        .unwrap();
    let records = crate::test_fixtures::test_records(&db);

    let picked = vec![
        listed[4].clone(),
        listed[1].clone(),
        "missing-track".to_string(),
        listed[4].clone(),
        listed[2].clone(),
    ];
    assert_eq!(
        records.tracks_in_order(crate::TrackList::picked(picked)).await.unwrap(),
        ["missing-track", &listed[1], &listed[2], &listed[4]]
    );
}
