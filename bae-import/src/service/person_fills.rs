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
        fetch_people_fills(
            &self.catalogs,
            &self.records,
            &self.profiles,
            &self.remote_images,
            &self.diagnostics,
            targets,
        )
        .await
    }
}

/// What the sources give the people `targets`, and the people their fills
/// name as members or bands that the library lacks, asked through a
/// session of `catalogs` in the library's languages: what a write that
/// creates people stores for them (§2.3, "A person's data"). No targets ask
/// nothing.
pub(crate) async fn fetch_people_fills<E>(
    catalogs: &crate::CatalogSessions,
    records: &bae_records::Records,
    profiles: &bae_members::Profiles,
    remote_images: &bae_local_cache::images::RemoteImageCache,
    diagnostics: &bae_diagnostics::Diagnostics,
    targets: Vec<bae_records::FillTarget>,
) -> Result<bae_records::PeopleFills, E>
where
    E: From<crate::CatalogSessionError>
        + From<bae_store::DbError>
        + From<bae_records::FillFetchError>,
{
    if targets.is_empty() {
        return Ok(bae_records::PeopleFills::default());
    }
    let fetcher = bae_catalogs::person_fill::PersonFetcher::new(
        catalogs.session().await?,
        std::sync::Arc::new(remote_images.clone()),
        diagnostics.clone(),
        profiles.library_languages().await?,
    );
    Ok(records.fetch_people_fills(&fetcher, targets).await?)
}

#[cfg(test)]
#[path = "person_fills_tests.rs"]
pub(crate) mod tests;
