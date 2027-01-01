//! Where a setup call stands, as the call says it and its screens pull it.

use std::sync::Arc;

use bae_app_base::CancellationToken;
use bae_store::live_query::ReadDelivery;
use tokio::sync::watch;

use crate::{BridgeError, PulledRead};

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
    pub fn read(&self) -> SetupStates<S> {
        let mut states = self.states.subscribe();
        // So that the first pull answers with the state now.
        states.mark_changed();
        SetupStates { states: tokio::sync::Mutex::new(states), stop: CancellationToken::new() }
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
pub struct SetupStates<S> {
    states: tokio::sync::Mutex<watch::Receiver<Option<S>>>,
    stop: CancellationToken,
}

impl<S: Clone + Send + Sync + 'static> PulledRead for SetupStates<S> {
    type Value = S;

    async fn next(&self) -> Result<S, BridgeError> {
        tokio::select! {
            biased;
            () = self.stop.cancelled() => Err(BridgeError::Cancelled),
            state = async {
                let mut states = self.states.lock().await;
                loop {
                    // Once every writer is gone, nothing more will be said.
                    if states.changed().await.is_err() {
                        return Err(BridgeError::Cancelled);
                    }
                    if let Some(state) = states.borrow_and_update().clone() {
                        return Ok(state);
                    }
                }
            } => state,
        }
    }

    async fn cancel(&self) -> Result<(), BridgeError> {
        self.stop.cancel();
        Ok(())
    }

    /// What a call says, which no live query reads.
    fn delivery(&self) -> Option<&ReadDelivery> {
        None
    }
}
