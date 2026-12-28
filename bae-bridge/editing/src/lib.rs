//! The apps' interface to release editing: the form a release editor holds,
//! the live reads of the editor's parts, and the calls that open the form,
//! change it from a source and save it.

#[cfg(desktop)]
use std::sync::Arc;

#[cfg(desktop)]
use bae_app_base::OpenLibrary;
#[cfg(desktop)]
use bae_bridge_shared::OperationRuntime;

uniffi::setup_scaffolding!();

#[cfg(desktop)]
#[macro_use]
extern crate bae_bridge_shared;
#[cfg(desktop)]
#[macro_use]
extern crate bae_mirror;

#[cfg(desktop)]
mod calls;
#[cfg(desktop)]
mod feeds;
#[cfg(desktop)]
mod form;
#[cfg(desktop)]
mod screens;
#[cfg(desktop)]
mod subscriptions;
#[cfg(desktop)]
mod types;

#[cfg(desktop)]
pub use feeds::{ReleaseSaveShareChange, ReleaseSaveShareStream};
#[cfg(desktop)]
pub use form::BridgeReleaseEditForm;
#[cfg(desktop)]
pub use screens::*;
#[cfg(desktop)]
pub use types::*;

/// The apps' release editing calls for one open library.
#[cfg(desktop)]
#[derive(uniffi::Object)]
pub struct BridgeEditing {
    library: OpenLibrary,
    runtime: OperationRuntime,
}

#[cfg(desktop)]
impl BridgeEditing {
    /// Make the editing object for a library on its runtime.
    pub fn new(library: OpenLibrary, runtime: OperationRuntime) -> Arc<Self> {
        Arc::new(Self { library, runtime })
    }
}

#[cfg(all(test, desktop))]
mod tests;
