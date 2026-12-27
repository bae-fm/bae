//! Playlist records and live updates.

use super::*;
use bae_app_base::followed::query_matching;
use bae_app_base::test_libraries::{own_profile, storage_library};
use bae_bridge_shared::BridgeCurrentTrackState::{self, Paused, Playing};
use bae_bridge_shared::BridgeTrackRating;
use bae_members::collections::{RatingTarget, Stars};
use bae_store::test_fixtures::query_plan::query_plan;
use bae_util::test_channels::HANG_GUARD;
use bae_util::test_ids::test_uuid;

#[tokio::test]
async fn the_page_reads_its_entries_along_their_index() {
    let (db, _temp) = bae_store::test_fixtures::temp_db(bae_app_base::SCHEMA).await;
    let plan = query_plan(&db, PlaylistPageEntriesParams { playlist: "id".into() }).await;
    assert!(
        plan.iter().any(|step| step.starts_with("SEARCH ")
            && step.contains("playlist_entries_position (playlist_id=?)")),
        "the page does not look up entries by playlist in their position index: {plan:?}"
    );
}

/// A new title on a track outside the playlist leaves the page's entries as
/// they are, and one on a track in it runs them again.
#[tokio::test]
async fn the_entries_follow_the_titles_of_their_own_tracks_alone() {
    let (db, _temp) = bae_store::test_fixtures::temp_db(bae_app_base::SCHEMA).await;
    let records = bae_records::test_fixtures::test_records(&db);
    let (listed, unlisted) = (test_uuid("titles-listed"), test_uuid("titles-unlisted"));
    for (n, track) in [&listed, &unlisted].into_iter().enumerate() {
        bae_records::test_fixtures::album_with_tracks(
            &records,
            (&test_uuid(&format!("titles-album-{n}")), &format!("Album {n}")),
            &test_uuid(&format!("titles-release-{n}")),
            &[(track, "Title")],
        )
        .await;
    }
    let profiles = bae_members::Profiles::new(db.clone(), coven::FileBudget::for_test());
    let id = coven::IdSource::new_id(&coven::UuidIds);
    profiles
        .create_playlist(id, "Evening", Sharing::Private, Vec::new(), Vec::new().into())
        .await
        .unwrap();
    let position = coven::IdSource::new_id(&coven::UuidIds);
    profiles.append_playlist_entry(id, position, listed.clone()).await.unwrap();

    let mut entries = subscribe_playlist_entries(&db, Some(id.to_string()));
    page_matching(&mut entries, Option::is_some).await;
    records.rename_track_for_test(&unlisted, "Another Title").await.unwrap();
    assert!(!entries.is_marked_for_rerun(), "the playlist does not list the renamed track");
    records.rename_track_for_test(&listed, "New Title").await.unwrap();
    assert!(entries.is_marked_for_rerun());
    page_matching(&mut entries, |entries| {
        entries
            .as_ref()
            .is_some_and(|entries| entries[0].track_row.track.display.title == "New Title")
    })
    .await;
}

