//! The covers a pick tries, one after the other until one gives a picture
//! (`bae_catalogs::source_release::pick_covers`): what a person's pick and a
//! run's both fetch their cover with.

use super::*;
use bae_catalogs::catalog::Catalog;
use bae_catalogs::rate_limiter::CallClass;
use bae_catalogs::remote_image::{CoverEntry, RemoteCover, RemoteImage};
use bae_catalogs::CatalogError;

/// Why a list of covers gave no picture: the catalog whose entry failed, and
/// how.
pub(super) struct CoverListFailure {
    pub(super) catalog: Catalog,
    pub(super) error: crate::ImportError,
}

/// What one entry of the list gave.
enum Tried {
    Picture(RemoteCover, RemoteImage),
    /// No picture is there, discogs.com has no such page, or it can't be asked
    /// for one.
    NoPicture,
    /// The request for what discogs.com lists failed, so the next entry is
    /// tried, and the list fails with this where none gives a picture.
    ListFailed(crate::ImportError),
}

impl ImportServiceHandle {
    /// The first of `covers` that gives a picture, with its bytes, or `None`
    /// where no entry has one. Each entry is told to `steps` as it is tried,
    /// and a request to discogs.com is admitted as `class`. A picture that
    /// fails to download ends the list with its failure.
    pub(super) async fn first_picture(
        &self,
        covers: &[CoverEntry],
        steps: &crate::CatalogApplySteps,
        class: CallClass,
    ) -> Result<Option<(RemoteCover, RemoteImage)>, CoverListFailure> {
        let mut unlisted = None;
        for entry in covers {
            let catalog = entry.catalog();
            let step = crate::CatalogApplyStep::FetchingCover(catalog);
            let tried = self
                .release_reads
                .during(steps, step, self.try_cover(entry, class))
                .await
                .map_err(|error| CoverListFailure { catalog, error })?;
            match tried {
                Tried::Picture(cover, image) => return Ok(Some((cover, image))),
                Tried::NoPicture => {}
                Tried::ListFailed(error) => unlisted = Some(CoverListFailure { catalog, error }),
            }
        }
        unlisted.map_or(Ok(None), Err)
    }

    /// Try one entry: the picture at its address, or, for the pictures of a
    /// Discogs page read from a source with none, the first of those
    /// discogs.com lists.
    async fn try_cover(
        &self,
        entry: &CoverEntry,
        class: CallClass,
    ) -> Result<Tried, crate::ImportError> {
        let listed;
        let pictures = match entry {
            CoverEntry::Picture(cover) => std::slice::from_ref(cover),
            CoverEntry::UnlistedDiscogs(page) => {
                let session = self.services.catalogs.session().await?;
                match session.discogs_pictures(page, class).await {
                    Ok(pictures) => {
                        listed = pictures;
                        &listed
                    }
                    Err(CatalogError::DiscogsNotConfigured) => {
                        debug!("no Discogs key, so discogs.com is not asked about {page:?}");
                        return Ok(Tried::NoPicture);
                    }
                    // The page was read from our mirror, and discogs.com has
                    // deleted or merged it since: it lists no picture.
                    Err(error) if error.is_absent() => {
                        debug!("discogs.com has no page {page:?}");
                        return Ok(Tried::NoPicture);
                    }
                    Err(error) => {
                        tracing::warn!(?page, %error, "Discogs did not list a page's pictures");
                        return Ok(Tried::ListFailed(error.into()));
                    }
                }
            }
        };
        for cover in pictures {
            if let Some(image) = self.services.remote_images.fetch(&cover.image.url).await? {
                return Ok(Tried::Picture(cover.clone(), image));
            }
        }
        Ok(Tried::NoPicture)
    }
}
