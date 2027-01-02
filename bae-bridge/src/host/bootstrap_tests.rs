use super::*;
use bae_app_base::test_libraries::{on_app_runtime, stop_once, Household};
use bae_diagnostics::{Diagnostics, RecordingBugReporter};

/// The failure of an attempt whose library `store` another call holds on this
/// device.
fn held_by_another_call(store: coven::StoreId) -> bae_app_base::RestoreFromCodeError {
    bae_app_base::RestoreFromCodeError::Restore(Box::new(coven::BootstrapError::Directory(
        coven::BootstrapDirectoryError::Lock(coven::StoreLockError::BootstrapPending(store)),
    )))
}

/// The failure of a join that a cancel stopped as its request was sent.
fn request_sent() -> bae_app_base::RestoreFromCodeError {
    bae_app_base::RestoreFromCodeError::Restore(Box::new(coven::BootstrapError::JoinRequestSent))
}

/// A device on which a join of the library waits for the approval of the
/// device that invited it.
struct WaitingJoin {
    household: Household,
    host: Arc<BridgeHost>,
    _home: bae_util::test_files::TestFolder,
}

impl WaitingJoin {
    async fn new() -> Self {
        let household = Household::new().await;
        let invite = household.invite("guest-key").await;
        let home = bae_util::test_files::TestFolder::new();
        let host = crate::handle::tests::test_host(home.path());
        let waiting = std::sync::atomic::AtomicBool::new(false);
        let diagnostics = Diagnostics::noop();
        let control = bae_app_base::JoinControl::new();
        let joining = bae_app_base::join_with_invite(
            || household.device(&host.coven),
            &invite.code,
            bae_store::EnteredName::parse("Rowan").unwrap(),
            "Phone",
            host.clock.clone(),
            |status| {
                if matches!(
                    status,
                    bae_app_base::BootstrapStatus::Coven(
                        coven::BootstrapStatus::WaitingForApproval { .. }
                    )
                ) {
                    waiting.store(true, std::sync::atomic::Ordering::Relaxed);
                }
            },
            &control,
            bae_own_computer::LocalNetwork::empty(diagnostics.clone()),
            &diagnostics,
        );
        stop_once(joining, || async { waiting.load(std::sync::atomic::Ordering::Relaxed) }).await;
        Self { household, host, _home: home }
    }

    fn store(&self) -> coven::StoreId {
        self.household.owner.store_id()
    }

    /// `answer` is the join that waits here, and the app goes on with it.
    async fn goes_on(self, answer: Result<BridgeBootstrapResult, BridgeError>) {
        let Ok(BridgeBootstrapResult::UnderWay { setup: BridgeUnfinishedSetup::Join { join } }) =
            answer
        else {
            panic!("the join holds its library on this device");
        };
        assert_eq!(join.join.metadata.store_id, self.store());
        self.household.owner.close().await.unwrap();
    }
}

#[test]
fn an_attempt_refused_for_a_waiting_join_answers_that_join() {
    on_app_runtime(async {
        let device = WaitingJoin::new().await;
        let refused = held_by_another_call(device.store());

        let answer = BridgeBootstrapResult::failure(refused, device.host.clone()).await;

        device.goes_on(answer).await;
    });
}

#[test]
fn a_join_cancelled_as_its_request_was_sent_answers_that_join() {
    on_app_runtime(async {
        let device = WaitingJoin::new().await;

        let cancelled = Err(request_sent());
        let answer =
            BridgeBootstrapResult::joined(cancelled, device.store(), device.host.clone()).await;

        device.goes_on(answer).await;
    });
}

/// A device on which no join or restore is under way, and the bugs bae reports
/// there.
struct NothingUnderWay {
    host: Arc<BridgeHost>,
    bugs: Arc<RecordingBugReporter>,
    _home: bae_util::test_files::TestFolder,
}

impl NothingUnderWay {
    fn new() -> Self {
        let home = bae_util::test_files::TestFolder::new();
        let bugs = Arc::new(RecordingBugReporter::default());
        let host = BridgeHost::with_test_keyring(
            crate::BridgeDiagnostics::reporting_bugs_to(bugs.clone()),
            crate::BridgeAppDir::new(home.path().to_str().unwrap().into()).unwrap(),
        )
        .unwrap();
        Self { host, bugs, _home: home }
    }

    fn store() -> coven::StoreId {
        coven::StoreId("00000000-0000-4000-8000-000000000001".parse().unwrap())
    }

    /// Coven says that a join or a restore holds the library on this device,
    /// so finding none is a bug: `answer` fails as one, and bae reports it.
    fn is_a_reported_bug(&self, answer: Result<BridgeBootstrapResult, BridgeError>) {
        assert!(matches!(
            answer.err(),
            Some(BridgeError::Diagnostic {
                category: bae_bridge_shared::BridgeErrorCategory::Internal,
                ..
            })
        ));
        assert_eq!(self.bugs.reports().len(), 1, "{:?}", self.bugs.reports());
    }
}

#[test]
fn an_attempt_refused_for_a_call_that_is_not_there_reports_the_bug() {
    on_app_runtime(async {
        let device = NothingUnderWay::new();
        let refused = held_by_another_call(NothingUnderWay::store());

        let answer = BridgeBootstrapResult::failure(refused, device.host.clone()).await;

        device.is_a_reported_bug(answer);
    });
}

#[test]
fn a_cancelled_join_that_left_none_under_way_reports_the_bug() {
    on_app_runtime(async {
        let device = NothingUnderWay::new();

        let cancelled = Err(request_sent());
        let store = NothingUnderWay::store();
        let answer = BridgeBootstrapResult::joined(cancelled, store, device.host.clone()).await;

        device.is_a_reported_bug(answer);
    });
}
