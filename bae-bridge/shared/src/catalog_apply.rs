//! An apply of a catalog release, an import pick or the release editor's, as
//! the app follows it. The app asks the object that starts the apply for an
//! apply object, the apply writes each network read it waits on to its own
//! row, and the screen reads that row through the same object's
//! `subscribe_catalog_apply_step`.

use std::sync::Arc;

use bae_store::live_query::LiveValues;

use crate::{BridgeCatalogApplyStep, PullRuntime};

/// The app asks for one for each apply it shows, subscribes to its step, then
/// hands it to the apply.
#[derive(uniffi::Object)]
pub struct BridgeCatalogApply {
    id: bae_import::CatalogApplyId,
}

impl BridgeCatalogApply {
    /// The app's object for the apply `id` names.
    pub fn new(id: bae_import::CatalogApplyId) -> Arc<Self> {
        Arc::new(Self { id })
    }

    /// The key of the apply's row.
    pub fn id(&self) -> &bae_import::CatalogApplyId {
        &self.id
    }
}

/// Where core writes an apply's steps: `apply`'s row, or nowhere when the
/// app doesn't show the apply.
pub fn catalog_apply_steps(apply: Option<&BridgeCatalogApply>) -> bae_import::CatalogApplySteps {
    apply.map_or_else(bae_import::CatalogApplySteps::unread, |apply| {
        bae_import::CatalogApplySteps::shown(apply.id.clone())
    })
}

/// The network read an apply of a catalog release waits on; `None` while it
/// waits on none.
#[derive(uniffi::Object)]
pub struct CatalogApplyStepSubscription {
    inner: LiveValues<Option<bae_import::CatalogApplyStep>>,
    runtime: PullRuntime,
}

impl CatalogApplyStepSubscription {
    /// The app's pulls of `inner`, which run on `runtime`.
    pub fn new(
        inner: LiveValues<Option<bae_import::CatalogApplyStep>>,
        runtime: PullRuntime,
    ) -> Arc<Self> {
        crate::PulledRead::hand_to_app(&inner, "CatalogApplyStepSubscription");
        Arc::new(Self { inner, runtime })
    }
}

crate::pulled_read_calls! {
    CatalogApplyStepSubscription => Option<BridgeCatalogApplyStep>,
    converted by |step: Option<bae_import::CatalogApplyStep>| {
        step.map(BridgeCatalogApplyStep::from_core)
    }
}
