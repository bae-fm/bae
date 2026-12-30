//! What Discogs lists of an artist (`artists/{id}/releases`), a page at a
//! time: each master and each release without one that the artist has a part
//! in, with the one part, or role, that Discogs gives it. A page holds at most
//! [`RELEASES_PAGE`] entries. An entry states its title, year, the artists'
//! line and a thumbnail, and no track or label. Discogs answers the list only
//! to a request with a key.

use super::*;
use crate::artist_lists::ListEntries;
use crate::catalog::Catalog;
use crate::remote_image::served_address;

/// How many entries one page answers: the most Discogs serves.
const RELEASES_PAGE: u32 = 100;

/// One entry of an artist's list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct DiscogsListedRelease {
    pub id: String,
    /// Whether the entry is a master, an album's page, rather than a release
    /// that has no master.
    pub master: bool,
    pub title: String,
    pub year: Option<u32>,
    /// The artist's part in it, in Discogs' words: `Main` for its own.
    pub role: String,
    /// The artists' line Discogs prints.
    pub artist: Option<String>,
    pub thumbnail: Option<String>,
}

/// One page of an artist's list.
pub(crate) struct DiscogsReleasesPage {
    pub releases: Vec<DiscogsListedRelease>,
    /// How many pages the list has.
    pub pages: u32,
    /// How many entries the list has, and how many of them the pages through
    /// this one answered.
    pub entries: ListEntries,
}

#[derive(Deserialize)]
struct ReleasesResponse {
    pagination: ReleasesPagination,
    #[serde(default)]
    releases: Vec<ListedResponse>,
}

#[derive(Deserialize)]
struct ReleasesPagination {
    pages: u32,
    /// How many entries the list has.
    items: u32,
}

#[derive(Deserialize)]
struct ListedResponse {
    id: u64,
    #[serde(rename = "type")]
    kind: String,
    title: String,
    #[serde(default)]
    year: Option<u32>,
    #[serde(default, deserialize_with = "crate::serde_helpers::empty_string_as_none")]
    role: Option<String>,
    #[serde(default, deserialize_with = "crate::serde_helpers::empty_string_as_none")]
    artist: Option<String>,
    #[serde(default, deserialize_with = "crate::serde_helpers::empty_string_as_none")]
    thumb: Option<String>,
}

impl DiscogsClient {
    /// Page `page`, counted from 1, of the artist's list, with how many pages
    /// and entries it has.
    pub(crate) async fn artist_releases(
        &self,
        artist_id: &str,
        page: u32,
        class: CallClass,
    ) -> Result<DiscogsReleasesPage, DiscogsError> {
        let url = self.discogs.releases_url(artist_id, page);
        let answer = self.retried("Discogs artist releases", || async {
            let body = self.get_unkept(self.get(&url), class).await?;
            let response: ReleasesResponse = serde_json::from_str(&body)?;
            // Each page before this one is full.
            let answered = u32::try_from(response.releases.len()).unwrap_or(u32::MAX);
            let entries = ListEntries {
                total: response.pagination.items,
                fetched: (page - 1).saturating_mul(RELEASES_PAGE).saturating_add(answered),
            };
            let releases = response
                .releases
                .into_iter()
                .filter_map(|listed| {
                    let master = match listed.kind.as_str() {
                        "master" => true,
                        "release" => false,
                        other => {
                            warn!(
                                discogs_id = listed.id,
                                kind = other,
                                "Discogs lists an entry that is neither a master nor a release"
                            );
                            return None;
                        }
                    };
                    Some(DiscogsListedRelease {
                        id: listed.id.to_string(),
                        master,
                        title: listed.title,
                        year: listed.year.filter(|year| *year > 0),
                        role: listed.role.unwrap_or_default(),
                        artist: listed.artist,
                        thumbnail: listed
                            .thumb
                            .filter(|thumb| served_address(thumb, Catalog::Discogs).is_some()),
                    })
                })
                .collect();
            Ok(DiscogsReleasesPage { releases, pages: response.pagination.pages, entries })
        });
        self.observed(answer).await
    }
}

impl Discogs {
    fn releases_url(&self, artist_id: &str, page: u32) -> String {
        format!(
            "{}/artists/{artist_id}/releases?sort=year&sort_order=asc&page={page}\
             &per_page={RELEASES_PAGE}",
            self.base_url
        )
    }

    /// Discogs answers page `page` of the releases of `artist_id` with
    /// `raw_json`.
    #[cfg(any(test, feature = "test-utils"))]
    pub fn seed_artist_releases(&self, artist_id: &str, page: u32, raw_json: String) {
        self.seed_response(&self.releases_url(artist_id, page), 200, raw_json);
    }
}
