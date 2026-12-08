use super::*;
use bae_records::{DbAlbum, DbPerson, DbRelease, DbTrack};
use bae_store::Store;
use bae_util::test_channels::HANG_GUARD;
use bae_util::test_files::TestFolder;
use std::sync::Arc;

/// Build a real `AppServices` — library manager, actor-backed playback,
/// and (natively) the import/identify/extraction trio — through the step
/// `bootstrap` starts them with on desktop, seeded with one release of
/// `track_count` tracks. Starts playing the release from its first track,
/// so the queue's context lane is the one a real play fills, for the
/// upcoming-window subscription to read. The seeded tracks have no
/// backing audio file, so preparing the first track for playback fails
/// fast (a DB lookup, no I/O); that failure only stops playback, it
/// doesn't touch the queue the `PlayRelease` command already set.
async fn playing_app_services(track_count: usize) -> (AppServices, Vec<String>, TestFolder) {
    playing_app_services_asking(track_count, bae_catalogs::fake_catalogs::FakeCatalogs::offline())
        .await
}

/// [`playing_app_services`] whose library asks `catalogs`.
async fn playing_app_services_asking(
    track_count: usize,
    catalogs: bae_catalogs::fake_catalogs::FakeCatalogs,
) -> (AppServices, Vec<String>, TestFolder) {
    let temp_dir = TestFolder::new();
    let db =
        Store::new_test(bae_library::SCHEMA, temp_dir.path(), Arc::new(coven::SystemClock)).await;
    let records = bae_records::test_fixtures::test_records(&db);

    let artist = DbPerson {
        id: bae_util::test_ids::test_uuid("e36744a5-1a36-460f-891c-e7e558034edf"),
        name: "Test Artist".to_string(),
        sort_name: None,
        discogs_artist_id: None,
        musicbrainz_artist_id: None,
        created_at: time::UtcDateTime::now(),
    };
    records.insert_person(&artist).await.unwrap();
    let album = DbAlbum::new_test("Album Title", &coven::UuidIds);
    let release = DbRelease::new_test(&album.id, "c61a9e19-f3ba-4728-842c-c59dbc82e238");
    records.insert_album(&album).await.unwrap();
    records
        .insert_album_person(&bae_records::DbAlbumPerson::new_test(&album.id, &artist.id))
        .await
        .unwrap();
    records.insert_release(&release).await.unwrap();
    records
        .insert_release_medium(&bae_records::DbReleaseMedium::new_test(&release.id))
        .await
        .unwrap();
    let mut track_ids = Vec::with_capacity(track_count);
    for i in 0..track_count {
        let track_id = bae_util::test_ids::test_uuid(&format!("track-{i}"));
        let track = DbTrack::new_test(
            &release.id,
            &track_id,
            &format!("Track {i}"),
            u32::try_from(i + 1).expect("a test track number fits u32"),
        );
        records.insert_track(&track).await.unwrap();
        track_ids.push(track_id);
    }

    // Playback on a device with no hardware behind it, not the real cpal
    // sink: this test drives the playback actor for its queue behavior and
    // never plays audio (track prep fails before any stream is built).
    // Building a cpal output would reach for the system audio device, and on
    // Windows a second such build on a fresh actor thread faults — cpal's
    // process-global WASAPI device enumerator is left dangling once the first
    // actor thread that made it exits (the enumerator dies with that thread's
    // COM apartment), and the test builds one player per case.
    let library = bae_library::test_libraries::TestLibrary::open(
        db,
        bae_app_dir::AppDir::under_home(temp_dir.path()).unwrap(),
        catalogs.providers(),
        bae_util::http::Http::for_test(),
    )
    .await;
    let services =
        crate::test_services::start_services(&library).await.expect("the services start");

    let played = services
        .playback_play_release(release.id.clone(), Some(track_ids[0].clone()), false)
        .await
        .expect("the play is answered");
    assert_eq!(played, bae_playback::PlayOutcome::Playing);

    (services, track_ids, temp_dir)
}

async fn queue_status_with_context(services: &AppServices) -> bae_playback::QueueStatus {
    let values = services.subscribe_queue_status();
    loop {
        let value = tokio::time::timeout(HANG_GUARD, values.next())
            .await
            .expect("queue subscription delivers")
            .expect("queue projection resolves");
        if value.context.is_some() {
            return value;
        }
    }
}

