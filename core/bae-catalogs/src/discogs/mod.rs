pub mod client;
pub mod documents;
pub mod formats;
mod markup;
pub mod models;

/// The notice that Discogs' API terms require of an application that uses the
/// API, in the words the terms give. Each app shows it in English.
pub const API_NOTICE: &str = "This application uses Discogs’ API but is not affiliated with, \
    sponsored or endorsed by Discogs. ‘Discogs’ is a trademark of Zink Media, LLC.";

/// The notice that Discogs' API terms require next to data taken from the API,
/// with a link to the page that has the data, in the words the terms give.
/// Each app shows it in English.
pub const DATA_NOTICE: &str = "Data provided by Discogs.";
use crate::catalog::Catalog;
use crate::remote_image::{
    served_address, CoverLabel, CoverService, CoverStanding, DownscaledCopy, RemoteCover,
    RemoteImageSet,
};
pub use models::*;
use tracing::debug;

/// Discogs packs the artist and album into one title field, separated by " - ".
/// `None` when there's no separator; an empty artist half also comes back `None`.
pub fn split_title(title: &str) -> Option<(Option<&str>, &str)> {
    title.split_once(" - ").map(|(a, b)| (a.trim(), b.trim())).map(|(artist, album)| {
        let artist = if artist.is_empty() { None } else { Some(artist) };
        (artist, album)
    })
}

/// The box Discogs fits its thumbnails in: an image's `uri150` and a search
/// result's `thumb` are both served at most 150 pixels on either side.
const DISCOGS_THUMBNAIL_EDGE: u32 = 150;

/// A Discogs cover from the two addresses Discogs gives an image: the image
/// (`uri`, or a search result's `cover_image`) and its thumbnail (`uri150`, or
/// `thumb`). A cover with only a thumbnail is that thumbnail at its one size.
/// `page` is the page of the release or master whose document lists the image.
pub fn remote_cover_from_urls(
    cover_image: Option<&str>,
    thumb: Option<&str>,
    page: url::Url,
) -> Option<RemoteCover> {
    let served = |address| served_address(address, Catalog::Discogs);
    let image = match (cover_image.and_then(served), thumb.and_then(served)) {
        (Some(url), Some(thumb)) => RemoteImageSet::with_copies(
            url.to_string(),
            vec![DownscaledCopy { url: thumb.to_string(), max_edge: DISCOGS_THUMBNAIL_EDGE }],
        ),
        (Some(url), None) => {
            debug!(
                discogs_page = %page,
                "Discogs cover has no thumbnail URL; every slot reads the image"
            );
            RemoteImageSet::original(url.to_string())
        }
        (None, Some(thumb)) => {
            debug!(
                discogs_page = %page,
                "Discogs cover has no cover image URL; using thumbnail URL"
            );
            RemoteImageSet::original(thumb.to_string())
        }
        (None, None) => {
            debug!(
                discogs_page = %page,
                "Discogs cover has no cover image or thumbnail URL; skipping remote cover"
            );
            return None;
        }
    };

    Some(RemoteCover {
        image,
        label: CoverLabel::Lead { release_group: false },
        source: CoverService::Discogs { page },
        // Discogs lists the images a record has; one it lists is there.
        standing: CoverStanding::Stated,
    })
}
