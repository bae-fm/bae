use std::{
    cell::RefCell,
    rc::Rc,
    sync::{Arc, Mutex},
    time::Duration,
};

use bae_gpui_bae_kit::{
    configure_local_logging, configure_rust_diagnostics, BridgeAppDir, BridgeDiagnosticsConfig,
    BridgeError, BridgeHost, BridgeLibrarySetup, BugReporter,
};
use bae_gpui_bae_kit_services::{
    close_library, LibrarySessionOpener, Outcome, PreparedLibrary, Sync as _,
};
use bae_gpui_bae_kit_views::view_work_counter::ViewWorkCounter;
use bae_gpui_services::user_defaults_codable::BrowseSortPreferences;
use bae_gpui_work_budgets::WorkBudget;
use gpui::{TestAppContext, VisualTestContext};

use super::{app_service::CurrentProfile, *};

/// An empty folder in place of the device's settings.
#[expect(clippy::disallowed_methods, reason = "device preferences live outside the library")]
fn settings_directory() -> tempfile::TempDir {
    tempfile::tempdir().expect("create a temporary settings folder")
}

async fn preview_window(cx: &mut TestAppContext) -> WindowHandle<RootView> {
    cx.update(|cx| {
        cx.set_reduce_motion(true);
        open_fixed_window(
            GpuiTheme::resolve(
                bae_gpui_bae_kit::appearance_preferences::GpuiAppearance::default(),
                gpui::WindowAppearance::Light,
            ),
            cx,
            || Ok(LocalePreferences { languages: vec!["en-US".into()], ..Default::default() }),
            MessageBugs::new(|detail| panic!("{detail}")),
        )
    })
    .await
    .unwrap()
}

#[gpui::test]
#[expect(
    clippy::disallowed_methods,
    reason = "the test supplies a temporary file in place of the home directory"
)]
async fn library_session_keeps_the_directory_failure_category_in_details(cx: &mut TestAppContext) {
    // No work budget: the test starts the app and makes no input.
    let file = tempfile::NamedTempFile::new().unwrap();
    configure_local_logging();
    let diagnostics = configure_rust_diagnostics(
        BridgeDiagnosticsConfig::Disabled,
        Arc::new(BugReports::default()),
    );
    let window = preview_window(cx).await;
    let mut visual = VisualTestContext::from_window(window.into(), cx);
    let root = window.root(&mut visual).unwrap();
    root.update(cx, |root, cx| {
        let sorts = BrowseSortPreferences::new(file.path());
        root.start(ApplicationServices::new(Ok(file.path().to_path_buf()), diagnostics, sorts), cx);
    });
    visual.run_until_parked();
    cx.read(|cx| {
        let AppScreen::StartupFailure(failure) = &root.read(cx).screen else {
            panic!("the window should show the startup notice");
        };
        assert_eq!(failure.read(cx).category_line(cx), "Something went wrong with your settings.");
    });
}

#[gpui::test]
async fn library_session_rejects_a_switch_before_the_host_is_ready(cx: &mut TestAppContext) {
    let counter = cx.update(ViewWorkCounter::install);
    let window = preview_window(cx).await;
    let mut visual = VisualTestContext::from_window(window.into(), cx);
    let root = window.root(&mut visual).unwrap();
    let budget = WorkBudget::discrete("Refuse a library switch")
        .allow_draws(0, "A refused switch changes nothing on screen");
    tests::counted(cx, &counter, budget, || {
        let result =
            root.update(&mut visual, |root, cx| root.switch_library("library-2".into(), cx));
        assert!(result.is_err());
    });
}

#[gpui::test]
async fn library_session_shows_details_for_a_broken_notice(cx: &mut TestAppContext) {
    use bae_gpui_services::load_error::{LoadError, LoadStep};

    use crate::app_screen::{LibraryFailure, LibraryNotice};

    let counter = cx.update(ViewWorkCounter::install);
    let window = preview_window(cx).await;
    let mut visual = VisualTestContext::from_window(window.into(), cx);
    let root = window.root(&mut visual).unwrap();
    let budget = WorkBudget::discrete("Show a broken library's notice");
    tests::counted(cx, &counter, budget, || {
        root.update(&mut visual, |root, cx| {
            root.screen = AppScreen::Notice(LibraryNotice::new(
                LibraryFailure::Load {
                    error: LoadError {
                        step: LoadStep::List,
                        error: BridgeError::Cancelled,
                        action: None,
                    },
                    cleanup: None,
                },
                None,
            ));
            cx.notify();
        });
    });
    assert!(visual.debug_bounds("library-details").is_some());
}

