use super::*;
use crate::release_metadata::{AlbumMetadata, ReleaseMetadata};
use url::Url;

impl ReleasePayloads {
    pub(super) fn counterpart(&self) -> Result<Option<LookupRef>, CatalogError> {
        match self.release.catalog() {
            LookupCatalog::MusicBrainz => {
                let keys = self.discogs_counterpart_keys()?;
                Ok(match keys.as_slice() {
                    [key] => Some(LookupRef::new(LookupCatalog::Discogs, key)),
                    _ => None,
                })
            }
            LookupCatalog::Discogs => self.musicbrainz_xref().map(|release| {
                release.map(|release| LookupRef::new(LookupCatalog::MusicBrainz, release.id))
            }),
        }
    }

    pub(super) fn anchor_parent(&self) -> Result<Option<MetadataRef>, CatalogError> {
        Ok(match self.release.catalog() {
            LookupCatalog::MusicBrainz => self
                .musicbrainz_anchor()?
                .release_group
                .map(|group| MetadataRef::new(Catalog::MusicBrainz, group.id))
                .transpose()?,
            LookupCatalog::Discogs => self
                .discogs_anchor()?
                .master_id
                .map(|key| MetadataRef::new(Catalog::Discogs, key))
                .transpose()?,
        })
    }

    /// Parents are projected in selected-provider order. Alias documents name
    /// the same entity as the canonical document and are read only once.
    pub(super) fn album_documents(&self) -> Result<Vec<(LookupCatalog, &str, &str)>, CatalogError> {
        let parent = self.anchor_parent()?;
        let admitted = self.album_links()?;
        let mut documents = Vec::new();
        for document in self.supporting.iter() {
            let catalog = match document.source {
                PayloadSource::MusicBrainzReleaseGroup => LookupCatalog::MusicBrainz,
                PayloadSource::DiscogsMaster => LookupCatalog::Discogs,
                _ => continue,
            };
            if !admitted
                .contains(&MetadataRef::of_lookup(catalog, document.source_release_id.clone()))
            {
                continue;
            }
            documents.push((catalog, document.source_release_id.as_str(), document.json.as_str()));
        }
        documents.sort_by_key(|(catalog, key, _)| {
            let is_parent = parent.as_ref().is_some_and(|parent| {
                parent.catalog() == catalog.catalog() && parent.key() == *key
            });
            (!is_parent, *catalog != self.release.catalog(), *key)
        });
        Ok(documents)
    }

    /// The release's album and pressing facts, with the page on Discogs that
    /// has the ones taken from Discogs (see [`SourceRelease::discogs_page`]).
    pub(super) fn projected_metadata(
        &self,
    ) -> Result<(ReleaseMetadata, Option<Url>), CatalogError> {
        let mut metadata = match self.release.catalog() {
            LookupCatalog::MusicBrainz => {
                crate::musicbrainz_mapper::metadata(&self.musicbrainz_anchor()?)?
            }
            LookupCatalog::Discogs => crate::discogs_mapper::metadata(&self.discogs_anchor()?),
        };
        // A Discogs release's own page has its values. A MusicBrainz release
        // takes none from Discogs until a Discogs document fills one below.
        let mut discogs_page = match self.release.catalog() {
            LookupCatalog::MusicBrainz => None,
            LookupCatalog::Discogs => Some(MetadataRef::from(self.release.clone()).release_page()),
        };
        let selected_pressing_year = metadata.pressing.typed.year;
        // A release's own album date, when present, precedes parent documents.
        let selected_album_year = metadata.album.year;
        let counterpart = match self.release.catalog() {
            LookupCatalog::MusicBrainz => {
                self.discogs_xref()?.map(|release| crate::discogs_mapper::metadata(&release))
            }
            LookupCatalog::Discogs => self
                .musicbrainz_xref()?
                .map(|mut release| {
                    release.artist_credit =
                        usable_supplemental_credits(release.artist_credit, &release.id)?;
                    crate::musicbrainz_mapper::metadata(&release)
                })
                .transpose()?,
        };
        let linked_album_year = counterpart.as_ref().and_then(|value| value.album.year);
        let linked_first_year = counterpart.as_ref().and_then(|value| value.album.first_year);
        if let Some(mut counterpart) = counterpart {
            // The linked record is the same pressing on the other catalog: it
            // speaks for the album they share, never for the pressing, whose
            // facts are the applied record's alone. Album dates are resolved
            // with parent precedence below.
            counterpart.album.year = None;
            counterpart.album.first_year = None;
            // A MusicBrainz release's linked record is its Discogs release.
            if metadata.album.fill_missing(counterpart.album) && discogs_page.is_none() {
                discogs_page =
                    self.counterpart()?.map(|release| MetadataRef::from(release).release_page());
            }
        }
        metadata.album.year = selected_album_year;
        for (catalog, key, json) in self.album_documents()? {
            let album = match catalog {
                LookupCatalog::MusicBrainz => {
                    let group = crate::musicbrainz::parse_release_group(json)
                        .map_err(|error| self.source_data(error.to_string()))?;
                    let credits = usable_supplemental_credits(group.artist_credit, key)?;
                    AlbumMetadata {
                        title: group.title.unwrap_or_default(),
                        artists: crate::musicbrainz_mapper::artist_credits(&credits, key)?,
                        year: crate::parse_year(group.first_release_date.as_deref()),
                        first_year: crate::parse_year(group.first_release_date.as_deref()),
                    }
                }
                LookupCatalog::Discogs => {
                    let master = crate::discogs::documents::parse_discogs_master_json(json)?;
                    AlbumMetadata {
                        title: master.title.unwrap_or_default(),
                        artists: crate::discogs_mapper::discogs_credits(&master.artists),
                        year: master.year.map(|year| year as i32),
                        first_year: master.year.map(|year| year as i32),
                    }
                }
            };
            if metadata.album.fill_missing(album) && catalog == LookupCatalog::Discogs {
                discogs_page
                    .get_or_insert_with(|| MetadataRef::of_lookup(catalog, key).album_page());
            }
        }
        metadata.album.year = metadata
            .album
            .year
            .or(linked_album_year)
            .or(selected_pressing_year)
            .or(metadata.pressing.typed.year);
        metadata.album.first_year = metadata.album.first_year.or(linked_first_year);
        Ok((metadata, discogs_page))
    }

