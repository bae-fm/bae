//! A setup call's steps, as the app reads them off the call's stream.

use super::*;
use crate::screens::BridgeFastValueChange;
use bae_bridge_shared::{
    BridgeBootstrapState, BridgeBootstrapStatus, BridgeBootstrapStep, BridgeCloudProvider,
    BridgeLoadProgress, BridgeLoadStep, BridgeSetupProgress, BridgeSetupStep,
};
use bae_util::test_channels::HANG_GUARD;

/// The stream's one key holds where the call is while it runs, and nothing
/// once the call's writing ends.
#[test]
#[expect(
    clippy::disallowed_methods,
    reason = "test code: the runtime it builds ends with the test"
)]
fn the_stream_holds_the_running_step_until_the_call_ends() {
    let runtime = tokio::runtime::Runtime::new().unwrap();
    let setup = library_setup(OperationRuntime::new(
        runtime.handle().clone(),
        bae_diagnostics::Diagnostics::noop(),
    ));
    let stream = setup.feed_setup_steps();
    let steps = crate::screens::SetupFeed::new(Some(setup.clone())).steps();

    steps.step(BridgeSetupStep::RemovingLibraries, 1, 3);
    assert_eq!(
        stream.latest(Vec::new()),
        Some(BridgeFastValue::SetupProgress {
            progress: BridgeSetupProgress::new(BridgeSetupStep::RemovingLibraries, 1, 3),
        })
    );
    assert_eq!(
        runtime.block_on(stream.clone().next()),
        Ok(vec![BridgeFastValueChange {
            key: Vec::new(),
            value: Some(BridgeFastValue::SetupProgress {
                progress: BridgeSetupProgress::new(BridgeSetupStep::RemovingLibraries, 1, 3),
            }),
        }]),
        "the step goes out at once"
    );

    drop(steps);
    assert_eq!(stream.latest(Vec::new()), None);
    assert_eq!(
        runtime.block_on(stream.clone().next()),
        Ok(vec![BridgeFastValueChange { key: Vec::new(), value: None }]),
        "the key went away"
    );
}

/// Creating a library runs one step, which ends with the call.
#[test]
#[expect(
    clippy::disallowed_methods,
    reason = "test code: the runtime it builds ends with the test"
)]
fn creating_a_library_reports_its_step() {
    let root = bae_util::test_files::TestFolder::new();
    let host = crate::handle::tests::test_host(root.path());
    let setup = BridgeLibrarySetup::new(host.clone());
    let caller = tokio::runtime::Runtime::new().unwrap();
    caller
        .block_on(host.create_library(
            Some("Created".into()),
            "Creator".into(),
            "Test Device".into(),
            setup.clone(),
        ))
        .unwrap();
    assert_eq!(
        setup.written(),
        vec![
            Some(BridgeFastValue::SetupProgress {
                progress: BridgeSetupProgress::new(BridgeSetupStep::CreatingLibrary, 0, 0),
            }),
            None,
        ]
    );
}

/// A blank creator's name fails the call before anything is made: no library
/// is listed and no step ran.
#[test]
#[expect(
    clippy::disallowed_methods,
    reason = "test code: the runtime it builds ends with the test"
)]
fn a_blank_creator_name_creates_nothing() {
    let root = bae_util::test_files::TestFolder::new();
    let host = crate::handle::tests::test_host(root.path());
    let setup = BridgeLibrarySetup::new(host.clone());
    let caller = tokio::runtime::Runtime::new().unwrap();
    let error = caller
        .block_on(host.clone().create_library(
            None,
            "  ".into(),
            "Test Device".into(),
            setup.clone(),
        ))
        .err()
        .expect("a blank name is refused");
    assert!(matches!(error, bae_bridge_shared::BridgeError::Diagnostic { .. }), "{error:?}");
    assert!(caller.block_on(host.list_libraries()).unwrap().libraries.is_empty());
    assert!(setup.written().is_empty());
}

