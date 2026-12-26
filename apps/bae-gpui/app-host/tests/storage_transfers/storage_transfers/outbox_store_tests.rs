use std::{cell::Cell, rc::Rc, sync::Arc};

use bae_gpui_bae_kit::{
    diagnostics::BugReports, BridgeReleaseUploadTransfer, BridgeTransfersFastValue,
    BridgeTransfersFastValueChange, BridgeUploadBar, BridgeUploadTransfer, RecordingBugReporter,
};
use bae_gpui_bae_kit_store::{LatestFeed, OutboxStore, UnansweredCount};
use bae_gpui_bae_kit_views::view_work_counter::ViewWorkCounter;
use bae_gpui_fake_core::{FakeOutbox, OwedAnswers};
use bae_gpui_test_support::Settling;
use bae_gpui_work_budgets::WorkBudget;
use gpui::{App, AppContext, Entity, TestAppContext};

struct TestOutbox {
    store: Entity<OutboxStore>,
    _transfers: (LatestFeed<BridgeReleaseUploadTransfer>, LatestFeed<BridgeUploadTransfer>),
    _files: LatestFeed<f64>,
    count: UnansweredCount,
    settling: Settling,
    work: ViewWorkCounter,
}

impl TestOutbox {
    fn new(cx: &mut TestAppContext, stage: impl FnOnce(&FakeOutbox)) -> Self {
        let line = OwedAnswers::default();
        let fake = FakeOutbox::new(&line);
        stage(&fake);
        let (settling, work) =
            cx.update(|cx| (Settling::install(cx, line), ViewWorkCounter::install(cx)));
        let count = UnansweredCount::default();
        let store = cx.new(|_| OutboxStore::new(false));
        let reporter = BugReports::new(Arc::new(RecordingBugReporter::default()));
        let (transfers, files) = store.read_with(cx, |store, cx| {
            let failed = |error, _: &mut App| panic!("{error}");
            (
                store.feed_transfers(fake.releases, fake.total, reporter.clone(), failed, cx),
                store.file_shares().fed(fake.files, reporter.clone(), failed, cx),
            )
        });
        Self { store, _transfers: transfers, _files: files, count, settling, work }
    }

    fn settle(&self, cx: &TestAppContext) {
        self.settling.wait(cx, |_| self.count.value()).unwrap();
    }

    fn check(&self, name: &'static str) {
        WorkBudget::discrete(name)
            .allow_draws(0, "The model opens no window")
            .check(&self.work.take())
            .unwrap();
    }
}

fn change(key: &[u8], value: BridgeTransfersFastValue) -> Vec<BridgeTransfersFastValueChange> {
    vec![BridgeTransfersFastValueChange { key: key.to_vec(), value: Some(value) }]
}

fn bar(bytes_done: u64) -> BridgeUploadBar {
    BridgeUploadBar { bytes_done, bytes_total: 100, fraction: bytes_done as f64 / 100.0 }
}

#[gpui::test]
fn uploads_paused_follows_each_delivery(cx: &mut TestAppContext) {
    let test = TestOutbox::new(cx, |_| {});
    let told = Rc::new(Cell::new(0));
    let count = told.clone();
    cx.update(|cx| cx.observe(&test.store, move |_, _| count.set(count.get() + 1)).detach());
    let apply = |paused, cx: &mut TestAppContext| {
        test.store.update(cx, |store, cx| store.apply_uploads_paused(paused, cx));
        test.settle(cx);
        (test.store.read_with(cx, |store, _| store.uploads_paused()), told.get())
    };
    assert_eq!(apply(true, cx), (true, 1));
    assert_eq!(apply(true, cx), (true, 1));
    assert_eq!(apply(false, cx), (false, 2));
    test.check("Apply the upload pause");
}

#[gpui::test]
fn release_view_is_shown_its_transfer(cx: &mut TestAppContext) {
    let transfer = BridgeReleaseUploadTransfer { bar: bar(20), throughput_bps: 10 };
    let test = TestOutbox::new(cx, |fake| {
        fake.releases
            .owe(Ok(change(b"release-a", BridgeTransfersFastValue::ReleaseUpload { transfer })));
    });
    test.settle(cx);
    test.store.read_with(cx, |store, _| {
        let (shown, following) = store.upload_progress("release-a").follow(|_, _| {});
        assert_eq!(shown, Some(transfer));
        drop(following);
        let (shown, _following) = store.upload_progress("release-b").follow(|_, _| {});
        assert_eq!(shown, None);
    });
    test.check("Read a release's upload progress");
}

#[gpui::test]
fn file_and_total_views_read_their_streams(cx: &mut TestAppContext) {
    let total = BridgeUploadTransfer { bar: Some(bar(10)), throughput_bps: 5 };
    let test = TestOutbox::new(cx, |fake| {
        fake.files
            .owe(Ok(change(b"file-a", BridgeTransfersFastValue::FileShare { fraction: 0.25 })));
        fake.total.owe(Ok(change(b"", BridgeTransfersFastValue::UploadTotal { transfer: total })));
    });
    test.settle(cx);
    test.store.read_with(cx, |store, _| {
        let (share, _file) = store.file_share("file-a").follow(|_, _| {});
        let (sent, _total) = store.total_progress().follow(|_, _| {});
        assert_eq!(share, Some(0.25));
        assert_eq!(sent, Some(total));
    });
    test.check("Read progress for one file and for the upload queue");
}
