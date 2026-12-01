//! The covers a candidate's cover picker offers, as one query reads them from
//! the library's tables: the covers its link's catalogs offered when this
//! device last fetched them, the images of its folder and the pictures its
//! audio embeds, each source's covers in order, and the cover its draft
//! chose. A library release's gallery is bae-views' `ReleaseGallery`; its
//! catalog lists are in bae-records (`release_cover_lists.sql`). Fetching
//! writes the tables, and a refetch replaces what they hold.

use super::*;
use crate::{CoverImageSource, CoverSelection};
use bae_catalogs::catalog::Catalog;
use bae_catalogs::remote_image::{CoverLabel, RemoteCover};
use bae_types::gallery_shown::GalleryShown;

mod candidate;
mod walk;

/// What this device knows of the catalog covers of the candidate a picker
/// shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CoverFetch {
    /// No fetch has stored an answer yet.
    NotFetched,
    /// The candidate names no catalog release, so there is nothing to offer.
    Unlinked,
    /// The candidate names a catalog release, and the last fetch stored the
    /// covers its catalogs offered, which can be none.
    Linked,
}

impl CoverFetch {
    /// What the last fetch found, as its stored `linked` column records it,
    /// or that no fetch has stored an answer.
    fn of_column(linked: Option<bool>) -> Self {
        match linked {
            None => Self::NotFetched,
            Some(false) => Self::Unlinked,
            Some(true) => Self::Linked,
        }
    }
}

/// What names a gallery cover to the person, and what saving it selects.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GalleryLabel {
    /// An image file of the folder, by its name there.
    File { name: String, selection: CoverSelection },
    /// A picture embedded in the tags of the folder's audio: what the tag that
    /// first holds it says it shows, and the number of audio files that hold
    /// it.
    Embedded {
        picture_type: bae_catalogs::remote_image::CoverImageType,
        file_count: u32,
        selection: CoverSelection,
    },
    /// A cover a catalog offers.
    Remote { label: CoverLabel, source: Catalog, selection: CoverSelection },
}

/// What names one cover of a picker: a catalog's image by its address, an
/// image file by its id, or an embedded picture by its hash.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum CoverKey {
    Remote(String),
    File(String),
    Embedded(String),
}

/// One cover the picker shows: its key, where its image comes from, and its
/// label, which holds what saving it selects.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GalleryCover {
    pub key: CoverKey,
    pub image: CoverImageSource,
    pub label: GalleryLabel,
}

/// A candidate's cover picker: the catalogs' covers, the folder's image files
/// and the embedded pictures, each in the order the picker lists them, and the
/// key of the candidate's own cover while the picker shows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CoverGallery {
    pub fetch: CoverFetch,
    pub remote: Vec<GalleryCover>,
    pub files: Vec<GalleryCover>,
    pub embedded: Vec<GalleryCover>,
    pub chosen: Option<CoverKey>,
    /// The cover the picker shows: the one the request focused while the
    /// picker has it, otherwise the candidate's own cover, otherwise the
    /// first.
    pub shown: Option<GalleryShown<CoverKey>>,
}

impl CoverGallery {
    /// The picker shown with `focus` focused.
    fn showing(mut self, focus: Option<&CoverKey>) -> Self {
        let keys: Vec<CoverKey> = self
            .remote
            .iter()
            .chain(&self.files)
            .chain(&self.embedded)
            .map(|cover| cover.key.clone())
            .collect();
        self.shown = GalleryShown::of(&keys, focus, self.chosen.as_ref());
        self
    }
}

/// A read of a candidate's picker: whose covers, and the cover the person
/// focused, if any.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CoverGalleryRequest {
    pub candidate: crate::CandidateKey,
    pub focus: Option<CoverKey>,
}

/// What a read of a candidate's picker delivered: the request it answered
/// and its covers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CoverGallerySnapshot {
    pub request: CoverGalleryRequest,
    pub gallery: CoverGallery,
}

/// What a gallery read returns: the picker's covers by section, and the
/// `linked` column of the candidate's last fetch.
type GalleryRow = (walk::PickerWalk, Option<bool>);

/// The read of the covers the picker of the candidate at `key` offers.
fn cover_gallery_read(key: &crate::CandidateKey) -> coven::ReadAs<GalleryRow> {
    coven::ReadAs::new(candidate::CandidateGalleryParams { key: key.clone() }, |row| {
        (row.walk, row.fetched)
    })
}

impl ImportTables {
    /// Follow the covers that the picker shows for the candidate `initial`
    /// names, or nothing, shown on the cover it focuses. Another candidate or
    /// focus is a new request on the same query, and coven reruns the query
    /// when a write changes the fetched covers, or the candidate's link,
    /// draft or folder.
    pub fn subscribe_cover_gallery(
        &self,
        initial: Option<CoverGalleryRequest>,
    ) -> coven::ReconfigurableLiveQuery<Option<CoverGalleryRequest>, Option<CoverGallery>, DbError>
    {
        self.store
            .subscribe_reconfigurable(initial, |request| {
                Ok(coven::Maybe::new(request.clone(), |request: &CoverGalleryRequest| {
                    cover_gallery_read(&request.candidate)
                }))
            })
            .process(|_, galleries| {
                let Some((request, galleries)) = galleries else {
                    return Ok(None);
                };
                let (walk, fetched) =
                    bae_store::exactly_one::<coven::ReadAs<GalleryRow>, _>(galleries)?;
                Ok(Some(walk.gallery(fetched, &request.candidate)?.showing(request.focus.as_ref())))
            })
    }
}

#[cfg(test)]
#[path = "cover_gallery_tests.rs"]
mod tests;
