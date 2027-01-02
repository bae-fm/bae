//! What the activity boards show: what sync and the transfers say while the panel is open, and
//! what needs the person.

use std::sync::Arc;

use bae_gpui_bae_kit::{
    BridgeActivityBar, BridgeActivityLine, BridgeActivityRing, BridgeCloudProvider,
    BridgeDownloadQueueActivity, BridgeError, BridgeErrorCategory, BridgeFastValue,
    BridgeFastValueChange, BridgeMetadataActivity, BridgeNotRunningTone, BridgeOpenError,
    BridgeQueueWait, BridgeRingLine, BridgeSubsonicNotRunning, BridgeSubsonicStatus,
    BridgeSubsonicView, BridgeSyncIndicator, BridgeSyncing, BridgeTransferBatch,
    BridgeTransferWait, BridgeUploadQueueActivity,
};
use bae_gpui_bae_kit_services::LaunchProblems;
use bae_gpui_fake_core::{FakeBridgeHost, FakeLibrary, FakeSync};

use crate::playback;

/// The id of the library that [`with_problems`] can't open.
pub const BROKEN_LIBRARY: &str = "library-2";

/// The computer with the boards' library.
pub fn host() -> FakeBridgeHost {
    FakeBridgeHost::with_library(playback::library())
}

/// The computer whose launch found no sign-in settings.
pub fn without_sign_in() -> FakeBridgeHost {
    let error = BridgeError::config("OAuthConfig: missing client id");
    let mut host = host();
    host.launch_problems = LaunchProblems { sign_in_settings: Some(error) };
    host
}

/// [`without_sign_in`] with [`BROKEN_LIBRARY`] beside its library, which fails to open.
pub fn with_problems() -> FakeBridgeHost {
    let mut broken = FakeLibrary::new(BROKEN_LIBRARY);
    let error = failure(BridgeErrorCategory::DatabaseBusy);
    broken.open = Err(BridgeOpenError::Failed { error });
    let mut host = without_sign_in();
    host.libraries.push(Arc::new(broken));
    host
}

/// The computer whose Subsonic server is on and not running, its port taken.
pub fn subsonic_not_running() -> FakeBridgeHost {
    let mut library = playback::library();
    library.config.as_mut().expect("the fixture has settings").subsonic.enabled = true;
    let status = BridgeSubsonicStatus::NotRunning {
        causes: vec![BridgeSubsonicNotRunning::PortTaken],
        tone: BridgeNotRunningTone::Warning,
    };
    let view = BridgeSubsonicView { status, networks: Vec::new(), password_saved: true };
    library.servers.publish_subsonic(view);
    FakeBridgeHost::with_library(library)
}

/// Sync runs, one release uploads, one downloads to stay and one moves to this device, and bae
/// downloads metadata, three of twelve people done.
pub fn moving(sync: &FakeSync) {
    let ring = BridgeActivityRing::Fills { line: BridgeRingLine::Uploading };
    say(sync, Some(ring), false, None);
    sync.syncing.owe(Ok(BridgeSyncing { syncing: true }));
    sync.uploading.owe(Ok(Some(uploads(1, 2, false))));
    sync.pinning.owe(Ok(Some(downloads(1, 3, false))));
    sync.moving.owe(Ok(Some(downloads(0, 1, false))));
    let batch = BridgeTransferBatch { done: 3, total: 12 };
    sync.metadata.owe(Ok(Some(BridgeMetadataActivity { batch, share: 0.25, wait: None })));
}

/// Dropbox refuses sync, with three releases to upload.
pub fn signed_out(sync: &FakeSync) {
    let provider = BridgeCloudProvider::Dropbox;
    say(sync, None, false, Some(failure(BridgeErrorCategory::SignedOut { provider })));
    waiting_uploads(sync);
}

/// The person paused the uploads and the downloads.
pub fn paused(sync: &FakeSync) {
    say(sync, None, true, None);
    sync.uploading.owe(Ok(Some(uploads(1, 4, true))));
    sync.pinning.owe(Ok(Some(downloads(0, 2, true))));
}

/// Three releases wait to upload.
pub fn waiting_uploads(sync: &FakeSync) {
    sync.uploading.owe(Ok(Some(uploads(0, 3, false))));
}

/// What sync is doing cannot be read.
pub fn unreadable(sync: &FakeSync) {
    sync.indicator.owe(Err(failure(BridgeErrorCategory::Database)));
}

/// How far each of `lines` is, as core's fast values say it.
pub fn progress(sync: &FakeSync, lines: &[(BridgeActivityLine, f64)]) {
    let change = |&(line, fraction): &(BridgeActivityLine, f64)| {
        let bar = BridgeActivityBar::Share { fraction };
        BridgeFastValueChange {
            key: line.stream_key(),
            value: Some(BridgeFastValue::ActivityBar { bar }),
        }
    };
    sync.bars.owe(Ok(lines.iter().map(change).collect()));
}

fn failure(category: BridgeErrorCategory) -> BridgeError {
    BridgeError::diagnostic(category, "The fixture fails it")
}

fn say(
    sync: &FakeSync,
    ring: Option<BridgeActivityRing>,
    held: bool,
    failure: Option<BridgeError>,
) {
    sync.indicator.owe(Ok(BridgeSyncIndicator {
        ring,
        held,
        metadata_waiting: false,
        failure,
        full_disk: None,
    }));
}

fn uploads(done: u32, total: u32, paused: bool) -> BridgeUploadQueueActivity {
    let batch = BridgeTransferBatch { done, total };
    let wait = paused.then_some(BridgeTransferWait::Paused);
    BridgeUploadQueueActivity { batch, wait, paused }
}

fn downloads(done: u32, total: u32, paused: bool) -> BridgeDownloadQueueActivity {
    let batch = BridgeTransferBatch { done, total };
    let wait = paused.then_some(BridgeQueueWait::Transfer { wait: BridgeTransferWait::Paused });
    BridgeDownloadQueueActivity { batch, wait, paused }
}
