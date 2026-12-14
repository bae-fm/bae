//! Library writes through the bridge object the platforms hold.

use std::sync::Arc;

/// A handle over a fresh library holding `fixture`, built the way the app
/// builds one.
fn bridge_handle_holding(
    fixture: &bae_app_base::LibraryFixture,
) -> crate::handle::tests::TestHandle {
    bridge_handle_holding_asking(fixture, &bae_catalogs::fake_catalogs::FakeCatalogs::offline())
}

/// [`bridge_handle_holding`] over a library asking `fakes`, the test's own
/// seeded catalogs.
fn bridge_handle_holding_asking(
    fixture: &bae_app_base::LibraryFixture,
    fakes: &bae_catalogs::fake_catalogs::FakeCatalogs,
) -> crate::handle::tests::TestHandle {
    let (runtime, library, root) = crate::handle::tests::fresh_test_library_asking(fakes);
    runtime.block_on(library.manager().write_fixture(fixture)).expect("write the library fixture");
    crate::handle::tests::start_test_handle(runtime, library, root)
}

/// Deleting an album through the handle takes it out of the grid and leaves
/// the other albums; deleting it again is refused, since the library no
/// longer holds it.
#[test]
fn delete_album_takes_the_album_out_of_the_grid() {
    let album = |title: &str| bae_app_base::FixtureAlbum {
        title: title.to_string(),
        artists: vec!["Artist Name".to_string()],
        tracks: bae_app_base::FixtureTracks::OneDisc(vec!["Track Title".to_string()]),
        cover: None,
    };
    let handle = bridge_handle_holding(&bae_app_base::LibraryFixture {
        albums: vec![album("Deleted Album"), album("Kept Album")],
        watched_folders: Vec::new(),
        playing: None,
        playlists: Vec::new(),
        works: Vec::new(),
    });
    let list =
        bae_bridge_albums::BridgeAlbumsList::AlbumGrid { sort: Vec::new(), group_by_artist: false };
    let subscription = handle.handle().albums().subscribe_list_view(list.clone(), 0, 9);
    let counts = handle.handle().albums().subscribe_list_count(list);
    let titles = |value: &bae_bridge_albums::BridgeAlbumsListView| -> Vec<String> {
        let bae_bridge_albums::BridgeAlbumsListRows::Albums { rows } = &value.rows else {
            panic!("the album grid's window holds albums");
        };
        rows.iter().map(|row| row.album.title.clone()).collect()
    };
    let listed =
        handle.handle().runtime.block_on(subscription.clone().next()).expect("album window value");
    assert_eq!(titles(&listed), ["Kept Album", "Deleted Album"]);
    let bae_bridge_albums::BridgeAlbumsListRows::Albums { rows } = &listed.rows else {
        panic!("the album grid's window holds albums");
    };
    let deleted = rows
        .iter()
        .find(|row| row.album.title == "Deleted Album")
        .expect("the album to delete is listed")
        .album
        .id
        .clone();
    let count = handle.handle().runtime.block_on(counts.clone().next()).expect("album count");
    assert_eq!(count.rows, 2);

    handle
        .handle()
        .runtime
        .block_on(handle.handle().albums().delete_album(deleted.clone()))
        .expect("delete the album");

    let after =
        handle.handle().runtime.block_on(subscription.clone().next()).expect("album window value");
    assert_eq!(titles(&after), ["Kept Album"]);
    let count = handle.handle().runtime.block_on(counts.clone().next()).expect("album count");
    assert_eq!(count.rows, 1);
    let again = handle.handle().runtime.block_on(handle.handle().albums().delete_album(deleted));
    assert!(matches!(again, Err(bae_bridge_shared::BridgeError::Diagnostic { .. })), "{again:?}");
}

