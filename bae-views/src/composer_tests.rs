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

#[tokio::test]
async fn work_detail_lists_child_works_with_their_representative_release() {
    let (db, _tmp) = composed_work_db(crate::TEST_SCHEMA).await;
    write_cover(&test_records(&db), RELEASE_A, "cover bytes").await;

    let detail = crate::LibraryViews::new(db.clone())
        .find_work_detail(WORK_PARENT_A)
        .await
        .unwrap()
        .expect("work detail");

    assert_eq!(detail.child_works.len(), 1);
    assert_eq!(detail.child_work_count, 1);
    assert_eq!(detail.child_works[0].work.id, WORK_CHILD_A);
    assert_eq!(
        detail.child_works[0].representative_cover.as_ref().map(|cover| cover.id.as_str()),
        Some(RELEASE_A)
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

const WORK_ACROSS_ALBUMS: &str = "55555555-0000-4000-8000-000000000001";
const ALBUM_ALPHA: &str = "11111111-0000-4000-8000-000000000002";
const RELEASE_BETA: &str = "22222222-0000-4000-8000-000000000001";
const RELEASE_ALPHA_PRIMARY: &str = "22222222-0000-4000-8000-000000000002";
const RELEASE_ALPHA_SECOND: &str = "22222222-0000-4000-8000-000000000004";
const RELEASE_ALPHA_THIRD: &str = "22222222-0000-4000-8000-000000000003";
const TRACK_ALPHA_PRIMARY: &str = "44444444-0000-4000-8000-000000000002";

/// `release`'s tracks: ones titled "Track Before" ahead of `track`, titled
/// `title`, its `number`th.
fn tracks_ending_in<'a>(
    release: &str,
    (track, title): (&'a str, &'a str),
    number: usize,
) -> Vec<(String, &'a str)> {
    let mut tracks: Vec<(String, &str)> = (1..number)
        .map(|place| (format!("4444{place:04}-0000-4000-8000-{}", &release[24..]), "Track Before"))
        .collect();
    tracks.push((track.to_string(), title));
    tracks
}

/// A work performed on releases of two albums, for the cover tests: `Album
/// Beta` performs it on its only release's first track; `album alpha`, first
/// by title compared without case, holds a primary release whose fourth track
/// doesn't perform it, then two that do, the earlier on its fifth track and
/// the later on its first.
fn work_across_albums() -> RecordsFixture {
    let album_beta = "11111111-0000-4000-8000-000000000001";
    let mut library = RecordsFixture::new()
        .album(album_beta, "Album Beta", Some(2026), &[])
        .album(ALBUM_ALPHA, "album alpha", Some(2026), &[])
        .release(album_beta, RELEASE_BETA)
        .tracks(RELEASE_BETA, &[("44444444-0000-4000-8000-000000000001", "Beta Track")])
        .work(WORK_ACROSS_ALBUMS, "Work Across Albums")
        .performs("44444444-0000-4000-8000-000000000001", WORK_ACROSS_ALBUMS);
    for (release, track, title, number, performs) in [
        (RELEASE_ALPHA_PRIMARY, TRACK_ALPHA_PRIMARY, "Alpha Primary Track", 4, false),
        (
            RELEASE_ALPHA_SECOND,
            "44444444-0000-4000-8000-000000000004",
            "Alpha Second Track",
            5,
            true,
        ),
        (RELEASE_ALPHA_THIRD, "44444444-0000-4000-8000-000000000003", "Alpha Third Track", 1, true),
    ] {
        let tracks = tracks_ending_in(release, (track, title), number);
        let tracks: Vec<(&str, &str)> =
            tracks.iter().map(|(id, title)| (id.as_str(), *title)).collect();
        library = library.release(ALBUM_ALPHA, release).tracks(release, &tracks);
        if performs {
            library = library.performs(track, WORK_ACROSS_ALBUMS);
        }
    }
    library
}

/// [`work_across_albums`]'s library, written.
async fn work_across_albums_db(
    library: RecordsFixture,
) -> (Store, bae_util::test_files::TestFolder) {
    let (db, tmp) = temp_db(crate::TEST_SCHEMA).await;
    library.write(&test_records(&db)).await;
    (db, tmp)
}

/// The release whose cover the work's rows draw, once every release of
/// [`work_across_albums`] has a cover.
async fn representative_release(db: &Store) -> Option<String> {
    let records = test_records(db);
    for release in [RELEASE_BETA, RELEASE_ALPHA_PRIMARY, RELEASE_ALPHA_SECOND, RELEASE_ALPHA_THIRD]
    {
        write_cover(&records, release, release).await;
    }
    crate::LibraryViews::new(db.clone())
        .find_work_detail(WORK_ACROSS_ALBUMS)
        .await
        .unwrap()
        .expect("the work is in the library")
        .work
        .representative_cover
        .map(|cover| cover.id)
}

/// A work's cover comes from its first album by title, compared without case
/// as the page compares titles, not from the track that performs it first:
/// that album's primary release performs none of it, so the cover is its
/// first release in album order that does.
#[tokio::test]
async fn a_works_cover_is_its_first_albums_first_release_performing_it() {
    let (db, _tmp) = work_across_albums_db(work_across_albums()).await;
    assert_eq!(representative_release(&db).await.as_deref(), Some(RELEASE_ALPHA_SECOND));
}

/// When the first album's primary release performs the work, its cover is the
/// work's, though a later release performs the work on an earlier track.
#[tokio::test]
async fn a_works_cover_is_its_first_albums_primary_release_when_it_performs_it() {
    let (db, _tmp) = work_across_albums_db(
        work_across_albums().performs(TRACK_ALPHA_PRIMARY, WORK_ACROSS_ALBUMS),
    )
    .await;
    assert_eq!(representative_release(&db).await.as_deref(), Some(RELEASE_ALPHA_PRIMARY));
}

/// A work's page lists the releases performing it, and their tracks, by album
/// title compared without case, as the cover rule picks its album: `album
/// alpha`'s releases come before `Album Beta`'s. An album sharing a title with
/// another follows it whole, by id, rather than interleaving its releases with
/// the other's by place.
#[tokio::test]
async fn a_works_page_lists_its_albums_by_title_without_case_each_album_whole() {
    let album_twin = "11111111-0000-4000-8000-000000000003";
    let release_twin = "22222222-0000-4000-8000-000000000005";
    let track_twin = "44444444-0000-4000-8000-000000000005";
    let (db, _tmp) = work_across_albums_db(
        work_across_albums()
            .album(album_twin, "album alpha", Some(2026), &[])
            .release(album_twin, release_twin)
            .tracks(release_twin, &[(track_twin, "Alpha Twin Track")])
            .performs(track_twin, WORK_ACROSS_ALBUMS),
    )
    .await;

    let detail = crate::LibraryViews::new(db.clone())
        .find_work_detail(WORK_ACROSS_ALBUMS)
        .await
        .unwrap()
        .expect("the work is in the library");

    let in_order = [RELEASE_ALPHA_SECOND, RELEASE_ALPHA_THIRD, release_twin, RELEASE_BETA];
    assert_eq!(
        detail.releases.iter().map(|release| release.release_id.as_str()).collect::<Vec<_>>(),
        in_order
    );
    assert_eq!(
        detail.tracks.iter().map(|track| track.display.release_id.as_str()).collect::<Vec<_>>(),
        in_order
    );
    assert_eq!(
        (detail.child_work_count, detail.release_count, detail.track_count),
        (0, 4, 4),
        "the page counts each section's rows"
    );
}

/// A range or a pick among a work's tracks comes in the order its page shows
/// them, which is release by release by album title.
#[tokio::test]
async fn a_works_ranges_and_picks_follow_the_order_of_its_page() {
    let (db, _tmp) = work_across_albums_db(work_across_albums()).await;
    let views = crate::LibraryViews::new(db.clone());

    let detail = views
        .find_work_detail(WORK_ACROSS_ALBUMS)
        .await
        .unwrap()
        .expect("the work is in the library");

    let shown: Vec<String> = detail.tracks.iter().map(|track| track.track_id.clone()).collect();
    assert!(shown.len() > 2, "the work has tracks on several releases");
    let (first, last) = (shown[0].clone(), shown[shown.len() - 1].clone());
    let work = || WORK_ACROSS_ALBUMS.to_string();
    assert_eq!(views.work_track_range(work(), first.clone(), last.clone()).await.unwrap(), shown);
    assert_eq!(views.work_track_range(work(), last.clone(), first.clone()).await.unwrap(), shown);
    assert_eq!(
        views.work_track_range(work(), "no-such-track".into(), last.clone()).await.unwrap(),
        std::slice::from_ref(&last)
    );
    assert!(views
        .work_track_range(work(), first.clone(), "no-such-track".into())
        .await
        .unwrap()
        .is_empty());
    assert_eq!(
        views
            .work_picked_tracks(work(), vec![last.clone(), "no-such-track".into(), first.clone()])
            .await
            .unwrap(),
        [first, last, "no-such-track".to_string()]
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
    let views = crate::LibraryViews::new(db.clone());
    assert!(crate::test_people::composer_page_rows(&db, LISTED_SURVIVOR).await.is_empty());
    assert!(views.get_work_detail(LISTED_WORK_ONE).await.unwrap().is_none());
}
