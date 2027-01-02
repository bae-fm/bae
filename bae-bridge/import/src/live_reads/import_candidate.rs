//! The import pane's live read of where one candidate stands, which tells the
//! identification queue which candidate the pane shows.

use bae_bridge_shared::live_reads::LiveDetail;
use bae_import::identification::ShownCandidate;
use bae_import::{CandidateKey, ImportCandidateHead, ImportError};
use bae_store::live_query::LiveQueryError;

/// The import pane's head of a candidate read live, by key. While it is set to a
/// candidate, the identification queue starts that candidate's job ahead of
/// every other; set to another, or ended, it no longer does.
pub struct LiveImportCandidate {
    read: LiveDetail<ImportCandidateHead, CandidateKey, ImportError>,
    /// Gone once the read is cancelled, which says the pane shows nothing.
    #[expect(
        clippy::read_kept_state,
        reason = "kept finding: keeps the candidate the pane shows in a Mutex beside its live query"
    )]
    shown: std::sync::Mutex<Option<ShownCandidate>>,
}

impl LiveImportCandidate {
    pub(crate) fn new(
        read: LiveDetail<ImportCandidateHead, CandidateKey, ImportError>,
        shown: ShownCandidate,
    ) -> Self {
        Self { read, shown: std::sync::Mutex::new(Some(shown)) }
    }

    /// Read `key` from now on, telling the queue before any value for it is
    /// delivered, and return the revision each read for it carries.
    pub fn set(&self, key: Option<CandidateKey>) -> Result<u64, LiveQueryError<ImportError>> {
        if let Some(shown) =
            self.shown.lock().expect("import candidate shown mutex poisoned").as_mut()
        {
            #[expect(
                clippy::read_kept_state,
                reason = "kept finding: tells the identification queue, which keeps the candidates the panes show in memory"
            )]
            shown.show(key.clone());
        }
        self.read.set(key)
    }

    /// The next value for the key last set, or the end of the read.
    pub async fn next(
        &self,
    ) -> Result<
        bae_bridge_shared::live_reads::DetailSnapshot<ImportCandidateHead, CandidateKey>,
        LiveQueryError<ImportError>,
    > {
        self.read.next().await
    }

    /// The read's share of its store's count.
    pub fn delivery(&self) -> &bae_store::live_query::ReadDelivery {
        self.read.delivery()
    }

    /// Tell the queue the pane shows nothing, then stop reading as
    /// [`LiveRead::cancel`](bae_store::live_query::LiveRead::cancel) does.
    pub async fn cancel(&self) {
        self.shown.lock().expect("import candidate shown mutex poisoned").take();
        self.read.cancel().await;
    }
}
