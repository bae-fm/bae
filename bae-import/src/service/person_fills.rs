//! The data of the people an import creates (§2.3, "A person's data"):
//! fetched before the import writes anything, and stored by the import's
//! write with the people.

use super::ImportService;

impl ImportService {
    /// What the sources give the people `targets`, and the people their
    /// fills name as members or bands that the library lacks, in the
    /// library's languages. A source that can't be reached gives nothing; a
    /// picture that can't be fetched fails the import.
    pub(super) async fn fetch_people_fills(
        &self,
        targets: Vec<bae_records::FillTarget>,
    ) -> Result<bae_records::PeopleFills, crate::ImportError> {
        if targets.is_empty() {
            return Ok(bae_records::PeopleFills::default());
        }
        let fetcher = bae_catalogs::person_fill::PersonFetcher::new(
            self.catalogs.session().await?,
            self.remote_images.clone(),
            self.diagnostics.clone(),
            self.profiles.library_languages().await?,
        );
        Ok(self.records.fetch_people_fills(&fetcher, targets).await?)
    }
}

#[cfg(test)]
#[path = "person_fills_tests.rs"]
pub(crate) mod tests;
