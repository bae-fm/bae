//! Recording a play: refused once this device is no longer the person the
//! play began as.

use crate::history::{HistoryEntry, HistoryPlay, PlayRecordError};
use crate::Profiles;
use std::time::Duration;

/// A play that began as a person this device no longer is, such as one
/// removed from the library during it, is refused as that, and nothing of
/// it is written.
#[tokio::test]
async fn a_play_begun_as_another_person_is_refused() {
    let (db, _temp) = bae_store::test_fixtures::temp_db(crate::test_fixtures::TEST_SCHEMA).await;
    let profiles = Profiles::new(db, coven::FileBudget::for_test());
    let member = coven::MemberId(uuid::Uuid::from_u128(1));
    let play = HistoryPlay {
        entry: HistoryEntry {
            id: uuid::Uuid::from_u128(2),
            track_id: "track".to_string(),
            started_at: bae_util::timestamp::parse_rfc3339("2026-10-18T16:30:00Z").unwrap(),
            played_on: time::Date::from_calendar_date(2026, time::Month::October, 18).unwrap(),
            played: Duration::from_secs(30),
            member,
            audience: coven::Audience::Store,
        },
        duration: Some(Duration::from_secs(40)),
    };

    let refused = profiles.record_play(&play).await;

    assert!(
        matches!(refused, Err(PlayRecordError::MemberChanged(refused)) if refused == member),
        "{refused:?}"
    );
    assert!(profiles.history().await.unwrap().is_empty());
}

/// A play reads who the device writes as in one statement.
#[tokio::test]
async fn who_a_play_begins_as_is_one_statement() {
    let (db, _temp) = bae_store::test_fixtures::temp_db(crate::test_fixtures::TEST_SCHEMA).await;
    let profiles = Profiles::new(db.clone(), coven::FileBudget::for_test());
    let started_at = bae_util::timestamp::parse_rfc3339("2026-10-18T16:30:00Z").unwrap();

    let counter = db.track_work_for_test().await.unwrap();
    let begun = profiles
        .begin_play(uuid::Uuid::from_u128(1), "track", None, started_at, started_at.date())
        .await;

    assert_eq!(counter.take().app_read_statements, 1);
    assert!(matches!(begun, Ok(Some(_))), "{begun:?}");
}
