//! An artist's other names.

use super::*;

/// A role or work credit printing one of the artist's other names links it as
/// an album credit does: the name is among the artist's other names, and
/// removing it unlinks the credit in the same write.
#[tokio::test]
async fn role_and_work_credits_link_the_names_they_print() {
    use crate::test_fixtures::{
        person_album_release, PERSON_COMPOSER, RELEASE_A, TRACK_A, TRACK_ROLE_A, WORK_A,
    };
    let (db, _temp) = bae_store::test_fixtures::temp_db(crate::test_fixtures::TEST_SCHEMA).await;
    let records = crate::test_fixtures::test_records(&db);
    let printed = OtherName::of("Printed Name");
    person_album_release()
        .artist(PERSON_COMPOSER, "Composer Name")
        .tracks(RELEASE_A, &[(TRACK_A, "Track Title")])
        .work(WORK_A, "Work Title")
        .composer(WORK_A, PERSON_COMPOSER)
        .release_role(
            "9b72bbbf-621e-41ca-8930-1623b643a20d",
            RELEASE_A,
            PERSON_COMPOSER,
            (
                bae_catalogs::catalog::Catalog::Discogs,
                bae_types::credit_role::CreditedAs::of(
                    bae_types::credit_role::CreditRoleKind::Composer,
                ),
            ),
        )
        .track_role(
            TRACK_ROLE_A,
            TRACK_A,
            PERSON_COMPOSER,
            (
                bae_catalogs::catalog::Catalog::Discogs,
                bae_types::credit_role::CreditedAs::of(
                    bae_types::credit_role::CreditRoleKind::Writer,
                ),
            ),
        )
        .edit(|rows| {
            rows.work_people[0].credit = Some(printed.clone());
            rows.release_person_roles[0].credit = Some(printed.clone());
            rows.track_person_roles[0].credit = Some(printed.clone());
        })
        .write(&records)
        .await;
    let linked = || async {
        let rows = records
            .store
            .read_rows(crate::records::person_names::RoleCreditKeysParams {})
            .await
            .unwrap();
        rows.into_iter().map(|row| row.credit_key).collect::<Vec<_>>()
    };

    let (held, count) = records
        .store
        .read(|sql| {
            let statement = OtherNamesOfPersonParams { artist: PERSON_COMPOSER.to_string() };
            Ok(bae_store::statement_row(&sql, &statement)?.listed.into_names())
        })
        .await
        .unwrap();
    assert_eq!(count, 1);
    assert_eq!(
        held.iter().map(|name| name.credit.name.as_str()).collect::<Vec<_>>(),
        ["Printed Name"]
    );
    assert_eq!(linked().await, vec![Some(printed.key.clone()); 3]);

    records
        .edit_person(
            PERSON_COMPOSER,
            crate::PersonEdit {
                name_changes: [(printed.key.clone(), crate::NameChange::Remove)].into(),
                ..Default::default()
            },
        )
        .await
        .unwrap();

    assert_eq!(linked().await, vec![None, None, None]);
}
