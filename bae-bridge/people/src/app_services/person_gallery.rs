//! What the lightbox over a person's page shows (§2.3, "A person's
//! pictures"): the kept pictures, then those each source shows, and why there
//! is none when nobody has one.

use bae_catalogs::person_sources::{FetchedSource, SourceState, SourcesSnapshot};

use super::SourcePictureSections;
use crate::types::{
    BridgeFetchedSource, BridgePersonGallery, BridgePersonGalleryGroup, BridgePersonGalleryImage,
    BridgePersonGalleryNeighbours, BridgePersonGalleryPicture, BridgePersonPicture,
    BridgePersonPictures,
};

/// A picture before its place among the others is known.
fn picture(
    id: String,
    image: BridgePersonGalleryImage,
    discogs_page: Option<url::Url>,
) -> BridgePersonGalleryPicture {
    BridgePersonGalleryPicture { id, image, discogs_page, neighbours: None }
}

/// The lightbox's picture of a kept one; none while its file has no version,
/// so that there are no bytes to show.
fn kept_picture(kept: &BridgePersonPicture) -> Option<BridgePersonGalleryPicture> {
    let image = kept.image.clone()?;
    Some(picture(
        kept.picture_id.clone(),
        BridgePersonGalleryImage::Kept { image },
        kept.discogs_page.clone(),
    ))
}

/// Give each picture of `groups` the ones before and after it in the order
/// the groups list them, and return how many there are.
fn link_neighbours(groups: &mut [BridgePersonGalleryGroup]) -> usize {
    let ids: Vec<String> =
        groups.iter().flat_map(|group| group.pictures()).map(|shown| shown.id.clone()).collect();
    let count = ids.len();
    if count > 1 {
        let shown = groups.iter_mut().flat_map(|group| group.pictures_mut());
        for (at, picture) in shown.enumerate() {
            picture.neighbours = Some(BridgePersonGalleryNeighbours {
                previous: ids[(at + count - 1) % count].clone(),
                next: ids[(at + 1) % count].clone(),
            });
        }
    }
    count
}

impl BridgePersonGallery {
    /// The lightbox of a person who keeps `kept` and whose sources say
    /// `snapshot`. `browsed` are the sources whose pictures bae lists
    /// ([`bae_catalogs::providers::CatalogSession::browsed_picture_sources`]),
    /// in their order, and one outside them is named nowhere. `discogs_page`
    /// is the page of the Discogs record the person links, none when they link
    /// none. A source's picture that a kept one copies shows in the kept group
    /// alone.
    pub(super) fn of(
        browsed: &[FetchedSource],
        snapshot: &SourcesSnapshot,
        kept: &BridgePersonPictures,
        discogs_page: Option<&url::Url>,
    ) -> Self {
        let mut groups = Vec::new();
        let library: Vec<_> = kept.pictures.iter().filter_map(kept_picture).collect();
        if !library.is_empty() {
            groups.push(BridgePersonGalleryGroup::Library { pictures: library });
        }
        let copied = |url: &String| {
            kept.pictures
                .iter()
                .any(|kept| kept.image.is_some() && kept.origin_url.as_ref() == Some(url))
        };
        let mut unreachable = Vec::new();
        let mut needs_key = false;
        for (source, state) in SourcePictureSections::picture_sources(browsed, snapshot) {
            let from = BridgeFetchedSource::from_core(*source);
            match state {
                SourceState::Asking => {
                    groups.push(BridgePersonGalleryGroup::Waiting { source: from });
                }
                SourceState::NeedsKey => needs_key = true,
                SourceState::Unreachable(_) => unreachable.push(from),
                SourceState::NotInMirror => {}
                SourceState::Answered(values) => {
                    let page = discogs_page.filter(|_| *source == FetchedSource::Discogs);
                    let shown: Vec<_> = values
                        .pictures
                        .iter()
                        .filter(|url| !copied(url))
                        .map(|url| {
                            let image =
                                BridgePersonGalleryImage::Source { source: from, url: url.clone() };
                            picture(url.clone(), image, page.cloned())
                        })
                        .collect();
                    if !shown.is_empty() {
                        groups.push(BridgePersonGalleryGroup::Source {
                            source: from,
                            pictures: shown,
                        });
                    }
                }
            }
        }

        let count = link_neighbours(&mut groups);
        let waiting =
            groups.iter().any(|group| matches!(group, BridgePersonGalleryGroup::Waiting { .. }));
        let main = kept.pictures.iter().find(|kept| kept.is_main).map(|kept| &kept.picture_id);
        let pictures = || groups.iter().flat_map(|group| group.pictures());
        let opens_on =
            pictures().find(|picture| Some(&picture.id) == main).or(pictures().next()).cloned();
        if let Some(opens_on) = opens_on {
            let keeps_discogs_line = pictures().any(|picture| picture.discogs_page.is_some());
            Self::Pictures {
                opens_on,
                shows_strip: count > 1 || waiting,
                keeps_discogs_line,
                groups,
            }
        } else if waiting {
            Self::Waiting
        } else if !unreachable.is_empty() {
            Self::Unreachable { sources: unreachable }
        } else if needs_key {
            Self::DiscogsNeedsKey
        } else {
            Self::NoPictures
        }
    }
}

#[cfg(test)]
#[path = "person_gallery_tests.rs"]
mod tests;
