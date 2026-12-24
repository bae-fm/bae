//! The pull objects Mac import's screens follow: the reads a screen follows
//! whole here, and the reads whose request a screen changes on the same live
//! query, and the streams, in the submodules.

use bae_bridge_shared::{BridgeError, PulledRead};
use bae_store::live_query::LiveValues;

mod cover_gallery;
mod detail;
mod folder_images;
mod import_list;
mod lists;
mod streams;

pub use cover_gallery::*;
pub use detail::*;
pub use folder_images::*;
pub use import_list::*;
pub use lists::*;
pub use streams::*;

impl PulledRead for crate::live_reads::LiveImportCandidate {
    type Value = bae_bridge_shared::live_reads::DetailSnapshot<
        bae_import::ImportCandidateHead,
        bae_import::CandidateKey,
    >;

    async fn next(&self) -> Result<Self::Value, BridgeError> {
        crate::live_reads::LiveImportCandidate::next(self).await.map_err(BridgeError::from)
    }

    async fn cancel(&self) -> Result<(), BridgeError> {
        crate::live_reads::LiveImportCandidate::cancel(self).await;
        Ok(())
    }

    fn delivery(&self) -> Option<&bae_store::live_query::ReadDelivery> {
        Some(crate::live_reads::LiveImportCandidate::delivery(self))
    }
}

pulled_read! {
    /// How far the identifications and imports in flight have got.
    ImportCountsSubscription:
        LiveValues<crate::types::BridgeImportCounts> => crate::types::BridgeImportCounts,
    converted by std::convert::identity,
    built by import_counts
}

pulled_read! {
    /// The identify state one candidate's pane shows.
    CandidateRuntimeSubscription:
        LiveValues<bae_import::CandidateRuntimeView>
            => crate::types::BridgeCandidateRuntimeSnapshot,
    // The read passes a closure, not the function's path, because the
    // ownership check follows the closure into the functions it calls and
    // checks the conversion as read code.
    converted by |view: bae_import::CandidateRuntimeView| {
        crate::types::BridgeCandidateRuntimeSnapshot::from_core(view)
    },
    built by candidate_runtime
}

pulled_read! {
    /// The head of the search one candidate holds: its typed search while it
    /// holds one, and the clues the form suggests.
    CandidateSearchHeadSubscription:
        LiveValues<bae_import::SearchHead> => crate::types::BridgeSearchHead,
    converted by |head: bae_import::SearchHead| crate::types::BridgeSearchHead::from_core(head),
    built by candidate_search_head
}

pulled_read! {
    /// Each source's part of the typed search one candidate holds.
    CandidateSearchSourcesSubscription:
        LiveValues<Vec<(bae_catalogs::catalog::LookupCatalog, crate::reads::typed_search::SourceLine)>>
            => crate::types::BridgeSearchSources,
    converted by |sources: Vec<(bae_catalogs::catalog::LookupCatalog, crate::reads::typed_search::SourceLine)>| {
        crate::types::BridgeSearchSources::from_core(sources)
    },
    built by candidate_search_sources
}

pulled_read! {
    /// The match cards of the typed search one candidate holds.
    CandidateSearchCardsSubscription:
        LiveValues<Vec<bae_identify::release_group::ReleaseGroup>>
            => crate::types::BridgeSearchCards,
    converted by |groups: Vec<bae_identify::release_group::ReleaseGroup>| {
        crate::types::BridgeSearchCards::from_core(groups)
    },
    built by candidate_search_cards
}

pulled_read! {
    /// The match cards of the identify state one candidate's pane shows.
    CandidateCardsSubscription:
        LiveValues<bae_identify::MatchCards> => crate::types::BridgeCandidateCards,
    converted by |cards: bae_identify::MatchCards| {
        crate::types::BridgeCandidateCards::from_core(cards)
    },
    built by candidate_cards
}

pulled_read! {
    /// Where each watched folder's scan stands, with an alert for each
    /// problem not among the alerts the app raised. The subscription keeps
    /// one live query while it is open, and the app sets the alerts it
    /// raised on it as it raises them; it starts with none.
    FolderScansSubscription:
        crate::live_reads::LiveFolderScans => crate::types::BridgeFolderScans,
    converted by std::convert::identity,
    built by folder_scans
}

#[uniffi::export]
impl FolderScansSubscription {
    /// Read with `raised` as every alert the app raised from now on: the
    /// folder scans list no alert for a problem among them.
    pub fn set_raised(
        &self,
        raised: Vec<crate::types::BridgeFolderScanAlert>,
    ) -> Result<(), bae_bridge_shared::BridgeError> {
        let raised = raised
            .into_iter()
            .map(crate::reads::folder_scans::RaisedScanAlert::of)
            .collect::<Result<crate::reads::folder_scans::RaisedScanAlerts, _>>()?;
        self.inner.set(raised).map(|_revision| ()).map_err(bae_bridge_shared::BridgeError::from)
    }
}

pulled_read! {
    /// The folders being scanned, each with how many folders its scan has
    /// stored.
    ScanningFoldersSubscription:
        LiveValues<Vec<crate::types::BridgeScanningFolder>>
            => Vec<crate::types::BridgeScanningFolder>,
    converted by std::convert::identity,
    built by scanning_folders
}