/// The head counts and times entries, and takes its covers from the first
/// four different releases or from the first entry.
#[tokio::test]
async fn a_playlists_summary_comes_counted_with_its_row() {
    let directory = bae_util::test_files::TestFolder::new();
    let (library, _storage) = storage_library(
        directory.path(),
        bae_catalogs::fake_catalogs::FakeCatalogs::offline().providers(),
        bae_util::http::Http::for_test(),
    )
    .await;
    let profiles =
        bae_members::Profiles::new(library.store().clone(), coven::FileBudget::for_test());
    let tracks: Vec<String> = (0..5).map(|n| test_uuid(&format!("summary-track-{n}"))).collect();
    for (n, track) in tracks.iter().enumerate() {
        bae_records::test_fixtures::album_with_tracks(
            library.records(),
            (&test_uuid(&format!("summary-album-{n}")), &format!("Album {n}")),
            &test_uuid(&format!("summary-release-{n}")),
            &[(track, &format!("Track {n}"))],
        )
        .await;
    }
    let playlist = async |name: &str, entries: &[usize]| {
        let id = coven::IdSource::new_id(&coven::UuidIds);
        profiles
            .create_playlist(id, name, Sharing::Private, Vec::new(), Vec::new().into())
            .await
            .unwrap();
        for &entry in entries {
            let position = coven::IdSource::new_id(&coven::UuidIds);
            profiles.append_playlist_entry(id, position, tracks[entry].clone()).await.unwrap();
        }
    };
    playlist("Many", &[0, 0, 1, 2, 3, 4]).await;
    playlist("Few", &[0, 0, 1]).await;
    playlist("Empty", &[]).await;

    let listing = query_matching(&mut subscribe_playlists(library.store()), |_| true).await;
    assert_eq!(listing.len(), 3);
    let summary = async |name: &str| {
        let id = listing.iter().find(|row| row.playlist.name == name).unwrap().playlist.id.clone();
        let mut head = subscribe_playlist_head(library.store(), Some(id));
        page_matching(&mut head, Option::is_some).await.unwrap()
    };
    let many = summary("Many").await;
    let few = summary("Few").await;
    let empty = summary("Empty").await;
    assert_eq!(many.summary.card.track_count.count, 6);
    assert_eq!(many.summary.total_duration, Some(BridgeDurationUnits::MinutesOnly { minutes: 18 }));
    assert_eq!(many.summary.card.cover, BridgePlaylistCover::Grid { covers: vec![None; 4] });
    assert_eq!(few.summary.card.track_count.count, 3);
    assert_eq!(few.summary.total_duration, Some(BridgeDurationUnits::MinutesOnly { minutes: 9 }));
    assert_eq!(few.summary.card.cover, BridgePlaylistCover::Single { cover: None });
    assert_eq!(empty.summary.card.track_count.count, 0);
    assert_eq!(empty.summary.total_duration, None);
    assert!(empty.empty);

    let targets =
        query_matching(&mut subscribe_playlist_add_targets(library.store()), |_| true).await;
    assert_eq!(
        targets.iter().collect::<Vec<_>>(),
        listing.iter().map(|row| &row.playlist).collect::<Vec<_>>(),
    );
    library.manager().close().await.unwrap();
}

/// The playlist page read's next value that `matches`, failing when none
/// comes.
async fn page_matching<T: Clone + PartialEq + Send + 'static>(
    values: &mut coven::ReconfigurableLiveQuery<Option<String>, Option<T>, bae_store::DbError>,
    matches: impl Fn(&Option<T>) -> bool,
) -> Option<T> {
    tokio::time::timeout(HANG_GUARD, async {
        loop {
            let event = values.next_inline().await.expect("the playlist's read stays open");
            let value = event.result.expect("the playlist reads");
            if matches(&value) {
                return value;
            }
        }
    })
    .await
    .expect("the playlist's page never showed the value waited for")
}

