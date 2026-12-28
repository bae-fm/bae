//! A draft's roles and works as stored values.

use crate::import_state::tests::*;
use bae_store::test_fixtures::empty_db;

/// A draft's roles and works are values it stores: they read back as they
/// were written.
#[tokio::test]
async fn preparation_round_trips_a_drafts_roles_and_works() {
    let (db, _tmp) = empty_db(crate::TEST_SCHEMA).await;
    let tables = crate::ImportTables::new(db.clone());
    fetched(&db, "release-with-role").await;
    let (_, hash) = stored_pane_candidate(&db).await;
    let draft = draft_with_roles_and_works("Release Title");

    crate::ImportTables::new(db.clone())
        .apply_source(
            &as_read(&hash, 0),
            &pane_candidate_key(),
            &bae_import_base::CandidateMetadataDraft {
                draft: draft.clone(),
                provenance: Some(release_pick("release-with-role")),
                cover: None,
            },
            &coven::UuidIds,
        )
        .await
        .unwrap();

    let preparation = tables
        .load_candidate_preparation(&hash)
        .await
        .unwrap()
        .and_then(crate::CandidatePreparationRead::stored)
        .expect("the candidate is prepared");
    assert_eq!(preparation.metadata.draft, draft);
}
