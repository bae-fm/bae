//! The covers the picker offers a candidate or a library release, and the
//! provider images it draws them from. The handle fetches what the catalogs
//! offer a candidate or a library release and stores it in the cover
//! tables, which the apps' cover pickers and galleries read.

use super::*;
use bae_catalogs::catalog::LookupCatalog;
use bae_catalogs::musicbrainz::DiscogsPage;
use bae_catalogs::rate_limiter::CallClass;
use bae_catalogs::remote_image::RemoteCover;
use bae_catalogs::sources::CatalogService;
use bae_catalogs::CatalogError;
use bae_types::picture_slot::PictureSlot;

impl ImportServiceHandle {
    /// Bytes of provider art for `slot`: the smallest copy the catalog serves
    /// that fills it, or the original when none does or `slot` is `None`.
    /// When the slot crops and that copy's shorter side does not cover it,
    /// the copy or original whose longer side covers the shorter. The slot
    /// names its size and fit and never a copy, so a large slot cannot be drawn from a thumbnail. Candidate
    /// preparation persists selected bytes independently; this session cache
    /// only avoids repeated transport within the process.
    ///
    /// `None` when the source serves no image at that address — an offered
    /// cover the archive turns out not to hold. The slot then renders as having
    /// no image, which is what it has, rather than as a failed load.
    pub async fn fetch_remote_image_bytes(
        &self,
        image: bae_catalogs::remote_image::RemoteImageSet,
        slot: Option<PictureSlot>,
    ) -> Result<Option<bae_catalogs::remote_image::RemoteImage>, crate::ImportError> {
        let images = &self.services.remote_images;
        let Some(slot) = slot else {
            return Ok(images.fetch(&image.url).await?);
        };
        let Some(copy) = image.copy_covering(slot.pixels) else {
            return Ok(images.fetch(&image.url).await?);
        };
        let Some(fetched) = images.fetch(&copy.url).await? else {
            return Ok(None);
        };
        let (width, height) =
            bae_util::stored_image::dimensions(&fetched.bytes).map_err(|reason| {
                bae_catalogs::remote_image::RemoteImageError::at(
                    &copy.url,
                    bae_catalogs::remote_image::RemoteImageFailure::Unusable {
                        detail: format!("reading the size of {}: {reason}", copy.url),
                    },
                )
            })?;
        match slot.longer_copy_edge(copy.max_edge, width, height) {
            Some(longer) => Ok(images.fetch(image.url_covering(longer)).await?),
            None => Ok(Some(fetched)),
        }
    }

    /// The share of the download that
    /// [`fetch_remote_image_bytes`](Self::fetch_remote_image_bytes) starts
    /// with for a slot of `pixels`, as it moves.
    pub fn watch_remote_image_read(
        &self,
        image: &bae_catalogs::remote_image::RemoteImageSet,
        pixels: u32,
    ) -> bae_util::running_shares::ShareWatch<String> {
        self.services.remote_images.watch_download(image.url_covering(pixels))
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
        let fetched = match self.services.tables.candidate_cover_link(&hash).await? {
            Some(snapshot) => {
                let covers = self.candidate_covers(key, &snapshot.release).await?;
                Some((snapshot, covers))
            }
            None => None,
        };
        self.services.tables.replace_candidate_covers(&hash, fetched).await?;
        Ok(())
    }

    /// Fetch what the catalogs offer the library release's picker and store
    /// it in place of the last fetch's, keeping the lists of the 100 releases
    /// opened last. A fetch that fails stores nothing, so the picker keeps
    /// showing the covers it had.
    pub async fn refresh_release_covers(&self, release_id: &str) -> Result<(), crate::ImportError> {
        // Every opening of a picker or lightbox refreshes, so the opening is
        // recorded first: a fetch that fails still opened the release.
        self.services.cover_lists.mark_opened(release_id).await?;
        let covers = self.release_covers(release_id).await?;
        self.services.cover_lists.replace(release_id, covers).await?;
        Ok(())
    }

