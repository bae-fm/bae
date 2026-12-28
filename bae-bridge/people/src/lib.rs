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
mod person_edits;
mod person_record_link;
pub mod reads;
mod screens;
mod subscriptions;
mod types;

pub use app_services::PeopleServices;
pub(crate) type PersonRecordLinkWaitWatch = bae_bridge_shared::WatchedValues<bool, bool>;
use app_services::*;
pub use lists::{
    BridgePeopleList, BridgePeopleListCount, BridgePeopleListRows, BridgePeoplePagedList,
};
pub use person_record_link::BridgePersonRecordLink;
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
