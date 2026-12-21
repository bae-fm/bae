//! The fake core for tests of services and screens.

#[cfg(any(test, feature = "test-utils"))]
mod fixtures;
#[cfg(any(test, feature = "test-utils"))]
mod host;
#[cfg(any(test, feature = "test-utils"))]
mod manual_clock;
#[cfg(any(test, feature = "test-utils"))]
mod owed_answers;
#[cfg(any(test, feature = "test-utils"))]
mod pull_queue;

#[cfg(any(test, feature = "test-utils"))]
pub use {
    fixtures::*,
    host::*,
    manual_clock::ManualClock,
    owed_answers::{FakeSettling, OpenFakeRead, OwedAnswers, RecordedCall, SettleStep},
    pull_queue::{FixedSubscription, PullQueue, SelectedRead},
};

#[cfg(test)]
mod fake_core_contract;
