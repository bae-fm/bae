//! The tracks an add to Up Next or to a playlist names: albums picked in the
//! album grid, tracks picked in a list, or one track.

use bae_app_base::test_libraries::{
    insert_release, open_test_library, test_album, test_release, TestLibrary,
};
use bae_bridge::test_services::start_services;
use bae_bridge::{AppServices, TrackChoice};
use bae_bridge_shared::track_lists::PickList;
use bae_bridge_shared::{BridgeSortCriterion, BridgeSortDirection, BridgeSortField};
use bae_records::{DbAlbum, DbTrack};
use bae_util::test_files::TestFolder;
use time::{Duration, UtcDateTime};

struct Seeded {
    library: TestLibrary,
    services: AppServices,
    _dir: TestFolder,
}

impl Seeded {
    async fn new() -> Self {
        let dir = TestFolder::new();
        let library = open_test_library(dir.path()).await;
        let services = start_services(&library).await.expect("the test library's services start");
        Self { library, services, _dir: dir }
    }

    /// An album titled `title` with one release holding a track for each of
    /// `tracks`, in that order; returns the album and the tracks' ids.
    async fn album(&self, title: &str, tracks: &[&str]) -> (DbAlbum, Vec<String>) {
        let records = self.library.records();
        let album = DbAlbum { title: title.to_string(), ..test_album() };
        records.insert_album(&album).await.unwrap();
        let ids = self.release(&album, tracks, UtcDateTime::now()).await.1;
        (album, ids)
    }

    /// Another release of `album`, made at `created_at`.
    async fn release(
        &self,
        album: &DbAlbum,
        tracks: &[&str],
        created_at: UtcDateTime,
    ) -> (String, Vec<String>) {
        let records = self.library.records();
        let mut release = test_release(&album.id);
        release.created_at = created_at;
        insert_release(records, &release).await;
        let mut ids = Vec::new();
        for (number, title) in (1..).zip(tracks) {
            let id = coven::IdSource::new_id(&coven::UuidIds).to_string();
            records
                .insert_track(&DbTrack::new_test(&release.id, &id, title, number))
                .await
                .unwrap();
            ids.push(id);
        }
        (release.id, ids)
    }

    async fn tracks_of(
        &self,
        choices: Vec<TrackChoice>,
    ) -> Result<Vec<String>, bae_app_base::LibraryError> {
        let by_title = [BridgeSortCriterion {
            field: BridgeSortField::Title,
            direction: BridgeSortDirection::Ascending,
        }];
        self.services.track_ids_of_choices(choices, &by_title, false).await
    }
}

fn fails_naming(result: Result<Vec<String>, bae_app_base::LibraryError>, named: &str) {
    assert!(
        matches!(&result, Err(bae_app_base::LibraryError::TrackMapping(message)) if message.contains(named)),
        "expected a failure naming {named:?}, got {result:?}"
    );
}

/// Albums go in the grid's order whatever order they were picked in, each as
/// its primary release's tracks; an album the grid doesn't list adds nothing,
/// and the choices keep their own order.
#[tokio::test]
async fn sources_name_tracks_in_their_order_and_albums_in_the_grids() {
    let seeded = Seeded::new().await;
    let (first, first_tracks) = seeded.album("Album A", &["One", "Two"]).await;
    let (second, _) = seeded.album("Album B", &["Old"]).await;
    let (primary, primary_tracks) =
        seeded.release(&second, &["New", "Newer"], UtcDateTime::now() - Duration::days(1)).await;
    seeded.library.records().set_album_primary_release(&second.id, &primary).await.unwrap();
    let (trackless, _) = seeded.album("Album C", &[]).await;

    let named = seeded
        .tracks_of(vec![
            TrackChoice::Track(first_tracks[1].clone()),
            TrackChoice::Albums(vec![
                trackless.id,
                second.id,
                "no-such-album".to_string(),
                first.id,
            ]),
            TrackChoice::Picked(PickList::Release, vec![first_tracks[0].clone()]),
        ])
        .await
        .unwrap();

    let expected: Vec<String> =
        [&first_tracks[1..], &first_tracks[..], &primary_tracks[..], &first_tracks[..1]].concat();
    assert_eq!(named, expected);
}

/// A track the library doesn't hold fails the whole add, naming it.
#[tokio::test]
async fn a_track_the_library_lacks_fails_naming_it() {
    let seeded = Seeded::new().await;
    let (_, tracks) = seeded.album("Album A", &["One"]).await;

    let lone = seeded.tracks_of(vec![TrackChoice::Track("missing-id".to_string())]).await;
    fails_naming(lone, "missing-id");
    let picked = seeded
        .tracks_of(vec![TrackChoice::Picked(
            PickList::Release,
            vec![tracks[0].clone(), "missing-id".to_string()],
        )])
        .await;
    fails_naming(picked, "missing-id");
}

/// Choices that name no track fail: albums that are gone, or hold none.
#[tokio::test]
async fn sources_that_name_no_track_fail() {
    let seeded = Seeded::new().await;
    let (trackless, _) = seeded.album("Album A", &[]).await;

    let named = seeded
        .tracks_of(vec![TrackChoice::Albums(vec![trackless.id, "no-such-album".to_string()])])
        .await;
    fails_naming(named, "no track");
}
