//! Discogs' artists, as a person's page asks about them: one artist's
//! document for the values its fields can take, and a search of the name for
//! the artist to link.

use super::*;
use crate::catalog::{Catalog, LookupCatalog};
use crate::discogs::markup::shown_text;
use crate::person_sources::CatalogMembership;
use crate::remote_image::served_address;
use bae_types::discogs_name::without_suffix;
use serde::Deserialize;

/// One Discogs artist as a person's fields read it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiscogsArtistDocument {
    pub id: String,
    /// The artist's name without the number Discogs adds to tell two artists
    /// of one name apart.
    pub name: String,
    /// The artist's profile as Discogs shows it, without its markup.
    pub profile: Option<String>,
    /// The addresses the artist links.
    pub links: Vec<String>,
    /// The other names the artist goes by.
    pub name_variations: Vec<String>,
    /// The addresses of the artist's pictures, the primary one first.
    pub pictures: Vec<String>,
    /// The members of the artist, when it is a band, in Discogs' order.
    /// Discogs names no instrument.
    pub members: Vec<CatalogMembership>,
    /// The bands the artist is a member of, in Discogs' order.
    pub bands: Vec<CatalogMembership>,
}

/// One artist a search found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiscogsArtistMatch {
    pub id: String,
    pub name: String,
    pub thumbnail: Option<String>,
}

#[derive(Deserialize)]
struct ArtistResponse {
    id: u64,
    name: String,
    #[serde(default, deserialize_with = "crate::serde_helpers::empty_string_as_none")]
    profile: Option<String>,
    #[serde(default)]
    urls: Vec<String>,
    #[serde(default)]
    namevariations: Vec<String>,
    #[serde(default)]
    images: Vec<ImageResponse>,
    #[serde(default)]
    members: Vec<RelatedArtistResponse>,
    #[serde(default)]
    groups: Vec<RelatedArtistResponse>,
}

/// An artist a Discogs artist names as one of its members or groups.
#[derive(Deserialize)]
struct RelatedArtistResponse {
    #[serde(deserialize_with = "optional_id")]
    id: Option<u64>,
    name: String,
}

impl RelatedArtistResponse {
    /// The membership the artist stands at the other end of, none when
    /// Discogs gives it no id, which is what finds the artist in the library,
    /// or no name.
    fn membership(self) -> Option<CatalogMembership> {
        let name = without_suffix(&self.name);
        let Some(id) = self.id else {
            warn!(artist_name = %name, "Discogs names a band membership's artist by no id");
            return None;
        };
        if name.trim().is_empty() {
            warn!(discogs_artist_id = id, "Discogs names a band membership's artist by no name");
            return None;
        }
        Some(CatalogMembership {
            catalog: LookupCatalog::Discogs,
            id: id.to_string(),
            name,
            instruments: Vec::new(),
        })
    }
}

#[derive(Deserialize)]
struct ImageResponse {
    #[serde(default, rename = "type")]
    kind: Option<String>,
    #[serde(default, deserialize_with = "crate::serde_helpers::empty_string_as_none")]
    uri: Option<String>,
}

#[derive(Deserialize)]
struct ArtistSearchResponse {
    #[serde(default)]
    results: Vec<ArtistSearchResult>,
}

#[derive(Deserialize)]
struct ArtistSearchResult {
    id: u64,
    title: String,
    #[serde(default, deserialize_with = "crate::serde_helpers::empty_string_as_none")]
    thumb: Option<String>,
    #[serde(default, rename = "type")]
    result_type: Option<String>,
}

/// `text` trimmed, `None` when nothing is left.
fn trimmed(text: &str) -> Option<String> {
    let text = text.trim();
    (!text.is_empty()).then(|| text.to_string())
}

impl DiscogsClient {
    /// The artist `artist_id`: its profile, links, other names, pictures, and
    /// its members or the bands it is in.
    pub async fn get_artist(
        &self,
        artist_id: &str,
        class: CallClass,
    ) -> Result<DiscogsArtistDocument, DiscogsError> {
        self.observed(self.get_artist_document(artist_id, class)).await
    }

    pub(super) async fn get_artist_document(
        &self,
        artist_id: &str,
        class: CallClass,
    ) -> Result<DiscogsArtistDocument, DiscogsError> {
        let url = artist_url(artist_id);
        self.retried("Discogs artist document fetch", || async {
            let body = self.get_cached(self.get(&url), class).await?;
            let artist: ArtistResponse = serde_json::from_str(&body)?;
            let mut pictures: Vec<(bool, String)> = artist
                .images
                .into_iter()
                .filter_map(|image| {
                    let primary = image.kind.as_deref() == Some("primary");
                    let uri = image.uri?;
                    served_address(&uri, Catalog::Discogs)?;
                    Some((primary, uri))
                })
                .collect();
            // The primary picture first, the rest as Discogs lists them.
            pictures.sort_by_key(|(primary, _)| !primary);
            Ok(DiscogsArtistDocument {
                id: artist.id.to_string(),
                name: without_suffix(&artist.name),
                profile: artist
                    .profile
                    .map(|profile| shown_text(&profile))
                    .filter(|profile| !profile.trim().is_empty()),
                links: artist.urls.iter().filter_map(|link| trimmed(link)).collect(),
                name_variations: artist.namevariations,
                pictures: pictures.into_iter().map(|(_, uri)| uri).collect(),
                members: artist
                    .members
                    .into_iter()
                    .filter_map(RelatedArtistResponse::membership)
                    .collect(),
                bands: artist
                    .groups
                    .into_iter()
                    .filter_map(RelatedArtistResponse::membership)
                    .collect(),
            })
        })
        .await
    }

    /// The artists Discogs lists under `name`, best match first. A blank
    /// name asks nothing.
    pub async fn search_artists(
        &self,
        name: &str,
        class: CallClass,
    ) -> Result<Vec<DiscogsArtistMatch>, DiscogsError> {
        let name = name.trim();
        // Outside the retry: no request is made, so repeating cannot help.
        if name.is_empty() {
            return Ok(Vec::new());
        }
        self.observed(self.search_artists_inner(name, class)).await
    }

    async fn search_artists_inner(
        &self,
        name: &str,
        class: CallClass,
    ) -> Result<Vec<DiscogsArtistMatch>, DiscogsError> {
        let url = format!("{API_BASE_URL}/database/search");
        let query = [("type", "artist"), ("q", name), ("per_page", "25")];
        self.retried("Discogs artist search", || async {
            let body = self.get_cached(self.get(&url).query(&query), class).await?;
            let response: ArtistSearchResponse = serde_json::from_str(&body)?;
            Ok(response
                .results
                .into_iter()
                .filter(|found| found.result_type.as_deref().is_none_or(|kind| kind == "artist"))
                .map(|found| DiscogsArtistMatch {
                    id: found.id.to_string(),
                    name: without_suffix(&found.title),
                    thumbnail: found
                        .thumb
                        .filter(|thumb| served_address(thumb, Catalog::Discogs).is_some()),
                })
                .collect())
        })
        .await
    }
}

#[cfg(test)]
#[path = "artist_tests.rs"]
mod tests;
