//! A save of the release editor's form as the app follows it. The app asks the
//! editing object for a save object, subscribes to whether the save waits on a
//! busy MusicBrainz through `subscribe_release_save_wait`, hands the object to
//! the save, and may stop the save through it.

use std::sync::Arc;

use bae_store::live_query::LiveValues;

use crate::PullRuntime;

/// The app asks for one for each save, subscribes to its wait, then hands it
/// to the save.
#[derive(uniffi::Object)]
pub struct BridgeReleaseSave {
    wait: bae_import::ReleaseSaveWait,
}

#[uniffi::export]
impl BridgeReleaseSave {
    /// Stop the save while it looks up the people it creates: the save then
    /// fails as cancelled and writes nothing. A save that has begun to write
    /// goes on to its end.
    pub fn stop(&self) {
        self.wait.stop();
    }
}

impl BridgeReleaseSave {
    /// The app's object for the save `id` names.
    pub fn new(id: bae_import::ReleaseSaveId) -> Arc<Self> {
        Arc::new(Self { wait: bae_import::ReleaseSaveWait::new(id) })
    }

    /// A new hold on where core says that the save waits, and hears that it is
    /// stopped, for the call that runs the save.
    pub fn wait(&self) -> bae_import::ReleaseSaveWait {
        self.wait.clone()
    }
}

/// Whether a save waits on a busy MusicBrainz.
#[derive(uniffi::Object)]
pub struct ReleaseSaveWaitSubscription {
    inner: LiveValues<bool>,
    runtime: PullRuntime,
}

impl ReleaseSaveWaitSubscription {
    /// The app's pulls of `inner`, which run on `runtime`.
    pub fn new(inner: LiveValues<bool>, runtime: PullRuntime) -> Arc<Self> {
        crate::PulledRead::hand_to_app(&inner, "ReleaseSaveWaitSubscription");
        Arc::new(Self { inner, runtime })
    }
}

crate::pulled_read_calls! {
    ReleaseSaveWaitSubscription => bool, converted by |waiting: bool| waiting
}