/// Where a restore stands reaches its subscription as each state changes,
/// the latest first; the counts of a step go to the stream alone, so a
/// count moving wakes no pull, and a step without counts empties the stream.
#[test]
#[expect(
    clippy::disallowed_methods,
    reason = "test code: the runtime it builds ends with the test"
)]
fn a_restore_s_states_are_pulled_and_its_counts_are_streamed() {
    let runtime = tokio::runtime::Runtime::new().unwrap();
    let setup = library_setup(OperationRuntime::new(
        runtime.handle().clone(),
        bae_diagnostics::Diagnostics::noop(),
    ));
    let stream = setup.feed_setup_steps();
    let states = setup.subscribe_states();
    let steps = crate::screens::SetupFeed::new(Some(setup.clone())).steps();
    let next_state = || {
        runtime.block_on(async {
            tokio::time::timeout(HANG_GUARD, states.clone().next())
                .await
                .expect("a changed state is pulled")
        })
    };
    let loading = |done| {
        coven::BootstrapStatus::Loading(coven::Progress {
            step: coven::LoadStep::Reading,
            done,
            total: 8,
        })
    };

    steps.bootstrap(coven::BootstrapStatus::Connecting, true);
    assert_eq!(
        next_state(),
        Ok(BridgeBootstrapState {
            status: BridgeBootstrapStatus::Connecting,
            cancellable: true,
            unanswered: false
        })
    );
    assert_eq!(stream.latest(Vec::new()), None, "connecting counts nothing");

    steps.bootstrap(loading(2), true);
    steps.bootstrap(loading(3), true);
    assert_eq!(
        stream.latest(Vec::new()),
        Some(BridgeFastValue::BootstrapStep {
            step: BridgeBootstrapStep::Loading {
                progress: BridgeLoadProgress::new(BridgeLoadStep::Reading, 3, 8),
            },
        })
    );
    assert_eq!(
        next_state(),
        Ok(BridgeBootstrapState {
            status: BridgeBootstrapStatus::Loading,
            cancellable: true,
            unanswered: false
        }),
        "two counts are one loading state"
    );

    let watched = setup.states.changes();
    steps.bootstrap(loading(4), true);
    assert!(!watched.has_changed().unwrap(), "a count moving changes no state");
    steps.bootstrap(coven::BootstrapStatus::Registering, true);
    assert_eq!(stream.latest(Vec::new()), None, "registering counts nothing");
    assert_eq!(
        next_state(),
        Ok(BridgeBootstrapState {
            status: BridgeBootstrapStatus::Registering,
            cancellable: true,
            unanswered: false
        }),
        "the count that moved woke no pull: the next is the next state"
    );
}

/// A reset can be cancelled while it signs in, and not from coven's first
/// state on.
#[test]
#[expect(
    clippy::disallowed_methods,
    reason = "test code: the runtime it builds ends with the test"
)]
fn a_reset_can_be_cancelled_only_while_it_signs_in() {
    let runtime = tokio::runtime::Runtime::new().unwrap();
    let setup = library_setup(OperationRuntime::new(
        runtime.handle().clone(),
        bae_diagnostics::Diagnostics::noop(),
    ));
    let states = setup.subscribe_states();
    let steps = crate::screens::SetupFeed::new(Some(setup.clone())).steps();
    let next_state = || {
        runtime.block_on(async {
            tokio::time::timeout(HANG_GUARD, states.clone().next())
                .await
                .expect("a changed state is pulled")
        })
    };

    steps.reset(bae_app_base::BootstrapStatus::SigningIn {
        provider: coven::CloudProvider::Dropbox,
    });
    assert_eq!(
        next_state(),
        Ok(BridgeBootstrapState {
            status: BridgeBootstrapStatus::SigningIn { provider: BridgeCloudProvider::Dropbox },
            cancellable: true,
            unanswered: false,
        })
    );

    steps.reset(coven::BootstrapStatus::Connecting);
    assert_eq!(
        next_state(),
        Ok(BridgeBootstrapState {
            status: BridgeBootstrapStatus::Connecting,
            cancellable: false,
            unanswered: false
        })
    );
}

/// While the computer that keeps the library does not answer, the join's number
/// stays on the screen: the computer shows the same number once it is back.
#[test]
#[expect(
    clippy::disallowed_methods,
    reason = "test code: the runtime it builds ends with the test"
)]
fn a_join_that_gets_no_answer_keeps_its_number() {
    let runtime = tokio::runtime::Runtime::new().unwrap();
    let setup = library_setup(OperationRuntime::new(
        runtime.handle().clone(),
        bae_diagnostics::Diagnostics::noop(),
    ));
    let states = setup.subscribe_states();
    let steps = crate::screens::SetupFeed::new(Some(setup.clone())).steps();
    let next_state = || {
        runtime.block_on(async {
            tokio::time::timeout(HANG_GUARD, states.clone().next())
                .await
                .expect("a changed state is pulled")
        })
    };
    let confirmation = coven::ConfirmationNumber(412_778);
    let asked = coven::BootstrapStatus::WaitingForApproval { confirmation };
    let waiting = |unanswered| BridgeBootstrapState {
        status: BridgeBootstrapStatus::WaitingForApproval { confirmation: "412 778".into() },
        cancellable: false,
        unanswered,
    };

    steps.bootstrap(asked.clone(), false);
    assert_eq!(next_state(), Ok(waiting(false)));
    steps.bootstrap(bae_app_base::BootstrapStatus::Unanswered(asked.clone()), false);
    assert_eq!(next_state(), Ok(waiting(true)));
    steps.bootstrap(asked, false);
    assert_eq!(next_state(), Ok(waiting(false)));
}
