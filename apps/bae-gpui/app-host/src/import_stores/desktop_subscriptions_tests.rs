use std::{cell::RefCell, rc::Rc, sync::Arc};

use bae_gpui_bae_kit::{
    bridge_words::DisplayError,
    strings::{LocalePreferences, MessageBugs, Strings},
    BridgeCandidateImages, BridgeCandidateLiveState, BridgeCandidatePanePlacement,
    BridgeCandidateStage, BridgeFolderCandidate, BridgeImportCandidateHead, BridgeLeftOutAudio,
    BridgeMetadataPresentation, BridgeMoveToThisDeviceProgress, BridgeSelectionSummary,
    BridgeSingleSelection, BridgeTransfersFastValue, BridgeTransfersFastValueChange,
    RecordingBugReporter,
};
use bae_gpui_bae_kit_services::PreparedLibrary;
use bae_gpui_bae_kit_store::{DownloadStore, OutboxStore, UnansweredCount};
use bae_gpui_bae_kit_views::view_work_counter::ViewWorkCounter;
use bae_gpui_fake_core::{
    FakeAppHandle, FakeBridgeHost, FakeImportCandidateQueries, FakeImporter, FakeLibrary,
    OwedAnswers,
};
use bae_gpui_services::{
    app_error_alert::AppErrorAlert,
    candidate_picks::{follow_picks, CandidatePicks},
    desktop_subscriptions::{DesktopSubscriptions, ImportSelectionObservation},
    import_store::ImportStore,
    output_store::OutputStore,
    subsonic_store::SubsonicStore,
    ui_store::UiStore,
    user_defaults_codable::BrowseSortPreferences,
};
use bae_gpui_test_support::Settling;
use gpui::{AppContext, Entity, TestAppContext};
use tempfile::TempDir;

use super::{check_work, deliver};

const PARTS: [&str; 8] = [
    "subscribe_import_candidate_head",
    "subscribe_import_candidate_summary",
    "subscribe_import_candidate_album_artists",
    "subscribe_import_candidate_tracks",
    "subscribe_import_candidate_files",
    "subscribe_import_candidate_images",
    "subscribe_import_candidate_filed_album",
    "subscribe_import_candidate_left_out",
];

fn head(key: &[u8]) -> BridgeImportCandidateHead {
    BridgeImportCandidateHead {
        candidate: BridgeFolderCandidate {
            parts: Vec::new(),
            candidate_key: key.to_vec(),
            folder_path: key.to_vec(),
            source_folder_name: "Folder".into(),
            watched_folder_path: b"/watch".to_vec(),
            file_metadata_identity: "audio".into(),
            skipped: false,
        },
        part_count: 0,
        actionable: true,
        placement: BridgeCandidatePanePlacement::Pending { folder_check: None },
        live: BridgeCandidateLiveState { import: None, offers: Vec::new(), needs_you: None },
        import_status: None,
        stage: BridgeCandidateStage::Drafting {
            failure: None,
            pane_failure: None,
            opens_on: BridgeMetadataPresentation::Draft,
        },
    }
}

fn summary(single: Option<&[u8]>) -> BridgeSelectionSummary {
    BridgeSelectionSummary {
        count: single.iter().len() as u64,
        single: single.map(|key| BridgeSingleSelection::Candidate { key: key.to_vec() }),
        offers: Vec::new(),
    }
}

/// A fake library's desktop subscriptions, started and answered, with the stores they write.
pub(super) struct Subscribed {
    pub(super) line: OwedAnswers,
    pub(super) handle: Arc<FakeAppHandle>,
    settling: Settling,
    count: UnansweredCount,
    pub(super) import_store: Entity<ImportStore>,
    output_store: Entity<OutputStore>,
    outbox_store: Entity<OutboxStore>,
    download_store: Entity<DownloadStore>,
    subscriptions: Entity<DesktopSubscriptions<FakeAppHandle>>,
    /// The watched folders' problems shown.
    pub(super) alerts: Rc<RefCell<Vec<DisplayError>>>,
    _preferences: TempDir,
}

