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
pub mod reads;
mod screens;
mod subscriptions;
mod types;

pub use app_services::PeopleServices;
use app_services::*;
pub use lists::{
    BridgePeopleList, BridgePeopleListCount, BridgePeopleListRows, BridgePeoplePagedList,
};
pub use screens::*;
pub use types::*;

#[derive(uniffi::Object)]
pub struct BridgePeople {
    services: Arc<PeopleServices>,
    runtime: OperationRuntime,
}

impl PeopleServices {
    /// Make an interface handle on this library's people services.
    pub fn bridge_handle(self: &Arc<Self>, runtime: OperationRuntime) -> Arc<BridgePeople> {
        Arc::new(BridgePeople { services: self.clone(), runtime })
    }
}