    pub(super) fn projected_records(&self) -> Result<Vec<ReleaseRecord>, CatalogError> {
        let parent = self.anchor_parent()?;
        let mut records = vec![ReleaseRecord::of_lookup(
            &self.release,
            parent.map(|parent| parent.key().to_string()),
        )];
        if let Some(counterpart) = self.counterpart()? {
            let parent = match counterpart.catalog() {
                LookupCatalog::Discogs => {
                    self.discogs_xref()?.and_then(|release| release.master_id)
                }
                LookupCatalog::MusicBrainz => self
                    .musicbrainz_xref()?
                    .and_then(|release| release.release_group.map(|group| group.id)),
            };
            merge_record(&mut records, ReleaseRecord::of_lookup(&counterpart, parent));
        }
        for album in self.album_links()? {
            merge_record(&mut records, ReleaseRecord::album(&album));
        }
        // The release's own record first, the applied one; the rest in the
        // order surfaces list catalogs.
        let own = self.release.catalog().catalog();
        records.sort_by_key(|record| {
            (
                record.catalog() != own,
                Catalog::ALL
                    .iter()
                    .position(|catalog| *catalog == record.catalog())
                    .expect("known catalog"),
            )
        });
        Ok(records)
    }
}

fn merge_record(records: &mut Vec<ReleaseRecord>, incoming: ReleaseRecord) {
    match records.iter_mut().find(|record| record.catalog() == incoming.catalog()) {
        Some(existing @ ReleaseRecord::Album { .. })
            if matches!(incoming, ReleaseRecord::Pressing { .. }) =>
        {
            *existing = incoming
        }
        Some(_) => {}
        None => records.push(incoming),
    }
}

/// Supplemental credits may be unusable without invalidating the selected
/// release or the other facts the linked document supplies. Keep the selected
/// release's strict validation in its mapper.
fn usable_supplemental_credits(
    credits: Vec<crate::musicbrainz::MbArtistCredit>,
    entity_id: &str,
) -> Result<Vec<crate::musicbrainz::MbArtistCredit>, CatalogError> {
    let mut usable = Vec::new();
    for credit in credits {
        match crate::musicbrainz_mapper::artist_credits(std::slice::from_ref(&credit), entity_id) {
            Ok(_) => usable.push(credit),
            Err(error @ CatalogError::SourceData { .. }) => {
                warn!(
                    entity_id,
                    %error,
                    "Skipping unusable supplemental MusicBrainz artist credit"
                );
            }
            Err(error) => return Err(error),
        }
    }
    Ok(usable)
}

#[cfg(test)]
#[path = "projection_tests.rs"]
mod tests;
