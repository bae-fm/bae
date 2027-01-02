use std::{cell::RefCell, rc::Rc, sync::Arc};

use bae_gpui_bae_kit::{
    BridgeCloudHome, BridgeDownloadCounts, BridgeDropboxLocation, BridgeError, BridgeErrorCategory,
    BridgeFolderLabel, BridgeMessage, BridgeQueueWait, BridgeStorageLocation, BridgeSyncShown,
    BridgeSyncStatusSnapshot, BridgeSyncTone, BridgeTransferWait,
};
use bae_gpui_bae_kit_services::{
    CommonSources, LibrarySessionHandle, PreparedLibrary, SyncStatusStore,
};
use bae_gpui_bae_kit_store::{PulledValues, UnansweredCount};
use bae_gpui_bae_kit_views::view_work_counter::ViewWorkCounter;
use bae_gpui_fake_core::{
    fake_config, FakeAppHandle, FakeBridgeHost, FakeStorageSetupRun, FakeSync, OwedAnswers,
    PullQueue,
};
use bae_gpui_services::{desktop_services::DesktopServices, importer::Importer};
use bae_gpui_test_support::Settling;
use bae_gpui_work_budgets::WorkBudget;
use gpui::TestAppContext;

use crate::followed_stores::{follow_library, idle_sources, no_failure, stopped_sources, Followed};

pub(super) struct StoreTest {
    pub(super) line: OwedAnswers,
    handle: Arc<FakeAppHandle>,
    pub(super) sync: Arc<FakeSync>,
    followed: Followed,
    pub(super) failures: Rc<RefCell<Vec<BridgeError>>>,
    count: UnansweredCount,
    settling: Settling,
    work: ViewWorkCounter,
}

impl StoreTest {
    /// The stores of an open library, before their first reads are handed on.
    pub(super) fn new(cx: &mut TestAppContext) -> Self {
        let host = FakeBridgeHost::device_with_a_library();
        let library = host.libraries[0].clone();
        let handle = host.prepared(library).open(false).unwrap();
        let sync = handle.sync();
        let count = UnansweredCount::default();
        let failures = Rc::new(RefCell::new(Vec::new()));
        let failed = failures.clone();
        let (followed, settling, work) = cx.update(|cx| {
            let settling = Settling::install(cx, host.line.clone());
            let work = ViewWorkCounter::install(cx);
            let followed = follow_library(
                CommonSources::new(handle.as_ref(), handle.settings().as_ref()),
                &host.line,
                &count,
                no_failure,
                move |_, error| failed.borrow_mut().push(error.clone()),
                cx,
            );
            (followed, settling, work)
        });
        let line = host.line.clone();
        Self { line, handle, sync, followed, failures, count, settling, work }
    }

    pub(super) fn settle(&self, cx: &TestAppContext) {
        self.settling.wait(cx, |_| self.count.value()).unwrap();
    }

    /// What the status read answers: nothing before its first value, else the latest value or
    /// why it couldn't be read.
    pub(super) fn shown(&self, cx: &TestAppContext) -> Option<Result<String, BridgeError>> {
        let status = &self.followed.stores.sync_status;
        cx.read(|cx| match status.read_error().read(cx) {
            Some(error) => Some(Err(error.clone())),
            None => status.shown(cx).map(|shown| Ok(shown.status.key.clone())),
        })
    }

