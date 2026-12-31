//! Asking a catalog for one request at the server its caller names: our mirror
//! or the official service. That server's answer is the answer, a missing page
//! and a failure included.

use std::borrow::Cow;
use std::collections::HashMap;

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

impl Providers {
    /// MusicBrainz at `server`.
    pub(super) fn musicbrainz_of(&self, server: CatalogServer) -> &MusicBrainz {
        match server {
            CatalogServer::Official => &self.musicbrainz,
            CatalogServer::Mirror => {
                &self.mirrors.as_ref().expect("a mirror is asked where one is built").musicbrainz
            }
        }
    }

    /// The client that asks Discogs at `server`: `official`, which holds the
    /// library's key for discogs.com and is none without one, or our mirror's,
    /// which sends none.
    pub(super) fn discogs_of<'a>(
        &self,
        server: CatalogServer,
        official: Option<&'a DiscogsClient>,
    ) -> Option<Cow<'a, DiscogsClient>> {
        match server {
            CatalogServer::Official => official.map(Cow::Borrowed),
            CatalogServer::Mirror => {
                let mirrors = self.mirrors.as_ref().expect("a mirror is asked where one is built");
                Some(Cow::Owned(DiscogsClient::keyless(mirrors.discogs.clone())))
            }
        }
    }

    /// [`Self::discogs_of`] for a caller that asks discogs.com only with a
    /// key: panics when `server` is discogs.com and `official` is none.
    fn discogs_to_ask<'a>(
        &self,
        server: CatalogServer,
        official: Option<&'a DiscogsClient>,
    ) -> Cow<'a, DiscogsClient> {
        self.discogs_of(server, official)
            .expect("a session asks discogs.com only where it has a key")
    }

    /// The release `release_id` and its raw JSON.
    pub(crate) async fn musicbrainz_release(
        &self,
        server: CatalogServer,
        release_id: &str,
        class: CallClass,
    ) -> Result<(MbReleaseResponse, String), MusicBrainzError> {
        self.musicbrainz_of(server).lookup_release_by_id(release_id, class).await
    }

    pub(crate) async fn musicbrainz_release_group_json(
        &self,
        server: CatalogServer,
        release_group_id: &str,
        class: CallClass,
    ) -> Result<String, MusicBrainzError> {
        self.musicbrainz_of(server).fetch_release_group_json(release_group_id, class).await
    }

    pub(crate) async fn musicbrainz_discogs_pages(
        &self,
        server: CatalogServer,
        pages: &[DiscogsPage],
        class: CallClass,
    ) -> Result<HashMap<DiscogsPage, Vec<String>>, MusicBrainzError> {
        self.musicbrainz_of(server).lookup_discogs_pages(pages, class).await
    }

    /// The releases a Disc ID is registered against; none where the server
    /// knows no such disc.
    pub(crate) async fn musicbrainz_discid_releases(
        &self,
        server: CatalogServer,
        discid: &str,
        class: CallClass,
    ) -> Result<Vec<(MbReleaseResponse, String)>, MusicBrainzError> {
        match self.musicbrainz_of(server).lookup_by_discid(discid, class).await {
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
        self.musicbrainz_of(server).search_recordings_by_isrcs(isrcs, class).await
    }

    pub(crate) async fn musicbrainz_release_search(
        &self,
        server: CatalogServer,
        params: &ReleaseSearchParams,
        class: CallClass,
    ) -> Result<Vec<SearchRelease>, MusicBrainzError> {
        self.musicbrainz_of(server).search_releases_with_params(params, class).await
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
        self.discogs_to_ask(server, official).get_release(id, class).await
    }

    /// A master and its raw JSON.
    pub(crate) async fn discogs_master(
        &self,
        official: Option<&DiscogsClient>,
        server: CatalogServer,
        master_id: &str,
        class: CallClass,
    ) -> Result<(DiscogsMaster, String), DiscogsError> {
        self.discogs_to_ask(server, official).get_master(master_id, class).await
    }

    pub(crate) async fn discogs_search(
        &self,
        official: Option<&DiscogsClient>,
        server: CatalogServer,
        params: &DiscogsSearchParams,
        class: CallClass,
    ) -> Result<Vec<DiscogsSearchResult>, DiscogsError> {
        self.discogs_to_ask(server, official).search_with_params(params, class).await
    }
}

#[cfg(test)]
#[path = "asking_tests.rs"]
mod tests;