/// The queue's upcoming tracks are a list of the bridge like any other: with
/// nothing playing its view holds no rows and its count is zero, and the
/// view's rows come as queue entries.
#[test]
fn the_upcoming_list_of_an_idle_queue_is_empty() {
    let handle = bridge_handle_holding(&bae_app_base::LibraryFixture {
        albums: Vec::new(),
        watched_folders: Vec::new(),
        playing: None,
        playlists: Vec::new(),
        works: Vec::new(),
    });
    let list = crate::types::BridgeList::Upcoming { shuffled: false };
    let window = handle.handle().subscribe_list_view(list.clone(), 0, 9).unwrap();
    let counts = handle.handle().subscribe_list_count(list).unwrap();
    let runtime = &handle.handle().runtime;

    let listed = runtime.block_on(window.clone().next()).expect("upcoming window value");
    let crate::types::BridgeListRows::Upcoming { rows } = &listed.rows else {
        panic!("the upcoming list's window holds queue entries");
    };
    assert!(rows.is_empty() && listed.start == 0);
    assert_eq!(runtime.block_on(counts.clone().next()).expect("upcoming count").rows, 0);
}

/// Setting S3 up as the library's storage writes the steps coven reports into
/// the setup's stream, the last its creating the library in storage, and the
/// stream holds nothing once the setup ends.
#[test]
fn setting_up_s3_storage_writes_its_steps() {
    let root = bae_util::test_files::TestFolder::new();
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .thread_stack_size(16 * 1024 * 1024)
        .enable_all()
        .build()
        .unwrap();
    let (library, storage) = runtime.block_on(bae_app_base::test_libraries::storage_library(
        root.path(),
        bae_catalogs::fake_catalogs::FakeCatalogs::offline().providers(),
        bae_util::http::Http::for_test(),
    ));
    let coven::StorageConfig::S3 { bucket, region, endpoint, profile } =
        coven::Storage::config(storage.as_ref())
    else {
        panic!("the memory provider uses S3 configuration");
    };
    let services = runtime.block_on(async move {
        bae_app_base::test_libraries::start_services(&library)
            .await
            .expect("the test library's services start")
    });
    let host = crate::BridgeHost::with_test_keyring(
        crate::BridgeDiagnostics::noop(),
        crate::BridgeAppDir::new(root.path().join("host").to_str().unwrap().into()).unwrap(),
    )
    .unwrap();
    let app = Arc::new(
        crate::host::start_handle(
            crate::handle::tests::test_host(root.path()),
            bae_diagnostics::Diagnostics::noop(),
        )(crate::handle::root::over(services, &runtime), runtime)
        .unwrap(),
    );
    let setup = crate::BridgeLibrarySetup::new(host);

    app.runtime
        .block_on(app.clone().save_sync_config(
            crate::types::BridgeSaveSyncConfig {
                bucket,
                region,
                endpoint: endpoint.map(|url| url.to_string()),
                access_key: "test-access".into(),
                secret_key: "test-secret".into(),
                profile: profile.map(bae_bridge_shared::BridgeS3Profile::from_core),
            },
            Some(setup.clone()),
        ))
        .unwrap();

    let written = setup.written();
    assert_eq!(written.last(), Some(&None), "{written:?}");
    assert_eq!(
        written.iter().rev().nth(1),
        Some(&Some(crate::types::BridgeFastValue::StorageSetupProgress {
            progress: bae_bridge_shared::BridgeStorageSetupProgress::from_core(coven::Progress {
                step: coven::StorageSetupStep::CreatingStore,
                done: 1,
                total: 1,
            }),
        })),
        "{written:?}"
    );
    app.close_library(None).unwrap();
}

