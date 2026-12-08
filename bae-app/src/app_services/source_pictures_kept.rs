//! Whether a picture kept for a person copies each source picture the
//! sources show: the library answers for the addresses the sources gave, and
//! the read moves to the new addresses as the sources answer.

use bae_catalogs::person_sources::SourcesSnapshot;
use bae_store::live_query::{CancellableLiveQuery, LiveQueryError};

use super::answer_watch::LibraryRead;
use super::person_source_menus::SourcePictureSections;

/// For each address asked, whether a picture kept for the person copies the
/// source picture at it.
pub(super) type KeptFlags = Vec<(String, bool)>;

/// The library read of the kept flags, asked for the addresses of the pictures
/// the sources show.
pub(super) struct KeptFollower {
    query: CancellableLiveQuery<Vec<String>, KeptFlags>,
    asked: Vec<String>,
}

impl KeptFollower {
    /// `query`, which starts asking for no address.
    pub(super) fn new(query: CancellableLiveQuery<Vec<String>, KeptFlags>) -> Self {
        Self { query, asked: Vec::new() }
    }
}

impl LibraryRead<SourcesSnapshot, KeptFlags> for KeptFollower {
    fn next(
        &mut self,
    ) -> std::pin::Pin<
        Box<dyn std::future::Future<Output = Result<KeptFlags, LiveQueryError>> + Send + '_>,
    > {
        Box::pin(async move {
            loop {
                let event = self.query.next().await?;
                // An answer for addresses the sources have since replaced is
                // not the answer to give.
                if event.request == self.asked {
                    return event.result.map_err(LiveQueryError::Query);
                }
            }
        })
    }

    fn retarget(&mut self, snapshot: &SourcesSnapshot) -> Result<bool, LiveQueryError> {
        let addresses = SourcePictureSections::addresses(snapshot);
        if addresses == self.asked {
            return Ok(false);
        }
        self.query.set(addresses.clone())?;
        self.asked = addresses;
        Ok(true)
    }
}
