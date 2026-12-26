use crate::catalog::Catalog;
use crate::credits::SourceCredit;
use crate::CatalogError;
use bae_types::pressing::Pressing;

/// Album facts can come from a release or its parent without claiming a
/// particular pressing or borrowing that parent's tracklist.
#[derive(Debug, Clone, PartialEq)]
pub struct AlbumMetadata {
    pub title: String,
    /// The album's credits, with what the catalog prints after each.
    pub artists: Vec<SourceCredit>,
    pub year: Option<i32>,
    /// The year the album first came out, as its MusicBrainz release group's
    /// first release date or its Discogs master's year states it — never a
    /// pressing's year. `None` when no album document states it.
    pub first_year: Option<i32>,
}

impl AlbumMetadata {
    /// Returns whether it took a title, an artist list, a year or a first year
    /// from `other`. A catalog's id added to an artist it already names does
    /// not count.
    pub(crate) fn fill_missing(&mut self, other: Self) -> bool {
        let mut filled = false;
        if self.title.trim().is_empty() && !other.title.trim().is_empty() {
            self.title = other.title;
            filled = true;
        }
        if self.year.is_none() && other.year.is_some() {
            self.year = other.year;
            filled = true;
        }
        if self.first_year.is_none() && other.first_year.is_some() {
            self.first_year = other.first_year;
            filled = true;
        }
        if self.artists.is_empty() {
            filled |= !other.artists.is_empty();
            self.artists = other.artists;
        } else {
            for SourceCredit { credit: artist, .. } in &mut self.artists {
                if let Some(linked) =
                    other.artists.iter().map(|linked| &linked.credit).find(|linked| {
                        bae_types::text_match::same_person_name(&linked.name, &artist.name)
                    })
                {
                    artist.musicbrainz_artist_id = artist
                        .musicbrainz_artist_id
                        .take()
                        .or_else(|| linked.musicbrainz_artist_id.clone());
                    artist.discogs_artist_id = artist
                        .discogs_artist_id
                        .take()
                        .or_else(|| linked.discogs_artist_id.clone());
                }
            }
        }
        filled
    }

    /// `Ok` when the release credits its album to an artist: a catalog
    /// release always does, so one that names none is data bae cannot read.
    pub(crate) fn require_artists(&self, catalog: Catalog, key: &str) -> Result<(), CatalogError> {
        if self.artists.is_empty() {
            return Err(CatalogError::SourceData {
                catalog,
                detail: format!("{} release {key} has no album artist", catalog.display_name()),
            });
        }
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct ReleaseMetadata {
    pub album: AlbumMetadata,
    pub pressing: Pressing,
}

#[cfg(test)]
#[path = "release_metadata_tests.rs"]
mod tests;
