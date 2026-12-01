//! The covers the picker offers a candidate or a library release, and the
//! provider images it draws them from. The handle fetches what the catalogs
//! offer a candidate or a library release and stores it in the cover
//! tables, which `ImportTables::subscribe_cover_gallery` follows for a
//! candidate and a release's gallery follows for a release.

use super::*;
use bae_catalogs::catalog::LookupCatalog;
use bae_catalogs::rate_limiter::CallClass;
use bae_catalogs::remote_image::RemoteCover;

impl ImportServiceHandle {
    /// Bytes of provider art for a slot `pixels` wide on its longer side: the
    /// smallest copy the catalog serves that fills it, or the original when
    /// none does or `pixels` is `None`. The slot names its size and never a
    /// copy, so a large slot cannot be drawn from a thumbnail. Candidate
    /// preparation persists selected bytes independently; this session cache
    /// only avoids repeated transport within the process.
    ///
    /// `None` when the source serves no image at that address — an offered
    /// cover the archive turns out not to hold. The slot then renders as having
    /// no image, which is what it has, rather than as a failed load.
    pub async fn fetch_remote_image_bytes(
        &self,
        image: bae_catalogs::remote_image::RemoteImageSet,
        pixels: Option<u32>,
    ) -> Result<Option<bae_catalogs::remote_image::RemoteImage>, crate::ImportError> {
        Ok(self.services.remote_images.fetch(image.url_covering(pixels)).await?)
    }

    /// Fetch what the catalogs of the candidate's link offer its picker and
    /// store it in place of the last fetch's, beside the link the handle
    /// fetched them for. A fetch that fails stores nothing, so the picker
    /// keeps showing the covers it had.
    pub async fn refresh_candidate_covers(
        &self,
        key: &crate::CandidateKey,
    ) -> Result<(), crate::ImportError> {
        let candidate = self.require_release_candidate(key).await?;
        let hash = candidate.files.content_hash();
        // The handle reads the link before it fetches the covers for it, so a
        // link that changes during the fetch leaves the stored covers under
        // the old link, where the picker of the new one does not show them.
        let link = self.services.tables.candidate_cover_link(&hash).await?;
        let covers = self.candidate_covers(key, &hash).await?;
        self.services.tables.replace_candidate_covers(&hash, link, covers).await?;
        Ok(())
    }

    /// Fetch what the catalogs offer the library release's picker and store
    /// it in place of the last fetch's, keeping the lists of the 100 releases
    /// opened last. A fetch that fails stores nothing, so the picker keeps
    /// showing the covers it had.
    pub async fn refresh_release_covers(&self, release_id: &str) -> Result<(), crate::ImportError> {
        // Every opening of a picker or lightbox refreshes, so the opening is
        // recorded first: a fetch that fails still opened the release.
        self.services.records.mark_release_covers_opened(release_id).await?;
        let covers = self.release_covers(release_id).await?;
        self.services.records.replace_release_covers(release_id, covers).await?;
        Ok(())
    }

    /// The live read of the covers a candidate's picker shows; see
    /// `ImportTables::subscribe_cover_gallery`.
    pub fn subscribe_cover_gallery(
        &self,
        initial: Option<crate::CoverGalleryRequest>,
    ) -> coven::ReconfigurableLiveQuery<
        Option<crate::CoverGalleryRequest>,
        Option<crate::CoverGallery>,
        bae_store::DbError,
    > {
        self.services.tables.subscribe_cover_gallery(initial)
    }

    /// The covers that the catalogs of the candidate's link offer, or `None`
    /// when the candidate links to none. The catalogs can offer a linked
    /// candidate no cover.
    async fn candidate_covers(
        &self,
        key: &crate::CandidateKey,
        content_hash: &str,
    ) -> Result<Option<Vec<RemoteCover>>, crate::ImportError> {
        let state = self.services.tables.load_import_candidate_state(content_hash).await?;
        let link = match state.and_then(|state| state.release_link) {
            None => return Ok(None),
            // An album's artwork is what each catalog shows for the album.
            Some(crate::ReleaseLink::Album(album)) => {
                return Ok(Some(self.records_gallery(&album.records()).await?));
            }
            Some(crate::ReleaseLink::Pressing(pressing)) => pressing,
        };
        let claimed: Vec<_> = link.claimed().collect();
        let claimed_releases = self
            .services
            .tables
            .load_source_releases(&claimed)
            .await?
            .into_iter()
            .zip(claimed)
            .map(|(read, claimed)| {
                read.ok_or_else(|| crate::ImportError::Internal {
                    detail: format!(
                        "{key} names {} release {} that is not stored",
                        claimed.catalog().as_str(),
                        claimed.key()
                    ),
                })
            })
            .collect::<Result<Vec<_>, _>>()?;
        let (primary, partners) =
            claimed_releases.split_first().expect("a pick claims at least its primary");
        Ok(Some(self.services.catalogs.musicbrainz().pick_gallery_covers(primary, partners).await?))
    }

    /// The covers that the catalogs named in the release's records offer, or
    /// `None` when the release has no records. The catalogs can offer a
    /// linked release no cover.
    async fn release_covers(
        &self,
        release_id: &str,
    ) -> Result<Option<Vec<RemoteCover>>, crate::ImportError> {
        let records = self.services.records.get_release_records(release_id).await?;

        if records.is_empty() {
            return Ok(None);
        }
        Ok(Some(self.records_gallery(&records).await?))
    }

    /// Every image the lookup catalogs among `records` show for what each
    /// record names, each once, in the records' order.
    async fn records_gallery(
        &self,
        records: &[bae_catalogs::records::ReleaseRecord],
    ) -> Result<Vec<bae_catalogs::remote_image::RemoteCover>, crate::ImportError> {
        let mut covers = Vec::new();
        for record in records {
            use bae_catalogs::records::ReleaseRecord;
            let Some(catalog) = record.catalog().lookup() else {
                continue;
            };
            let gallery = match (record, catalog) {
                (ReleaseRecord::Pressing { release, album, .. }, LookupCatalog::MusicBrainz) => {
                    self.services
                        .catalogs
                        .musicbrainz()
                        .musicbrainz_gallery(
                            release.key(),
                            album.as_ref().map(bae_catalogs::records::MetadataRef::key),
                        )
                        .await?
                }
                (ReleaseRecord::Pressing { release, .. }, LookupCatalog::Discogs) => {
                    self.services
                        .catalogs
                        .session()
                        .await?
                        .release_covers(release.key(), CallClass::AWAITED)
                        .await?
                }
                (ReleaseRecord::Album { album }, LookupCatalog::MusicBrainz) => {
                    self.services
                        .catalogs
                        .musicbrainz()
                        .musicbrainz_group_gallery(album.key())
                        .await?
                }
                (ReleaseRecord::Album { album }, LookupCatalog::Discogs) => {
                    self.services
                        .catalogs
                        .session()
                        .await?
                        .master_covers(album.key(), CallClass::AWAITED)
                        .await?
                }
            };
            for cover in gallery {
                bae_catalogs::remote_image::push_unique_cover(&mut covers, cover);
            }
        }
        Ok(covers)
    }
}

#[cfg(test)]
#[path = "covers_tests.rs"]
mod tests;
