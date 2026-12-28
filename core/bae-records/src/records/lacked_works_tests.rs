//! A lacked work's page is kept from what MusicBrainz states of the work, with its writers as
//! artists of the library and its parts.

use super::*;
use bae_catalogs::credits::ArtistCredit;
use bae_types::credit_role::{CreditRoleKind, CreditedAs};

const WORK: &str = "0c4a9f9c-2222-4222-8333-944455556666";

/// A work of the given id that states `events`.
fn work(id: &str, title: &str, events: Vec<SourceWorkEvent>) -> SourceWork {
    SourceWork {
        musicbrainz_work_id: id.into(),
        title: title.into(),
        disambiguation: None,
        work_type: Some("Suite".into()),
        events,
    }
}

fn part(direction: PartDirection, id: &str, title: &str) -> SourceWorkEvent {
    SourceWorkEvent::Part { direction, work: work(id, title, Vec::new()) }
}

#[tokio::test]
async fn a_lacked_work_is_kept_once_with_its_writers_and_parts() {
    let (db, _temp) = bae_store::test_fixtures::temp_db(crate::test_fixtures::TEST_SCHEMA).await;
    let records = crate::test_fixtures::test_records(&db);
    let credited = |role| SourceWorkEvent::Credit {
        artist: ArtistCredit::named("Composer Name"),
        role: CreditedAs::of(role),
    };
    let suite = work(
        WORK,
        "Work Title",
        vec![
            credited(CreditRoleKind::Composer),
            credited(CreditRoleKind::Lyricist),
            part(PartDirection::Forward, "part-1", "First Part"),
            part(PartDirection::Forward, "part-2", "Second Part"),
            part(PartDirection::Backward, "whole", "Whole"),
        ],
    );
    assert!(!records.lacked_work_kept(WORK).await.unwrap());

    records.save_lacked_work(WORK, suite.clone()).await.unwrap();
    records.save_lacked_work(WORK, suite).await.unwrap();

    assert!(records.lacked_work_kept(WORK).await.unwrap());
    let rows = records.store.read_row(LackedWorkRowsParams {}).await.unwrap();
    assert_eq!((rows.writers, rows.parts, rows.people), (2, 2, 1));
}
