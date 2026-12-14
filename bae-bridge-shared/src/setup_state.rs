//! Where a setup call stands, as the call says it and its screens pull it.

use std::sync::Arc;

use bae_app_base::CancellationToken;
use tokio::sync::watch;

use crate::WatchedValues;

/// Where a call stands, as it says it and its screens pull it: `None` until
/// the call says.
pub struct SetupStateWatch<S> {
    states: Arc<watch::Sender<Option<S>>>,
}

impl<S> Default for SetupStateWatch<S> {
    fn default() -> Self {
        Self { states: Arc::new(watch::channel(None).0) }
    }
}

impl<S> SetupStateWatch<S> {
    /// A read answering with the latest state once the call has said one,
    /// then each change.
    pub fn read(&self) -> SetupStates<S>
    where
        S: Clone + Send + Sync + 'static,
    {
        WatchedValues::new(self.states.subscribe(), CancellationToken::new(), Option::clone)
    }

    /// The states themselves, which a test watches for a change.
    #[cfg(any(test, feature = "test-utils"))]
    pub fn changes(&self) -> watch::Receiver<Option<S>> {
        self.states.subscribe()
    }

    /// Where one call says where it stands.
    pub fn writer(&self) -> SetupStateWriter<S> {
        SetupStateWriter { states: self.states.clone() }
    }
}

/// One call's saying where it stands.
pub struct SetupStateWriter<S> {
    states: Arc<watch::Sender<Option<S>>>,
}

impl<S: PartialEq> SetupStateWriter<S> {
    /// The call stands at `state`; a state that changed wakes the
    /// subscriptions, one that didn't wakes nothing.
    pub fn say(&self, state: S) {
        self.states.send_if_modified(|current| {
            let changed = current.as_ref() != Some(&state);
            if changed {
                *current = Some(state);
            }
            changed
        });
    }
}

/// The states one subscription pulls: none until the call says one.
pub type SetupStates<S> = WatchedValues<Option<S>, S>;