#[derive(Clone, Default)]
struct BugReports(Arc<Mutex<Vec<String>>>);

impl BugReporter for BugReports {
    fn report(&self, operation: &str, detail: &str) {
        self.0.lock().unwrap().push(format!("{operation}: {detail}"));
    }
}

async fn fixture(host: &Arc<BridgeHost>, name: &str, cx: &TestAppContext) -> String {
    let prepared = host
        .clone()
        .create_library(
            Some(name.into()),
            name.into(),
            "Desktop fixture".into(),
            BridgeLibrarySetup::new(host.clone()),
        )
        .await
        .unwrap();
    let id = prepared.library_id();
    let background = cx.executor();
    let opener = LibrarySessionOpener::new(background.clone(), "en".into(), |session, _| session);
    let outcome = opener
        .open_with(
            move || PreparedLibrary::open(prepared.as_ref(), false),
            || true,
            &mut cx.to_async(),
        )
        .await;
    let Outcome::Opened(session) = outcome else { panic!("the fixture library should open") };
    close_library(session.handle, &background, None).await.unwrap();
    id
}

/// The open library's profile, once it isn't `replaced`'s.
async fn profile(
    root: &Entity<RootView>,
    replaced: Option<&Entity<CurrentProfile>>,
    cx: &mut TestAppContext,
) -> Entity<CurrentProfile> {
    loop {
        let next = root.next_notification(Duration::ZERO, cx);
        let profile = root.read_with(cx, |view, _| {
            assert!(!matches!(
                view.screen,
                AppScreen::Notice(_)
                    | AppScreen::KeychainLocked { .. }
                    | AppScreen::StartupFailure(_)
            ));
            view.active_service().map(|service| service.profile().clone())
        });
        if let Some(profile) = profile.filter(|profile| Some(profile) != replaced) {
            return profile;
        }
        next.await;
    }
}

async fn expect_profile(
    profile: &Entity<CurrentProfile>,
    expected: &str,
    window: &mut VisualTestContext,
    cx: &mut TestAppContext,
) {
    loop {
        let next = profile.next_notification(Duration::ZERO, cx);
        let line = window.update(|window, cx| {
            window.draw(cx).clear(cx);
            profile.read(cx).line(cx)
        });
        if line == expected {
            return;
        }
        assert_eq!(line, "No name");
        next.await;
    }
}

#[gpui::test]
async fn library_session_follows_a_profile_and_switches_in_the_same_window(
    cx: &mut TestAppContext,
) {
    // No work budget: a real library answers from its own threads, so how often
    // the window draws follows their timing.
    cx.executor().allow_parking();
    tests::install_test_appearance(cx);
    let bugs = BugReports::default();
    configure_local_logging();
    let diagnostics =
        configure_rust_diagnostics(BridgeDiagnosticsConfig::Disabled, Arc::new(bugs.clone()));
    let host = cx
        .executor()
        .spawn(async move {
            BridgeHost::with_test_keyring(diagnostics, BridgeAppDir::temporary().unwrap()).unwrap()
        })
        .await;
    let second = fixture(&host, "Second fixture", cx).await;
    fixture(&host, "First fixture", cx).await;

    let window = cx
        .update(|cx| {
            open_window_with_locales(
                cx,
                || Ok(LocalePreferences::default()),
                MessageBugs::new(|detail| panic!("{detail}")),
            )
        })
        .await
        .unwrap();
    let mut visual = VisualTestContext::from_window(window.into(), cx);
    let root = window.root(&mut visual).unwrap();
    let settings = settings_directory();
    let sorts = BrowseSortPreferences::new(settings.path());
    root.update(cx, |root, cx| root.load_host(host.clone(), sorts, cx));
    let first_profile = profile(&root, None, cx).await;
    expect_profile(&first_profile, "First fixture", &mut visual, cx).await;

    let rename = |cx: &TestAppContext, name: &str| {
        root.read_with(cx, |root, _| {
            let service = root.active_service().expect("the fixture is open");
            service.shared().library().sync().rename_profile(name.into())
        })
    };
    let rename_after_close = rename(cx, "Closed");
    let changes = Rc::new(RefCell::new(Vec::new()));
    let recorded = changes.clone();
    let subscription = cx.update(|cx| {
        cx.observe(&first_profile, move |profile, cx| {
            recorded.borrow_mut().push(profile.read(cx).line(cx))
        })
    });
    assert!(rename(cx, "").await.is_err());
    let changed = first_profile.next_notification(Duration::ZERO, cx);
    rename(cx, "First fixture renamed").await.unwrap();
    changed.await;
    expect_profile(&first_profile, "First fixture renamed", &mut visual, cx).await;

    root.update(cx, |root, cx| root.switch_library(second, cx)).unwrap();
    let second_profile = profile(&root, Some(&first_profile), cx).await;
    expect_profile(&second_profile, "Second fixture", &mut visual, cx).await;
    assert_eq!(*changes.borrow(), ["First fixture renamed"]);
    drop(subscription);
    root.update(cx, |root, cx| root.shutdown(cx)).await;
    assert!(matches!(rename_after_close.await, Err(bae_gpui_bae_kit::BridgeError::ShuttingDown)));
    assert_eq!(*bugs.0.lock().unwrap(), Vec::<String>::new());
}

