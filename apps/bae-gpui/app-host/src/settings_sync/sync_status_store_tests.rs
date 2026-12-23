use std::{cell::RefCell, rc::Rc, sync::Arc};

use bae_gpui_bae_kit::{
    BridgeDropboxLocation, BridgeError, BridgeErrorCategory, BridgeFolderLabel,
    BridgeRecordedStorage, BridgeStorageLocation, BridgeSyncShown, BridgeSyncStatusSnapshot,
    BridgeSyncStatusWord, BridgeSyncTone, RecordingBugReporter,
};
use bae_gpui_bae_kit_services::{
    ConfigStore, LibrarySessionHandle, LibrarySettings, PreparedLibrary, SyncActivityStore,
    SyncStatusStore,
};
use bae_gpui_bae_kit_store::UnansweredCount;
use bae_gpui_bae_kit_views::view_work_counter::ViewWorkCounter;
use bae_gpui_fake_core::{
    fake_seed, FakeAppHandle, FakeBridgeHost, FakeStorageSetupRun, FakeSync, OwedAnswers,
};
use bae_gpui_test_support::Settling;
use bae_gpui_work_budgets::WorkBudget;
use gpui::TestAppContext;

struct StoreTest {
    line: OwedAnswers,
    handle: Arc<FakeAppHandle>,
    sync: Arc<FakeSync>,
    status: SyncStatusStore,
    activity: SyncActivityStore,
    config: ConfigStore,
    failures: Rc<RefCell<Vec<BridgeError>>>,
    count: UnansweredCount,
    settling: Settling,
    work: ViewWorkCounter,
}

impl StoreTest {
    /// The stores of an open library, before their first reads are handed on.
    fn new(cx: &mut TestAppContext) -> Self {
        let host = FakeBridgeHost::device_with_a_library();
        let library = host.libraries[0].clone();
        let initial = library.config.clone().unwrap();
        let handle = host.prepared(library).open(false).unwrap();
        let sync = handle.sync();
        let count = UnansweredCount::default();
        let failures = Rc::new(RefCell::new(Vec::new()));
        let failed = failures.clone();
        let (status, activity, config, settling, work) = cx.update(|cx| {
            let settling = Settling::install(cx, host.line.clone());
            let work = ViewWorkCounter::install(cx);
            let (status, activity) = sync.subscriptions().start(
                &count,
                Arc::new(RecordingBugReporter::default()),
                move |error| failed.borrow_mut().push(error),
                cx,
            );
            let config = ConfigStore::new(
                handle.settings().as_ref(),
                initial,
                &fake_seed(),
                &count,
                |error| panic!("{error}"),
                cx,
            );
            (status, activity, config, settling, work)
        });
        let line = host.line.clone();
        Self { line, handle, sync, status, activity, config, failures, count, settling, work }
    }

    fn settle(&self, cx: &TestAppContext) {
        self.settling.wait(cx, |_| self.count.value()).unwrap();
    }

    /// What the status read answers: nothing before its first value, else the latest value or
    /// why it couldn't be read.
    fn shown(&self, cx: &TestAppContext) -> Option<Result<BridgeSyncStatusWord, BridgeError>> {
        self.status.status().read_with(cx, |read, _| {
            Some(match read.answer()? {
                Ok(snapshot) => Ok(snapshot.shown.status),
                Err(error) => Err(error.clone()),
            })
        })
    }

    fn storage(&self, cx: &TestAppContext) -> Option<BridgeStorageLocation> {
        self.config.recorded_storage().read_with(cx, |read, _| {
            let storage: &BridgeRecordedStorage = read.value().expect("The storage was read");
            storage.location.clone()
        })
    }

    /// Connect the storage at `location`, as a setup does.
    fn connect(&self, location: BridgeStorageLocation, cx: &TestAppContext) {
        let sync = self.sync.clone();
        let run = FakeStorageSetupRun::new(&self.line);
        cx.foreground_executor()
            .spawn(async move {
                sync.setup_oauth_storage(location, run).await.unwrap();
            })
            .detach();
        self.settle(cx);
    }

