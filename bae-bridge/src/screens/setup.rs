//! A library's open and each setup call (a restore, a join, a creation, a
//! dev reset), as the app follows them: the stream the call reports its
//! steps in, which the call writes, and, for a restore, a join or a reset,
//! where it stands, which the app pulls as it pulls every screen value. The app
//! makes the object (its constructor is the host's, whose runtime the stream
//! and the states are pulled on), starts reading its steps, then hands it to
//! the call.

use std::sync::Arc;
#[cfg(test)]
use std::sync::Mutex;

use super::FastValueStream;
use crate::types::{BridgeFastValue, BridgeStartWork};
use bae_bridge_shared::fast_value_stream::{ProgressStream, ProgressWriter};
use bae_bridge_shared::OperationRuntime;
use bae_bridge_shared::{
    BridgeBootstrapState, BridgeBootstrapStatus, BridgeCloudProvider, BridgeOpenProgress,
    BridgeSetupProgress, BridgeSetupStep, SetupStateWatch, SetupStateWriter, SetupStates,
};

/// The app makes one for each call that opens a library, starts reading its
/// steps with [`Self::feed_open_steps`], then hands it to that call.
#[derive(uniffi::Object)]
pub struct BridgeLibraryOpening {
    /// Where the open reports its steps: the stream
    /// [`Self::feed_open_steps`] last handed out.
    steps: ProgressStream<BridgeFastValue>,
}

/// An opening whose stream is pulled on `runtime`.
pub(crate) fn library_opening(runtime: OperationRuntime) -> Arc<BridgeLibraryOpening> {
    Arc::new(BridgeLibraryOpening { steps: ProgressStream::new(runtime) })
}

#[uniffi::export]
impl BridgeLibraryOpening {
    /// The stream the open reports its steps in: its one key, `""`, while
    /// the open runs a step, and nothing once the open ends. A cancelled
    /// stream holds nothing from then on.
    pub fn feed_open_steps(&self) -> Arc<FastValueStream> {
        FastValueStream::over(self.steps.feed())
    }
}

impl BridgeLibraryOpening {
    /// Write each step the open reports into the stream; dropping what this
    /// returns, as the open ends, empties the stream. An opening nobody reads
    /// writes nothing.
    pub(crate) fn report(&self) -> impl Fn(coven::Progress<coven::OpenStep>) + Send + 'static {
        let writer = self.steps.writer();
        move |progress| {
            writer.set(BridgeFastValue::OpenProgress {
                progress: BridgeOpenProgress::from_core(progress),
            });
        }
    }
}

/// The app makes one for each setup call, starts reading its steps with
/// [`Self::feed_setup_steps`], then hands it to that call.
#[derive(uniffi::Object)]
pub struct BridgeLibrarySetup {
    /// Where the call reports its steps: the stream
    /// [`Self::feed_setup_steps`] last handed out.
    steps: ProgressStream<BridgeFastValue>,
    /// Where a restore, a join or a reset says where it stands.
    states: SetupStateWatch<BridgeBootstrapState>,
    /// Where the states are pulled.
    runtime: OperationRuntime,
    /// Every value a call wrote, and `None` where its writing ended, so a
    /// test reads steps that come and go faster than it could look.
    #[cfg(test)]
    written: Arc<Mutex<Vec<Option<BridgeFastValue>>>>,
}

/// A setup whose stream is pulled on `runtime`.
pub(crate) fn library_setup(runtime: OperationRuntime) -> Arc<BridgeLibrarySetup> {
    Arc::new(BridgeLibrarySetup {
        steps: ProgressStream::new(runtime.clone()),
        states: SetupStateWatch::default(),
        runtime,
        #[cfg(test)]
        written: Arc::default(),
    })
}

#[uniffi::export]
impl BridgeLibrarySetup {
    /// The stream the call reports its steps in: its one key, `""`, while
    /// the call runs, and nothing once it ends. A cancelled stream holds
    /// nothing from then on.
    pub fn feed_setup_steps(&self) -> Arc<FastValueStream> {
        FastValueStream::over(self.steps.feed())
    }

    /// Where a restore, a join or a reset stands, and whether its Cancel can
    /// still stop it: the latest once the call has said, then each change.
    /// A step's counts are in the steps' stream instead, so they change
    /// nothing here.
    pub fn subscribe_states(&self) -> Arc<SetupStatesSubscription> {
        setup_states(self.states.read(), self.runtime.clone())
    }
}

pulled_read! {
    /// Where a restore, a join or a reset stands, as its screen shows it.
    SetupStatesSubscription: SetupStates<BridgeBootstrapState> => BridgeBootstrapState,
    converted by |state: BridgeBootstrapState| state,
    built by setup_states
}

/// The app makes one for each call that starts the app or opens a library from
/// a list, starts reading what the call does and its steps, then hands it to
/// that call.
#[derive(uniffi::Object)]
pub struct BridgeLibraryLoading {
    work: SetupStateWatch<BridgeStartWork>,
    /// Where opening the library reports its steps.
    opening: Arc<BridgeLibraryOpening>,
    /// Where finishing a reset or restore of the library reports its steps.
    setup: Arc<BridgeLibrarySetup>,
    /// Where the work is pulled.
    runtime: OperationRuntime,
}

/// A loading whose streams are pulled on `runtime`.
pub(crate) fn library_loading(runtime: OperationRuntime) -> Arc<BridgeLibraryLoading> {
    Arc::new(BridgeLibraryLoading {
        work: SetupStateWatch::default(),
        opening: library_opening(runtime.clone()),
        setup: library_setup(runtime.clone()),
        runtime,
    })
}

