use std::sync::Mutex;

use bae_gpui_bae_kit::BugReporter;

/// A crash reporter that keeps each bug it hears.
#[derive(Default)]
pub struct FakeBugReporter(Mutex<Vec<(String, String)>>);

impl FakeBugReporter {
    /// The operation and detail of each bug, in the order it heard them.
    pub fn reports(&self) -> Vec<(String, String)> {
        self.0.lock().unwrap().clone()
    }
}

impl BugReporter for FakeBugReporter {
    fn report(&self, operation: &str, detail: &str) {
        self.0.lock().unwrap().push((operation.to_owned(), detail.to_owned()));
    }
}
