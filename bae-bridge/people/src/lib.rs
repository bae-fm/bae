//! The apps' interface to person, composer and work pages and artist pickers.

use std::sync::Arc;

use bae_bridge_shared::OperationRuntime;

uniffi::setup_scaffolding!();
coven::records!();

#[macro_use]
extern crate bae_bridge_shared;
#[macro_use]
extern crate bae_mirror;

mod app_services;
mod lists;
mod live_reads;
mod open_person_page;
mod person_edits;
pub mod reads;
mod screens;
mod subscriptions;
mod types;

pub use app_services::PeopleServices;
use app_services::*;
pub use lists::{
    BridgePeopleList, BridgePeopleListCount, BridgePeopleListRows, BridgePeoplePagedList,
};
pub use open_person_page::BridgeOpenPersonPage;
pub use screens::*;
pub use types::*;

#[derive(uniffi::Object)]
pub struct BridgePeople {
    services: Arc<PeopleServices>,
    library: bae_app_base::OpenLibrary,
    runtime: OperationRuntime,
}

impl BridgePeople {
    /// Make the people object for a library on its runtime.
    pub fn new(
        services: Arc<PeopleServices>,
        library: bae_app_base::OpenLibrary,
        runtime: OperationRuntime,
    ) -> Arc<Self> {
        Arc::new(Self { services, library, runtime })
    }
}
