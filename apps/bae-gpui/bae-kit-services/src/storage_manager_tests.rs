use std::sync::Mutex;

use bae_bridge_transfers::BridgeTransfersListRows;
use bae_gpui_bae_kit::{BridgeError, BridgeErrorCategory, BugReporter};

use super::storage_rows;

#[derive(Default)]
struct Reports(Mutex<Vec<String>>);

impl BugReporter for Reports {
    fn report(&self, operation: &str, _: &str) {
        self.0.lock().unwrap().push(operation.to_owned());
    }
}

#[test]
fn rows_of_another_list_fail_the_read_as_a_reported_bug() {
    let reports = Reports::default();

    let answer = storage_rows(&reports, BridgeTransfersListRows::Downloads { rows: Vec::new() });

    assert!(matches!(
        answer,
        Err(BridgeError::Diagnostic { category: BridgeErrorCategory::Internal, .. })
    ));
    assert_eq!(*reports.0.lock().unwrap(), ["Read the storage list"]);
}
