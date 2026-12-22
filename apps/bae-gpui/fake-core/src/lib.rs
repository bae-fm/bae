//! The fake core for tests of services and screens.

#[cfg(any(test, feature = "test-utils"))]
mod fixtures;
#[cfg(any(test, feature = "test-utils"))]
mod host;
#[cfg(any(test, feature = "test-utils"))]
mod images;
#[cfg(any(test, feature = "test-utils"))]
mod owed_answers;
#[cfg(any(test, feature = "test-utils"))]
mod people;
#[cfg(any(test, feature = "test-utils"))]
mod pull_queue;
#[cfg(any(test, feature = "test-utils"))]
mod storage;
#[cfg(any(test, feature = "test-utils"))]
mod transfers;
#[cfg(any(test, feature = "test-utils"))]
mod works;

#[cfg(any(test, feature = "test-utils"))]
pub use {
    fixtures::*,
    host::*,
    images::FakeImages,
    owed_answers::{FakeSettling, OpenFakeRead, OwedAnswers, RecordedCall, SettleStep},
    people::{FakeAnswers, FakePeople, FakePeopleFixtures, FakePersonEditor},
    pull_queue::PullQueue,
    storage::{FakeDeviceStorage, FakeStorage, FakeStorageSetupRun},
    transfers::{FakeDownloads, FakeOutbox, FakeTransferCommands},
    works::FakeWorkReads,
};

#[cfg(any(test, feature = "test-utils"))]
pub use pull_queue::FakeStream;

#[cfg(test)]
mod fake_core_contract;
