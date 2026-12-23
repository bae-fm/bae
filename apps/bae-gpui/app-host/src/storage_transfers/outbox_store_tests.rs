use std::sync::Arc;

use bae_gpui_bae_kit::{
    BridgeReleaseUploadTransfer, BridgeTransfersFastValue, BridgeTransfersFastValueChange,
    BridgeUploadBar, BridgeUploadTransfer, RecordingBugReporter,
};
use bae_gpui_bae_kit_store::{OutboxStore, UnansweredCount};
use bae_gpui_bae_kit_views::view_work_counter::ViewWorkCounter;
use bae_gpui_fake_core::{FakeOutbox, OwedAnswers, PullQueue};
use bae_gpui_test_support::Settling;
use bae_gpui_work_budgets::WorkBudget;
use gpui::{AppContext, Entity, TestAppContext};

struct TestOutbox {
    store: Entity<OutboxStore>,
    pause: Arc<PullQueue<bool>>,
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
        let paused = fake.subscribe_uploads_paused();
        let store = cx.new(|cx| {
            OutboxStore::new(
                false,
                fake.feeds,
                paused,
                &count,
                Arc::new(RecordingBugReporter::default()),
                |error| panic!("{error}"),
                cx,
            )
        });
        Self { store, pause: fake.pause, count, settling, work }
    }

    fn deliver_pause(&self, paused: bool, cx: &TestAppContext) {
        self.pause.owe(Ok(paused));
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
    test.deliver_pause(true, cx);
    assert!(test.store.read_with(cx, |store, _| store.uploads_paused()));
    test.deliver_pause(false, cx);
    assert!(!test.store.read_with(cx, |store, _| store.uploads_paused()));
    test.check("Follow the upload pause setting");
}

#[gpui::test]
fn release_view_is_shown_its_transfer(cx: &mut TestAppContext) {
    let transfer = BridgeReleaseUploadTransfer { bar: bar(20), throughput_bps: 10 };
    let test = TestOutbox::new(cx, |fake| {
        fake.feeds
            .releases
            .owe(Ok(change(b"release-a", BridgeTransfersFastValue::ReleaseUpload { transfer })));
    });
    test.deliver_pause(false, cx);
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
        fake.feeds
            .files
            .owe(Ok(change(b"file-a", BridgeTransfersFastValue::FileShare { fraction: 0.25 })));
        fake.feeds
            .total
            .owe(Ok(change(b"", BridgeTransfersFastValue::UploadTotal { transfer: total })));
    });
    test.deliver_pause(false, cx);
    test.store.read_with(cx, |store, _| {
        let (share, _file) = store.file_share("file-a").follow(|_, _| {});
        let (sent, _total) = store.total_progress().follow(|_, _| {});
        assert_eq!(share, Some(0.25));
        assert_eq!(sent, Some(total));
    });
    test.check("Read progress for one file and for the upload queue");
}
