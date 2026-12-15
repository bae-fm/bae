use super::*;
use ReleaseStorageState::*;

const PINNED: ReleaseStorageState = InStorage { pinned: true };
const NOT_PINNED: ReleaseStorageState = InStorage { pinned: false };

#[test]
fn storage_state_is_the_stored_fact_with_pinning_inside_it() {
    assert_eq!(storage_state(false, false), OnOneDevice);
    assert_eq!(storage_state(true, false), NOT_PINNED);
    assert_eq!(storage_state(true, true), PINNED);
}