/// The upcoming tracks are a list the queue screens read like any other: a
/// window of the lane's order from a key, which the screen moves on the same
/// live query, its own count, and the key at a position. Skipping ahead
/// moves the playing track, which moves the list's top, its count and the
/// window over it.
#[tokio::test]
async fn the_upcoming_list_follows_the_playing_track_through_its_window_and_count() {
    let (services, track_ids, _temp_dir) = playing_app_services(12).await;
    queue_status_with_context(&services).await;
    let top = |limit| bae_store::ListWindow::top(limit);
    let window = services.subscribe_upcoming_window(false, top(3));
    let ids = |value: &bae_views::ListWindowValue| match &value.rows {
        bae_views::ListRows::Upcoming(rows) => {
            rows.iter().map(|item| item.track.track_id.clone()).collect::<Vec<_>>()
        }
        other => panic!("the upcoming list delivered {other:?}"),
    };
    let first = tokio::time::timeout(HANG_GUARD, window.next()).await.unwrap().unwrap();
    assert_eq!(ids(&first), track_ids[1..4].to_vec());

    // The same window object moves to later rows, from a key the list
    // gave.
    let key =
        services.library.manager().upcoming_key_at(false, 6).await.unwrap().expect("a key at 6");
    window.set(bae_store::ListWindow { from: Some(key), limit: 2 }).unwrap();
    let moved = loop {
        let value = tokio::time::timeout(HANG_GUARD, window.next()).await.unwrap().unwrap();
        if ids(&value) == track_ids[7..9].to_vec() {
            break value;
        }
    };
    assert_eq!(moved.keys.len(), 2, "each row carries its key");

    // Skipping to the next track moves the list's top, and its count.
    window.set(top(3)).unwrap();
    let count = services.subscribe_upcoming_count(false);
    let counted = tokio::time::timeout(HANG_GUARD, count.next()).await.unwrap().unwrap();
    assert_eq!(counted.rows, 11);
    services
        .playback_skip_to_entry(match &first.rows {
            bae_views::ListRows::Upcoming(rows) => rows[0].entry_id.parse().unwrap(),
            other => panic!("the upcoming list delivered {other:?}"),
        })
        .await
        .unwrap();
    let skipped = loop {
        let value = tokio::time::timeout(HANG_GUARD, window.next()).await.unwrap().unwrap();
        if ids(&value).first() == Some(&track_ids[2]) {
            break value;
        }
    };
    assert_eq!(ids(&skipped), track_ids[2..5].to_vec());
    loop {
        let counted = tokio::time::timeout(HANG_GUARD, count.next()).await.unwrap().unwrap();
        if counted.rows == 10 {
            break;
        }
    }
}

/// Wait until the storage inspector, set to one release, shows its export
/// entry as `matches` looks for.
#[cfg(desktop)]
async fn inspected_export_until(
    inspector: &bae_library::LiveDetail<bae_views::storage_inspector::StorageInspector>,
    matches: impl Fn(&bae_transfers::OutputPhaseRow) -> bool,
) -> bae_transfers::OutputPhaseRow {
    use bae_views::storage_inspector::StorageInspectorTransfer;
    loop {
        let snapshot = tokio::time::timeout(HANG_GUARD, inspector.next())
            .await
            .expect("the inspector delivers")
            .expect("the inspector reads");
        let Some(value) = snapshot.value else {
            continue;
        };
        for transfer in value.transfers {
            if let StorageInspectorTransfer::Output { operation, .. } = transfer {
                if matches(&operation) {
                    return operation;
                }
            }
        }
    }
}

