//! A work as a row shows it.

use super::*;
use bae_records::test_fixtures::composed_work::*;
use bae_records::test_fixtures::*;

/// A media browser's work item shows the work's title, composers and cover,
/// and there is none for an id that names no work.
#[tokio::test]
async fn a_work_item_is_read_by_id() {
    let (db, _tmp) = composed_work_db(bae_app_base::SCHEMA).await;
    write_cover(&test_records(&db), RELEASE_A, "cover bytes").await;

    let work = find_work_item(&db, WORK_CHILD_A).await.unwrap().expect("work");

    assert_eq!(work.work_id, WORK_CHILD_A);
    assert_eq!(work.title, "Displayed Work A");
    assert_eq!(work.composer_names.as_deref(), Some("Displayed Composer A"));
    assert_eq!(work.representative_cover.map(|cover| cover.id), Some(RELEASE_A.to_string()));
    assert!(find_work_item(&db, PERSON_COMPOSER).await.unwrap().is_none());
}

/// A work no release performs shows no cover.
#[tokio::test]
async fn a_work_no_release_performs_shows_no_cover() {
    let (db, _tmp) = composed_work_db(bae_app_base::SCHEMA).await;

    let work = find_work_item(&db, WORK_PARENT_A).await.unwrap().expect("work");

    assert!(work.representative_cover.is_none());
}
