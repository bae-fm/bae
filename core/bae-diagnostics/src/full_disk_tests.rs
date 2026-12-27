use super::*;
use crate::FULL_DISK_SYSTEM_ERROR;

/// A listener that keeps what it is told.
#[derive(Default)]
struct Heard {
    details: std::sync::Mutex<Vec<String>>,
}

impl FullDiskListener for Heard {
    fn full_disk(&self, detail: &str) {
        self.details.lock().expect("heard mutex poisoned").push(detail.to_owned());
    }
}

/// What a listener hears as `error` is reported.
fn heard_of(error: std::io::Error) -> Vec<String> {
    let heard = Arc::new(Heard::default());
    let diagnostics = Diagnostics::noop().telling_full_disks_to(heard.clone());
    diagnostics.report_bug("write a row", &bae_store::DbError::Io(error));
    let details = heard.details.lock().expect("heard mutex poisoned").clone();
    details
}

#[test]
fn a_full_disk_reaches_the_listener() {
    let full = std::io::Error::from_raw_os_error(FULL_DISK_SYSTEM_ERROR);
    let told = bae_store::DbError::Io(std::io::Error::from_raw_os_error(FULL_DISK_SYSTEM_ERROR));
    assert_eq!(heard_of(full), [told.to_string()]);
}

#[test]
fn another_failure_does_not_reach_the_listener() {
    let refused = std::io::Error::from(std::io::ErrorKind::PermissionDenied);
    assert_eq!(heard_of(refused), Vec::<String>::new());
}