impl Subscribed {
    #[expect(clippy::disallowed_methods, reason = "device preferences live outside the library")]
    pub(super) fn start(library: FakeLibrary, cx: &mut TestAppContext) -> Self {
        let host = FakeBridgeHost::with_library(library);
        let line = host.line.clone();
        let handle = host.prepared(host.libraries[0].clone()).open(false).unwrap();
        let count = UnansweredCount::default();
        let settling = cx.update(|cx| Settling::install(cx, line.clone()));
        let preferences = tempfile::tempdir().unwrap();
        let strings = cx.new(|_| {
            Strings::new(
                LocalePreferences { languages: vec!["en-US".into()], ..Default::default() }
                    .resolve(),
                MessageBugs::new(|message| panic!("{message}")),
            )
        });
        let alert = cx.new(AppErrorAlert::new);
        let ui = cx.new(|cx| UiStore::new(alert, cx));
        let import_store = cx.new(|_| ImportStore::default());
        let output_store = cx.new(|_| OutputStore::default());
        let outbox_store = cx.new(|_| OutboxStore::new(false));
        let download_store = cx.new(|_| DownloadStore::default());
        let alerts: Rc<RefCell<Vec<DisplayError>>> = Rc::default();
        let shown = alerts.clone();
        let subscriptions = cx.update(|cx| {
            DesktopSubscriptions::new(
                handle.clone(),
                count.clone(),
                import_store.clone(),
                output_store.clone(),
                outbox_store.clone(),
                download_store.clone(),
                cx.new(|_| SubsonicStore::default()),
                BrowseSortPreferences::new(preferences.path()),
                ui,
                strings,
                Arc::new(RecordingBugReporter::default()),
                |operation, error, _| panic!("{operation} failed ({error})"),
                |operation, error| panic!("{operation} failed ({error})"),
                move |error, _| shown.borrow_mut().push(error),
                cx,
            )
        });
        subscriptions.update(cx, |subscriptions, cx| subscriptions.start(cx));
        let subscribed = Self {
            line,
            handle,
            settling,
            count,
            import_store,
            output_store,
            outbox_store,
            download_store,
            subscriptions,
            alerts,
            _preferences: preferences,
        };
        subscribed.settle(cx);
        subscribed
    }

    pub(super) fn settle(&self, cx: &TestAppContext) {
        self.settling.wait(cx, |_| self.count.value()).unwrap();
    }

    /// Stop the subscriptions, which leaves none of their reads open.
    pub(super) fn stop(&self, cx: &mut TestAppContext) {
        drop(self.subscriptions.update(cx, |subscriptions, cx| subscriptions.stop(cx)));
        self.settle(cx);
        assert_eq!(self.line.snapshot(), Default::default());
        self.line.check_for_failure().unwrap();
    }
}

struct Test {
    line: OwedAnswers,
    count: UnansweredCount,
    settling: Settling,
    work: ViewWorkCounter,
    reads: Arc<FakeImportCandidateQueries>,
    pane: Entity<ImportSelectionObservation>,
}

impl Test {
    fn new(cx: &mut TestAppContext) -> Self {
        let line = OwedAnswers::default();
        let count = UnansweredCount::default();
        let (settling, work) =
            cx.update(|cx| (Settling::install(cx, line.clone()), ViewWorkCounter::install(cx)));
        let reads = Arc::new(FakeImportCandidateQueries::new(line.clone()));
        let pane = cx.new(|_| {
            ImportSelectionObservation::new(
                reads.clone(),
                count.clone(),
                |error, _| panic!("{error}"),
                |error| panic!("{error}"),
            )
        });
        Self { line, count, settling, work, reads, pane }
    }

    fn select(&self, key: Option<&[u8]>, cx: &mut TestAppContext) {
        self.pane.update(cx, |pane, cx| pane.selection_changed(key.map(<[u8]>::to_vec), cx));
    }

    fn answer_before_left_out(&self, key: &[u8]) {
        self.reads.tracks.answer(key.to_vec(), None);
        self.reads.summary.answer(key.to_vec(), None);
        self.reads.head.answer(key.to_vec(), Some(head(key)));
        self.reads.filed_album.answer(key.to_vec(), None);
        self.reads.images.answer(key.to_vec(), None);
        self.reads.album_artists.answer(key.to_vec(), None);
        self.reads.files.answer(key.to_vec(), None);
    }

    fn settle(&self, cx: &TestAppContext) {
        self.settling.wait(cx, |_| self.count.value()).unwrap();
    }

    fn assert_shown(&self, expected: Option<&[u8]>, cx: &TestAppContext) {
        self.pane.read_with(cx, |pane, cx| {
            assert_eq!(pane.shown(cx).map(|candidate| candidate.key.as_slice()), expected);
        });
    }

    fn assert_requests(&self, keys: &[&[u8]]) {
        let calls = self.line.calls();
        for part in PARTS {
            assert_eq!(calls.iter().filter(|call| call.name == part).count(), 1, "{part}");
            let requests = calls
                .iter()
                .filter(|call| call.name == format!("{part}.set_id"))
                .map(|call| call.arguments.clone())
                .collect::<Vec<_>>();
            assert_eq!(requests, keys.iter().map(|key| format!("{key:?}")).collect::<Vec<_>>());
        }
    }
}