/// The playlist reads follow a playlist as its author makes, renames, shares,
/// adds to, reorders and deletes it.
#[tokio::test]
async fn the_playlist_reads_follow_each_change_to_a_playlist() {
    let directory = bae_util::test_files::TestFolder::new();
    let (library, _storage) = storage_library(
        directory.path(),
        bae_catalogs::fake_catalogs::FakeCatalogs::offline().providers(),
        bae_util::http::Http::for_test(),
    )
    .await;
    let robin = own_profile(library.profiles()).await;
    let profiles =
        bae_members::Profiles::new(library.store().clone(), coven::FileBudget::for_test());
    let first = test_uuid("reads-first");
    let second = test_uuid("reads-second");
    let (album, release) = (test_uuid("reads-album"), test_uuid("reads-release"));
    let (album_person, track_person) = (test_uuid("reads-artist"), test_uuid("reads-guest"));
    bae_records::test_fixtures::library::RecordsFixture::new()
        .artist(&album_person, "Artist Name Album")
        .artist(&track_person, "Artist Name Track")
        .album(&album, "Reads", None, &[&album_person])
        .release(&album, &release)
        .tracks(&release, &[(&first, "First"), (&second, "Second")])
        .track_credits(&second, &[&track_person])
        .write(library.records())
        .await;

    let mut playback =
        bae_playback::tables::PlaybackNowRow::new(library.store().clone()).await.unwrap();
    let mut listing = subscribe_playlists(library.store());
    let mut targets = subscribe_playlist_add_targets(library.store());
    let mut list_empty = subscribe_playlists_empty(library.store(), false);
    let mut targets_empty = subscribe_playlists_empty(library.store(), true);
    let mut can_create = subscribe_can_create_playlist(library.store());
    assert!(query_matching(&mut listing, |_| true).await.is_empty());
    assert!(query_matching(&mut targets, |_| true).await.is_empty());
    assert!(query_matching(&mut list_empty, |_| true).await);
    assert!(query_matching(&mut targets_empty, |_| true).await);
    assert!(query_matching(&mut can_create, |_| true).await.can_create);

    let id = library
        .create_playlist("Evening", Sharing::Private, vec![second.clone(), first.clone()])
        .await
        .unwrap();
    let mut head = subscribe_playlist_head(library.store(), Some(id.to_string()));
    let mut entries = subscribe_playlist_entries(library.store(), Some(id.to_string()));
    let made = query_matching(&mut listing, |listing| !listing.is_empty()).await;
    let row = &made[0];
    let summary = &row.playlist;
    assert_eq!(summary.id, id.to_string());
    assert_eq!(summary.name, "Evening");
    assert_eq!(summary.sharing, BridgeSharing::Private);
    assert!(row.yours);
    assert_eq!(summary.track_count.count, 2);
    assert_eq!(query_matching(&mut targets, |targets| !targets.is_empty()).await[0].id, summary.id);
    query_matching(&mut list_empty, |empty| !empty).await;
    query_matching(&mut targets_empty, |empty| !empty).await;
    let shown = page_matching(&mut head, |head| head.is_some()).await.unwrap();
    assert_eq!(&shown.summary.card, summary);
    assert_eq!(shown.summary.owner.member, robin.id.0.to_string());
    assert_eq!(shown.summary.owner.name, bae_store::test_devices::TEST_CREATOR);
    let shown = page_matching(&mut entries, |entries| {
        entries.as_ref().is_some_and(|entries| entries.len() == 2)
    })
    .await
    .unwrap();
    assert_eq!(
        shown.iter().map(|entry| entry.track_row.track.display.title.as_str()).collect::<Vec<_>>(),
        vec!["Second", "First"]
    );
    assert_eq!(
        shown
            .iter()
            .filter_map(|entry| entry.track_row.track.display.artist_line.as_ref())
            .map(|line| line.plain_text())
            .collect::<Vec<_>>(),
        vec!["Artist Name Track", "Artist Name Album"],
        "each entry prints its track's own credits, else its album's"
    );
    assert!(shown.iter().all(|entry| entry.track_row.track.display.album_title == "Reads"
        && entry.track_row.track.display.album_id == album
        && entry.track_row.track.display.release_id == release));

    // An entry shows this person's rating of its track.
    profiles.set_rating(RatingTarget::Track(second.clone()), Some(Stars::Four)).await.unwrap();
    page_matching(&mut entries, |entries| {
        entries.as_ref().is_some_and(|entries| {
            entries[0].track_row.track.rating
                == BridgeTrackRating::Stars { mine: Some(bae_bridge_shared::BridgeStars::Four) }
        })
    })
    .await
    .unwrap();

    // The entry of the track playback names shows what playback does with
    // it, and moves with each change of track and state.
    let track =
        |id: &String| bae_playback::PlayingTrack { track_id: id.clone(), duration_ms: None };
    for (state, marks) in [
        (bae_playback::PlaybackState::Playing { track: track(&first) }, [None, Some(Playing)]),
        (bae_playback::PlaybackState::Playing { track: track(&second) }, [Some(Playing), None]),
        (
            bae_playback::PlaybackState::Paused {
                track: track(&second),
                reason: bae_playback::PlaybackPauseReason::Manual,
            },
            [Some(Paused), None],
        ),
        (bae_playback::PlaybackState::Stopped, [None, None]),
    ] {
        playback.apply(&bae_playback::PlaybackChange::State(state)).await.unwrap();
        let marks: [Option<BridgeCurrentTrackState>; 2] = marks;
        page_matching(&mut entries, |entries| {
            entries.as_ref().is_some_and(|entries| {
                entries.iter().map(|entry| entry.track_row.current).eq(marks)
            })
        })
        .await;
    }

    profiles.edit_playlist(id, "Gathering", Sharing::Household).await.unwrap();
    query_matching(&mut listing, |listing| {
        listing[0].playlist.name == "Gathering"
            && listing[0].playlist.sharing == BridgeSharing::Household
    })
    .await;
    page_matching(&mut head, |head| {
        head.as_ref().is_some_and(|head| head.summary.card.name == "Gathering")
    })
    .await;

    let appended = library.append_playlist_entry(id, first.clone()).await.unwrap();
    let grown = page_matching(&mut entries, |entries| {
        entries.as_ref().is_some_and(|entries| entries.len() == 3)
    })
    .await
    .unwrap();
    let counted = page_matching(&mut head, |head| {
        head.as_ref().is_some_and(|head| head.summary.card.track_count.count == 3)
    })
    .await;
    assert_eq!(counted.unwrap().summary.card.track_count.count, 3);
    let mut order: Vec<_> = grown.iter().map(|entry| entry.position_id.clone()).collect();
    order.rotate_right(1);
    profiles
        .move_playlist_entry(
            id,
            appended,
            bae_members::collections::EntryPlace::Beside(
                bae_members::collections::BesideEntry::Before(order[1].parse().unwrap()),
            ),
        )
        .await
        .unwrap();
    let reordered = page_matching(&mut entries, |entries| {
        entries.as_ref().is_some_and(|entries| entries[0].position_id == appended.to_string())
    })
    .await
    .unwrap();
    assert_eq!(reordered.iter().map(|entry| entry.position_id.clone()).collect::<Vec<_>>(), order);
    let moves: Vec<_> = reordered
        .iter()
        .map(|entry| (entry.number, entry.can_move_up, entry.can_move_down))
        .collect();
    assert_eq!(
        moves,
        vec![(1, false, true), (2, true, true), (3, true, false)],
        "each entry says its number from 1, and whether one comes before it and after it"
    );

    // A playlist with no entries reads an empty list, and a deleted one reads none.
    for entry in &reordered {
        profiles.remove_playlist_entry(id, entry.position_id.parse().unwrap()).await.unwrap();
    }
    page_matching(&mut entries, |entries| entries.as_ref().is_some_and(Vec::is_empty)).await;

    profiles.delete_playlist(id).await.unwrap();
    page_matching(&mut head, |head| head.is_none()).await;
    page_matching(&mut entries, |entries| entries.is_none()).await;
    query_matching(&mut listing, Vec::is_empty).await;
    query_matching(&mut targets, Vec::is_empty).await;
    query_matching(&mut list_empty, |empty| *empty).await;
    query_matching(&mut targets_empty, |empty| *empty).await;
    library.manager().close().await.unwrap();
}

