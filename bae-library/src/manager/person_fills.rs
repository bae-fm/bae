//! What a write that creates people, or links a person to a catalog record,
//! fetches for them before it writes (§2.3, "A person's data").

use super::*;
use bae_catalogs::person_fill::PersonFetcher;
use bae_catalogs::providers::CatalogSession;

impl LibraryManager {
    /// Fetch what the people `targets` are filled with, asking the catalogs
    /// through `session` in the library's languages, ready for the write
    /// that creates or links them.
    pub(super) async fn fetch_people_fills(
        &self,
        session: CatalogSession,
        targets: Vec<bae_records::FillTarget>,
    ) -> Result<bae_records::PeopleFillsWrite, LibraryError> {
        let languages = self.profiles.library_languages().await?;
        let fetcher = PersonFetcher::new(
            session,
            self.remote_images.clone(),
            self.diagnostics.clone(),
            languages,
        );
        let fills = self.records.fetch_people_fills(&fetcher, targets).await?;
        Ok(bae_records::PeopleFillsWrite::new(fills, &*self.ids, self.store.now_utc()))
    }

    /// What a write of `credits`, with `picked` and `gone` as the write takes
    /// them, stores for the people it creates, fetched as the library stands
    /// now.
    #[cfg(desktop)]
    pub(super) async fn new_people_fills(
        &self,
        credits: &[DbPerson],
        picked: &[String],
        gone: bae_records::GonePicked,
    ) -> Result<bae_records::PeopleFillsWrite, LibraryError> {
        let targets = self.records.new_people_to_fill(credits, picked, gone).await?;
        if targets.is_empty() {
            return Ok(bae_records::PeopleFillsWrite::default());
        }
        let session = self.catalogs.session().await?;
        self.fetch_people_fills(session, targets).await
    }
}

/// What a write's people are filled with could not be had: one person's
/// sources could not give it, or the library could not say who the write
/// creates.
impl From<bae_records::FillFetchError> for LibraryError {
    fn from(error: bae_records::FillFetchError) -> Self {
        match error {
            bae_records::FillFetchError::Person(failed) => Self::PersonLookup(failed),
            bae_records::FillFetchError::Library(error) => error.into(),
        }
    }
}