#[gpui::test]
fn a_new_candidate_shows_once_all_reads_returned(cx: &mut TestAppContext) {
    let test = Test::new(cx);
    let first = b"candidate-a";
    let second = b"candidate-b";

    test.select(Some(first), cx);
    test.answer_before_left_out(first);
    test.reads.left_out.answer(first.to_vec(), None);
    test.settle(cx);
    test.assert_shown(Some(first), cx);

    test.select(Some(second), cx);
    test.reads.head.answer(second.to_vec(), Some(head(second)));
    deliver(cx, &test.line);
    test.assert_shown(Some(first), cx);

    test.reads.left_out.answer(
        first.to_vec(),
        Some(BridgeLeftOutAudio { file_count: 1, files: vec!["Old.flac".into()] }),
    );
    deliver(cx, &test.line);
    test.answer_before_left_out(second);
    for _ in 0..7 {
        deliver(cx, &test.line);
    }
    test.assert_shown(Some(first), cx);
    assert_eq!(test.count.value(), 1);

    test.reads.left_out.answer(second.to_vec(), None);
    test.settle(cx);
    test.assert_shown(Some(second), cx);
    test.assert_requests(&[first, second]);
    check_work(&test.work);
}

#[gpui::test]
fn a_later_value_of_one_read_changes_only_its_part(cx: &mut TestAppContext) {
    let test = Test::new(cx);
    let key = b"candidate";
    test.select(Some(key), cx);
    test.answer_before_left_out(key);
    test.reads.left_out.answer(key.to_vec(), None);
    test.settle(cx);

    let (head, images) = test.pane.read_with(cx, |pane, cx| {
        let shown = pane.shown(cx).unwrap();
        (shown.head.clone(), shown.images.clone())
    });
    let changes = std::rc::Rc::new(std::cell::Cell::new(0));
    let _watch = cx.update(|cx| {
        let changes = changes.clone();
        cx.observe(&head, move |_, _| changes.set(changes.get() + 1))
    });

    test.reads.images.answer(key.to_vec(), Some(BridgeCandidateImages { images: Vec::new() }));
    test.settle(cx);
    test.pane.read_with(cx, |pane, cx| {
        let shown = pane.shown(cx).unwrap();
        assert_eq!(shown.head, head);
        assert_eq!(shown.images, images);
        assert!(shown.images.read(cx).as_ref().unwrap().images.is_empty());
        assert!(shown.left_out.read(cx).is_none());
    });
    assert_eq!(changes.get(), 0);
    check_work(&test.work);
}

#[gpui::test]
fn the_reads_follow_the_single_selection(cx: &mut TestAppContext) {
    let first = b"candidate-a".to_vec();
    let second = b"candidate-b".to_vec();
    let mut library = FakeLibrary::new("library-1");
    for key in [&first, &second] {
        library.import_list.selection.set(vec![key.clone()], vec![Ok(summary(Some(key)))]);
    }
    let test = Subscribed::start(library, cx);
    let selection = test
        .subscriptions
        .read_with(cx, |subscriptions, _| subscriptions.import_selection().clone());
    for key in [&first, &second] {
        selection.update(cx, |selection, cx| selection.select_only([key.clone()].into(), cx));
        deliver(cx, &test.line);
    }
    let requests = |part: &str| {
        let name = format!("{part}.set_id");
        let calls = test.line.calls();
        calls.into_iter().filter(|call| call.name == name).map(|call| call.arguments).collect()
    };
    for part in PARTS {
        let requests: Vec<String> = requests(part);
        assert_eq!(requests, [format!("{first:?}"), format!("{second:?}")], "{part}");
    }

    selection.update(cx, |selection, cx| selection.select_only(Default::default(), cx));
    test.settle(cx);
    let calls = test.line.calls();
    for part in PARTS {
        assert_eq!(calls.iter().filter(|call| call.name == format!("{part}.cancel")).count(), 1);
    }
    test.stop(cx);
}

#[gpui::test]
fn start_runs_each_read_once_and_stop_ends_each_one(cx: &mut TestAppContext) {
    const READS: [&str; 15] = [
        "subscribe_folder_scans",
        "subscribe_scanning_folders",
        "subscribe_import_counts",
        "subscribe_subsonic",
        "subscribe_summary",
        "subscribe_filter_entries",
        "subscribe_selection",
        "feed_import_percents",
        "feed_export_percents",
        "feed_upload_file_shares",
        "feed_pin_file_shares",
        "feed_move_to_this_device_transfers",
        "feed_move_to_this_device_transfers.files",
        "subscribe_list_view",
        "subscribe_list_count",
    ];
    let test = Subscribed::start(FakeLibrary::new("library-1"), cx);
    for name in READS {
        let calls = test.line.calls();
        assert_eq!(calls.iter().filter(|call| call.name == name).count(), 1, "{name}");
    }
    test.import_store.read_with(cx, |store, _| {
        assert_eq!(store.summary().map(|summary| summary.has_watched_folders), Some(false));
    });
    test.stop(cx);
}

