use std::{cell::RefCell, rc::Rc, sync::Arc};

use bae_gpui_bae_kit::{
    diagnostics::BugReports, BridgeCandidateImages, BridgeCandidatePanePlacement,
    BridgeFolderScanCount, BridgeImportFastValue, BridgeImportFastValueChange, BridgeLeftOutAudio,
    BridgeMoveToThisDeviceProgress, BridgeSelectionSummary, BridgeSingleSelection,
    BridgeTransfersFastValue, BridgeTransfersFastValueChange, RecordingBugReporter, ShareChange,
};
use bae_gpui_bae_kit_services::PreparedLibrary;
use bae_gpui_bae_kit_store::{DownloadStore, OutboxStore, UnansweredCount};
use bae_gpui_fake_core::{FakeAppHandle, FakeBridgeHost, FakeImporter, FakeLibrary, OwedAnswers};
use bae_gpui_services::{
    app_error_alert::AppErrorAlert,
    candidate_picks::{follow_picks, CandidatePicks},
    desktop_subscriptions::DesktopSubscriptions,
    import_store::ImportStore,
    kept_library_store::KeptLibraryStore,
    output_store::OutputStore,
    subsonic_store::SubsonicStore,
    ui_store::UiStore,
    user_defaults_codable::BrowseSortPreferences,
};
use bae_gpui_test_support::Settling;
use gpui::{AppContext, Entity, TestAppContext};
use tempfile::TempDir;

