//! Complete Cover Art Archive galleries, fetched only when a picker opens.

use super::covers::served_address;
use super::fetch::send_artwork_request;
use super::{
    push_unique_cover, CoverImageType, CoverLabel, CoverService, CoverStanding, DownscaledCopy,
    RemoteCover, RemoteImageError, RemoteImageFailure, RemoteImageSet, ARCHIVE,
};
use crate::catalog::Catalog;
use crate::CatalogError;
use bae_util::http::Http;
use serde::Deserialize;
use std::collections::HashMap;

#[derive(Deserialize)]
struct ArchiveGallery {
    images: Vec<ArchiveImage>,
}

#[derive(Deserialize)]
struct ArchiveImage {
    image: String,
    thumbnails: HashMap<String, String>,
    types: Vec<CoverImageType>,
    comment: String,
    front: bool,
}

/// Release images first, followed by the release group's representative
/// gallery. Shared image URLs appear once even when both endpoints list them.
pub async fn musicbrainz_gallery(
    http: &Http,
    release_id: &str,
    group_id: Option<&str>,
) -> Result<Vec<RemoteCover>, CatalogError> {
    let mut covers = fetch_gallery(http, &format!("{ARCHIVE}/release/{release_id}/")).await?;
    if let Some(group_id) = group_id {
        for cover in musicbrainz_group_gallery(http, group_id).await? {
            push_unique_cover(&mut covers, cover);
        }
    }
    Ok(covers)
}

/// A known album identity requests only its release-group gallery.
pub async fn musicbrainz_group_gallery(
    http: &Http,
    group_id: &str,
) -> Result<Vec<RemoteCover>, CatalogError> {
    fetch_gallery(http, &format!("{ARCHIVE}/release-group/{group_id}/")).await
}

async fn fetch_gallery(http: &Http, url: &str) -> Result<Vec<RemoteCover>, CatalogError> {
    read_gallery(http, url)
        .await
        .map_err(|failure| CatalogError::RemoteImage(RemoteImageError::at(url, failure)))
}

async fn read_gallery(http: &Http, url: &str) -> Result<Vec<RemoteCover>, RemoteImageFailure> {
    let Some(response) = send_artwork_request(http, url, "Cover Art Archive gallery").await? else {
        return Ok(Vec::new());
    };
    let bytes = bae_util::http::read_body_capped(response, 4 * 1024 * 1024, &|_| {})
        .await
        .map_err(|error| {
            super::fetch::artwork_body_error(error, "Failed to read Cover Art Archive gallery")
        })?;
    parse_gallery(&bytes)
}

fn parse_gallery(bytes: &[u8]) -> Result<Vec<RemoteCover>, RemoteImageFailure> {
    let mut gallery: ArchiveGallery =
        serde_json::from_slice(bytes).map_err(|error| RemoteImageFailure::Unusable {
            detail: format!("Invalid Cover Art Archive gallery: {error}"),
        })?;
    gallery.images.sort_by_key(|image| !image.front);
    let mut covers = Vec::new();
    for image in gallery.images {
        if served_address(&image.image, Catalog::MusicBrainz).is_none() {
            continue;
        }
        let copies = downscaled_copies(&image.thumbnails);
        if copies.is_empty() {
            tracing::debug!(url = %image.image, "Archive image lists no downscaled copies; every slot reads its original");
        }
        push_unique_cover(
            &mut covers,
            RemoteCover {
                image: RemoteImageSet::with_copies(image.image, copies),
                label: CoverLabel::Gallery { types: image.types, comment: image.comment },
                source: CoverService::MusicBrainz,
                // The archive's own listing of what it holds.
                standing: CoverStanding::Stated,
            },
        );
    }
    Ok(covers)
}

/// The copies a gallery image's `thumbnails` map lists, keyed by the box they
/// fit in. The archive names each by its edge (`250`, `500`, `1200`) and keeps
/// two older names for the same files: `small` is the 250 copy and `large` the
/// 500 one. An edge-named entry is the one read; an older name stands in only
/// for an edge the map does not name.
fn downscaled_copies(thumbnails: &HashMap<String, String>) -> Vec<DownscaledCopy> {
    let served: HashMap<&str, &str> = thumbnails
        .iter()
        .filter_map(|(key, url)| Some((key.as_str(), served_address(url, Catalog::MusicBrainz)?)))
        .collect();
    let mut copies: Vec<DownscaledCopy> = served
        .iter()
        .filter_map(|(key, url)| {
            Some(DownscaledCopy { url: url.to_string(), max_edge: key.parse().ok()? })
        })
        .collect();
    for (alias, max_edge) in [("small", 250), ("large", 500)] {
        if let Some(url) = served.get(alias) {
            if !copies.iter().any(|copy| copy.max_edge == max_edge) {
                copies.push(DownscaledCopy { url: url.to_string(), max_edge });
            }
        }
    }
    copies
}

#[cfg(test)]
#[path = "archive_tests.rs"]
mod tests;
