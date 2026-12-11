//! The composer views: the composer list, a composer's detail, library
//! search over composers and works, and the list's live query.

use crate::*;
use bae_catalogs::catalog::Catalog;
use bae_records::test_fixtures::aggregate_ordering::*;
use bae_records::test_fixtures::composed_work::*;
use bae_records::test_fixtures::library::RecordsFixture;
use bae_records::test_fixtures::people_apart::merge_apart;
use bae_records::test_fixtures::*;
use bae_store::test_fixtures::*;
use bae_types::credit_role::part::{Instrument, Part};
use bae_types::credit_role::{CreditRole, CreditRoleKind, CreditedAs};

#[tokio::test]
async fn composer_page_lists_a_part_under_its_parent_with_its_representative_release() {
    let (db, _tmp) = composed_work_db(crate::TEST_SCHEMA).await;
    write_cover(&test_records(&db), RELEASE_A, "cover bytes").await;

    let rows = crate::test_people::composer_page_rows(&db, PERSON_COMPOSER).await;

    let works = rows
        .into_iter()
        .map(|row| match row.item {
            DbComposerDetailItem::Work { work, part } => {
                (work.work.id, part, work.representative_cover.map(|cover| cover.id))
            }
            other => panic!("the composer holds no credits: {other:?}"),
        })
        .collect::<Vec<_>>();
    assert_eq!(
        works,
        vec![
            (WORK_PARENT_A.to_string(), false, None),
            (WORK_CHILD_A.to_string(), true, Some(RELEASE_A.to_string())),
        ]
    );
}

const LISTED_SURVIVOR: &str = "87afe278-5071-4811-a8fb-06ad2ed2d01c";
const LISTED_ABSORBED: &str = "cc0b10bd-7e72-4e7a-85f6-6c6d5d5dc691";
const LISTED_CREDITED: &str = "60b490bc-23a7-41c3-8d2f-fe49880c33a8";

const LISTED_RELEASE_ONE: &str = "c4325183-800c-41da-9082-5d998f9a7ecd";
const LISTED_RELEASE_TWO: &str = "f3dbd598-48d1-44e8-9608-94db537ec89c";
const LISTED_TRACK_ONE: &str = "5b302a80-b1c4-448b-8d1d-2b289e192e6d";
const LISTED_TRACK_TWO: &str = "85682757-e082-494e-b93f-c5bbb776363d";
const LISTED_WORK_ONE: &str = "65c7e99f-2638-4086-aac4-9dceab1ae6ef";
const LISTED_WORK_TWO: &str = "6cfd8091-60c1-4879-ac82-2ab93fd09ca0";

/// Two releases of one track each, on albums of their own.
fn listed_releases() -> RecordsFixture {
    RecordsFixture::new()
        .album("b8f2ed98-6074-4a3f-87d8-19598807e767", "Album Title One", Some(2026), &[])
        .release("b8f2ed98-6074-4a3f-87d8-19598807e767", LISTED_RELEASE_ONE)
        .tracks(LISTED_RELEASE_ONE, &[(LISTED_TRACK_ONE, "Track Title One")])
        .album("bb2d8f2e-43ec-4e07-a430-0b9950b88d92", "Album Title Two", Some(2026), &[])
        .release("bb2d8f2e-43ec-4e07-a430-0b9950b88d92", LISTED_RELEASE_TWO)
        .tracks(LISTED_RELEASE_TWO, &[(LISTED_TRACK_TWO, "Track Title Two")])
}

/// The composer list by name: each composer's id and its work and linked
/// release counts.
async fn listed_composers(db: &Store) -> Vec<(String, i64, i64)> {
    db.read_rows(crate::composer::ComposerSortCountsParams {})
        .await
        .unwrap()
        .into_iter()
        .map(|composer| (composer.person_id, composer.work_count, composer.linked_release_count))
        .collect()
}

