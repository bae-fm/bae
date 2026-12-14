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
use crate::{BridgeSyncIndicator, BridgeSyncing, BridgeUploadQueueActivity};

pulled_read! {
    /// What sync is doing, what it waits on, and why a start failed.
    SyncStatusSubscription:
        LiveValues<BridgeSyncStatusSnapshot> => BridgeSyncStatusSnapshot,
    converted by std::convert::identity,
    built by sync_status
}

pulled_read! {
    /// What the activity indicator shows: sync's failure, whether it spins
    /// and whether it shows the pause symbol.
    SyncIndicatorSubscription:
        LiveValues<BridgeSyncIndicator> => BridgeSyncIndicator,
    converted by std::convert::identity,
    built by sync_indicator
}

pulled_read! {
    /// Whether coven's sync state is syncing, which the Activity panel's
    /// Syncing changes line shows.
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

/// A storage setup call's writing of its steps. A call the app doesn't show
/// writes nowhere. Dropping it, as the call ends, empties the stream.
pub(crate) struct StorageSetupSteps {
    writer: Option<ProgressWriter<BridgeStorageSetupProgress>>,
    finishing: Option<SetupStateWriter<bool>>,
    #[cfg(test)]
    written: Arc<Mutex<Vec<Option<BridgeStorageSetupProgress>>>>,
}

impl StorageSetupSteps {
    /// The writing of `shown`, the object the app passed to the call.
    pub(crate) fn new(shown: Option<Arc<BridgeStorageSetupRun>>) -> Self {
        match shown {
            Some(run) => Self {
                writer: Some(run.steps.writer()),
                finishing: Some(run.finishing.writer()),
                #[cfg(test)]
                written: run.written.clone(),
            },
            None => Self {
                writer: None,
                finishing: None,
                #[cfg(test)]
                written: Arc::default(),
            },
        }
    }

    /// How far the setup has come, as coven reports it, and whether the step
    /// it runs is past its point of no return: a change of that wakes its
    /// subscriptions, and each step's counts go to the stream.
    pub(crate) fn storage(&self, progress: coven::Progress<coven::StorageSetupStep>) {
        if let Some(finishing) = &self.finishing {
            finishing.say(bae_sync_status::storage_setup_finishing(&progress.step));
        }
        let progress = BridgeStorageSetupProgress::from_core(progress);
        #[cfg(test)]
        self.written.lock().unwrap().push(Some(progress.clone()));
        if let Some(writer) = &self.writer {
            writer.set(progress);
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
