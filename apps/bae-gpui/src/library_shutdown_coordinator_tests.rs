use bae_gpui_bae_kit::{BridgeError, BridgeErrorCategory};
use gpui::TestAppContext;

use crate::library_shutdown_coordinator::LibraryShutdownCoordinator;

fn failure() -> BridgeError {
    BridgeError::diagnostic(BridgeErrorCategory::Internal, "the store would not close")
}

#[gpui::test]
async fn failed_shutdown_is_shared(cx: &mut TestAppContext) {
    // No work budget: the coordinator draws nothing.
    let mut coordinator = LibraryShutdownCoordinator::default();

    let first = coordinator.begin(cx.foreground_executor().spawn(async { Err(failure()) }));
    let second = coordinator.pending().expect("a second request finds the close");

    assert_eq!(first.await.unwrap_err().to_string(), failure().to_string());
    assert_eq!(second.await.unwrap_err().to_string(), failure().to_string());
}

#[gpui::test]
async fn tracks_pending_owner(cx: &mut TestAppContext) {
    // No work budget: the coordinator draws nothing.
    let mut coordinator = LibraryShutdownCoordinator::default();
    let (open, gate) = async_channel::bounded::<()>(1);
    assert!(coordinator.pending().is_none());

    let close = coordinator.begin(cx.foreground_executor().spawn(async move {
        gate.recv().await.expect("the test opens the gate");
        Ok(())
    }));
    cx.run_until_parked();
    assert!(coordinator.pending().is_some());

    open.send(()).await.expect("the close waits at the gate");
    close.await.expect("the close succeeds");
    assert!(coordinator.pending().is_none());
}