mod interrupted_open {
    use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

    use bae_gpui_bae_kit::{
        BridgeError, BridgeErrorCategory, BridgeLibraryClosing, BridgeOpenError, BridgeSettings,
    };
    use bae_gpui_bae_kit_services::LibrarySessionHandle;

    use super::*;

    #[derive(Default)]
    struct TrackedHandle {
        seeds: AtomicUsize,
        closes: AtomicUsize,
    }

    impl LibrarySessionHandle for TrackedHandle {
        type ActivityBars = bae_gpui_bae_kit::FastValueStream;
        type Transfers = bae_gpui_bae_kit::TransfersFastValueStream;

        fn sync_sources(&self) -> bae_gpui_bae_kit_services::SyncSources<Self::ActivityBars> {
            panic!("a rejected session opens no sync reads");
        }

        fn transfer_sources(&self) -> bae_gpui_bae_kit_services::TransferSources<Self::Transfers> {
            panic!("a rejected session opens no transfer reads");
        }

        type People = <bae_gpui_bae_kit::AppHandle as LibrarySessionHandle>::People;

        fn people(&self) -> Arc<Self::People> {
            panic!("the seed stops at uploads paused");
        }

        type Settings = BridgeSettings;
        type MembershipReads = BridgeSettings;
        type Closing = BridgeLibraryClosing;
        type TrackBuffered = bae_gpui_bae_kit::TrackBufferedStream;
        type Playback = <bae_gpui_bae_kit::AppHandle as LibrarySessionHandle>::Playback;
        type PreviewAudio = <bae_gpui_bae_kit::AppHandle as LibrarySessionHandle>::PreviewAudio;
        type Queue = <bae_gpui_bae_kit::AppHandle as LibrarySessionHandle>::Queue;
        type PlaylistWrites = <bae_gpui_bae_kit::AppHandle as LibrarySessionHandle>::PlaylistWrites;
        type Cast = <bae_gpui_bae_kit::AppHandle as LibrarySessionHandle>::Cast;
        type Sync = <bae_gpui_bae_kit::AppHandle as LibrarySessionHandle>::Sync;
        type Downloads = <bae_gpui_bae_kit::AppHandle as LibrarySessionHandle>::Downloads;

        fn membership_reads(&self) -> Arc<Self::MembershipReads> {
            panic!("a rejected session reads no members");
        }

        fn playback(&self) -> Arc<Self::Playback> {
            panic!("a rejected session plays nothing");
        }

        fn preview_audio(&self) -> Arc<Self::PreviewAudio> {
            panic!("a rejected session previews nothing");
        }

        fn queue(&self) -> Arc<Self::Queue> {
            panic!("a rejected session has no queue");
        }

        fn playlist_writes(&self) -> Arc<Self::PlaylistWrites> {
            panic!("a rejected session writes no playlist");
        }

        fn cast(&self) -> Arc<Self::Cast> {
            panic!("a rejected session casts nothing");
        }