/// Two composers each credited on a work, merged when the devices that each
/// gave one of them a Discogs id meet: the survivor, the smaller id, lists
/// both works and both releases.
#[test]
fn composer_list_counts_a_merged_composer_under_its_survivor() {
    bae_store::test_devices::run_two_store_test(crate::TEST_SCHEMA, async |devices| {
        let db = devices.a();
        listed_releases()
            .artist(LISTED_SURVIVOR, "Composer Name Survivor")
            .artist(LISTED_ABSORBED, "Composer Name Absorbed")
            .work(LISTED_WORK_ONE, "Work Title One")
            .composer(LISTED_WORK_ONE, LISTED_SURVIVOR)
            .work(LISTED_WORK_TWO, "Work Title Two")
            .composer(LISTED_WORK_TWO, LISTED_ABSORBED)
            .performs(LISTED_TRACK_ONE, LISTED_WORK_ONE)
            .performs(LISTED_TRACK_TWO, LISTED_WORK_TWO)
            .write(&test_records(db))
            .await;
        assert_eq!(
            listed_composers(db).await,
            vec![(LISTED_ABSORBED.to_string(), 1, 1), (LISTED_SURVIVOR.to_string(), 1, 1),]
        );
        devices.settle("both composers", async |_, db| listed_composers(db).await.len() == 2).await;

        merge_apart(
            devices,
            ("Composer Name Survivor", "Composer Name Absorbed"),
            "discogs-composer",
        )
        .await;
        assert_eq!(
            listed_composers(db).await,
            vec![(LISTED_SURVIVOR.to_string(), 2, 2)],
            "the absorbed composer's work and release count under the survivor"
        );
        let survivor = crate::test_people::composer_page_rows(db, LISTED_SURVIVOR).await;
        assert!(
            matches!(&survivor[0].item,
                DbComposerDetailItem::Work { work, .. } if work.work.id == LISTED_WORK_ONE),
            "the page opens with the first work"
        );
        assert_eq!(survivor.len(), 2, "the absorbed composer's work is on the survivor's page");
    });
}

#[tokio::test]
async fn composer_list_counts_a_role_credit_until_a_work_links_it() {
    let (db, _tmp) = temp_db(crate::TEST_SCHEMA).await;
    let records = test_records(&db);
    let track_role = "d413a2a9-7cc4-4d1c-a0bb-da462bb79f03";
    let release_role = "1f1d760c-41ce-4db7-9c9a-7145f87d1864";
    let role_credits = || {
        RecordsFixture::new()
            .track_role(
                track_role,
                LISTED_TRACK_ONE,
                LISTED_CREDITED,
                (Catalog::MusicBrainz, CreditedAs::of(CreditRoleKind::Composer)),
            )
            .release_role(
                release_role,
                LISTED_RELEASE_ONE,
                LISTED_CREDITED,
                (Catalog::Discogs, CreditedAs::of(CreditRoleKind::Writer)),
            )
    };
    listed_releases()
        .artist(LISTED_CREDITED, "Composer Name Credited")
        .edit(|rows| {
            let roles = role_credits().rows();
            rows.track_person_roles = roles.track_person_roles;
            rows.release_person_roles = roles.release_person_roles;
        })
        .write(&records)
        .await;
    assert_eq!(listed_composers(&db).await, vec![(LISTED_CREDITED.to_string(), 0, 0)]);
    let credits = crate::test_people::composer_page_rows(&db, LISTED_CREDITED)
        .await
        .into_iter()
        .map(|row| match row.item {
            DbComposerDetailItem::ReleaseCredit(credit) => ("release", credit.role.id),
            DbComposerDetailItem::TrackCredit(credit) => ("track", credit.role.id),
            DbComposerDetailItem::Work { .. } => panic!("the artist is credited on no work"),
        })
        .collect::<Vec<_>>();
    assert_eq!(
        credits,
        vec![("release", release_role.to_string()), ("track", track_role.to_string()),]
    );

    // An edit applying a catalog finds the track performing a work the artist
    // wrote: both credits are linked.
    records
        .apply_release_links_for_test(
            LISTED_RELEASE_ONE,
            role_credits()
                .work(LISTED_WORK_ONE, "Work Title One")
                .composer(LISTED_WORK_ONE, LISTED_CREDITED)
                .performs(LISTED_TRACK_ONE, LISTED_WORK_ONE)
                .rows(),
        )
        .await
        .unwrap();
    assert_eq!(listed_composers(&db).await, vec![(LISTED_CREDITED.to_string(), 1, 1)]);
    let rows = crate::test_people::composer_page_rows(&db, LISTED_CREDITED).await;
    assert!(
        rows.iter().all(|row| matches!(row.item, DbComposerDetailItem::Work { .. })),
        "linked credits leave the page: {rows:?}"
    );

    // Deleting the release takes its track, credits and links with it, the
    // work no track performs any more and the composer nothing credits.
    delete_release(&records, LISTED_RELEASE_ONE).await;
    assert_eq!(listed_composers(&db).await, vec![]);
}

