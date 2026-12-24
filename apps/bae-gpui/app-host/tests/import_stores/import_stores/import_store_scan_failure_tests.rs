//! A watched folder's problem is raised from the folder scans' read, which is then handed every
//! alert raised.

use std::{cell::RefCell, rc::Rc};

use bae_gpui_bae_kit::{
    BridgeFolderScanAlert, BridgeFolderScanProblem, BridgeFolderScans, BridgeImportCounts,
    BridgeImportFastValue, BridgeImportFastValueChange, BridgeUnwatchedCause,
    BridgeUnwatchedReason, BridgeWatchedFolder,
};
use bae_gpui_fake_core::FakeLibrary;
use bae_gpui_services::import_store::ImportStore;
use gpui::{AppContext, Entity, TestAppContext};

use super::desktop_subscriptions_tests::Subscribed;

type Raised = Rc<RefCell<Vec<BridgeFolderScanAlert>>>;
type Requests = Rc<RefCell<Vec<Vec<BridgeFolderScanAlert>>>>;

/// A store whose raised alerts, and the lists it hands the folder scans' read, are recorded.
fn store(cx: &mut TestAppContext) -> (Entity<ImportStore>, Raised, Requests) {
    let raised = Raised::default();
    let requests = Requests::default();
    let heard = raised.clone();
    let handed = requests.clone();
    let store = cx.new(|_| {
        let mut store = ImportStore::default();
        store.on_scan_failure = Some(Box::new(move |alert, _| heard.borrow_mut().push(alert)));
        store.set_raised_scan_alerts = Some(Box::new(move |alerts| {
            handed.borrow_mut().push(alerts);
            Ok(())
        }));
        store
    });
    (store, raised, requests)
}

fn scans(alerts: &[BridgeFolderScanAlert]) -> BridgeFolderScans {
    BridgeFolderScans {
        statuses: Vec::new(),
        has_problem: true,
        scanning: false,
        alerts: alerts.to_vec(),
    }
}

fn apply(store: &Entity<ImportStore>, alerts: &[BridgeFolderScanAlert], cx: &mut TestAppContext) {
    store.update(cx, |store, cx| store.apply_folder_scans(scans(alerts), cx).unwrap());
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

fn not_watched(name: &str) -> BridgeFolderScanAlert {
    alert(
        name,
        BridgeFolderScanProblem::NotWatched {
            reason: BridgeUnwatchedReason {
                directory: format!("/{name}/a").into_bytes(),
                shown_directory: format!("{name}/a"),
                cause: BridgeUnwatchedCause::LimitReached,
                message: "limit reached".into(),
            },
        },
    )
}

#[gpui::test]
fn the_store_raises_a_listed_alert_and_hands_it_to_the_query(cx: &mut TestAppContext) {
    let (store, raised, requests) = store(cx);
    let offline = failed("Media", "no such column");
    let not_watched = not_watched("Other");

    apply(&store, &[offline.clone(), not_watched.clone()], cx);

    assert_eq!(*raised.borrow(), [offline.clone(), not_watched.clone()]);
    assert_eq!(*requests.borrow(), [vec![offline, not_watched]]);
}

#[gpui::test]
fn the_store_hands_the_query_every_alert_it_raised(cx: &mut TestAppContext) {
    let (store, raised, requests) = store(cx);
    let offline = failed("Media", "offline");
    let full = failed("Other", "the disk is full");

    apply(&store, std::slice::from_ref(&offline), cx);
    apply(&store, std::slice::from_ref(&full), cx);
    apply(&store, &[], cx);

    assert_eq!(*raised.borrow(), [offline.clone(), full.clone()]);
    assert_eq!(
        *requests.borrow(),
        [vec![offline.clone()], vec![offline.clone(), full.clone()], vec![offline, full]]
    );
}

#[gpui::test]
fn the_subscriptions_show_a_problem_in_words(cx: &mut TestAppContext) {
    let test = Subscribed::start(FakeLibrary::new("library-1"), cx);
    let alerts = [failed("Media", "no such column"), not_watched("Other")];

    test.handle.desktop().owe_scans(scans(&alerts));
    test.settle(cx);

    let shown = test.alerts.borrow();
    let lines: Vec<&str> = shown.iter().map(|alert| alert.line.as_str()).collect();
    assert_eq!(lines, ["Could not scan Media", "Not watching Other for changes"]);
    assert_eq!(shown[0].detail.as_deref(), Some("no such column"));
    assert!(shown[1].detail.as_deref().unwrap().contains("Other/a"));
    assert_eq!(test.handle.desktop().raised().last().map(Vec::as_slice), Some(&alerts[..]));
    test.stop(cx);
}

#[gpui::test]
fn the_counts_and_percents_follow_core(cx: &mut TestAppContext) {
    let test = Subscribed::start(FakeLibrary::new("library-1"), cx);
    let shown = Rc::new(RefCell::new(Vec::new()));
    let (current, _following) = test.import_store.read_with(cx, |store, _| {
        let shown = shown.clone();
        store
            .import_percents()
            .source(b"folder")
            .follow(move |percent, _| shown.borrow_mut().push(percent.copied()))
    });
    assert_eq!(current, None);
    let counts = BridgeImportCounts {
        identified: 1,
        admitted: 3,
        identified_fraction: 1. / 3.,
        imports_in_flight: 2,
    };

    test.handle.desktop().owe_import_counts(counts.clone());
    test.handle.desktop().import_percents().owe(Ok(vec![BridgeImportFastValueChange {
        key: b"folder".to_vec(),
        value: Some(BridgeImportFastValue::ImportPercent { percent: 40 }),
    }]));
    test.settle(cx);

    assert_eq!(*shown.borrow(), [Some(40)]);
    test.import_store.read_with(cx, |store, _| {
        assert_eq!(store.counts(), Some(&counts));
        assert!(store.scanning_folders().is_empty());
        assert!(!store.folder_scans().unwrap().has_problem);
    });
    test.stop(cx);
}
