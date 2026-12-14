//! The apps' interface to the settings: this device's preferences and save
//! formats, this person's profile, the library's people and devices, and the
//! settings of the services beside the library.

use std::sync::Arc;

use bae_bridge_shared::OperationRuntime;

uniffi::setup_scaffolding!();
coven::records!();

#[macro_use]
extern crate bae_bridge_shared;
#[macro_use]
extern crate bae_mirror;

mod app_services;
mod membership;
mod personal;
mod preferences;
pub mod reads;
mod screens;
#[cfg(desktop)]
mod services;
mod types;

pub use app_services::{LiveSaveChoice, MetadataSourceSwitchError, SettingsServices};
pub use membership::*;
pub use screens::*;
pub use types::*;

#[derive(uniffi::Object)]
pub struct BridgeSettings {
    services: Arc<SettingsServices>,
    runtime: OperationRuntime,
}

impl SettingsServices {
    /// Make an interface handle on this library's settings.
    pub fn bridge_handle(self: &Arc<Self>, runtime: OperationRuntime) -> Arc<BridgeSettings> {
        Arc::new(BridgeSettings { services: self.clone(), runtime })
    }
}