    fn storage(&self, cx: &TestAppContext) -> Option<BridgeStorageLocation> {
        cx.read(|cx| self.followed.stores.config.storage(cx).cloned())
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

    pub(super) fn finish(self, name: &'static str, cx: &TestAppContext) {
        cx.update(|cx| drop(self.followed.stop(cx)));
        self.settling.wait(cx, |_| self.count.value()).unwrap();
        self.handle.close_library(None).unwrap();
        WorkBudget::discrete(name)
            .allow_draws(0, "The stores open no window")
            .check(&self.work.take())
            .unwrap();
    }
}

/// The key of the words of a library in sync.
pub(super) const SYNCED: &str = "core.sync.synced";

pub(super) fn synced_snapshot() -> BridgeSyncStatusSnapshot {
    BridgeSyncStatusSnapshot {
        shown: BridgeSyncShown {
            status: BridgeMessage::plain(SYNCED),
            short_status: BridgeMessage::plain(SYNCED),
            tone: BridgeSyncTone::Success,
            cause: None,
            fix: None,
            last_synced: None,
        },
        setup_running: false,
        cloud_home: BridgeCloudHome::Recorded { location: dropbox(None) },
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
fn recorded_storage_values_bring_the_storage_location(cx: &mut TestAppContext) {
    let test = StoreTest::new(cx);
    test.settle(cx);
    assert_eq!(test.storage(cx), None);
    assert!(!cx.read(|cx| test.followed.stores.config.syncs(cx)));

    test.connect(dropbox(None), cx);
    assert_eq!(test.storage(cx), Some(dropbox(None)));
    assert!(cx.read(|cx| test.followed.stores.config.syncs(cx)));

    let renamed = dropbox(Some(BridgeFolderLabel {
        name: "Renamed Music".into(),
        web_url: "https://www.dropbox.com/home/Renamed%20Music".into(),
    }));
    test.connect(renamed.clone(), cx);
    assert_eq!(test.storage(cx), Some(renamed));
    test.finish("Follow the recorded storage", cx);
}

#[gpui::test]
fn config_values_do_not_publish_the_state(cx: &mut TestAppContext) {
    let test = StoreTest::new(cx);
    test.settle(cx);
    test.sync.status.owe(Ok(synced_snapshot()));
    test.settle(cx);

    let importer = test.handle.importer();
    cx.foreground_executor()
        .spawn(async move {
            importer.set_identify_automatically(false).await.unwrap();
        })
        .detach();
    test.settle(cx);

    test.followed.stores.config.config().read_with(cx, |config, _| {
        assert!(!config.identify_automatically);
    });
    assert_eq!(test.shown(cx), Some(Ok(SYNCED.into())));
    test.finish("Change a setting while the library is synced", cx);
}

#[gpui::test]
fn the_state_is_absent_until_the_status_is_read(cx: &mut TestAppContext) {
    let test = StoreTest::new(cx);
    assert_eq!(test.shown(cx), None);
    test.settle(cx);
    test.sync.status.owe(Ok(synced_snapshot()));
    test.settle(cx);
    assert_eq!(test.shown(cx), Some(Ok(SYNCED.into())));
    test.finish("Follow the first sync status", cx);
}

/// A read that fails withdraws the state with the snapshot it came from, and says it couldn't
/// be read until a read succeeds.
#[gpui::test]
fn a_failed_read_withdraws_the_state(cx: &mut TestAppContext) {
    let store = cx.update(SyncStatusStore::new);
    let shown =
        |cx: &TestAppContext| cx.read(|cx| store.shown(cx).map(|shown| shown.status.key.clone()));
    let unreadable = |cx: &TestAppContext| cx.read(|cx| store.unreadable(cx));
    cx.update(|cx| store.apply(synced_snapshot(), cx));
    assert_eq!(shown(cx), Some(SYNCED.into()));

    let error = BridgeError::diagnostic(BridgeErrorCategory::Database, "the read failed");
    cx.update(|cx| store.fail(error, cx));
    assert_eq!(shown(cx), None);
    assert!(unreadable(cx));

    cx.update(|cx| store.apply(synced_snapshot(), cx));
    assert_eq!(shown(cx), Some(SYNCED.into()));
    assert!(!unreadable(cx));
}

#[gpui::test]
fn the_upload_pause_and_download_pause_reach_their_stores(cx: &mut TestAppContext) {
    let line = OwedAnswers::default();
    let uploads_paused = PullQueue::new(&line, "subscribe_uploads_paused");
    let download_counts = PullQueue::new(&line, "subscribe_download_counts");
    let counts = |wait| BridgeDownloadCounts {
        pin_summary: Vec::new(),
        has_entries: true,
        has_failures: false,
        paused: wait == Some(BridgeQueueWait::Transfer { wait: BridgeTransferWait::Paused }),
        wait,
    };
    uploads_paused.owe(Ok(true));
    download_counts
        .owe(Ok(counts(Some(BridgeQueueWait::Transfer { wait: BridgeTransferWait::Paused }))));
    let count = UnansweredCount::default();
    let (followed, settling) = cx.update(|cx| {
        let settling = Settling::install(cx, line.clone());
        let mut sources =
            idle_sources(stopped_sources(), FakeSync::open(&line).sync_sources(), &line);
        sources.transfers.uploads_paused =
            PulledValues::map(uploads_paused.clone(), std::convert::identity);
        sources.transfers.download_counts =
            PulledValues::map(download_counts.clone(), std::convert::identity);
        let followed = follow_library(
            sources,
            &line,
            &count,
            no_failure,
            |operation, error| panic!("{operation} failed ({error})"),
            cx,
        );
        (followed, settling)
    });
    let paused = |cx: &TestAppContext| {
        cx.read(|cx| {
            let stores = &followed.stores;
            (stores.outbox.read(cx).uploads_paused(), stores.download.read(cx).downloads_paused())
        })
    };
    settling.wait(cx, |_| count.value()).unwrap();
    assert_eq!(paused(cx), (true, Some(true)));

    uploads_paused.owe(Ok(false));
    download_counts
        .owe(Ok(counts(Some(BridgeQueueWait::Transfer { wait: BridgeTransferWait::Offline }))));
    settling.wait(cx, |_| count.value()).unwrap();
    assert_eq!(paused(cx), (false, Some(false)));

    cx.update(|cx| drop(followed.stop(cx)));
    settling.wait(cx, |_| count.value()).unwrap();
}

#[gpui::test]
fn a_failed_settings_read_is_heard_and_keeps_the_last_value(cx: &mut TestAppContext) {
    let line = OwedAnswers::default();
    let config = PullQueue::new(&line, "subscribe_config");
    config.owe(Ok(fake_config("first")));
    let count = UnansweredCount::default();
    let heard = Rc::new(RefCell::new(Vec::new()));
    let failed = heard.clone();
    let (followed, settling) = cx.update(|cx| {
        let settling = Settling::install(cx, line.clone());
        let mut sources =
            idle_sources(stopped_sources(), FakeSync::open(&line).sync_sources(), &line);
        sources.config = PulledValues::map(config.clone(), std::convert::identity);
        let followed = follow_library(
            sources,
            &line,
            &count,
            move |operation, error, _| failed.borrow_mut().push((operation, error.clone())),
            |operation, error| panic!("{operation} failed ({error})"),
            cx,
        );
        (followed, settling)
    });
    let library = |cx: &TestAppContext| {
        followed.stores.config.config().read_with(cx, |config, _| config.library_id.clone())
    };
    settling.wait(cx, |_| count.value()).unwrap();
    assert_eq!(library(cx), "first");

    let error = BridgeError::diagnostic(BridgeErrorCategory::Database, "the read failed");
    config.owe(Err(error.clone()));
    settling.wait(cx, |_| count.value()).unwrap();
    assert_eq!(heard.take(), [("Read settings", error)]);
    assert_eq!(library(cx), "first");

    cx.update(|cx| drop(followed.stop(cx)));
    settling.wait(cx, |_| count.value()).unwrap();
}