/// A catalog credit in a role other than a writing one makes no composer: an
/// artist who produced and played on a release and wrote nothing is not on the
/// list, and once the artist is credited in a writing role the list counts
/// that credit alone while the page lists every one.
#[tokio::test]
async fn composer_list_counts_writing_role_credits_and_the_page_lists_every_role() {
    let (db, _tmp) = temp_db(crate::TEST_SCHEMA).await;
    let records = test_records(&db);
    let producer = "4b2f3f0e-5a8c-4a6e-b4a7-0f5c4d2f9a11";
    let guitar = "9c1d7e62-0b3a-4e55-8a1e-6f7d2c3b8a22";
    let writer = "e5a30c18-7d44-4c19-9b0f-1d2e3f4a5b33";
    let mixer = CreditedAs::of(CreditRoleKind::Mixer);
    let credits = |writing: bool| {
        let mut library = listed_releases()
            .artist(LISTED_CREDITED, "Composer Name Credited")
            .release_role(
                producer,
                LISTED_RELEASE_ONE,
                LISTED_CREDITED,
                (Catalog::MusicBrainz, CreditedAs::of(CreditRoleKind::Producer)),
            )
            .track_role(
                guitar,
                LISTED_TRACK_ONE,
                LISTED_CREDITED,
                (
                    Catalog::MusicBrainz,
                    CreditedAs {
                        role: CreditRole::Performer(Some(Part::Instrument(
                            Instrument::from_name("guitar").unwrap(),
                        ))),
                        qualifiers: vec![],
                    },
                ),
            )
            .track_role(
                "0a1b2c3d-4e5f-4a6b-8c7d-9e0f1a2b3c44",
                LISTED_TRACK_TWO,
                LISTED_CREDITED,
                (Catalog::Discogs, mixer.clone()),
            );
        if writing {
            library = library.track_role(
                writer,
                LISTED_TRACK_ONE,
                LISTED_CREDITED,
                (Catalog::Discogs, CreditedAs::of(CreditRoleKind::Writer)),
            );
        }
        library
    };
    credits(false).write(&records).await;
    assert_eq!(listed_composers(&db).await, vec![]);

    let (db, _tmp) = temp_db(crate::TEST_SCHEMA).await;
    credits(true).write(&test_records(&db)).await;
    assert_eq!(listed_composers(&db).await, vec![(LISTED_CREDITED.to_string(), 0, 0)]);
    let shown = crate::test_people::composer_page_rows(&db, LISTED_CREDITED)
        .await
        .into_iter()
        .map(|row| match row.item {
            DbComposerDetailItem::ReleaseCredit(credit) => credit.role.role,
            DbComposerDetailItem::TrackCredit(credit) => credit.role.role,
            DbComposerDetailItem::Work { .. } => panic!("the artist is credited on no work"),
        })
        .collect::<Vec<_>>();
    assert_eq!(shown.len(), 4, "{shown:?}");
    assert!(shown.contains(&CreditedAs::of(CreditRoleKind::Producer)));
    assert!(shown.contains(&mixer));
    assert!(shown.contains(&CreditedAs::of(CreditRoleKind::Writer)));
}