use super::{check_work, deliver};
use crate::selection_observation::{head, Test, PARTS};
use crate::test_strings::english;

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
        let strings = cx.new(|_| english());
        let alert = cx.new(AppErrorAlert::new);
        let ui = cx.new(|cx| UiStore::new(alert, cx));
        let import_store = cx.new(|_| ImportStore::default());
        let output_store = cx.new(|_| OutputStore::default());
        let outbox_store = cx.new(|_| OutboxStore::new(false));
        let download_store = cx.new(|_| DownloadStore::default());
        let subscriptions = cx.update(|cx| {
            DesktopSubscriptions::new(
                handle.clone(),
                count.clone(),
                import_store.clone(),
                output_store.clone(),
                outbox_store.clone(),
                download_store.clone(),
                cx.new(|_| SubsonicStore::default()),
                cx.new(|_| KeptLibraryStore::default()),
                BrowseSortPreferences::new(preferences.path()),
                ui,
                strings,
                BugReports::new(Arc::new(RecordingBugReporter::default())),
                |operation, error, _| panic!("{operation} failed ({error})"),
                |operation, error| panic!("{operation} failed ({error})"),
                |error, _| panic!("an alert showed: {}", error.line),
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

    test.reads.left_out.answer(
        second.to_vec(),
        Some(BridgeLeftOutAudio { file_count: 1, files: vec!["New.flac".into()] }),
    );
    test.settle(cx);
    test.assert_shown(Some(second), cx);
    test.pane.read_with(cx, |pane, cx| {
        let shown = pane.shown(cx).unwrap();
        let head = shown.head.read(cx).as_ref().unwrap();
        assert_eq!(head.candidate.candidate_key, second);
        assert_eq!(head.candidate.source_folder_name, "Folder");
        assert_eq!(head.placement, BridgeCandidatePanePlacement::Pending { folder_check: None });
        assert!(head.import_status.is_none());
        assert_eq!(shown.left_out.read(cx).as_ref().unwrap().files, ["New.flac"]);
    });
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

    let image_changes = std::rc::Rc::new(std::cell::Cell::new(0));
    let _image_watch = cx.update(|cx| {
        let image_changes = image_changes.clone();
        cx.observe(&images, move |_, _| image_changes.set(image_changes.get() + 1))
    });
    let mut skipped = crate::selection_observation::head(key);
    skipped.candidate.skipped = true;
    test.reads.head.answer(key.to_vec(), Some(skipped));
    test.settle(cx);
    test.pane.read_with(cx, |pane, cx| {
        let shown = pane.shown(cx).unwrap();
        assert!(shown.head.read(cx).as_ref().unwrap().candidate.skipped);
        assert_eq!(shown.images, images);
        assert!(shown.images.read(cx).as_ref().unwrap().images.is_empty());
    });
    assert_eq!(image_changes.get(), 0);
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
    for part in PARTS {
        let requests = test.line.arguments(&format!("{part}.set_id"));
        assert_eq!(requests, [format!("{first:?}"), format!("{second:?}")], "{part}");
    }

    selection.update(cx, |selection, cx| selection.select_only(Default::default(), cx));
    test.settle(cx);
    for part in PARTS {
        assert_eq!(test.line.call_count(&format!("{part}.cancel")), 1);
    }
    test.stop(cx);
}

#[gpui::test]
fn start_runs_each_read_once_and_stop_ends_each_one(cx: &mut TestAppContext) {
    const READS: [&str; 18] = [
        "subscribe_folder_scans",
        "subscribe_scanning_folders",
        "subscribe_import_counts",
        "subscribe_subsonic",
        "subscribe_summary",
        "subscribe_filter_entries",
        "subscribe_selection",
        "feed_import_percents",
        "feed_folder_scan_counts.shares",
        "feed_folder_scan_counts.counts",
        "feed_export_percents",
        "feed_track_save_shares",
        "feed_upload_file_shares",
        "feed_pin_file_shares",
        "feed_move_to_this_device_transfers",
        "feed_move_to_this_device_transfers.files",
        "subscribe_list_view",
        "subscribe_list_count",
    ];
    let test = Subscribed::start(FakeLibrary::new("library-1"), cx);
    for name in READS {
        assert_eq!(test.line.call_count(name), 1, "{name}");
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
    let save = hear("track save")();
    let (_, _save) = test.output_store.read_with(cx, |store, _| {
        store.track_saves().source("track").follow(move |share, _| save(format!("{share:?}")))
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
    let scan = hear("scan share")();
    let (_, _scan) = test.import_store.read_with(cx, |store, _| {
        store.scan_shares().source("folder").follow(move |share, _| scan(format!("{share:?}")))
    });
    let scanned = hear("scan count")();
    let (_, _scanned) = test.import_store.read_with(cx, |store, _| {
        store
            .scan_counts()
            .source("folder")
            .follow(move |count, _| scanned(format!("{:?}", count.map(|count| count.read))))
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
    // One count reaches the rings' shares and the popover's counts.
    let count = BridgeFolderScanCount { read: 3, listed: 12, share: 0.25 };
    let counted = || {
        Ok(vec![BridgeImportFastValueChange {
            key: "folder".into(),
            value: Some(BridgeImportFastValue::FolderScanCount { count }),
        }])
    };
    desktop.scan_shares().owe(counted());
    desktop.scan_counts().owe(counted());
    desktop
        .track_save_shares()
        .owe(Ok(vec![ShareChange { key: "track".into(), value: Some(0.625) }]));
    desktop
        .upload_file_shares()
        .owe(change("file", BridgeTransfersFastValue::FileShare { fraction: 0.5 }));
    desktop
        .pin_file_shares()
        .owe(change("file", BridgeTransfersFastValue::FileShare { fraction: 0.75 }));
    desktop
        .move_releases()
        .owe(change("release", BridgeTransfersFastValue::MoveToThisDevice { progress }));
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
            ("scan count", "Some(3)".to_owned()),
            ("scan share", "Some(0.25)".to_owned()),
            ("track save", "Some(0.625)".to_owned()),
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
    cx.run_until_parked();
    test.assert_shown(Some(key), cx);
    test.assert_requests(&[key]);
    for part in PARTS {
        assert_eq!(test.line.call_count(&format!("{part}.cancel")), 0, "{part}");
    }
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
            crate::test_strings::english().into_entity(cx),
            test.count.clone(),
            Rc::new(|error, _| panic!("{error}")),
            |error| panic!("{error}"),
        )
    });
    let _following =
        cx.update(|cx| follow_picks(&picks, &test.pane, |error, _| panic!("{}", error.line), cx));
    test.line.hold("select_candidate_release");
    test.select(Some(key), cx);
    test.answer_before_left_out(key);
    test.reads.left_out.answer(key.to_vec(), None);
    test.settle(cx);
    picks.update(cx, |picks, cx| {
        drop(picks.pick(
            key.to_vec(),
            "audio".into(),
            super::pressing_link(),
            gpui::Task::ready(Ok(())),
            cx,
        ));
    });
    test.settle(cx);
    assert!(picks.read_with(cx, |picks, _| picks.is_applying(key)));

    test.reads.head.answer(key.to_vec(), None);
    test.settle(cx);

    assert!(!picks.read_with(cx, |picks, _| picks.is_applying(key)));
}
