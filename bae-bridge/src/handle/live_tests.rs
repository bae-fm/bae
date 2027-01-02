use super::*;
use bae_util::test_channels::HANG_GUARD;
use std::sync::{mpsc, Arc};

/// A library created in `root` and opened, as a host opens one.
fn open_library(root: &bae_util::test_files::TestFolder) -> Arc<AppHandle> {
    open_library_reporting(root, crate::BridgeDiagnostics::noop())
}

/// [`open_library`], reporting its bugs to `diagnostics`.
#[expect(
    clippy::disallowed_methods,
    reason = "test code: the runtime it builds ends with the test"
)]
fn open_library_reporting(
    root: &bae_util::test_files::TestFolder,
    diagnostics: Arc<crate::BridgeDiagnostics>,
) -> Arc<AppHandle> {
    let host = crate::BridgeHost::with_test_keyring(
        diagnostics,
        crate::BridgeAppDir::new(root.path().to_str().unwrap().into()).unwrap(),
    )
    .unwrap();
    let caller = tokio::runtime::Runtime::new().unwrap();
    let opened = crate::handle::tests::create_opened_library(&host, &caller, "Subscribed Library");
    opened.open(false).unwrap()
}

#[cfg(all(debug_assertions, feature = "test-hooks", desktop))]
#[test]
#[expect(
    clippy::disallowed_methods,
    reason = "test code: the runtime it builds ends with the test"
)]
fn desktop_work_counts_settle_after_a_fixture_library_write() {
    use bae_bridge_shared::BridgeSidePauseCountdown;

    let files = bae_util::test_files::TestFolder::new();
    let fixture = files.write(
        "library.json",
        r#"{"albums": [], "watched_folders": [], "playlists": [], "works": []}"#,
    );
    let host = crate::BridgeHost::with_test_keyring(
        crate::BridgeDiagnostics::noop(),
        crate::BridgeAppDir::temporary().unwrap(),
    )
    .unwrap();
    let caller = tokio::runtime::Runtime::new().unwrap();
    host.set_test_launch(crate::BridgeTestLaunch {
        first_library: crate::BridgeTestLibrary {
            name: Some("Fixture Library".into()),
            creator_name: "Fixture Creator".into(),
            device_name: "Fixture Device".into(),
        },
        fixture_path: Some(fixture.into_os_string().into_string().unwrap()),
    });
    let loading = crate::BridgeLibraryLoading::new(host.clone());
    let started = host.start_app(false, loading, bae_bridge_shared::BridgeCancellation::new());
    let crate::BridgeStartupAnswer::Opened { opened, .. } =
        caller.block_on(started).unwrap().answer
    else {
        panic!("the launch opens the library it makes");
    };
    let app = opened.library;
    let changes = app.library.store().undelivered_changes();
    let settings = app.settings();
    let config = settings.subscribe_config();

    caller.block_on(async {
        tokio::time::timeout(HANG_GUARD, async {
            let initial = config.clone().next().await.unwrap();
            assert_eq!(initial.side_pause_countdown, BridgeSidePauseCountdown::Off);
            // Keep one counted task pending while the write runs so the count
            // can be checked independently of when the core finishes the write.
            let work = changes.start();
            // The save waits for the subscription to take the change, so the
            // two run together.
            let (saved, ()) = tokio::join!(
                settings.set_side_pause_countdown(BridgeSidePauseCountdown::Seconds5),
                async {
                    let updated = config.clone().next().await.unwrap();
                    assert_eq!(updated.side_pause_countdown, BridgeSidePauseCountdown::Seconds5);
                    assert!(crate::core_work_count(app.clone()) > 0);
                    assert!(crate::undelivered_live_query_changes(app.clone()) > 0);
                    config.clone().cancel().await.unwrap();
                }
            );
            saved.unwrap();
            drop(work);
        })
        .await
        .expect("the preference change reaches the subscription");
        // Other live queries can still need to rerun after this subscription closes.
        tokio::time::timeout(HANG_GUARD, async {
            while crate::core_work_count(app.clone()) != 0
                || crate::undelivered_live_query_changes(app.clone()) != 0
            {
                tokio::task::yield_now().await;
            }
        })
        .await
        .unwrap_or_else(|_| {
            panic!(
                "the library did not settle: {} core operations, {} undelivered live query changes",
                crate::core_work_count(app.clone()),
                crate::undelivered_live_query_changes(app.clone()),
            );
        });
    });

    app.close_library(None).unwrap();
}

