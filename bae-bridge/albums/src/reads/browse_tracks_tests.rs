//! A media browser's reads of an album's tracks, its primary release's in
//! playing order, read a page at a time, and of one track, over libraries
//! written through the records domain's own writes.

use super::*;
use bae_records::test_fixtures::library::RecordsFixture;
use bae_records::test_fixtures::{delete_release, test_records, write_cover};
use bae_store::test_fixtures::live_query::{next_page, page_values};
use bae_store::test_fixtures::query_plan::{unbound_plan_steps, PlanOf};
use bae_store::test_fixtures::temp_db;
use bae_util::test_channels::HANG_GUARD;

const PAGED_PERSON: &str = "f3a0e3a4-8c3d-4e6b-9f0b-4a6f3f6a5021";
const PLAYABLE_ALBUM: &str = "f3a0e3a4-8c3d-4e6b-9f0b-4a6f3f6a5011";
const PLAYABLE_RELEASE: &str = "f3a0e3a4-8c3d-4e6b-9f0b-4a6f3f6a5012";
const EMPTY_RELEASE: &str = "f3a0e3a4-8c3d-4e6b-9f0b-4a6f3f6a5002";
const PICKED_TRACK: &str = "f3a0e3a4-8c3d-4e6b-9f0b-4a6f3f6a5043";
const OTHER_TRACK: &str = "f3a0e3a4-8c3d-4e6b-9f0b-4a6f3f6a5044";
const COMPOSER: &str = "6d1f0b3a-2c4e-4f7a-9b1d-5e8c7a6b4c01";
const ALBUM: &str = "6d1f0b3a-2c4e-4f7a-9b1d-5e8c7a6b4c51";
const MAIN_RELEASE: &str = "6d1f0b3a-2c4e-4f7a-9b1d-5e8c7a6b4c52";
const OTHER_RELEASE: &str = "6d1f0b3a-2c4e-4f7a-9b1d-5e8c7a6b4c53";
const FIRST: &str = "6d1f0b3a-2c4e-4f7a-9b1d-5e8c7a6b4c54";
const SECOND: &str = "6d1f0b3a-2c4e-4f7a-9b1d-5e8c7a6b4c55";
const THIRD: &str = "6d1f0b3a-2c4e-4f7a-9b1d-5e8c7a6b4c56";

/// An album with three tracks on its main release and one on another.
async fn paged_album() -> (Store, bae_util::test_files::TestFolder) {
    let (db, tmp) = temp_db(bae_app_base::SCHEMA).await;
    RecordsFixture::new()
        .artist(COMPOSER, "Composer Name")
        .album(ALBUM, "Paged Album", Some(2026), &[COMPOSER])
        .release(ALBUM, MAIN_RELEASE)
        .tracks(MAIN_RELEASE, &[(FIRST, "First"), (SECOND, "Second"), (THIRD, "Third")])
        .release(ALBUM, OTHER_RELEASE)
        .tracks(OTHER_RELEASE, &[("6d1f0b3a-2c4e-4f7a-9b1d-5e8c7a6b4c57", "Other")])
        .write(&test_records(&db))
        .await;
    (db, tmp)
}

/// Each track's id and title in one delivery of a page of the album's
/// tracks.
fn tracks_of(rows: Vec<BridgeListedTrack>) -> Vec<(String, String)> {
    rows.into_iter().map(|track| (track.track_id, track.display.title)).collect()
}

fn track(id: &str, title: &str) -> (String, String) {
    (id.to_string(), title.to_string())
}

/// A page holds its limit of the main release's tracks from the track at its
/// first place, in playing order, never another release's.
#[tokio::test]
async fn an_albums_tracks_are_its_main_releases_in_pages() {
    let (db, _tmp) = paged_album().await;
    let page =
        |offset| page_values(subscribe_album_track_page(&db, ALBUM, ListPage { offset, limit: 2 }));

    let rows = next_page(&page(0)).await;
    assert_eq!(tracks_of(rows), [track(FIRST, "First"), track(SECOND, "Second")]);
    let rows = next_page(&page(2)).await;
    assert_eq!(tracks_of(rows), [track(THIRD, "Third")]);
    let rows = next_page(&page(3)).await;
    assert_eq!(tracks_of(rows), Vec::<(String, String)>::new());
}