#[uniffi::export]
impl BridgeLibraryLoading {
    /// What the call does: the latest once it has said, then each change.
    pub fn subscribe_work(&self) -> Arc<StartWorkSubscription> {
        start_work(self.work.read(), self.runtime.clone())
    }

    pub fn opening(&self) -> Arc<BridgeLibraryOpening> {
        self.opening.clone()
    }

    pub fn setup(&self) -> Arc<BridgeLibrarySetup> {
        self.setup.clone()
    }
}

impl BridgeLibraryLoading {
    /// Where the call says what it does.
    pub(crate) fn work(&self) -> SetupStateWriter<BridgeStartWork> {
        self.work.writer()
    }
}

pulled_read! {
    /// What starting the app or opening a library does, which picks its screen.
    StartWorkSubscription: SetupStates<BridgeStartWork> => BridgeStartWork,
    converted by |work: BridgeStartWork| work,
    built by start_work
}

impl BridgeLibrarySetup {
    /// What calls wrote, in order, `None` where each one's writing ended.
    #[cfg(test)]
    pub(crate) fn written(&self) -> Vec<Option<BridgeFastValue>> {
        self.written.lock().unwrap().clone()
    }
}

/// The setup call the app shows, if it shows one: what the app passed to the
/// call. A call the app doesn't show is the empty feed, and writes nowhere.
pub(crate) struct SetupFeed(Option<Arc<BridgeLibrarySetup>>);

impl SetupFeed {
    /// The feed of `BridgeLibrarySetup`, the object the app passed, or the empty feed.
    pub(crate) fn new(shown: Option<Arc<BridgeLibrarySetup>>) -> Self {
        Self(shown)
    }

    /// Where the call writes its steps; dropping it, as the call ends,
    /// empties the stream. A setup nobody reads writes nothing.
    pub(crate) fn steps(&self) -> SetupSteps {
        SetupSteps {
            #[cfg(test)]
            written: self.0.as_ref().map(|setup| setup.written.clone()).unwrap_or_default(),
            shown: self.0.as_ref().map(|setup| (setup.steps.writer(), setup.states.writer())),
        }
    }
}

/// A setup call's writing of its stream.
pub(crate) struct SetupSteps {
    /// The shown setup's stream and where the call says where it stands.
    shown: Option<(ProgressWriter<BridgeFastValue>, SetupStateWriter<BridgeBootstrapState>)>,
    #[cfg(test)]
    written: Arc<Mutex<Vec<Option<BridgeFastValue>>>>,
}

impl SetupSteps {
    /// The call runs `step`, `done` of its `total` units; a total of 0 has
    /// nothing to count.
    pub(crate) fn step(&self, step: BridgeSetupStep, done: u64, total: u64) {
        self.set(BridgeFastValue::SetupProgress {
            progress: BridgeSetupProgress::new(step, done, total),
        });
    }

    /// The call runs `step`, which has nothing to count.
    pub(crate) fn uncounted(&self, step: BridgeSetupStep) {
        self.step(step, 0, 0);
    }

    /// How far the storage setup a dev reset runs has come, as coven reports
    /// it.
    #[cfg(all(feature = "dev-reset", desktop, unix))]
    pub(crate) fn storage(&self, progress: coven::Progress<coven::StorageSetupStep>) {
        self.set(BridgeFastValue::StorageSetupProgress {
            progress: bae_bridge_shared::BridgeStorageSetupProgress::from_core(progress),
        });
    }

    /// Where a restore, join or reset stands now, and whether its Cancel can
    /// still stop it: a state that changed wakes its subscriptions, and the
    /// counts of the step it runs go to the stream, which holds nothing
    /// between counted steps.
    pub(crate) fn bootstrap(
        &self,
        status: impl Into<bae_app_base::BootstrapStatus>,
        cancellable: bool,
    ) {
        let status = status.into();
        let unanswered = matches!(status, bae_app_base::BootstrapStatus::Unanswered(_));
        let (status, step) = match status {
            bae_app_base::BootstrapStatus::SigningIn { provider } => {
                let provider = BridgeCloudProvider::from_core(provider);
                (BridgeBootstrapStatus::SigningIn { provider }, None)
            }
            bae_app_base::BootstrapStatus::Coven(status)
            | bae_app_base::BootstrapStatus::Unanswered(status) => {
                BridgeBootstrapStatus::from_core(status)
            }
        };
        if let Some((_, states)) = &self.shown {
            states.say(BridgeBootstrapState { status, cancellable, unanswered });
        }
        match step {
            Some(step) => self.set(BridgeFastValue::BootstrapStep { step }),
            None => self.clear(),
        }
    }

    /// [`Self::bootstrap`] for a reset, which can be cancelled only while it
    /// signs in.
    pub(crate) fn reset(&self, status: impl Into<bae_app_base::BootstrapStatus>) {
        let status = status.into();
        let cancellable = bae_app_base::reset_cancellable(&status);
        self.bootstrap(status, cancellable)
    }

    fn set(&self, value: BridgeFastValue) {
        #[cfg(test)]
        self.written.lock().unwrap().push(Some(value.clone()));
        if let Some((steps, _)) = &self.shown {
            steps.set(value);
        }
    }

    /// The stream holds nothing until the next step that counts.
    pub(crate) fn clear(&self) {
        if let Some((steps, _)) = &self.shown {
            steps.clear();
        }
    }
}

#[cfg(test)]
impl Drop for SetupSteps {
    fn drop(&mut self) {
        self.written.lock().unwrap().push(None);
    }
}

#[cfg(test)]
#[path = "setup_tests.rs"]
mod tests;