/// A save returns once the app has taken the rows it changed and asked past
/// them, so a control that lets go at the save's return draws the new value.
#[test]
fn a_save_returns_after_the_app_took_its_rows() {
    let test = crate::handle::tests::fresh_bridge_handle();
    let app = test.handle();
    let changes = app.library.store().undelivered_changes();
    let config = app.settings().subscribe_config();

    app.runtime.block_on(async {
        config.clone().next().await.unwrap();
        let (saved, taken) = changes
            .save_after_the_app_takes(app.settings().set_mcp_server_config(false, 4321), || {
                config.clone().next()
            })
            .await;
        saved.unwrap();
        assert_eq!(taken.mcp.port, 4321);
    });
}

/// The album, its release and its two tracks that [`saved_tracks`] writes.
async fn saved_tracks(app: &AppHandle) -> (String, [String; 2]) {
    let id = bae_util::test_ids::test_uuid;
    let (album, first, second) = (id("saved-album"), id("first-track"), id("second-track"));
    bae_records::test_fixtures::album_with_tracks(
        app.library.records(),
        (&album, "Album Title"),
        &id("saved-release"),
        &[(&first, "First Track"), (&second, "Second Track")],
    )
    .await;
    (album, [first, second])
}

#[test]
fn a_heart_returns_after_the_album_page_took_it() {
    use bae_bridge_albums::BridgeAlbumRating;
    use bae_bridge_settings::{BridgeRatedItems, BridgeRatingSystem, BridgeRatingTarget};

    let test = crate::handle::tests::fresh_bridge_handle();
    let app = test.handle();
    let changes = app.library.store().undelivered_changes();

    app.runtime.block_on(async {
        app.settings()
            .set_rating_system(BridgeRatedItems::Albums, BridgeRatingSystem::Heart)
            .await
            .unwrap();
        let (album, _) = saved_tracks(app).await;
        let head = app.albums().subscribe_album_head();
        head.set_id(album.clone()).unwrap();
        head.clone().next().await.unwrap();

        let heart = app.settings().set_hearted(BridgeRatingTarget::Album { id: album }, true);
        let (saved, taken) = changes.save_after_the_app_takes(heart, || head.clone().next()).await;
        saved.unwrap();
        let rating = taken.value.expect("the album stands").rating;
        assert!(matches!(rating, BridgeAlbumRating::Heart { hearted: true, .. }), "{rating:?}");
    });
}

#[test]
fn a_moved_playlist_entry_returns_after_the_entries_took_it() {
    use bae_bridge_playlists::{BridgeEntryPlace, BridgeSharing};

    let test = crate::handle::tests::fresh_bridge_handle();
    let app = test.handle();
    let changes = app.library.store().undelivered_changes();

    app.runtime.block_on(async {
        let (_, tracks) = saved_tracks(app).await;
        let playlist = app
            .playlists()
            .create_playlist("Evening".into(), BridgeSharing::Private, tracks.to_vec())
            .await
            .unwrap();
        let entries = app.playlists().subscribe_playlist_entries();
        entries.set_id(playlist.clone()).unwrap();
        let shown = entries.clone().next().await.unwrap().value.expect("the playlist stands");
        let first = shown[0].position_id.clone();

        let moved =
            app.playlists().move_playlist_entry(playlist, first.clone(), BridgeEntryPlace::Down);
        let (saved, taken) =
            changes.save_after_the_app_takes(moved, || entries.clone().next()).await;
        saved.unwrap();
        assert_eq!(taken.value.expect("the playlist stands")[1].position_id, first);
    });
}

