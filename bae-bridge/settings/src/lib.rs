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
mod feeds;
mod membership;
mod personal;
mod preferences;
pub mod reads;
mod screens;
#[cfg(desktop)]
mod services;
mod types;

pub use app_services::{LiveSaveChoice, MetadataSourceSwitchError, SettingsServices};
pub use feeds::{BeforeResetDeletionChange, BeforeResetDeletionStream};
pub use membership::*;
pub use screens::*;
pub use types::*;

#[derive(uniffi::Object)]
pub struct BridgeSettings {
    services: Arc<SettingsServices>,
    library: bae_app_base::OpenLibrary,
    #[cfg(desktop)]
    servers: Arc<bae_app_desktop::DesktopServices>,
    runtime: OperationRuntime,
}

impl BridgeSettings {
    /// Make the settings object for a library on its runtime.
    pub fn new(
        services: Arc<SettingsServices>,
        library: bae_app_base::OpenLibrary,
        #[cfg(desktop)] servers: Arc<bae_app_desktop::DesktopServices>,
        runtime: OperationRuntime,
    ) -> Arc<Self> {
        Arc::new(Self {
            services,
            library,
            #[cfg(desktop)]
            servers,
            runtime,
        })
    }
}
