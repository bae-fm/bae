//! The import store holds the counts and percents that core's reads and feed deliver.

use std::{cell::RefCell, rc::Rc};

use bae_gpui_bae_kit::{BridgeImportCounts, BridgeImportFastValue, BridgeImportFastValueChange};
use bae_gpui_fake_core::FakeLibrary;
use gpui::TestAppContext;

use super::desktop_subscriptions_tests::Subscribed;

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