/// A change of a release editor's form writes no row, and returns once the app
/// has taken the tracks of the changed form and asked past them.
#[cfg(desktop)]
#[test]
fn a_form_change_returns_after_the_app_took_its_tracks() {
    use bae_bridge_shared::{BridgeTrackChange, BridgeTrackTableRun};

    let test = crate::handle::tests::fresh_bridge_handle();
    let app = test.handle();
    let changes = app.library.store().undelivered_changes();

    app.runtime.block_on(async {
        let (_, [first, second]) = saved_tracks(app).await;
        let release = bae_util::test_ids::test_uuid("saved-release");
        // The editor loads a release whose tracks have their audio.
        for track in [&first, &second] {
            let records = app.library.records();
            bae_records::test_fixtures::audio::store_audio(
                records,
                test.root(),
                &release,
                track,
                false,
            )
            .await;
        }
        let form = app.editing().open_release_edit(release).await.unwrap();
        let tracks = app.editing().subscribe_release_edit_tracks();
        tracks.set_form(form.clone()).unwrap();
        tracks.clone().next().await.unwrap();

        let title = BridgeTrackChange::Title { title: "Changed Track".to_string() };
        tracks.set_form(form.with_track_change(first, title).unwrap()).unwrap();
        let (delivered, taken) = changes
            .save_after_the_app_takes(tracks.clone().form_delivered(), || tracks.clone().next())
            .await;
        delivered.unwrap();
        let titles: Vec<String> = taken
            .expect("the release has tracks")
            .into_iter()
            .flat_map(|side| side.runs)
            .flat_map(|run| match run {
                BridgeTrackTableRun::Track { row } => vec![row],
                BridgeTrackTableRun::Sheet { rows, .. } => rows,
            })
            .map(|row| row.track.title)
            .collect();
        assert_eq!(titles, ["Changed Track", "Second Track"]);
    });
}

/// A call that writes no row returns while a save waits for the app.
#[test]
fn a_read_call_does_not_wait() {
    let test = crate::handle::tests::fresh_bridge_handle();
    let app = test.handle();
    let changes = app.library.store().undelivered_changes();
    let config = app.settings().subscribe_config();

    app.runtime.block_on(async {
        config.clone().next().await.unwrap();
        let mut save = std::pin::pin!(app.settings().set_show_remaining_time(true));
        // The app takes the new preferences and does not ask past them.
        tokio::select! {
            biased;
            _ = &mut save => panic!("the save waits for the app"),
            taken = config.clone().next() => assert!(taken.unwrap().show_remaining_time),
        }
        tokio::select! {
            biased;
            _ = &mut save => panic!("the save waits for the app to ask again"),
            read = tokio::time::timeout(HANG_GUARD, app.settings().get_config()) => {
                assert!(read.expect("the read returns").unwrap().show_remaining_time);
            }
        }
        changes.save_while_pulling(save, || config.clone().next()).await.0.unwrap();
    });
}

/// Says it was dropped, so a test knows the delivery holding it ended.
struct DropSignal(mpsc::Sender<()>);

impl Drop for DropSignal {
    fn drop(&mut self) {
        self.0.send(()).expect("the test waits for the drop");
    }
}

/// A feed that waits until it is stopped, with the token that stops it and
/// the receivers that say when it started and when it ended.
fn waiting_feed(
    app: &AppHandle,
) -> (bae_app_base::CancellationToken, mpsc::Receiver<()>, mpsc::Receiver<()>) {
    let (started_tx, started) = mpsc::channel();
    let (ended_tx, ended) = mpsc::channel();
    let stop = bae_app_base::CancellationToken::new();
    app.deliver_until(stop.clone(), move |_| async move {
        let _ended = DropSignal(ended_tx);
        started_tx.send(()).expect("the test waits for the start");
        std::future::pending::<()>().await;
    });
    (stop, started, ended)
}