/// A queued export names its release by id only, so an album title edited
/// while it waits shows on its row: the inspector's read delivers the row
/// with the new title, and a fresh read of the queue agrees.
#[cfg(desktop)]
#[tokio::test(flavor = "multi_thread")]
async fn a_queued_release_shows_its_title_as_edited_while_it_waits() {
    let (services, _track_ids, temp_dir) = playing_app_services(1).await;
    let release_id = "c61a9e19-f3ba-4728-842c-c59dbc82e238";
    let manager = services.library.manager();
    manager.set_outputs_paused(true).await.unwrap();
    manager.enqueue_export(release_id, temp_dir.path().join("export-out")).await.unwrap();

    let inspector = services.subscribe_storage_inspector();
    inspector.set(Some(release_id.to_string())).unwrap();
    let queued = inspected_export_until(&inspector, |row| row.release.is_some()).await;
    let release = queued.release.as_ref().unwrap();
    assert_eq!(release.title, "Album Title");
    assert_eq!(queued.op.file_count, 0);
    assert_eq!(queued.op.release_id, release_id);

    manager
        .apply_release_metadata_user_edit(
            release_id,
            &bae_import::ReleaseMetadataEdit {
                album_title: "Renamed Album".to_string(),
                album_person_assignments: vec![bae_import::Credited::plain(
                    bae_import::PersonAssignment::Picked {
                        credit_name: None,
                        artist: bae_records::ExistingPerson {
                            person_id: bae_util::test_ids::test_uuid(
                                "e36744a5-1a36-460f-891c-e7e558034edf",
                            ),
                            name: "Test Artist".to_string(),
                            sort_name: None,
                            musicbrainz_artist_id: None,
                            discogs_artist_id: None,
                        },
                    },
                )],
                album_year: None,
                pressing: Default::default(),
                tracks: vec![bae_import::TrackUserEdit {
                    title: "Track 0".to_string(),
                    person_assignments: bae_import::TrackPersonAssignments::AlbumPeople,
                    file: None,
                }],
            },
        )
        .await
        .unwrap();

    inspected_export_until(&inspector, |row| {
        row.release.as_ref().is_some_and(|release| release.title == "Renamed Album")
    })
    .await;
    let read = services.output_snapshot().await.unwrap();
    assert_eq!(
        read.rows[0].release.as_ref().map(|release| release.title.as_str()),
        Some("Renamed Album")
    );
    assert!(read.paused);
}

/// The inspector reads the release it is set to in core: its entry in each
/// queue, and nothing of a release the library does not hold.
#[cfg(desktop)]
#[tokio::test(flavor = "multi_thread")]
async fn the_storage_inspector_reads_the_release_it_is_set_to() {
    use bae_views::storage_inspector::StorageInspectorTransfer;
    let (services, _track_ids, temp_dir) = playing_app_services(1).await;
    let release_id = "c61a9e19-f3ba-4728-842c-c59dbc82e238";
    let manager = services.library.manager();
    manager.set_outputs_paused(true).await.unwrap();
    manager.enqueue_export(release_id, temp_dir.path().join("export-out")).await.unwrap();

    let inspector = services.subscribe_storage_inspector();
    inspector.set(Some(release_id.to_string())).unwrap();
    let next = || async {
        tokio::time::timeout(HANG_GUARD, inspector.next())
            .await
            .expect("the inspector delivers")
            .expect("the inspector reads")
    };
    let shown = loop {
        let snapshot = next().await;
        assert_eq!(snapshot.id.as_deref(), Some(release_id));
        let value = snapshot.value.expect("the library holds the release");
        if !value.transfers.is_empty() {
            break value;
        }
    };
    let [StorageInspectorTransfer::Output { operation }] = shown.transfers.as_slice() else {
        panic!("only the export queue holds the release: {:?}", shown.transfers);
    };
    assert_eq!(operation.op.release_id, release_id);
    assert!(shown.files.is_empty(), "the seeded release has no files");

    let missing = "f0a5c8e2-7d61-4b9e-a3c4-1e2d3f4a5b6c";
    inspector.set(Some(missing.to_string())).unwrap();
    let gone = next().await;
    assert_eq!(gone.id.as_deref(), Some(missing));
    assert!(gone.value.is_none(), "no such release");
}

/// Closing the library ends the task behind a subscription its holder still
/// keeps before the store closes: the subscription ends, and never hears from
/// the closed store.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn closing_the_library_ends_a_held_subscriptions_task_before_its_store_closes() {
    let (services, _track_ids, _temp_dir) = playing_app_services(3).await;
    let values = services.subscribe_download_counts();
    tokio::time::timeout(HANG_GUARD, values.next())
        .await
        .expect("the download counts subscription delivers")
        .expect("the download counts resolve");

    services.close_for_test().await.unwrap();

    let ended =
        tokio::time::timeout(HANG_GUARD, values.next()).await.expect("the subscription ends");
    assert!(
        matches!(ended, Err(bae_store::live_query::LiveQueryError::Cancelled)),
        "the subscription heard from the closed store: {ended:?}"
    );
}

