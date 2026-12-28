//! The data of the people an import creates (§2.3, "A person's data"):
//! fetched before the import writes anything, and stored by the import's
//! write with the people.

use super::ImportService;
use bae_catalogs::rate_limiter::CallClass;

impl ImportService {
    /// What the sources give the people `targets`, and the people their
    /// fills name as members or bands that the library lacks, in the
    /// library's languages, each source call admitted as `class`. A source
    /// that can't be reached, or a picture that can't be fetched, fails the
    /// import.
    pub(super) async fn fetch_people_fills(
        &self,
        targets: Vec<bae_records::FillTarget>,
        class: CallClass,
    ) -> Result<bae_records::PeopleFills, crate::ImportError> {
        fetch_people_fills(
            &self.catalogs,
            &self.records,
            &self.profiles,
            &self.remote_images,
            &self.diagnostics,
            targets,
            class,
        )
        .await
    }
}

/// What the sources give the people `targets`, and the people their fills
/// name as members or bands that the library lacks, asked through a
/// session of `catalogs` in the library's languages, each source call
/// admitted as `class`: what a write that
/// creates people stores for them (§2.3, "A person's data"). No targets ask
/// nothing.
pub(crate) async fn fetch_people_fills<E>(
    catalogs: &crate::CatalogSessions,
    records: &bae_records::Records,
    profiles: &bae_members::Profiles,
    remote_images: &bae_local_cache::images::RemoteImageCache,
    diagnostics: &bae_diagnostics::Diagnostics,
    targets: Vec<bae_records::FillTarget>,
    class: CallClass,
) -> Result<bae_records::PeopleFills, E>
where
    E: From<crate::CatalogSessionError>
        + From<bae_store::DbError>
        + From<bae_records::FillFetchError>,
{
    if targets.is_empty() {
        return Ok(bae_records::PeopleFills::default());
    }
    Ok(records
        .fetch_people_fills(
            catalogs.session().await?,
            std::sync::Arc::new(remote_images.clone()),
            diagnostics,
            profiles.library_languages().await?,
            targets,
            class,
        )
        .await?)
}

#[cfg(test)]
#[path = "person_fills_tests.rs"]
pub(crate) mod tests;