#[test]
fn stopping_a_feed_ends_it() {
    let root = bae_util::test_files::TestFolder::new();
    let app = open_library(&root);
    let (stop, started, ended) = waiting_feed(&app);
    started.recv_timeout(HANG_GUARD).expect("the feed starts");

    stop.cancel();

    ended.recv_timeout(HANG_GUARD).expect("stopping ends the feed");
    app.close_library(None).unwrap();
}

#[test]
fn closing_the_library_ends_a_feed() {
    let root = bae_util::test_files::TestFolder::new();
    let app = open_library(&root);
    let (_stop, started, ended) = waiting_feed(&app);
    started.recv_timeout(HANG_GUARD).expect("the feed starts");

    app.close_library(None).unwrap();

    ended.recv_timeout(HANG_GUARD).expect("closing the library ends the feed");
}

#[test]
fn a_feed_started_on_a_closed_library_never_runs() {
    let root = bae_util::test_files::TestFolder::new();
    let app = open_library(&root);
    app.close_library(None).unwrap();

    let (_stop, started, _ended) = waiting_feed(&app);

    assert_eq!(started.recv(), Err(mpsc::RecvError), "the feed is dropped without starting");
}

/// A library closed while the host still pulls one of its subscriptions
/// closes: the pull waiting on it answers that it was cancelled, before the
/// store closes, so it never answers from a closed store.
#[test]
#[expect(
    clippy::disallowed_methods,
    reason = "test code: the runtime it builds ends with the test"
)]
fn closing_a_library_cancels_a_waiting_pull_before_its_store_closes() {
    let root = bae_util::test_files::TestFolder::new();
    let app = open_library(&root);
    let members = app.settings().subscribe_members();
    let caller = tokio::runtime::Runtime::new().unwrap();
    // The timeout's timer is made on the runtime, inside the future it runs.
    caller
        .block_on(async { tokio::time::timeout(HANG_GUARD, members.clone().next()).await })
        .expect("the first pull answers")
        .expect("the subscription reads the library's members");

    let (answered_tx, answered) = mpsc::channel();
    let waiting = members.clone();
    bae_util::test_spawn::thread(move || {
        let answer = tokio::runtime::Runtime::new().unwrap().block_on(waiting.next());
        answered_tx.send(answer.map(|_| ())).expect("the test waits for the answer");
    });
    let (closed_tx, closed) = mpsc::channel();
    bae_util::test_spawn::thread(move || {
        closed_tx.send(app.close_library(None)).expect("the test waits for the close");
    });
    closed
        .recv_timeout(HANG_GUARD)
        .expect("closing the library finishes")
        .expect("the library closes");
    let answer = answered.recv_timeout(HANG_GUARD).expect("the waiting pull answers");
    assert!(
        matches!(answer, Err(BridgeError::Cancelled)),
        "the waiting pull answers that it was cancelled: {answer:?}"
    );
}

/// A feed that panics — as a host callback that throws does, through
/// uniffi — ends with its panic reported once, by the panic hook, and the
/// library's other feeds go on.
#[test]
fn a_feed_that_panics_is_reported_and_others_go_on() {
    let hooked = bae_diagnostics::test_panic::reported_panics();
    let message = "Callback interface failure: the host threw";
    let root = bae_util::test_files::TestFolder::new();
    let reports = Arc::new(bae_diagnostics::HeardBugReports::new());
    let app =
        open_library_reporting(&root, crate::BridgeDiagnostics::reporting_bugs_to(reports.clone()));

    app.deliver_until(bae_app_base::CancellationToken::new(), move |_| async move {
        panic!("{message}");
    });
    let (operation, _) =
        app.runtime.block_on(bae_diagnostics::test_panic::report_about(hooked, message));
    assert_eq!(operation, "feed a stream");

    let (_stop, started, _ended) = waiting_feed(&app);
    started.recv_timeout(HANG_GUARD).expect("another feed still starts");
    app.close_library(None).unwrap();
    assert!(!hooked.holds_about(message), "the panic is reported once");
    assert!(reports.all_taken(), "the feed doesn't report it again");
}