/// Playlists list by name in the device's language, and the live listing
/// lists them again when the language changes: Swedish puts å and ä after z,
/// the root order puts them with a, and the byte order after every ASCII
/// letter.
#[tokio::test]
async fn playlists_list_by_name_in_the_devices_language() {
    let directory = bae_util::test_files::TestFolder::new();
    let (library, _storage) = storage_library(
        directory.path(),
        bae_catalogs::fake_catalogs::FakeCatalogs::offline().providers(),
        bae_util::http::Http::for_test(),
    )
    .await;
    for name in ["Ängel", "Zebra", "Apa"] {
        library.create_playlist(name, Sharing::Private, Vec::new()).await.unwrap();
    }
    let names = |listing: &[BridgePlaylistListRow]| -> Vec<String> {
        listing.iter().map(|row| row.playlist.name.clone()).collect()
    };

    let mut listing = subscribe_playlists(library.store());
    let root = query_matching(&mut listing, |listing| listing.len() == 3).await;
    assert_eq!(names(&root), ["Ängel", "Apa", "Zebra"]);

    library.records().set_sort_language("sv").await.unwrap();
    let swedish = query_matching(&mut listing, |listing| names(listing)[0] == "Apa").await;
    assert_eq!(names(&swedish), ["Apa", "Zebra", "Ängel"]);
    library.manager().close().await.unwrap();
}
