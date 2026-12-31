//! The covers a pick tries, one after the other until one gives a picture
//! (`bae_catalogs::source_release::pick_covers`): what a person's pick and a
//! run's both fetch their cover with.

use super::*;
use bae_catalogs::catalog::Catalog;
use bae_catalogs::remote_image::{ArchiveCover, RemoteImage};

impl ImportServiceHandle {
    /// The first of `covers` that gives a picture, with that entry and the
    /// picture's bytes, or `None` where no entry has one. Each entry is told
    /// to `steps` as it is tried. A picture that fails to download ends the
    /// list with its failure.
    pub(super) async fn first_picture<'a>(
        &self,
        covers: &'a [ArchiveCover],
        steps: &crate::CatalogApplySteps,
    ) -> Result<Option<(&'a ArchiveCover, RemoteImage)>, crate::ImportError> {
        for cover in covers {
            let step = crate::CatalogApplyStep::FetchingCover(Catalog::MusicBrainz);
            let fetch = async {
                self.services
                    .remote_images
                    .fetch(&cover.image.url)
                    .await
                    .map_err(crate::ImportError::from)
            };
            let image = self.release_reads.during(steps, step, fetch).await?;
            if let Some(image) = image {
                return Ok(Some((cover, image)));
            }
        }
        Ok(None)
    }
}