/// A live read its holder still keeps ends with the library the same way,
/// before the store closes.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn closing_the_library_ends_a_held_live_read_before_its_store_closes() {
    let (services, _track_ids, _temp_dir) = playing_app_services(3).await;
    let head = services.subscribe_album_head();
    head.set(Some("c61a9e19-f3ba-4728-842c-c59dbc82e238".to_string())).unwrap();
    tokio::time::timeout(HANG_GUARD, head.next())
        .await
        .expect("the album head delivers")
        .expect("the album head resolves");

    services.close_for_test().await.unwrap();

    // Values sent before the close may still be waiting to be read.
    loop {
        match tokio::time::timeout(HANG_GUARD, head.next()).await.expect("the live read ends") {
            Ok(_) => {}
            Err(bae_store::live_query::LiveQueryError::Query(error)) => {
                panic!("the live read heard from the closed store: {error}")
            }
            Err(bae_store::live_query::LiveQueryError::Cancelled) => break,
        }
    }
}

/// The Storage sheet's read of a release's files answers the request it is
/// set to, naming it: the release's files in the order asked for, and none
/// for a release the library does not hold.
#[cfg(desktop)]
#[tokio::test(flavor = "multi_thread")]
async fn the_release_files_read_answers_the_request_it_is_set_to() {
    use bae_views::{ReleaseFileColumn, ReleaseFileOrder, ReleaseFilesRequest};
    let (services, _track_ids, _temp_dir) = playing_app_services(1).await;
    let files = services.subscribe_release_files();
    let request = |release_id: &str| ReleaseFilesRequest {
        release_id: release_id.to_string(),
        order: ReleaseFileOrder { column: ReleaseFileColumn::Size, descending: true },
    };
    let answer = |asked: ReleaseFilesRequest| {
        let files = &files;
        async move {
            files.set(Some(asked.clone())).unwrap();
            tokio::time::timeout(HANG_GUARD, async {
                loop {
                    let snapshot = files.next().await.expect("the read runs");
                    if snapshot.request.as_ref() == Some(&asked) {
                        break snapshot.files;
                    }
                }
            })
            .await
            .expect("the read answers the request")
        }
    };
    let held = answer(request("c61a9e19-f3ba-4728-842c-c59dbc82e238")).await;
    assert_eq!(held.map(|files| files.len()), Some(0), "the release holds no files");
    assert!(answer(request("no-such-release")).await.is_none());
}

/// Catalogs that take each request and hold it until the returned sender
/// sends `true`, then drop its connection, which the catalogs take as out of
/// reach.
async fn held_catalogs(
) -> (bae_catalogs::fake_catalogs::FakeCatalogs, tokio::sync::watch::Sender<bool>) {
    let listener =
        tokio::net::TcpListener::bind("127.0.0.1:0").await.expect("test listener should bind");
    let origin = format!("http://{}", listener.local_addr().expect("the listener has an address"));
    let (release, released) = tokio::sync::watch::channel(false);
    bae_util::test_spawn::task(async move {
        while let Ok((stream, _)) = listener.accept().await {
            let mut released = released.clone();
            bae_util::test_spawn::task(async move {
                let held = stream;
                // The sender dropping ends the wait too, with the test over.
                drop(released.wait_for(|released| *released).await);
                drop(held);
            });
        }
    });
    let http = bae_util::http::Http::for_test().serve_every_host(&origin);
    (bae_catalogs::fake_catalogs::FakeCatalogs::over(http), release)
}

/// A person's source menus list the sources the records the person links lead
/// to, each asking while the catalogs hold their answers, and name every
/// source they cannot reach in one line once the catalogs can't be reached; a
/// person linking no record has none.
#[tokio::test]
async fn a_persons_menus_follow_their_linked_records_until_each_answers() {
    use crate::MenuState;
    use bae_records::PersonSource;
    let (catalogs, release) = held_catalogs().await;
    let (services, _track_ids, _temp_dir) = playing_app_services_asking(1, catalogs).await;
    let artist = bae_util::test_ids::test_uuid("e36744a5-1a36-460f-891c-e7e558034edf");

    let unlinked = services.subscribe_person_source_menus(&artist, Some("en")).await.unwrap();
    let nobody = unlinked.next().await.unwrap();
    assert!(nobody.name.rows.is_empty() && nobody.name.unreachable.is_none());

    // The link stores what the sources give, which the held catalogs hold
    // back, so the artist links the record with no answer.
    services
        .library
        .records()
        .link_person_catalog_record_for_test(
            &artist,
            bae_catalogs::catalog::LookupCatalog::MusicBrainz,
            "mb-1",
        )
        .await
        .unwrap();
    let watch = services.subscribe_person_source_menus(&artist, Some("en")).await.unwrap();
    let first = tokio::time::timeout(HANG_GUARD, watch.next()).await.unwrap().unwrap();
    let listed: Vec<_> = first.name.rows.iter().map(|row| row.source).collect();
    assert_eq!(listed, [PersonSource::MusicBrainz, PersonSource::Wikipedia]);
    assert!(first.name.rows.iter().all(|row| row.state == MenuState::Asking));
    release.send(true).expect("the held requests are waiting");
    let mut last = first;
    while !last.name.rows.is_empty() {
        last = tokio::time::timeout(HANG_GUARD, watch.next()).await.unwrap().unwrap();
    }
    assert_eq!(
        last.bio.unreachable,
        Some(vec![PersonSource::MusicBrainz, PersonSource::Wikipedia])
    );

    let pictures = services.subscribe_person_source_pictures(&artist).await.unwrap();
    let mut shown = tokio::time::timeout(HANG_GUARD, pictures.next()).await.unwrap().unwrap();
    while !shown.sections.is_empty() {
        shown = tokio::time::timeout(HANG_GUARD, pictures.next()).await.unwrap().unwrap();
    }
    assert_eq!(shown.unreachable, Some(vec![bae_catalogs::person_sources::FetchedSource::Commons]));
}

