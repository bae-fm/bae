//! The answers of the commands that add to Up Next.

/// A handle over a fresh library holding one album of `tracks` tracks, and
/// the album's track ids in order.
fn handle_over_one_album(tracks: &[&str]) -> (super::super::tests::TestHandle, Vec<String>) {
    let (runtime, library, root) = super::super::tests::fresh_test_library();
    let fixture = bae_app_base::LibraryFixture {
        albums: vec![bae_app_base::FixtureAlbum {
            title: "Album Title".to_string(),
            artists: vec!["Artist Name".to_string()],
            tracks: bae_app_base::FixtureTracks::OneDisc(
                tracks.iter().map(|title| title.to_string()).collect(),
            ),
            cover: None,
        }],
        watched_folders: Vec::new(),
        playing: None,
        playlists: Vec::new(),
        works: Vec::new(),
    };
    let track_ids = runtime.block_on(async {
        library.manager().write_fixture(&fixture).await.expect("write the library fixture");
        let albums = bae_bridge_albums::reads::album_grid::subscribe_album_page(
            library.store(),
            &[],
            bae_store::ListPage { offset: 0, limit: 10 },
        )
        .next_inline()
        .await
        .expect("the query stays open")
        .expect("read the albums");
        let albums: Vec<_> = albums.into_iter().map(|row| row.album).collect();
        let releases = library
            .records()
            .get_releases_for_album(&albums[0].id)
            .await
            .expect("read the releases");
        library
            .records()
            .get_tracks_for_release(&releases[0].id)
            .await
            .expect("read the tracks")
            .into_iter()
            .map(|track| track.id)
            .collect()
    });
    (super::super::tests::start_test_handle(runtime, library, root), track_ids)
}

/// Each command that adds tracks to Up Next returns how many tracks it added.
#[test]
fn each_add_returns_how_many_tracks_it_added() {
    let (handle, tracks) = handle_over_one_album(&["One", "Two"]);
    let runtime = &handle.handle().runtime;

    let added = runtime.block_on(handle.handle().clone().add_to_queue(tracks.clone()));
    assert_eq!(added.expect("add the tracks"), 2);
    let added = runtime.block_on(handle.handle().clone().add_next(vec![tracks[0].clone()]));
    assert_eq!(added.expect("add the track next"), 1);
    let added = runtime.block_on(handle.handle().clone().insert_in_queue(tracks, 1));
    assert_eq!(added.expect("insert the tracks"), 2);
}
