use std::{future::Future, sync::Arc};

use bae_gpui_bae_kit::{
    diagnostics::BugReports, BridgeCacheLimit, BridgeCacheLimitChoice, BridgeDeviceStorage,
    BridgeError, BridgeErrorCategory, RecordingBugReporter,
};
use bae_gpui_bae_kit_services::{
    DeviceStorageStore, LibrarySessionHandle, PreparedLibrary, SectionLoad,
};
use bae_gpui_bae_kit_store::UnansweredCount;
use bae_gpui_fake_core::FakeBridgeHost;
use bae_gpui_test_support::Settling;
use gpui::{AppContext, Entity, TestAppContext};

const SMALL: BridgeCacheLimit =
    BridgeCacheLimit { choice: BridgeCacheLimitChoice::Gb1, bytes: 1_000_000_000 };
const LARGE: BridgeCacheLimit =
    BridgeCacheLimit { choice: BridgeCacheLimitChoice::Gb5, bytes: 5_000_000_000 };

fn measured() -> BridgeDeviceStorage {
    BridgeDeviceStorage {
        total: 30,
        parts: Vec::new(),
        cache: 20,
        can_clear_cache: true,
        cache_limit: SMALL,
        cache_limits: vec![SMALL, LARGE],
        before_reset: Some(10),
    }
}

/// A store that follows the fake's storage.
struct Followed {
    store: Entity<DeviceStorageStore>,
    reporter: Arc<RecordingBugReporter>,
    count: UnansweredCount,
    settling: Settling,
    host: FakeBridgeHost,
}

impl Followed {
    fn start(cx: &mut TestAppContext) -> Self {
        let host = FakeBridgeHost::device_with_a_library();
        let settings = host.prepared(host.libraries[0].clone()).open(false).unwrap().settings();
        settings.device_storage.publish_device_storage(Ok(measured()));
        let count = UnansweredCount::default();
        let reporter = Arc::new(RecordingBugReporter::default());
        let (store, settling) = cx.update(|cx| {
            let settling = Settling::install(cx, host.line.clone());
            let store = cx.new(|cx| {
                let store = DeviceStorageStore::new(
                    settings,
                    &count,
                    BugReports::new(reporter.clone()),
                    |_| {},
                    cx,
                );
                store.follow(cx);
                store
            });
            (store, settling)
        });
        let followed = Self { store, reporter, count, settling, host };
        followed.settle(cx);
        followed
    }

    fn settle(&self, cx: &mut TestAppContext) {
        self.settling.wait(cx, |_| self.count.value()).unwrap();
    }

    /// What core answers the command that `send` asks the store for.
    fn answer<F: Future<Output = Result<(), BridgeError>> + 'static>(
        &self,
        cx: &mut TestAppContext,
        send: impl FnOnce(&DeviceStorageStore) -> F,
    ) -> Result<(), BridgeError> {
        let command = self.store.read_with(cx, |store, _| send(store));
        let executor = cx.foreground_executor().clone();
        let answer = executor.spawn(command);
        self.settle(cx);
        executor.block_test(answer)
    }

    fn storage(&self, cx: &mut TestAppContext) -> Option<BridgeDeviceStorage> {
        self.store.read_with(cx, |store, cx| store.storage(cx).cloned())
    }
}

#[gpui::test]
fn a_chosen_cache_limit_shows_and_a_refused_one_reaches_the_caller(cx: &mut TestAppContext) {
    let followed = Followed::start(cx);
    let chosen = followed.answer(cx, |store| store.set_cache_limit(LARGE.choice));
    assert_eq!(chosen, Ok(()));
    assert_eq!(followed.storage(cx).unwrap().cache_limit, LARGE);
    let refused = followed.answer(cx, |store| store.set_cache_limit(BridgeCacheLimitChoice::Gb50));
    assert!(refused.is_err());
    assert_eq!(followed.storage(cx).unwrap().cache_limit, LARGE);
}

#[gpui::test]
fn retry_after_stop_is_a_shown_bug(cx: &mut TestAppContext) {
    let followed = Followed::start(cx);
    followed.store.update(cx, |store, cx| {
        drop(store.suspend(cx));
        store.retry(cx);
    });
    followed.settle(cx);
    assert_eq!(followed.reporter.reports().len(), 1);
    followed.store.read_with(cx, |store, cx| {
        assert!(matches!(
            store.measurement(cx),
            SectionLoad::Failed(BridgeError::Diagnostic {
                category: BridgeErrorCategory::Internal,
                ..
            })
        ));
    });
}

#[gpui::test]
fn a_deletion_keeps_its_size_until_core_answers(cx: &mut TestAppContext) {
    let followed = Followed::start(cx);
    followed.host.line.hold("delete_data_from_before_reset");
    let deletion =
        followed.store.update(cx, |store, cx| store.delete_data_from_before_reset(540_000_000, cx));
    let executor = cx.foreground_executor().clone();
    let deleting = executor.spawn(deletion);
    cx.run_until_parked();
    let size = followed.store.read_with(cx, |store, _| store.deleting_before_reset());
    assert_eq!(size, Some(540_000_000));

    followed.host.line.release("delete_data_from_before_reset");
    followed.settle(cx);
    assert_eq!(executor.block_test(deleting), Ok(()));
    let size = followed.store.read_with(cx, |store, _| store.deleting_before_reset());
    assert_eq!(size, None);
}