/// A source picture's bytes come from core's cache on every platform, and a
/// picture it can't fetch is an error, not an empty picture.
#[tokio::test]
async fn a_source_pictures_bytes_come_from_the_cache() {
    let (services, _track_ids, _temp_dir) = playing_app_services(1).await;
    let url = "https://img.example.test/one.jpg";
    services.library.remote_images().put_for_test(url, b"jpeg bytes").await;

    assert_eq!(services.source_picture_bytes(url).await.unwrap(), b"jpeg bytes");
    assert!(services.source_picture_bytes("https://img.example.test/none.jpg").await.is_err());
}

/// Catalogs whose every request is answered with `body`, a JSON document.
async fn answering_catalogs(body: &'static str) -> bae_catalogs::fake_catalogs::FakeCatalogs {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    let listener =
        tokio::net::TcpListener::bind("127.0.0.1:0").await.expect("test listener should bind");
    let origin = format!("http://{}", listener.local_addr().expect("the listener has an address"));
    bae_util::test_spawn::task(async move {
        while let Ok((mut stream, _)) = listener.accept().await {
            bae_util::test_spawn::task(async move {
                let mut request = Vec::new();
                let mut chunk = [0u8; 1024];
                while !request.windows(4).any(|end| end == b"\r\n\r\n") {
                    match stream.read(&mut chunk).await {
                        Ok(0) | Err(_) => return,
                        Ok(read) => request.extend_from_slice(&chunk[..read]),
                    }
                }
                let response = format!(
                    "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                    body.len()
                );
                drop(stream.write_all(response.as_bytes()).await);
            });
        }
    });
    let http = bae_util::http::Http::for_test().serve_every_host(&origin);
    bae_catalogs::fake_catalogs::FakeCatalogs::over(http)
}

/// The catalogs' people for a typed name leave out the person whose record a
/// library person links, and Discogs, which this device keeps no key for, is
/// neither searched nor named as out of reach.
#[tokio::test]
async fn catalog_people_leave_out_the_records_the_library_holds() {
    use bae_catalogs::artist_search::CatalogPeopleState;
    let catalogs = answering_catalogs(
        r#"{"artists":[{"id":"mb-1","name":"Test Artist"},{"id":"mb-2","name":"Test Artist","disambiguation":"another"}]}"#,
    )
    .await;
    let (services, _track_ids, _temp_dir) = playing_app_services_asking(1, catalogs).await;
    let artist = bae_util::test_ids::test_uuid("e36744a5-1a36-460f-891c-e7e558034edf");
    services
        .library
        .records()
        .link_person_catalog_record_for_test(
            &artist,
            bae_catalogs::catalog::LookupCatalog::MusicBrainz,
            "mb-1",
        )
        .await
        .unwrap();

    let watch = services.subscribe_catalog_people("Test Artist").await.unwrap();
    let mut state = tokio::time::timeout(HANG_GUARD, watch.next()).await.unwrap().unwrap();
    while state == CatalogPeopleState::Searching {
        state = tokio::time::timeout(HANG_GUARD, watch.next()).await.unwrap().unwrap();
    }

    let CatalogPeopleState::Answered { people, unreachable } = state else {
        panic!("the search answered");
    };
    let records: Vec<_> = people.iter().map(|person| person.found.record_id.as_str()).collect();
    assert_eq!(records, ["mb-2"]);
    assert!(unreachable.is_empty());
}