#[tokio::test]
async fn work_summary_orders_composer_names_inside_the_aggregate() {
    let (db, _tmp) = aggregate_db(crate::TEST_SCHEMA).await;
    let results =
        crate::LibraryViews::new(db.clone()).search_rows("Work Title A", 10).await.unwrap();
    let summary = results.works.first().expect("work summary row");

    assert_eq!(
        summary.composer_names.as_deref(),
        Some("Composer Name First, Composer Name Second")
    );
}

/// Only the writing credits of a work make an artist its composer: an artist
/// the work credits as its arranger is no composer, counts for no work, and
/// does not name the work.
#[tokio::test]
async fn composer_list_counts_the_writing_credits_of_a_work_only() {
    use bae_types::credit_role::{CreditRole, CreditRoleKind, CreditedAs, RoleQualifier};
    let (db, _tmp) = temp_db(crate::TEST_SCHEMA).await;
    listed_releases()
        .artist(LISTED_SURVIVOR, "Composer Name Writer")
        .artist(LISTED_ABSORBED, "Composer Name Arranger")
        .work(LISTED_WORK_ONE, "Work Title One")
        .work_credit(LISTED_WORK_ONE, LISTED_SURVIVOR, CreditedAs::of(CreditRoleKind::Writer))
        .work_credit(
            LISTED_WORK_ONE,
            LISTED_ABSORBED,
            CreditedAs {
                role: CreditRole::Kind(CreditRoleKind::Arranger),
                qualifiers: vec![RoleQualifier::Stated("lead vocals".to_string())],
            },
        )
        .performs(LISTED_TRACK_ONE, LISTED_WORK_ONE)
        .write(&test_records(&db))
        .await;

    assert_eq!(listed_composers(&db).await, vec![(LISTED_SURVIVOR.to_string(), 1, 1)]);
    let results =
        crate::LibraryViews::new(db.clone()).search_rows("Work Title One", 10).await.unwrap();
    assert_eq!(
        results.works.first().expect("the work").composer_names.as_deref(),
        Some("Composer Name Writer")
    );
}

/// A composer's one work is performed by one release's track; deleting that
/// release deletes the work and, credited nowhere else, the composer, and the
/// composer list follows. The other release's composer stays.
#[tokio::test]
async fn deleting_the_release_performing_a_composers_work_removes_the_composer() {
    let (db, _tmp) = temp_db(crate::TEST_SCHEMA).await;
    let records = test_records(&db);
    listed_releases()
        .artist(LISTED_SURVIVOR, "Composer Name One")
        .artist(LISTED_ABSORBED, "Composer Name Two")
        .work(LISTED_WORK_ONE, "Work Title One")
        .composer(LISTED_WORK_ONE, LISTED_SURVIVOR)
        .work(LISTED_WORK_TWO, "Work Title Two")
        .composer(LISTED_WORK_TWO, LISTED_ABSORBED)
        .performs(LISTED_TRACK_ONE, LISTED_WORK_ONE)
        .performs(LISTED_TRACK_TWO, LISTED_WORK_TWO)
        .write(&records)
        .await;
    assert_eq!(listed_composers(&db).await.len(), 2);

    delete_release(&records, LISTED_RELEASE_ONE).await;

    assert_eq!(listed_composers(&db).await, vec![(LISTED_ABSORBED.to_string(), 1, 1)]);
    assert!(crate::test_people::composer_page_rows(&db, LISTED_SURVIVOR).await.is_empty());
}
