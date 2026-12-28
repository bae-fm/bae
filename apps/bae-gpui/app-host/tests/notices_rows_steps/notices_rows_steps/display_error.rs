//! What a place that logs a failure logs of it and gets back to show.

use bae_gpui::diagnostics::log_failure;
use bae_gpui_bae_kit::{
    bridge_words::{BridgeErrorDetails, LocalizedFailure},
    BridgeError, BridgeErrorCategory, BridgeOpenError,
};
use bae_gpui_test_support::logged;

use crate::test_strings::english;

#[test]
fn failure_logs_an_error() {
    let strings = english();
    let error = BridgeError::diagnostic(BridgeErrorCategory::Database, "no such table: albums");

    let (shown, events) = logged(|| error.failure("rename failed", &strings));

    assert_eq!(shown, error.display_error(&strings));
    assert_eq!(events, [format!("ERROR message=rename failed;error={error:?};")]);
}

#[test]
fn nothing_to_show_logs_no_error() {
    let strings = english();
    for error in [BridgeError::Cancelled, BridgeError::ShuttingDown] {
        let (shown, events) = logged(|| error.failure("rename failed", &strings));

        assert_eq!(shown, None);
        let line = format!("DEBUG message=rename failed, with nothing to show;error={error:?};");
        assert_eq!(events, [line]);
    }

    // The desktop's own log of a failed operation asks too, a failed open's error included.
    let open = BridgeOpenError::Failed { error: BridgeError::ShuttingDown };
    let ((), events) = logged(|| log_failure("open failed", &open));

    let line = "DEBUG message=open failed, with nothing to show;error=ShuttingDown;";
    assert_eq!(events, [line]);
}