/// A merge's picker finds every artist its text matches but the one merged,
/// each as the artist list shows it; merging leaves one artist under the
/// kept name, which an edit then renames.
#[test]
fn a_merge_picker_finds_the_other_artists_and_a_merge_leaves_one() {
    let album = |title: &str, artist: &str| bae_app_base::FixtureAlbum {
        title: title.to_string(),
        artists: vec![artist.to_string()],
        tracks: bae_app_base::FixtureTracks::OneDisc(vec!["Track Title".to_string()]),
        cover: None,
    };
    let fakes = bae_catalogs::fake_catalogs::FakeCatalogs::offline();
    fakes.seed_musicbrainz_artist_absent("mb-record");
    let handle = bridge_handle_holding_asking(
        &bae_app_base::LibraryFixture {
            albums: vec![
                album("First Album", "Artist Name A"),
                album("Second Album", "Artist Name B"),
            ],
            watched_folders: Vec::new(),
            playing: None,
            playlists: Vec::new(),
            works: Vec::new(),
        },
        &fakes,
    );
    let runtime = &handle.handle().runtime;
    let artists = || {
        let list = bae_bridge_albums::BridgeAlbumsList::Artists { sort: Vec::new() };
        let view = handle.handle().albums().subscribe_list_view(list, 0, 9);
        let value = runtime.block_on(view.next()).expect("artist window value");
        let bae_bridge_albums::BridgeAlbumsListRows::Artists { rows } = value.rows else {
            panic!("the artist list's window holds artists");
        };
        rows.into_iter().map(|row| (row.person_id, row.name)).collect::<Vec<_>>()
    };
    let listed = artists();
    let (first, second) = (listed[0].0.clone(), listed[1].0.clone());

    // The finder over everyone shows each person's sections, not a count.
    let people = bae_bridge_people::BridgePeopleList::PersonMerge {
        person_id: first.clone(),
        text: "artist name".to_string(),
    };
    let view = handle.handle().people().subscribe_list_view(people, 0, 9).unwrap();
    let found = runtime.block_on(view.next()).expect("person finder value");
    let bae_bridge_people::BridgePeopleListRows::PersonMerge { rows } = found.rows else {
        panic!("the person finder holds merge candidates");
    };
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].found.artist.person_id, second);
    assert!(matches!(rows[0].sections[..], [bae_bridge_people::BridgePersonSectionKind::Albums]));

    runtime
        .block_on(handle.handle().people().merge_people(
            first.clone(),
            second.clone(),
            bae_bridge_people::BridgeKeptName::Other,
        ))
        .expect("merge the artists");
    // The artist with the smaller id survives the merge.
    let survivor = first.clone().min(second.clone());
    assert_eq!(artists(), [(survivor.clone(), "Artist Name B".to_string())]);

    let edit = |name: &str| bae_bridge_people::BridgePersonEdit {
        name: Some(bae_bridge_people::BridgeNameEdit {
            name: name.to_string(),
            source: Some(bae_bridge_people::BridgePersonSource::Discogs),
        }),
        name_changes: Default::default(),
        added_names: vec!["Other Printed".to_string()],
        texts: vec![bae_bridge_people::BridgeLanguageTextEdit {
            language: "en".to_string(),
            bio: Some(bae_bridge_people::BridgeBioEdit {
                text: "A bio.".to_string(),
                picked: Some(bae_bridge_people::BridgePersonSource::Wikipedia),
            }),
            links: Some(bae_bridge_people::BridgeLinksEdit {
                urls: vec!["https://en.wikipedia.org/wiki/X".to_string()],
                source: Some(bae_bridge_people::BridgePersonSource::Wikipedia),
            }),
        }],
    };
    runtime
        .block_on(handle.handle().people().edit_person(survivor.clone(), edit("Edited Person")))
        .expect("edit the person");
    assert_eq!(artists(), [(survivor.clone(), "Edited Person".to_string())]);
    runtime
        .block_on(handle.handle().people().link_person_catalog_record(
            survivor.clone(),
            bae_bridge_shared::BridgeLookupCatalog::MusicBrainz,
            "mb-record".to_string(),
        ))
        .expect("link the person's record");
    let again = runtime.block_on(handle.handle().people().link_person_catalog_record(
        survivor.clone(),
        bae_bridge_shared::BridgeLookupCatalog::MusicBrainz,
        "another-record".to_string(),
    ));
    assert!(again.is_err(), "a second record in a catalog is refused");
    let blank = runtime.block_on(handle.handle().people().edit_person(survivor, edit("  ")));
    assert!(blank.is_err(), "a blank name is refused");
}