        type AlbumWrites = <bae_gpui_bae_kit::AppHandle as LibrarySessionHandle>::AlbumWrites;
        type AlbumPageReads = <bae_gpui_bae_kit::AppHandle as LibrarySessionHandle>::AlbumPageReads;
        type PlaylistReads = <bae_gpui_bae_kit::AppHandle as LibrarySessionHandle>::PlaylistReads;
        type TrackListReads = <bae_gpui_bae_kit::AppHandle as LibrarySessionHandle>::TrackListReads;

        fn album_writes(self: &Arc<Self>) -> Arc<Self::AlbumWrites> {
            panic!("a rejected session writes no album");
        }

        fn album_page_reads(&self) -> Arc<Self::AlbumPageReads> {
            panic!("a rejected session opens no album page");
        }

        fn playlist_reads(self: &Arc<Self>) -> Arc<Self::PlaylistReads> {
            panic!("a rejected session opens no playlist reads");
        }

        fn track_list_reads(self: &Arc<Self>) -> Arc<Self::TrackListReads> {
            panic!("a rejected session opens no track list");
        }

        fn sync(&self) -> Arc<Self::Sync> {
            panic!("a rejected session syncs nothing");
        }

        fn downloads(&self) -> Arc<Self::Downloads> {
            panic!("a rejected session downloads nothing");
        }

        fn settings(&self) -> Arc<Self::Settings> {
            panic!("the seed stops at uploads paused");
        }

        fn register_artwork_analyzer(&self, _: Box<dyn bae_gpui_bae_kit::ArtworkAnalyzerCallback>) {
            panic!("a rejected session does not register an analyzer");
        }

        fn playback_sources(&self) -> bae_gpui_bae_kit_services::PlaybackSources {
            panic!("the seed stops before opening the playback reads")
        }

        fn feed_track_buffered(&self) -> Arc<Self::TrackBuffered> {
            panic!("the seed stops before opening the playback buffer feed")
        }

        fn tell_device_time_zone(
            &self,
            _: bae_gpui_bae_kit_services::DeviceTimeZone,
        ) -> Result<(), BridgeError> {
            panic!("the seed stops before telling core the device time zone")
        }

        async fn get_uploads_paused(&self) -> Result<bool, BridgeError> {
            self.seeds.fetch_add(1, Ordering::SeqCst);
            Err(BridgeError::diagnostic(BridgeErrorCategory::Config, "cannot read uploads state"))
        }

        async fn save_playback(&self) -> Result<(), BridgeError> {
            panic!("this handle never becomes the active library");
        }

        async fn add_watched_folder(&self, _: Vec<u8>) -> Result<(), BridgeError> {
            panic!("this handle never becomes the active library");
        }

        fn close_library(&self, progress: Option<Arc<Self::Closing>>) -> Result<(), BridgeError> {
            assert!(progress.is_none());
            self.closes.fetch_add(1, Ordering::SeqCst);
            Ok(())
        }
    }

    #[gpui::test]
    async fn library_session_closes_a_superseded_open(cx: &mut TestAppContext) {
        let opener = LibrarySessionOpener::new(cx.executor(), "en".into(), |_, _| ());
        let current = Arc::new(AtomicBool::new(true));
        let request = current.clone();
        let handle = Arc::new(TrackedHandle::default());
        let returned = handle.clone();
        let result = opener
            .open_with(
                move || {
                    request.store(false, Ordering::SeqCst);
                    Ok(returned)
                },
                || current.load(Ordering::SeqCst),
                &mut cx.to_async(),
            )
            .await;
        assert!(matches!(result, Outcome::Superseded));
        assert_eq!(handle.seeds.load(Ordering::SeqCst), 0);
        assert_eq!(handle.closes.load(Ordering::SeqCst), 1);
    }

    #[gpui::test]
    async fn library_session_closes_a_handle_when_reading_the_seed_fails(cx: &mut TestAppContext) {
        let opener = LibrarySessionOpener::new(cx.executor(), "en".into(), |_, _| ());
        let handle = Arc::new(TrackedHandle::default());
        let returned = handle.clone();
        let result = opener.open_with(move || Ok(returned), || true, &mut cx.to_async()).await;
        assert!(matches!(
            result,
            Outcome::Failed {
                error: BridgeOpenError::Failed {
                    error: BridgeError::Diagnostic { category: BridgeErrorCategory::Config, .. },
                },
                cleanup: None,
            }
        ));
        assert_eq!(handle.seeds.load(Ordering::SeqCst), 1);
        assert_eq!(handle.closes.load(Ordering::SeqCst), 1);
    }
}
