//! An apply of a catalog release, an import pick or the release editor's, as
//! the app follows it. An area's object makes the apply with a new id, the
//! apply writes each network read it waits on to its row under that id, and
//! the screen reads that row through the apply's subscription.

use std::sync::Arc;

use bae_app_base::OpenLibrary;
use bae_store::live_query::LiveValues;

use crate::{BridgeCatalogApplyStep, OperationRuntime};

/// The app asks for one for each apply it shows, subscribes to its step with
/// [`Self::subscribe_step`], then hands it to the apply.
#[derive(uniffi::Object)]
pub struct BridgeCatalogApply {
    /// The id of the apply's row.
    id: bae_import::CatalogApplyId,
    /// Where the apply writes its steps: the row `id` names.
    steps: bae_import::CatalogApplySteps,
    library: OpenLibrary,
    /// Where the subscription's pulls run.
    runtime: OperationRuntime,
}

impl BridgeCatalogApply {
    /// A new apply over `library`, its subscription pulled on `runtime`.
    pub fn new(library: OpenLibrary, runtime: OperationRuntime) -> Arc<Self> {
        let id = library.import().new_catalog_apply_id();
        let steps = library.import().catalog_apply_steps(id.clone());
        Arc::new(Self { id, steps, library, runtime })
    }
}

#[uniffi::export]
impl BridgeCatalogApply {
    /// The network read the apply waits on, now and as it changes; `None`
    /// before it starts one, between reads, and once it ends.
    pub fn subscribe_step(&self) -> Arc<CatalogApplyStepSubscription> {
        Arc::new(CatalogApplyStepSubscription {
            inner: self.library.import().subscribe_catalog_apply_step(&self.id),
            runtime: self.runtime.clone(),
        })
    }
}

/// Where core writes an apply's steps: `apply`'s row, or nowhere when the
/// app doesn't show the apply.
pub fn catalog_apply_steps(apply: Option<&BridgeCatalogApply>) -> bae_import::CatalogApplySteps {
    apply.map_or_else(bae_import::CatalogApplySteps::unread, |apply| apply.steps.clone())
}

/// The network read an apply of a catalog release waits on; `None` while it
/// waits on none. Only [`BridgeCatalogApply::subscribe_step`] makes one.
#[derive(uniffi::Object)]
pub struct CatalogApplyStepSubscription {
    inner: LiveValues<Option<bae_import::CatalogApplyStep>>,
    runtime: OperationRuntime,
}

crate::pulled_read_calls! {
    CatalogApplyStepSubscription => Option<BridgeCatalogApplyStep>,
    converted by |step: Option<bae_import::CatalogApplyStep>| {
        step.map(BridgeCatalogApplyStep::from_core)
    }
}
