//! Asking a catalog's sources for one request, in the order a library asks
//! them: the next source where one fails, or has no page under the id asked
//! for, and the official MusicBrainz service waited out where nothing else
//! answered while it turned everyone away.

use std::collections::HashMap;
use std::fmt::Debug;
use std::future::Future;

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
use crate::sources::{AskFrom, CatalogService};
use bae_util::http::TransportFailure;
use tracing::{debug, warn};

/// What a source's failure to answer leaves the asking to do.
enum After {
    /// The source gave way while it turns everyone away, so it has not
    /// answered: ask the others, and wait for it where none of them answers.
    GaveWay,
    /// The source has no page under the id asked for: ask the next.
    NoPage,
    /// The source failed: ask the next.
    Failed,
    /// The failure is bae's own, which another source would meet too.
    Stop,
}

/// A catalog client's error, as the asking of its sources reads it.
trait SourceError: std::fmt::Display {
    fn after(&self) -> After;
}

impl SourceError for MusicBrainzError {
    fn after(&self) -> After {
        match self {
            Self::TurnedAway => After::GaveWay,
            Self::Request(_) | Self::NothingAsked(_) => After::Stop,
            Self::NotFound(_) => After::NoPage,
            Self::Network(_)
            | Self::Redirected(_)
            | Self::Timeout
            | Self::Provider { .. }
            | Self::Other(_)
            | Self::ErrorAnswer(_) => After::Failed,
        }
    }
}

impl SourceError for DiscogsError {
    fn after(&self) -> After {
        match self {
            Self::Transport(error)
                if TransportFailure::of(error) == TransportFailure::Unmakeable =>
            {
                After::Stop
            }
            Self::Transport(_)
            | Self::Provider { .. }
            | Self::InvalidApiKey
            | Self::Serialization(_) => After::Failed,
            Self::NotFound => After::NoPage,
        }
    }
}

/// The sources one lookup asks of a catalog, in the order it asks them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct SourceOrder {
    /// In the order asked; never empty.
    services: Vec<CatalogService>,
    /// Whether the official service gives way while it turns everyone away:
    /// the person's order asks it first, with another source after it.
    gives_way: bool,
}

impl SourceOrder {
    /// `services`, which are in the person's order, asked from `from`; `None`
    /// where there are none.
    pub(crate) fn new(services: &[CatalogService], from: AskFrom) -> Option<Self> {
        let first = *services.first()?;
        let gives_way =
            from == AskFrom::First && services.len() > 1 && first == CatalogService::Official;
        let mut services = services.to_vec();
        if from == AskFrom::Next {
            services.rotate_left(1);
        }
        Some(Self { services, gives_way })
    }

    /// What the first source that answers says, with which source that was.
    /// Where none does, the failure of the last one asked. `request` names what
    /// is asked, for the log, and `client_of` is what each source is asked
    /// with.
    async fn ask<'a, Client: 'a, T, E, Asked>(
        &self,
        class: CallClass,
        request: &(impl Debug + Sync),
        client_of: impl Fn(CatalogService) -> &'a Client,
        ask: impl Fn(&'a Client, CallClass) -> Asked,
    ) -> Result<(T, CatalogService), E>
    where
        E: SourceError,
        Asked: Future<Output = Result<T, E>>,
    {
        let mut turned_away = None;
        let mut failed = None;
        for &service in &self.services {
            let gives_way = self.gives_way && service == CatalogService::Official;
            let class = if gives_way { class.giving_way() } else { class };
            match ask(client_of(service), class).await {
                Ok(answer) => return Ok((answer, service)),
                Err(error) => match error.after() {
                    After::GaveWay => turned_away = Some(service),
                    After::NoPage => {
                        debug!(source = ?service, ?request, "A catalog source has no such page");
                        failed = Some(error);
                    }
                    After::Failed => {
                        warn!(source = ?service, ?request, %error, "A catalog source failed");
                        failed = Some(error);
                    }
                    After::Stop => return Err(error),
                },
            }
        }
        match turned_away {
            // Nothing else answered, so the answer waited for is the official
            // service's.
            Some(service) => ask(client_of(service), class).await.map(|answer| (answer, service)),
            None => Err(failed.expect("a source is asked, and it failed")),
        }
    }
}

/// What a source of Discogs is asked with: `official` holds the library's key,
/// and `mirror` sends none.
fn discogs_client_of<'a>(
    service: CatalogService,
    official: Option<&'a DiscogsClient>,
    mirror: Option<&'a DiscogsClient>,
) -> &'a DiscogsClient {
    match service {
        CatalogService::Official => official,
        CatalogService::Mirror => mirror,
    }
    .expect("a session's order names only the sources it has a client for")
}

/// What the first MusicBrainz source of `order` that answers says.
async fn ask_musicbrainz<'a, T, Asked>(
    providers: &'a Providers,
    order: &SourceOrder,
    class: CallClass,
    request: &(impl Debug + Sync),
    ask: impl Fn(&'a MusicBrainz, CallClass) -> Asked,
) -> Result<T, MusicBrainzError>
where
    Asked: Future<Output = Result<T, MusicBrainzError>>,
{
    let client_of = |service| match service {
        CatalogService::Official => &*providers.musicbrainz,
        CatalogService::Mirror => {
            &*providers.mirrors.as_ref().expect("a mirror is asked where one is built").musicbrainz
        }
    };
    Ok(order.ask(class, request, client_of, ask).await?.0)
}

