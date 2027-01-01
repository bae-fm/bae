//! The pulls the sync screens read through, and the object a storage setup is
//! followed through.

use std::sync::Arc;
#[cfg(test)]
use std::sync::Mutex;

use bae_bridge_shared::fast_value_stream::{ProgressStream, ProgressWriter};
use bae_bridge_shared::{
    BridgeStorageSetupProgress, OperationRuntime, SetupStateWatch, SetupStateWriter, SetupStates,
};
use bae_store::live_query::LiveValues;

use crate::types::{BridgeDownloadQueueActivity, BridgeSyncStatusSnapshot};
use crate::{
    BridgeMetadataActivity, BridgeSyncIndicator, BridgeSyncing, BridgeUploadQueueActivity,
};

pulled_read! {
    /// What sync is doing, what it waits on, and why a start failed.
    SyncStatusSubscription:
        LiveValues<BridgeSyncStatusSnapshot> => BridgeSyncStatusSnapshot,
    converted by std::convert::identity,
    built by sync_status
}

pulled_read! {
    /// What the activity indicator shows: sync's failure, its ring and whether
    /// it shows the pause symbol.
    SyncIndicatorSubscription:
        LiveValues<BridgeSyncIndicator> => BridgeSyncIndicator,
    converted by std::convert::identity,
    built by sync_indicator
}

pulled_read! {
    /// Whether the Activity panel's Syncing changes line shows.
    SyncingSubscription:
        LiveValues<BridgeSyncing> => BridgeSyncing,
    converted by std::convert::identity,
    built by syncing
}

pulled_read! {
    /// The Activity panel's Uploading line, none while its batch holds no
    /// release.
    UploadingLineSubscription:
        LiveValues<Option<BridgeUploadQueueActivity>> => Option<BridgeUploadQueueActivity>,
    converted by std::convert::identity,
    built by uploading_line
}

pulled_read! {
    /// The Activity panel's Pinning line, none while its batch holds no
    /// release.
    PinningLineSubscription:
        LiveValues<Option<BridgeDownloadQueueActivity>> => Option<BridgeDownloadQueueActivity>,
    converted by std::convert::identity,
    built by pinning_line
}

pulled_read! {
    /// The Activity panel's Moving to this device line, none while its batch
    /// holds no release.
    MovingToThisDeviceLineSubscription:
        LiveValues<Option<BridgeDownloadQueueActivity>> => Option<BridgeDownloadQueueActivity>,
    converted by std::convert::identity,
    built by moving_to_this_device_line
}

pulled_read! {
    /// The Activity panel's Downloading metadata line, none while nobody is
    /// left to download.
    DownloadingMetadataLineSubscription:
        LiveValues<Option<BridgeMetadataActivity>> => Option<BridgeMetadataActivity>,
    converted by std::convert::identity,
    built by downloading_metadata_line
}

pulled_read! {
    #[cfg(desktop)]
    /// Whether this computer keeps the library, and how it serves it.
    KeptLibrarySubscription:
        LiveValues<bae_own_computer::KeptLibrary> => crate::types::BridgeKeptLibrary,
    converted by crate::types::BridgeKeptLibrary::from_core,
    built by kept_library
}

pulled_read! {
    /// Whether the person paused uploads.
    UploadsPausedSubscription: LiveValues<bool> => bool,
    converted by |paused: bool| paused,
    built by uploads_paused
}

pulled_read! {
    /// Whether files move only on unmetered networks.
    UnmeteredOnlySubscription: LiveValues<bool> => bool,
    converted by |unmetered_only: bool| unmetered_only,
    built by unmetered_only
}

// How far a storage setup has come, under its one key, `""`, while it runs a
// step.
bae_bridge_shared::fast_value_stream! {
    BridgeStorageSetupStream => BridgeStorageSetupProgress,
    change: BridgeStorageSetupChange
}

/// The app makes one for each storage setup call, starts reading its steps
/// with [`Self::feed_setup_steps`], then hands it to that call.
#[derive(uniffi::Object)]
pub struct BridgeStorageSetupRun {
    /// Where the call reports its steps: the stream
    /// [`Self::feed_setup_steps`] last handed out.
    steps: ProgressStream<BridgeStorageSetupProgress>,
    /// Where the setup says whether it is past its point of no return.
    finishing: SetupStateWatch<bool>,
    /// Where the finishing states are pulled.
    runtime: OperationRuntime,
    /// Every value a call wrote, and `None` where its writing ended, so a
    /// test reads steps that come and go faster than it could look.
    #[cfg(test)]
    written: Arc<Mutex<Vec<Option<BridgeStorageSetupProgress>>>>,
}

