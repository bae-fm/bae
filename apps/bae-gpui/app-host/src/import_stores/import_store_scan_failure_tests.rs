use std::{cell::RefCell, rc::Rc, sync::Arc};

use bae_gpui_bae_kit::{
    bridge_words::DisplayError,
    strings::{LocalePreferences, MessageBugs, Strings},
    BridgeFolderScanAlert, BridgeFolderScanProblem, BridgeFolderScans, BridgeImportCounts,
    BridgeImportFastValue, BridgeImportFastValueChange, BridgeUnwatchedCause,
    BridgeUnwatchedReason, BridgeWatchedFolder, RecordingBugReporter,
};
use bae_gpui_bae_kit_store::UnansweredCount;
use bae_gpui_fake_core::{FakeImportFolders, FakeStream, OwedAnswers};
use bae_gpui_services::import_store::ImportStore;
use bae_gpui_test_support::Settling;
use gpui::{AppContext, Entity, TestAppContext};

use super::deliver;

struct Test {
    line: OwedAnswers,
    settling: Settling,
    folders: Rc<FakeImportFolders>,
    progress: std::sync::Arc<FakeStream<BridgeImportFastValueChange>>,
    alerts: Rc<RefCell<Vec<DisplayError>>>,
    store: Entity<ImportStore>,
}

impl Test {
    fn new(cx: &mut TestAppContext) -> Self {
        let line = OwedAnswers::default();
        let count = UnansweredCount::default();
        let settling = cx.update(|cx| Settling::install(cx, line.clone()));
        let folders = FakeImportFolders::new(line.clone());
        let progress = FakeStream::new(&line, "feed_import_percents");
        let strings = cx.new(|_| {
            Strings::new(
                LocalePreferences { languages: vec!["en-US".into()], ..Default::default() }
                    .resolve(),
                MessageBugs::new(|message| panic!("{message}")),
            )
        });
        let alerts: Rc<RefCell<Vec<DisplayError>>> = Rc::default();
        let raised = alerts.clone();
        let handle = folders.handle();
        let store = cx.new(|cx| {
            ImportStore::new(
                &handle,
                progress.clone(),
                strings,
                &count,
                Rc::new(|error, _| panic!("{error}")),
                Arc::new(RecordingBugReporter::default()),
                move |error, _| raised.borrow_mut().push(error),
                |error| panic!("{error}"),
                cx,
            )
        });
        Self { line, settling, folders, progress, alerts, store }
    }

    fn deliver_scans(&self, alerts: &[BridgeFolderScanAlert], cx: &TestAppContext) {
        self.folders.owe_scans(BridgeFolderScans {
            statuses: Vec::new(),
            has_problem: true,
            scanning: false,
            alerts: alerts.to_vec(),
        });
        deliver(cx, &self.line);
    }

    fn lines(&self) -> Vec<String> {
        self.alerts.borrow().iter().map(|alert| alert.line.clone()).collect()
    }
}

fn alert(name: &str, problem: BridgeFolderScanProblem) -> BridgeFolderScanAlert {
    BridgeFolderScanAlert {
        folder: BridgeWatchedFolder {
            path: format!("/{name}").into_bytes(),
            path_text: format!("/{name}"),
            name: name.into(),
        },
        problem,
    }
}

fn failed(name: &str, error: &str) -> BridgeFolderScanAlert {
    alert(name, BridgeFolderScanProblem::Failed { error: error.into() })
}

#[gpui::test]
fn the_store_raises_a_listed_alert_and_hands_it_to_the_query(cx: &mut TestAppContext) {
    let test = Test::new(cx);
    let offline = failed("Media", "no such column");
    let not_watched = alert(
        "Other",
        BridgeFolderScanProblem::NotWatched {
            reason: BridgeUnwatchedReason {
                directory: b"/Other/a".to_vec(),
                shown_directory: "Other/a".into(),
                cause: BridgeUnwatchedCause::LimitReached,
                message: "limit reached".into(),
            },
        },
    );

    test.deliver_scans(&[offline.clone(), not_watched.clone()], cx);

    assert_eq!(test.lines(), ["Could not scan Media", "Not watching Other for changes"]);
    let alerts = test.alerts.borrow();
    assert_eq!(alerts[0].detail.as_deref(), Some("no such column"));
    assert!(alerts[1].detail.as_deref().unwrap().contains("Other/a"));
    assert_eq!(test.folders.raised(), [vec![offline, not_watched]]);
}

#[gpui::test]
fn the_store_hands_the_query_every_alert_it_raised(cx: &mut TestAppContext) {
    let test = Test::new(cx);
    let offline = failed("Media", "offline");
    let full = failed("Other", "the disk is full");

    test.deliver_scans(std::slice::from_ref(&offline), cx);
    test.deliver_scans(std::slice::from_ref(&full), cx);
    test.deliver_scans(&[], cx);

    assert_eq!(test.lines(), ["Could not scan Media", "Could not scan Other"]);
    assert_eq!(
        test.folders.raised(),
        [vec![offline.clone()], vec![offline.clone(), full.clone()], vec![offline, full]]
    );
}

#[gpui::test]
fn the_counts_and_percents_follow_core(cx: &mut TestAppContext) {
    let test = Test::new(cx);
    let shown = Rc::new(RefCell::new(Vec::new()));
    let (current, _following) = test.store.read_with(cx, |store, _| {
        let shown = shown.clone();
        store
            .import_percents()
            .source(b"folder")
            .follow(move |percent, _| shown.borrow_mut().push(percent.copied()))
    });
    assert_eq!(current, None);
    let counts = BridgeImportCounts { identified: 1, admitted: 3, imports_in_flight: 2 };

    test.folders.owe_import_counts(counts.clone());
    test.folders.owe_scanning_folders(Vec::new());
    test.folders.owe_scans(BridgeFolderScans {
        statuses: Vec::new(),
        has_problem: false,
        scanning: false,
        alerts: Vec::new(),
    });
    test.progress.owe(Ok(vec![BridgeImportFastValueChange {
        key: b"folder".to_vec(),
        value: Some(BridgeImportFastValue::ImportPercent { percent: 40 }),
    }]));
    test.settling.wait(cx, |_| 0).unwrap();

    assert_eq!(*shown.borrow(), [Some(40)]);
    test.store.read_with(cx, |store, _| {
        assert_eq!(store.counts(), Some(&counts));
        assert!(store.scanning_folders().is_empty());
        assert!(!store.folder_scans().unwrap().has_problem);
    });
}