impl Providers {
    /// The client asking our Discogs mirror, which sends no key, in a build
    /// that has one.
    fn mirror_discogs_client(&self) -> Option<DiscogsClient> {
        self.mirrors.as_ref().map(|mirrors| DiscogsClient::keyless(mirrors.discogs.clone()))
    }

    /// The release `release_id` and its raw JSON.
    pub(crate) async fn musicbrainz_release(
        &self,
        order: &SourceOrder,
        release_id: &str,
        class: CallClass,
    ) -> Result<(MbReleaseResponse, String), MusicBrainzError> {
        let request = ("MusicBrainz release", release_id);
        ask_musicbrainz(self, order, class, &request, |client, class| {
            client.lookup_release_by_id(release_id, class)
        })
        .await
    }

    pub(crate) async fn musicbrainz_release_group_json(
        &self,
        order: &SourceOrder,
        release_group_id: &str,
        class: CallClass,
    ) -> Result<String, MusicBrainzError> {
        let request = ("MusicBrainz release group", release_group_id);
        ask_musicbrainz(self, order, class, &request, |client, class| {
            client.fetch_release_group_json(release_group_id, class)
        })
        .await
    }

    pub(crate) async fn musicbrainz_discogs_pages(
        &self,
        order: &SourceOrder,
        pages: &[DiscogsPage],
        class: CallClass,
    ) -> Result<HashMap<DiscogsPage, Vec<String>>, MusicBrainzError> {
        let request = ("MusicBrainz links of Discogs pages", pages);
        ask_musicbrainz(self, order, class, &request, |client, class| {
            client.lookup_discogs_pages(pages, class)
        })
        .await
    }

    /// The releases a Disc ID is registered against; none where the source
    /// that answered knows no such disc.
    pub(crate) async fn musicbrainz_discid_releases(
        &self,
        order: &SourceOrder,
        discid: &str,
        class: CallClass,
    ) -> Result<Vec<(MbReleaseResponse, String)>, MusicBrainzError> {
        let request = ("MusicBrainz Disc ID", discid);
        ask_musicbrainz(self, order, class, &request, |client, class| async move {
            match client.lookup_by_discid(discid, class).await {
                Err(MusicBrainzError::NotFound(_)) => Ok(Vec::new()),
                answer => answer,
            }
        })
        .await
    }

    pub(crate) async fn musicbrainz_isrc_recordings(
        &self,
        order: &SourceOrder,
        isrcs: &[String],
        class: CallClass,
    ) -> Result<Vec<SearchRecording>, MusicBrainzError> {
        let request = ("MusicBrainz ISRCs", isrcs);
        ask_musicbrainz(self, order, class, &request, |client, class| {
            client.search_recordings_by_isrcs(isrcs, class)
        })
        .await
    }

    pub(crate) async fn musicbrainz_release_search(
        &self,
        order: &SourceOrder,
        params: &ReleaseSearchParams,
        class: CallClass,
    ) -> Result<Vec<SearchRelease>, MusicBrainzError> {
        let request = ("MusicBrainz search", params);
        ask_musicbrainz(self, order, class, &request, |client, class| {
            client.search_releases_with_params(params, class)
        })
        .await
    }

    /// A release, its raw JSON, and the source that answered. `official` asks
    /// discogs.com with the library's key.
    pub(crate) async fn discogs_release(
        &self,
        official: Option<&DiscogsClient>,
        order: &SourceOrder,
        id: &str,
        class: CallClass,
    ) -> Result<((DiscogsRelease, String), CatalogService), DiscogsError> {
        let mirror = self.mirror_discogs_client();
        let client_of = |service| discogs_client_of(service, official, mirror.as_ref());
        let request = ("Discogs release", id);
        order.ask(class, &request, client_of, |client, class| client.get_release(id, class)).await
    }

    /// A master, its raw JSON, and the source that answered.
    pub(crate) async fn discogs_master(
        &self,
        official: Option<&DiscogsClient>,
        order: &SourceOrder,
        master_id: &str,
        class: CallClass,
    ) -> Result<((DiscogsMaster, String), CatalogService), DiscogsError> {
        let mirror = self.mirror_discogs_client();
        let client_of = |service| discogs_client_of(service, official, mirror.as_ref());
        let request = ("Discogs master", master_id);
        order
            .ask(class, &request, client_of, |client, class| client.get_master(master_id, class))
            .await
    }

    pub(crate) async fn discogs_search(
        &self,
        official: Option<&DiscogsClient>,
        order: &SourceOrder,
        params: &DiscogsSearchParams,
        class: CallClass,
    ) -> Result<Vec<DiscogsSearchResult>, DiscogsError> {
        let mirror = self.mirror_discogs_client();
        let client_of = |service| discogs_client_of(service, official, mirror.as_ref());
        let asked = order
            .ask(class, &("Discogs search", params), client_of, |client, class| {
                client.search_with_params(params, class)
            })
            .await?;
        Ok(asked.0)
    }
}

#[cfg(test)]
#[path = "asking_tests.rs"]
mod tests;
