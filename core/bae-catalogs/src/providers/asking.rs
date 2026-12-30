//! Asking a catalog for one request at the server its caller names: our mirror
//! or the official service. That server's answer is the answer, a missing page
//! and a failure included.

use std::collections::HashMap;
use std::ops::Deref;

use super::Providers;
use crate::discogs::client::{
    DiscogsClient, DiscogsError, DiscogsSearchParams, DiscogsSearchResult,
};
use crate::discogs::models::{DiscogsMaster, DiscogsRelease};
use crate::musicbrainz::{
    DiscogsPage, MbReleaseResponse, MusicBrainz, MusicBrainzError, ReleaseSearchParams,
    SearchRecording, SearchRelease,
};
use crate::rate_limiter::CallClass;
use crate::servers::CatalogServer;

/// The client a request to Discogs is made with: the one holding the library's
/// key for discogs.com, or our mirror's, which sends none.
enum DiscogsAt<'a> {
    Official(&'a DiscogsClient),
    Mirror(DiscogsClient),
}

impl Deref for DiscogsAt<'_> {
    type Target = DiscogsClient;

    fn deref(&self) -> &DiscogsClient {
        match self {
            Self::Official(client) => client,
            Self::Mirror(client) => client,
        }
    }
}

impl Providers {
    /// MusicBrainz at `server`.
    fn musicbrainz_at(&self, server: CatalogServer) -> &MusicBrainz {
        match server {
            CatalogServer::Official => &self.musicbrainz,
            CatalogServer::Mirror => {
                &self.mirrors.as_ref().expect("a mirror is asked where one is built").musicbrainz
            }
        }
    }

    /// Discogs at `server`. `official` asks discogs.com with the library's key.
    fn discogs_at<'a>(
        &self,
        server: CatalogServer,
        official: Option<&'a DiscogsClient>,
    ) -> DiscogsAt<'a> {
        match server {
            CatalogServer::Official => DiscogsAt::Official(
                official.expect("a session asks discogs.com only where it has a key"),
            ),
            CatalogServer::Mirror => {
                let mirrors = self.mirrors.as_ref().expect("a mirror is asked where one is built");
                DiscogsAt::Mirror(DiscogsClient::keyless(mirrors.discogs.clone()))
            }
        }
    }

    /// The release `release_id` and its raw JSON.
    pub(crate) async fn musicbrainz_release(
        &self,
        server: CatalogServer,
        release_id: &str,
        class: CallClass,
    ) -> Result<(MbReleaseResponse, String), MusicBrainzError> {
        self.musicbrainz_at(server).lookup_release_by_id(release_id, class).await
    }

    pub(crate) async fn musicbrainz_release_group_json(
        &self,
        server: CatalogServer,
        release_group_id: &str,
        class: CallClass,
    ) -> Result<String, MusicBrainzError> {
        self.musicbrainz_at(server).fetch_release_group_json(release_group_id, class).await
    }

    pub(crate) async fn musicbrainz_discogs_pages(
        &self,
        server: CatalogServer,
        pages: &[DiscogsPage],
        class: CallClass,
    ) -> Result<HashMap<DiscogsPage, Vec<String>>, MusicBrainzError> {
        self.musicbrainz_at(server).lookup_discogs_pages(pages, class).await
    }

    /// The releases a Disc ID is registered against; none where the server
    /// knows no such disc.
    pub(crate) async fn musicbrainz_discid_releases(
        &self,
        server: CatalogServer,
        discid: &str,
        class: CallClass,
    ) -> Result<Vec<(MbReleaseResponse, String)>, MusicBrainzError> {
        match self.musicbrainz_at(server).lookup_by_discid(discid, class).await {
            Err(MusicBrainzError::NotFound(_)) => Ok(Vec::new()),
            answer => answer,
        }
    }

    pub(crate) async fn musicbrainz_isrc_recordings(
        &self,
        server: CatalogServer,
        isrcs: &[String],
        class: CallClass,
    ) -> Result<Vec<SearchRecording>, MusicBrainzError> {
        self.musicbrainz_at(server).search_recordings_by_isrcs(isrcs, class).await
    }

    pub(crate) async fn musicbrainz_release_search(
        &self,
        server: CatalogServer,
        params: &ReleaseSearchParams,
        class: CallClass,
    ) -> Result<Vec<SearchRelease>, MusicBrainzError> {
        self.musicbrainz_at(server).search_releases_with_params(params, class).await
    }

    /// A release and its raw JSON. `official` asks discogs.com with the
    /// library's key.
    pub(crate) async fn discogs_release(
        &self,
        official: Option<&DiscogsClient>,
        server: CatalogServer,
        id: &str,
        class: CallClass,
    ) -> Result<(DiscogsRelease, String), DiscogsError> {
        self.discogs_at(server, official).get_release(id, class).await
    }

    /// A master and its raw JSON.
    pub(crate) async fn discogs_master(
        &self,
        official: Option<&DiscogsClient>,
        server: CatalogServer,
        master_id: &str,
        class: CallClass,
    ) -> Result<(DiscogsMaster, String), DiscogsError> {
        self.discogs_at(server, official).get_master(master_id, class).await
    }

    pub(crate) async fn discogs_search(
        &self,
        official: Option<&DiscogsClient>,
        server: CatalogServer,
        params: &DiscogsSearchParams,
        class: CallClass,
    ) -> Result<Vec<DiscogsSearchResult>, DiscogsError> {
        self.discogs_at(server, official).search_with_params(params, class).await
    }
}

#[cfg(test)]
#[path = "asking_tests.rs"]
mod tests;