    /// The covers the catalogs offer for the candidate's captured link. A
    /// claimed Discogs release or master read from a source with no pictures is
    /// asked of discogs.com.
    async fn candidate_covers(
        &self,
        key: &crate::CandidateKey,
        link: &crate::ReleaseLink,
    ) -> Result<Vec<RemoteCover>, crate::ImportError> {
        let pressing = match link {
            crate::ReleaseLink::Album(album) => {
                return self.records_gallery(&album.records()).await
            }
            crate::ReleaseLink::Pressing(pressing) => pressing,
        };
        let claimed: Vec<_> = pressing.claimed().collect();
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
        let mut covers =
            self.services.catalogs.musicbrainz().pick_gallery_covers(primary, partners).await?;
        let mut discogs_unasked = false;
        for page in bae_catalogs::source_release::unlisted_discogs_pages(primary, partners) {
            let session = self.services.catalogs.session().await?;
            match session.discogs_pictures(&page, CallClass::AWAITED).await {
                Ok(pictures) => {
                    for cover in pictures {
                        bae_catalogs::remote_image::push_unique_cover(&mut covers, cover);
                    }
                }
                Err(CatalogError::DiscogsNotConfigured) => {
                    debug!("no Discogs key, so the pictures of {page:?} are not asked of Discogs");
                    discogs_unasked = true;
                }
                // discogs.com has deleted or merged the page our mirror has:
                // it lists no picture.
                Err(error) if error.is_absent() => debug!("discogs.com has no page {page:?}"),
                Err(error) => return Err(error.into()),
            }
        }
        self.require_discogs_key(discogs_unasked, &covers).await?;
        Ok(covers)
    }

    /// Fail a picker's lookup for the missing Discogs key where `unasked` says
    /// discogs.com could not be asked for want of one, it is switched on, and
    /// no other picture is offered. Switched off, it is not asked and nothing
    /// is missing.
    async fn require_discogs_key(
        &self,
        unasked: bool,
        covers: &[RemoteCover],
    ) -> Result<(), crate::ImportError> {
        if !unasked || !covers.is_empty() {
            return Ok(());
        }
        let preferences = bae_preferences::preferences(&self.services.store).await?;
        let switched_on = preferences.identification.catalogs.is_on(
            self.services.catalogs.build_sources(),
            LookupCatalog::Discogs,
            CatalogService::Official,
        );
        if switched_on {
            return Err(CatalogError::DiscogsNotConfigured.into());
        }
        Ok(())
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
    /// record names, each once, in the records' order. Without a Discogs key
    /// discogs.com is not asked, and the lookup fails for the missing key only
    /// when it is switched on and no other record gives an image.
    async fn records_gallery(
        &self,
        records: &[bae_catalogs::records::ReleaseRecord],
    ) -> Result<Vec<bae_catalogs::remote_image::RemoteCover>, crate::ImportError> {
        let mut covers = Vec::new();
        let mut discogs_unasked = false;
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
                        .await
                }
                (ReleaseRecord::Pressing { release, .. }, LookupCatalog::Discogs) => {
                    let session = self.services.catalogs.session().await?;
                    session.release_covers(release.key(), CallClass::AWAITED).await
                }
                (ReleaseRecord::Album { album }, LookupCatalog::MusicBrainz) => {
                    self.services
                        .catalogs
                        .musicbrainz()
                        .musicbrainz_group_gallery(album.key())
                        .await
                }
                (ReleaseRecord::Album { album }, LookupCatalog::Discogs) => {
                    let session = self.services.catalogs.session().await?;
                    let page = DiscogsPage::Master(album.key().to_string());
                    session.discogs_pictures(&page, CallClass::AWAITED).await
                }
            };
            let gallery = match gallery {
                Err(CatalogError::DiscogsNotConfigured) => {
                    debug!("no Discogs key, so the covers of {record:?} are not asked of Discogs");
                    discogs_unasked = true;
                    continue;
                }
                gallery => gallery?,
            };
            for cover in gallery {
                bae_catalogs::remote_image::push_unique_cover(&mut covers, cover);
            }
        }
        self.require_discogs_key(discogs_unasked, &covers).await?;
        Ok(covers)
    }
}

#[cfg(test)]
#[path = "covers_tests.rs"]
mod tests;
