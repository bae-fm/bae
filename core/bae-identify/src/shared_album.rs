//! The album a list's offered pressings are of, which a folder is linked to
//! when the person cannot tell which of them their copy is.
//!
//! A list offers several pressings of one album when its offered rows — the
//! ones above the set-aside disclosure — are at least two, all on one album's
//! card, and every lookup catalog that files them files them under one album:
//! one MusicBrainz release group, one Discogs master. The link names those
//! albums and no pressing; the copy may be one no catalog lists.

use bae_catalogs::records::{LookupRef, MetadataRef, ReleaseRecord};

/// The album a candidate is linked to while its pressing is unknown: one
/// album per catalog that files it — a MusicBrainz release group, a Discogs
/// master — in catalog order, at least one.
///
/// It claims no pressing, not even one of the pressings it was chosen among:
/// the folder's copy may be one no catalog lists.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(into = "Vec<MetadataRef>", try_from = "Vec<MetadataRef>")]
pub struct AlbumLink {
    albums: Vec<MetadataRef>,
}

impl AlbumLink {
    /// The link naming `albums`, which must already be in catalog order. `None`
    /// for no album, for albums out of catalog order, or for two albums of one
    /// catalog: a link names the album once per catalog.
    pub fn new(albums: impl IntoIterator<Item = MetadataRef>) -> Option<Self> {
        let albums: Vec<MetadataRef> = albums.into_iter().collect();
        let in_order =
            albums.windows(2).all(|pair| pair[0].catalog().rank() < pair[1].catalog().rank());
        (!albums.is_empty() && in_order).then_some(Self { albums })
    }

    /// The album in each catalog, in catalog order.
    pub fn albums(&self) -> &[MetadataRef] {
        &self.albums
    }

    /// Every catalog's record of the album, in catalog order: what an import
    /// of a candidate linked to it stores.
    pub fn records(&self) -> Vec<ReleaseRecord> {
        self.albums.iter().map(ReleaseRecord::album).collect()
    }
}

impl From<AlbumLink> for Vec<MetadataRef> {
    fn from(link: AlbumLink) -> Self {
        link.albums
    }
}

impl TryFrom<Vec<MetadataRef>> for AlbumLink {
    type Error = &'static str;

    fn try_from(albums: Vec<MetadataRef>) -> Result<Self, Self::Error> {
        Self::new(albums).ok_or("not one album of each catalog, in catalog order")
    }
}

/// The offered rows of a list that are several pressings of one album.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SharedAlbum {
    /// Each offered row's lead — the release picking the row reads — as
    /// identification ranked the rows, most agreed-with first.
    pub leads: Vec<LookupRef>,
    /// The album the rows are pressings of.
    pub link: AlbumLink,
}

#[cfg(test)]
#[path = "shared_album_tests.rs"]
mod tests;
