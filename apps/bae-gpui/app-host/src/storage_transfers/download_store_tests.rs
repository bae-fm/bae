use std::sync::Arc;

use bae_gpui_bae_kit::{
    BridgeDownloadCounts, BridgeDownloadProgress, BridgeDownloadTransferProgress,
    BridgeTransfersFastValue, BridgeTransfersFastValueChange, RecordingBugReporter,
};
use bae_gpui_bae_kit_store::{DownloadStore, UnansweredCount};
use bae_gpui_bae_kit_views::view_work_counter::ViewWorkCounter;
use bae_gpui_fake_core::{FakeDownloads, OwedAnswers};
use bae_gpui_test_support::Settling;
use bae_gpui_work_budgets::WorkBudget;
use gpui::{AppContext, TestAppContext};

fn progress(bytes_done: u64) -> BridgeDownloadTransferProgress {
    BridgeDownloadTransferProgress {
        bytes_done,
        bytes_total: 100,
        fraction: bytes_done as f64 / 100.0,
        throughput_bps: None,
    }
}

#[gpui::test]
fn release_view_is_shown_its_progress(cx: &mut TestAppContext) {
    let line = OwedAnswers::default();
    let fake = FakeDownloads::new(&line);
    let (settling, work) =
        cx.update(|cx| (Settling::install(cx, line), ViewWorkCounter::install(cx)));
    let count = UnansweredCount::default();
    let counts = fake.subscribe_counts();
    fake.counts.owe(Ok(BridgeDownloadCounts {
        total: BridgeDownloadProgress { queued: 0, active: 2, failed: 0 },
        has_entries: true,
        has_failures: false,
        wait: None,
    }));
    fake.feeds.releases.owe(Ok(vec![
        BridgeTransfersFastValueChange {
            key: b"release-a".to_vec(),
            value: Some(BridgeTransfersFastValue::Download { progress: progress(10) }),
        },
        BridgeTransfersFastValueChange {
            key: b"release-b".to_vec(),
            value: Some(BridgeTransfersFastValue::Download { progress: progress(70) }),
        },
    ]));
    let store = cx.new(|cx| {
        DownloadStore::new(
            fake.feeds,
            counts,
            &count,
            Arc::new(RecordingBugReporter::default()),
            |error| panic!("{error}"),
            cx,
        )
    });
    settling.wait(cx, |_| count.value()).unwrap();
    store.read_with(cx, |store, _| {
        let (shown, following) = store.download_progress("release-a").follow(|_, _| {});
        assert_eq!(shown, Some(progress(10)));
        drop(following);
        let (shown, _following) = store.download_progress("release-c").follow(|_, _| {});
        assert_eq!(shown, None);
    });
    WorkBudget::discrete("Read a release's download progress")
        .allow_draws(0, "The model opens no window")
        .check(&work.take())
        .unwrap();
}
