//! A work's page: its head, parts, releases and tracks, each read of its own.

use super::*;
use crate::reads::work_rows::find_work_item;
use crate::types::{BridgeListedTrack, BridgeTrackRow, BridgeWorkSummary};
use bae_records::test_fixtures::composed_work::*;
use bae_records::test_fixtures::library::RecordsFixture;
use bae_records::test_fixtures::*;
use bae_store::test_fixtures::temp_db;

async fn parts_of(db: &Store, work: &str) -> Vec<BridgeWorkSummary> {
    let rows = db.read_rows(WorkPartsOfParams { work: work.to_string() }).await.unwrap();
    rows.into_iter().map(|row| row.listed.record().unwrap()).collect()
}

async fn releases_of(db: &Store, work: &str) -> Vec<BridgeWorkReleaseSummary> {
    let rows = db.read_rows(WorkReleasesOfParams { work: work.to_string() }).await.unwrap();
    rows.into_iter().map(|row| row.listed.record().unwrap()).collect()
}

async fn track_rows_of(db: &Store, work: &str) -> Vec<BridgeTrackRow> {
    let rows = db.read_rows(WorkTracksOfParams { work: work.to_string() }).await.unwrap();
    rows.into_iter().map(|row| row.listed.record().unwrap()).collect()
}

async fn tracks_of(db: &Store, work: &str) -> Vec<BridgeListedTrack> {
    track_rows_of(db, work).await.into_iter().map(|row| row.track).collect()
}

#[tokio::test]
async fn a_work_lists_its_parts_with_their_representative_release() {
    let (db, _tmp) = composed_work_db(bae_app_base::SCHEMA).await;
    write_cover(&test_records(&db), RELEASE_A, "cover bytes").await;

    let parts = parts_of(&db, WORK_PARENT_A).await;

    assert_eq!(parts.len(), 1);
    assert_eq!(parts[0].work_id, WORK_CHILD_A);
    assert_eq!(
        parts[0].representative_cover.as_ref().map(|cover| cover.id.as_str()),
        Some(RELEASE_A)
    );
    assert!(parts_of(&db, WORK_CHILD_A).await.is_empty());
}

#[tokio::test]
async fn a_works_release_rows_carry_the_album_and_release_display_fields() {
    let (db, _tmp) = composed_work_db(bae_app_base::SCHEMA).await;
    write_cover(&test_records(&db), RELEASE_A, "cover bytes").await;

    let releases = releases_of(&db, WORK_CHILD_A).await;

    assert_eq!(releases.len(), 1);
    let release = &releases[0];
    assert_eq!(release.release_id, RELEASE_A);
    assert_eq!(release.album_id, ALBUM_A);
    assert_eq!(release.album_title, "Album Title A");
    // One CD, worded by the medium's printed name alone.
    let one_cd = vec![bae_bridge_shared::BridgeFactTerm::Worded {
        label: bae_bridge_shared::BridgeTermLabel::Verbatim { text: "CD".to_string() },
    }];
    assert_eq!(
        release.name,
        crate::types::BridgeReleaseName::Described { year: Some(2026), media: one_cd.clone() }
    );
    assert_eq!(release.media, one_cd);
    let cover = release.cover.as_ref().expect("the release's cover");
    assert_eq!(cover.id, RELEASE_A);
    assert!(!cover.version.is_empty());
}

#[tokio::test]
async fn a_works_tracks_are_listed_with_what_a_track_row_shows() {
    let (db, _tmp) = composed_work_db(bae_app_base::SCHEMA).await;

    let rows = track_rows_of(&db, WORK_CHILD_A).await;

    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].track.track_id, TRACK_A);
    assert_eq!(rows[0].track.display.title, "Track Title A");
    assert_eq!(rows[0].track.display.release_id, RELEASE_A);
    assert_eq!(rows[0].current, None, "a stopped library has no current track");
    assert!(tracks_of(&db, WORK_PARENT_A).await.is_empty());
}

async fn sections_of(db: &Store, work: &str) -> BridgeWorkSections {
    let rows = db.read_rows(WorkSectionsOfParams { work: work.to_string() }).await.unwrap();
    WorkSectionsOfRow::records(rows).unwrap().expect("the sizes of a work's sections")
}

/// The page's sections are as big as the lists that fill them.
#[tokio::test]
async fn a_works_sections_count_its_parts_releases_and_tracks() {
    let (db, _tmp) = composed_work_db(bae_app_base::SCHEMA).await;

    let parent = sections_of(&db, WORK_PARENT_A).await;
    let child = sections_of(&db, WORK_CHILD_A).await;

    assert_eq!((parent.child_work_count, parent.release_count, parent.track_count), (1, 0, 0));
    assert_eq!((child.child_work_count, child.release_count, child.track_count), (0, 1, 1));
}

/// The tracks follow the request the subscription's query is pointed at, and
/// show nothing until it names a work.
#[tokio::test]
async fn the_tracks_subscription_follows_the_work_it_is_pointed_at() {
    let (db, _tmp) = composed_work_db(bae_app_base::SCHEMA).await;
    let mut query = subscribe_work_tracks(&db);
    assert_eq!(query.next_inline().await.unwrap().result.unwrap(), None);

    query.requests().set(Some(WORK_CHILD_A.to_string())).unwrap();

    let tracks = query.next_inline().await.unwrap().result.unwrap().expect("the work's tracks");
    assert_eq!(tracks.len(), 1);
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
    let (db, tmp) = temp_db(bae_app_base::SCHEMA).await;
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
    find_work_item(db, WORK_ACROSS_ALBUMS)
        .await
        .unwrap()
        .expect("the work is in the library")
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

    let in_order = [RELEASE_ALPHA_SECOND, RELEASE_ALPHA_THIRD, release_twin, RELEASE_BETA];
    assert_eq!(
        releases_of(&db, WORK_ACROSS_ALBUMS)
            .await
            .iter()
            .map(|release| release.release_id.as_str())
            .collect::<Vec<_>>(),
        in_order
    );
    assert_eq!(
        tracks_of(&db, WORK_ACROSS_ALBUMS)
            .await
            .iter()
            .map(|track| track.display.release_id.as_str())
            .collect::<Vec<_>>(),
        in_order
    );
}