/// A storage setup whose stream and states are pulled on `runtime`.
pub(crate) fn storage_setup_run(runtime: OperationRuntime) -> Arc<BridgeStorageSetupRun> {
    Arc::new(BridgeStorageSetupRun {
        steps: ProgressStream::new(runtime.clone()),
        finishing: SetupStateWatch::default(),
        runtime,
        #[cfg(test)]
        written: Arc::default(),
    })
}

#[uniffi::export]
impl BridgeStorageSetupRun {
    /// The stream the call reports its steps in: its one key, `""`, while
    /// the call runs, and nothing once it ends. A cancelled stream holds
    /// nothing from then on.
    pub fn feed_setup_steps(&self) -> Arc<BridgeStorageSetupStream> {
        BridgeStorageSetupStream::over(self.steps.feed())
    }

    /// Whether the setup is past its point of no return, creating the
    /// library in storage or recording changed access, where it finishes
    /// rather than undoing and its screen offers no Cancel: the latest once
    /// the call has reported a step, then each change.
    pub fn subscribe_storage_finishing(&self) -> Arc<StorageSetupFinishingSubscription> {
        storage_setup_finishing(self.finishing.read(), self.runtime.clone())
    }
}

pulled_read! {
    /// Whether a storage setup is past its point of no return, as its
    /// screen shows Cancel or not.
    StorageSetupFinishingSubscription: SetupStates<bool> => bool,
    converted by |finishing: bool| finishing,
    built by storage_setup_finishing
}

#[cfg(test)]
impl BridgeStorageSetupRun {
    /// What calls wrote, in order, `None` where each one's writing ended.
    pub(crate) fn written(&self) -> Vec<Option<BridgeStorageSetupProgress>> {
        self.written.lock().unwrap().clone()
    }
}

/// The storage setup call the app shows, if it shows one: what the app passed
/// to the call.
pub(crate) struct StorageSetupFeed(Option<Arc<BridgeStorageSetupRun>>);

impl StorageSetupFeed {
    /// The feed of the object the app passed, or the empty feed.
    pub(crate) fn new(shown: Option<Arc<BridgeStorageSetupRun>>) -> Self {
        Self(shown)
    }

    /// Where the call writes its steps; dropping it, as the call ends,
    /// empties the stream. A call the app doesn't show writes nowhere.
    pub(crate) fn steps(&self) -> StorageSetupSteps {
        StorageSetupSteps {
            shown: self.0.as_ref().map(|run| (run.steps.writer(), run.finishing.writer())),
            #[cfg(test)]
            written: self.0.as_ref().map(|run| run.written.clone()).unwrap_or_default(),
        }
    }
}

/// A storage setup call's writing of its steps.
pub(crate) struct StorageSetupSteps {
    /// The shown run's stream and where it says whether the setup is finishing.
    shown: Option<(ProgressWriter<BridgeStorageSetupProgress>, SetupStateWriter<bool>)>,
    #[cfg(test)]
    written: Arc<Mutex<Vec<Option<BridgeStorageSetupProgress>>>>,
}

impl StorageSetupSteps {
    /// How far the setup has come, as coven reports it, and whether the step
    /// it runs is past its point of no return: a change of that wakes its
    /// subscriptions, and each step's counts go to the stream.
    pub(crate) fn storage(&self, progress: coven::Progress<coven::StorageSetupStep>) {
        let finishing = bae_sync_status::storage_setup_finishing(&progress.step);
        let progress = BridgeStorageSetupProgress::from_core(progress);
        #[cfg(test)]
        self.written.lock().unwrap().push(Some(progress.clone()));
        if let Some((steps, finishing_states)) = &self.shown {
            finishing_states.say(finishing);
            steps.set(progress);
        }
    }
}

#[cfg(test)]
impl Drop for StorageSetupSteps {
    fn drop(&mut self) {
        self.written.lock().unwrap().push(None);
    }
}

#[cfg(test)]
#[path = "screens_tests.rs"]
mod tests;