#[gpui::test]
fn each_feed_fills_its_store(cx: &mut TestAppContext) {
    let test = Subscribed::start(FakeLibrary::new("library-1"), cx);
    let shown = Rc::new(RefCell::new(Vec::new()));
    let hear = |name: &'static str| {
        let shown = shown.clone();
        move || {
            let shown = shown.clone();
            move |value: String| shown.borrow_mut().push((name, value))
        }
    };
    let export = hear("export")();
    let (_, _export) = test.output_store.read_with(cx, |store, _| {
        store.export_progress("release").follow(move |percent, _| export(format!("{percent:?}")))
    });
    let upload = hear("upload")();
    let (_, _upload) = test.outbox_store.read_with(cx, |store, _| {
        store.file_share("file").follow(move |share, _| upload(format!("{share:?}")))
    });
    let pin = hear("pin")();
    let (_, _pin) = test.download_store.read_with(cx, |store, _| {
        store.file_share("file").follow(move |share, _| pin(format!("{share:?}")))
    });
    let moved = Rc::new(RefCell::new(Vec::new()));
    let received = moved.clone();
    let (_, _moved) = test.download_store.read_with(cx, |store, _| {
        store
            .move_to_this_device_progress("release")
            .follow(move |progress, _| received.borrow_mut().push(progress.cloned()))
    });
    let file = hear("moved file")();
    let (_, _file) = test.download_store.read_with(cx, |store, _| {
        store.move_file_shares().source("file").follow(move |share, _| file(format!("{share:?}")))
    });
    let progress = BridgeMoveToThisDeviceProgress {
        file: None,
        bytes_done: 1,
        bytes_total: 4,
        fraction: 0.25,
    };

    let change = |key: &str, value| {
        Ok(vec![BridgeTransfersFastValueChange { key: key.into(), value: Some(value) }])
    };
    let desktop = test.handle.desktop();
    desktop
        .export_percents()
        .owe(change("release", BridgeTransfersFastValue::ExportPercent { percent: 40 }));
    desktop
        .upload_file_shares()
        .owe(change("file", BridgeTransfersFastValue::FileShare { fraction: 0.5 }));
    desktop
        .pin_file_shares()
        .owe(change("file", BridgeTransfersFastValue::FileShare { fraction: 0.75 }));
    desktop.move_releases().owe(change(
        "release",
        BridgeTransfersFastValue::MoveToThisDevice { progress: progress.clone() },
    ));
    desktop
        .move_file_shares()
        .owe(change("file", BridgeTransfersFastValue::FileShare { fraction: 0.125 }));
    test.settle(cx);

    let mut shown = shown.take();
    shown.sort();
    assert_eq!(
        shown,
        [
            ("export", "Some(40)".to_owned()),
            ("moved file", "Some(0.125)".to_owned()),
            ("pin", "Some(0.75)".to_owned()),
            ("upload", "Some(0.5)".to_owned()),
        ]
    );
    assert_eq!(*moved.borrow(), [Some(progress)]);
    test.stop(cx);
}

#[gpui::test]
fn the_same_selection_again_keeps_the_pane(cx: &mut TestAppContext) {
    let test = Test::new(cx);
    let key = b"candidate";
    test.select(Some(key), cx);
    test.answer_before_left_out(key);
    test.reads.left_out.answer(key.to_vec(), None);
    test.settle(cx);

    test.select(Some(key), cx);
    test.assert_shown(Some(key), cx);
    test.assert_requests(&[key]);
    check_work(&test.work);
}

#[gpui::test]
fn a_gone_folder_cancels_the_pick(cx: &mut TestAppContext) {
    let test = Test::new(cx);
    let key = b"candidate";
    let commands = FakeImporter::new(test.line.clone());
    let picks = cx.new(|cx| {
        CandidatePicks::new(
            commands.clone(),
            cx.new(|_| crate::test_strings::english()),
            test.count.clone(),
            Rc::new(|error, _| panic!("{error}")),
            |error| panic!("{error}"),
        )
    });
    let _following = cx.update(|cx| follow_picks(&picks, &test.pane, cx));
    test.line.hold("select_candidate_release");
    test.select(Some(key), cx);
    test.answer_before_left_out(key);
    test.reads.left_out.answer(key.to_vec(), None);
    test.settle(cx);
    picks.update(cx, |picks, cx| {
        picks.pick(key.to_vec(), "audio".into(), super::pressing_link(), cx);
    });
    test.settle(cx);
    assert!(picks.read_with(cx, |picks, _| picks.is_applying(key)));

    test.reads.head.answer(key.to_vec(), None);
    test.settle(cx);

    assert!(!picks.read_with(cx, |picks, _| picks.is_applying(key)));
}