/// A range or a pick among a work's tracks comes in the order its page shows
/// them, which is release by release by album title.
#[tokio::test]
async fn a_works_ranges_and_picks_follow_the_order_of_its_page() {
    let (db, _tmp) = work_across_albums_db(work_across_albums()).await;
    let views = bae_views::LibraryViews::new(db.clone());

    let shown: Vec<String> =
        tracks_of(&db, WORK_ACROSS_ALBUMS).await.into_iter().map(|track| track.track_id).collect();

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

const PAGE_COMPOSER: &str = "6d1f0b3a-2c4e-4f7a-9b1d-5e8c7a6b4c01";
const PAGED_WORK: &str = "6d1f0b3a-2c4e-4f7a-9b1d-5e8c7a6b4c11";
const FIRST_PART: &str = "6d1f0b3a-2c4e-4f7a-9b1d-5e8c7a6b4c12";
const SECOND_PART: &str = "6d1f0b3a-2c4e-4f7a-9b1d-5e8c7a6b4c13";
const ALPHA_ALBUM: &str = "6d1f0b3a-2c4e-4f7a-9b1d-5e8c7a6b4c21";
const ALPHA_RELEASE: &str = "6d1f0b3a-2c4e-4f7a-9b1d-5e8c7a6b4c22";
const BETA_ALBUM: &str = "6d1f0b3a-2c4e-4f7a-9b1d-5e8c7a6b4c31";
const BETA_RELEASE: &str = "6d1f0b3a-2c4e-4f7a-9b1d-5e8c7a6b4c32";

/// Each child's id in one delivery of a page of a work's children: a part's
/// work id, or a release's id.
fn children_of(rows: Vec<BridgeWorkChild>) -> Vec<String> {
    rows.into_iter()
        .map(|child| match child {
            BridgeWorkChild::Part { work } => work.work_id,
            BridgeWorkChild::Release { release } => release.release_id,
        })
        .collect()
}

/// A work's children are its parts in their place among its parts whatever
/// their titles, then each release that performs it, once however many of
/// its tracks do, in the order its page lists them: bae sorts the releases
/// by their album's title. A page holds its limit of children from the child
/// at its first place, and follows a renamed album that moves its release
/// into the page. The count is a live query of its own.
#[tokio::test]
async fn a_works_children_are_its_parts_then_its_releases_in_pages() {
    let (db, _tmp) = temp_db(bae_app_base::SCHEMA).await;
    RecordsFixture::new()
        .artist(PAGE_COMPOSER, "Composer Name")
        .work(PAGED_WORK, "Whole Work")
        .composer(PAGED_WORK, PAGE_COMPOSER)
        .work(FIRST_PART, "Zeta Part")
        .part(PAGED_WORK, FIRST_PART)
        .work(SECOND_PART, "Alpha Part")
        .part(PAGED_WORK, SECOND_PART)
        .album(BETA_ALBUM, "Beta Album", Some(2026), &[PAGE_COMPOSER])
        .release(BETA_ALBUM, BETA_RELEASE)
        .tracks(BETA_RELEASE, &[("6d1f0b3a-2c4e-4f7a-9b1d-5e8c7a6b4c33", "Beta Track")])
        .performs("6d1f0b3a-2c4e-4f7a-9b1d-5e8c7a6b4c33", PAGED_WORK)
        .album(ALPHA_ALBUM, "Alpha Album", Some(2026), &[PAGE_COMPOSER])
        .release(ALPHA_ALBUM, ALPHA_RELEASE)
        .tracks(
            ALPHA_RELEASE,
            &[
                ("6d1f0b3a-2c4e-4f7a-9b1d-5e8c7a6b4c23", "Alpha Track One"),
                ("6d1f0b3a-2c4e-4f7a-9b1d-5e8c7a6b4c24", "Alpha Track Two"),
            ],
        )
        .performs("6d1f0b3a-2c4e-4f7a-9b1d-5e8c7a6b4c23", PAGED_WORK)
        .performs("6d1f0b3a-2c4e-4f7a-9b1d-5e8c7a6b4c24", PAGED_WORK)
        .write(&test_records(&db))
        .await;
    let page = |offset| {
        bae_store::test_fixtures::live_query::page_values(subscribe_work_child_page(
            &db,
            PAGED_WORK,
            bae_store::ListPage { offset, limit: 3 },
        ))
    };
    let live = page(0);
    let rows = bae_store::test_fixtures::live_query::next_page(&live).await;
    assert_eq!(children_of(rows), [FIRST_PART, SECOND_PART, ALPHA_RELEASE]);
    let rows = bae_store::test_fixtures::live_query::next_page(&page(3)).await;
    assert_eq!(children_of(rows), [BETA_RELEASE]);
    let mut count = subscribe_work_child_count(&db, PAGED_WORK);
    assert_eq!(count.next_inline().await.expect("the query stays open").unwrap(), 4);

    test_records(&db).rename_album_for_test(BETA_ALBUM, "Aardvark Album").await.unwrap();
    let rows = bae_store::test_fixtures::live_query::next_page(&live).await;
    assert_eq!(children_of(rows), [FIRST_PART, SECOND_PART, BETA_RELEASE]);
}