    fn finish(mut self, name: &'static str, cx: &TestAppContext) {
        drop(self.status.stop());
        drop(self.activity.stop());
        drop(self.config.stop());
        self.settling.wait(cx, |_| self.count.value()).unwrap();
        self.handle.close_library(None).unwrap();
        WorkBudget::discrete(name)
            .allow_draws(0, "The stores open no window")
            .check(&self.work.take())
            .unwrap();
    }
}

fn snapshot(status: BridgeSyncStatusWord) -> BridgeSyncStatusSnapshot {
    BridgeSyncStatusSnapshot {
        shown: BridgeSyncShown {
            status_key: status.key().into(),
            short_status_key: status.short_key().into(),
            status,
            tone: BridgeSyncTone::Neutral,
            cause: None,
            fix: None,
            last_synced: None,
        },
        setup_running: false,
        has_cloud_home: true,
        undone_setup: None,
    }
}

fn dropbox(folder_label: Option<BridgeFolderLabel>) -> BridgeStorageLocation {
    BridgeStorageLocation::Dropbox {
        location: BridgeDropboxLocation::AppFolder,
        account_label: Some("name@example.com".into()),
        folder_label,
    }
}

#[gpui::test]
fn each_recorded_storage_value_brings_its_location(cx: &mut TestAppContext) {
    let test = StoreTest::new(cx);
    test.settle(cx);
    assert_eq!(test.storage(cx), None);

    test.connect(dropbox(None), cx);
    assert_eq!(test.storage(cx), Some(dropbox(None)));

    let renamed = dropbox(Some(BridgeFolderLabel {
        name: "Renamed Music".into(),
        web_url: "https://www.dropbox.com/home/Renamed%20Music".into(),
    }));
    test.connect(renamed.clone(), cx);
    assert_eq!(test.storage(cx), Some(renamed));
    test.finish("Follow the recorded storage", cx);
}

#[gpui::test]
fn a_config_value_does_not_change_the_state(cx: &mut TestAppContext) {
    let test = StoreTest::new(cx);
    test.settle(cx);
    test.sync.status.owe(Ok(snapshot(BridgeSyncStatusWord::Synced)));
    test.settle(cx);

    let settings = test.handle.settings();
    cx.foreground_executor()
        .spawn(async move {
            settings.set_identify_automatically(false).await.unwrap();
        })
        .detach();
    test.settle(cx);

    test.config.config().read_with(cx, |read, _| {
        assert!(!read.value().unwrap().identify_automatically);
    });
    assert_eq!(test.shown(cx), Some(Ok(BridgeSyncStatusWord::Synced)));
    test.finish("Change a setting while the library is synced", cx);
}

#[gpui::test]
fn a_failed_read_withdraws_the_state_until_a_read_succeeds(cx: &mut TestAppContext) {
    let test = StoreTest::new(cx);
    assert_eq!(test.shown(cx), None);
    test.settle(cx);
    test.sync.status.owe(Ok(snapshot(BridgeSyncStatusWord::Synced)));
    test.settle(cx);
    assert_eq!(test.shown(cx), Some(Ok(BridgeSyncStatusWord::Synced)));

    let error = BridgeError::diagnostic(BridgeErrorCategory::Database, "the read failed");
    test.sync.status.owe(Err(error.clone()));
    test.settle(cx);
    assert_eq!(test.shown(cx), Some(Err(error.clone())));
    assert_eq!(*test.failures.borrow(), [error]);

    test.sync.status.owe(Ok(snapshot(BridgeSyncStatusWord::Synced)));
    test.settle(cx);
    assert_eq!(test.shown(cx), Some(Ok(BridgeSyncStatusWord::Synced)));
    test.finish("Follow the sync status through a failed read", cx);
}
