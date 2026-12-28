//! The fake core for tests of services and screens.

#[cfg(any(test, feature = "test-utils"))]
mod album_browse;
#[cfg(any(test, feature = "test-utils"))]
mod albums;
#[cfg(any(test, feature = "test-utils"))]
mod answers;
#[cfg(any(test, feature = "test-utils"))]
mod beside;
#[cfg(any(test, feature = "test-utils"))]
mod fake_album_commands;
#[cfg(any(test, feature = "test-utils"))]
mod fake_cast;
#[cfg(any(test, feature = "test-utils"))]
mod fake_playback;
#[cfg(any(test, feature = "test-utils"))]
mod fake_playlist_writes;
#[cfg(any(test, feature = "test-utils"))]
mod fake_playlists;
#[cfg(any(test, feature = "test-utils"))]
mod fake_preview_audio;
#[cfg(any(test, feature = "test-utils"))]
mod fake_queue;
#[cfg(any(test, feature = "test-utils"))]
mod fake_settings;
#[cfg(any(test, feature = "test-utils"))]
mod fake_settling_limit;
#[cfg(any(test, feature = "test-utils"))]
mod fixtures;
#[cfg(any(test, feature = "test-utils"))]
mod history;
#[cfg(any(test, feature = "test-utils"))]
mod host;
#[cfg(any(test, feature = "test-utils"))]
mod images;
#[cfg(any(test, feature = "test-utils"))]
mod import_candidates;
#[cfg(any(test, feature = "test-utils"))]
mod import_list;
#[cfg(any(test, feature = "test-utils"))]
mod importer;
#[cfg(any(test, feature = "test-utils"))]
mod keyed_readers;
#[cfg(any(test, feature = "test-utils"))]
mod library_bootstrap;
#[cfg(any(test, feature = "test-utils"))]
mod library_calls;
#[cfg(any(test, feature = "test-utils"))]
mod library_setup;
#[cfg(any(test, feature = "test-utils"))]
mod list_reads;
#[cfg(any(test, feature = "test-utils"))]
mod membership;
#[cfg(any(test, feature = "test-utils"))]
mod outputs;
#[cfg(any(test, feature = "test-utils"))]
mod owed_answers;
#[cfg(any(test, feature = "test-utils"))]
mod people;
#[cfg(any(test, feature = "test-utils"))]
mod picture_text;
#[cfg(any(test, feature = "test-utils"))]
mod progress;
#[cfg(any(test, feature = "test-utils"))]
mod pull_queue;
#[cfg(any(test, feature = "test-utils"))]
mod receivers;
#[cfg(any(test, feature = "test-utils"))]
mod release_editing;
mod scanner_camera;
#[cfg(any(test, feature = "test-utils"))]
mod search;
#[cfg(any(test, feature = "test-utils"))]
mod storage;
#[cfg(any(test, feature = "test-utils"))]
mod track_lists;
#[cfg(any(test, feature = "test-utils"))]
mod transfers;
#[cfg(any(test, feature = "test-utils"))]
mod works;

#[cfg(any(test, feature = "test-utils"))]
pub use {
    album_browse::{FakeAlbumBrowse, FakeAlbumListing, FakeSelectableAlbums},
    albums::{FakeAlbums, FakeDetailAnswers},
    answers::FakeAnswers,
    desktop_reads::FakeDesktopReads,
    fake_album_commands::FakeAlbumCommands,
    fake_cast::{FakeCast, FakeCode},
    fake_playback::FakePlayback,
    fake_playlist_writes::FakePlaylistWrites,
    fake_playlists::{FakePlaylistPage, FakePlaylists},
    fake_preview_audio::FakePreviewAudio,
    fake_queue::{FakeQueue, FakeUpcoming, FakeUpcomingAnswer},
    fake_settings::FakeSettings,
    fake_settling_limit::FakeSettlingLimit,
    fixtures::*,
    history::FakeHistory,
    host::*,
    images::FakeImages,
    import_candidates::{
        FakeCandidate, FakeCandidateSearch, FakeCandidates, FakeDraft, FakeIdentify,
        FakeImportCandidateQueries, FakeImportPictures, FakeInvalidCandidateQueries,
        FakeInvalidFolder,
    },
    import_list::{FakeImportList, FakeImportListFixtures, FakeImportListPage},
    importer::FakeImporter,
    library_bootstrap::{FakeBootstrap, FakeJoinControl},
    library_setup::{FakeLibraryRemovals, FakeLibrarySetup},
    membership::{FakeInviteScreenSync, FakeMemberReads, FakeMemberReplies, FakeMemberSettings},
    outputs::FakeOutputs,
    owed_answers::{FakeSettling, OpenFakeRead, OwedAnswers, RecordedCall, SettleStep},
    people::{FakePeople, FakePeopleFixtures, FakePersonEditor},
    progress::{FakeClosing, FakeOpening, FakeSteps},
    pull_queue::PullQueue,
    release_editing::{
        FakeReleaseEdit, FakeReleaseEditForm, FakeReleaseEditSnapshot, FakeReleaseEditing,
        LibraryReleaseEditChange, LibraryReleaseEditSave, ReleaseEditPart,
    },
    search::FakeSearch,
    storage::{
        Answers, FakeDeviceStorage, FakeStorage, FakeStorageSetupRun, FakeTransferValues, Ranges,
        Selections, StockStorage,
    },
    track_lists::FakeTrackLists,
    transfers::{FakeAppHandleDownloads, FakeDownloads, FakeOutbox, FakeReleaseEditor},
    works::FakeWorkReads,
};

#[cfg(any(test, feature = "test-utils"))]
pub use picture_text::FakePictureText;
#[cfg(any(test, feature = "test-utils"))]
pub use pull_queue::FakeStream;
pub use scanner_camera::{code_picture, fake_now, FakeScannerCamera};

#[cfg(any(test, feature = "test-utils"))]
mod config_settings;
#[cfg(any(test, feature = "test-utils"))]
mod desktop_reads;
#[cfg(test)]
mod fake_core_contract;
#[cfg(test)]
mod fake_settling_limit_tests;
#[cfg(test)]
mod owed_answers_tests;
#[cfg(any(test, feature = "test-utils"))]
mod servers;
#[cfg(any(test, feature = "test-utils"))]
mod session_read;
#[cfg(any(test, feature = "test-utils"))]
mod stored_settings;
#[cfg(any(test, feature = "test-utils"))]
pub use {
    config_settings::{FakeConfigSettings, FakeDiscogs},
    servers::FakeServers,
    stored_settings::FakeStoredSettings,
};

#[cfg(any(test, feature = "test-utils"))]
mod settings_sync;
#[cfg(any(test, feature = "test-utils"))]
pub use settings_sync::{
    FakeAccessKey, FakeAddDevice, FakePersonalSettings, FakeRatingSystems, FakeRestoreCode,
};

#[cfg(any(test, feature = "test-utils"))]
mod sync;
#[cfg(any(test, feature = "test-utils"))]
pub use sync::{sync_shown, FakeAppHandleSync, FakeSetupReport, FakeSync, FakeSyncReplies};

#[cfg(test)]
mod settings_sync_tests;
