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
    /// The desktop's composition root, whose servers the settings screens
    /// set and watch.
    #[cfg(desktop)]
    desktop: bae_app_desktop::DesktopLibrary,
}

impl SettingsServices {
    /// Make an interface handle on this library's settings, over the servers
    /// `desktop` runs.
    #[cfg(desktop)]
    pub fn bridge_handle(
        self: &Arc<Self>,
        runtime: OperationRuntime,
        desktop: &bae_app_desktop::DesktopLibrary,
    ) -> Arc<BridgeSettings> {
        Arc::new(BridgeSettings { services: self.clone(), runtime, desktop: desktop.clone() })
    }

    /// Make an interface handle on this library's settings. A phone's
    /// composition root is the open library, which runs no servers.
    #[cfg(not(desktop))]
    pub fn bridge_handle(
        self: &Arc<Self>,
        runtime: OperationRuntime,
        _phone: &bae_app_base::OpenLibrary,
    ) -> Arc<BridgeSettings> {
        Arc::new(BridgeSettings { services: self.clone(), runtime })
    }
}
