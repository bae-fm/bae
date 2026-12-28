//! That a person's page is open (§2.3, "A person's data"), which the apps say
//! for as long as their page shows.

use std::sync::Arc;

use crate::BridgePeople;

/// A person's page is open while this lives: releasing it says the page closed.
#[derive(uniffi::Object)]
pub struct BridgeOpenPersonPage {
    _open: bae_records::OpenPersonPage,
}

#[uniffi::export]
impl BridgePeople {
    /// The page of the person `person_id` is open until the object this returns
    /// is released. Data the library lacks of them downloads, before anyone
    /// else's, and the page's reads show it as it is saved.
    pub fn open_person_page(&self, person_id: String) -> Arc<BridgeOpenPersonPage> {
        Arc::new(BridgeOpenPersonPage { _open: self.services.open_person_page(&person_id) })
    }
}