/// A page of the album's tracks follows a rename of a track inside it, and
/// the count of the tracks follows the album to the release that becomes its
/// main one when the test deletes the first release.
#[tokio::test]
async fn a_page_follows_a_renamed_track_and_the_count_follows_the_main_release() {
    let (db, _tmp) = paged_album().await;
    let live =
        page_values(subscribe_album_track_page(&db, ALBUM, ListPage { offset: 0, limit: 3 }));
    next_page(&live).await;

    test_records(&db).rename_track_for_test(SECOND, "Second Renamed").await.unwrap();
    assert_eq!(
        tracks_of(next_page(&live).await),
        [track(FIRST, "First"), track(SECOND, "Second Renamed"), track(THIRD, "Third")]
    );

    let mut count = subscribe_album_track_count(&db, ALBUM);
    assert_eq!(count.next_inline().await.expect("the query stays open").unwrap(), 3);
    delete_release(&test_records(&db), MAIN_RELEASE).await;
    let counted =
        tokio::time::timeout(HANG_GUARD, count.next_inline()).await.unwrap().unwrap().unwrap();
    assert_eq!(counted, 1);
}

/// A page of an album's tracks, and their count, search the primary
/// release's tracks through the index of releases' positions, and sort none
/// of them.
#[tokio::test]
async fn an_albums_tracks_are_read_in_order_from_the_position_index() {
    let (db, _tmp) = crate::reads::tests::library().await;
    let reads: [PlanOf; 2] = [AlbumTrackPage::SQL, AlbumTrackCount::SQL];
    for plan_of in reads {
        let steps = unbound_plan_steps(&db, plan_of).await;
        assert!(
            steps.iter().any(|step| step.detail.contains("tracks_release_position (release_id=?")),
            "{steps:?}"
        );
        assert!(
            !steps.iter().any(|step| step.own() && step.detail.starts_with("USE TEMP B-TREE")),
            "{steps:?}"
        );
    }
}

/// `find_release_track` returns the browse item for a track by its release
/// and track ids, and none when the track is on another release.
#[tokio::test]
async fn a_release_track_is_read_by_its_ids() {
    let (db, _tmp) = temp_db(bae_app_base::SCHEMA).await;
    RecordsFixture::new()
        .artist(PAGED_PERSON, "Paged Artist")
        .album(PLAYABLE_ALBUM, "Picked Album", Some(2026), &[PAGED_PERSON])
        .release(PLAYABLE_ALBUM, PLAYABLE_RELEASE)
        .tracks(PLAYABLE_RELEASE, &[(PICKED_TRACK, "Picked"), (OTHER_TRACK, "Other")])
        .write(&test_records(&db))
        .await;
    write_cover(&test_records(&db), PLAYABLE_RELEASE, "cover bytes").await;
    let picked = find_release_track(&db, PLAYABLE_RELEASE, PICKED_TRACK).await.unwrap();
    assert_eq!(
        picked.as_ref().map(|track| (
            track.display.artist_line.clone(),
            track.display.cover_image.as_ref().map(|cover| cover.id.clone()),
        )),
        Some((
            Some(bae_types::credits::CreditLine::of_name("Paged Artist")),
            Some(PLAYABLE_RELEASE.to_string()),
        ))
    );
    assert_eq!(
        picked.map(|track| (track.track_id, track.display.title, track.display.release_id)),
        Some((PICKED_TRACK.to_string(), "Picked".to_string(), PLAYABLE_RELEASE.to_string(),))
    );
    assert!(find_release_track(&db, EMPTY_RELEASE, PICKED_TRACK).await.unwrap().is_none());
}
