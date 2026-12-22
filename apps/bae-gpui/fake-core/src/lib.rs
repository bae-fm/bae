//! The fake core for tests of services and screens.

#[cfg(any(test, feature = "test-utils"))]
mod fake_cast_playback;
#[cfg(any(test, feature = "test-utils"))]
mod fake_playback;
#[cfg(any(test, feature = "test-utils"))]
mod fake_playlists;
#[cfg(any(test, feature = "test-utils"))]
mod fake_queue;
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
    fake_cast_playback::FakeCastPlayback,
    fake_playback::FakePlayback,
    fake_playlists::{FakePlaylistPage, FakePlaylists},
    fake_queue::FakeQueue,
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
