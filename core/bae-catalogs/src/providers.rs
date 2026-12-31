//! The services bae asks about releases, one of each for the app's life: each
//! catalog's official service, and in a build that has them our mirrors.
//!
//! Each owns its rate limit and the answers it has already had, so there is
//! exactly one for each server per app: two objects for one server would each
//! let a request through at that server's rate, and answer the same question
//! twice. The app builds [`Providers`] when it starts and hands it to the
//! library, which asks it everything a provider answers. A test builds its own
//! and shares nothing with any other test.

use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet};
use std::future::Future;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

use crate::catalog::{Catalog, LookupCatalog};
use crate::discogs::client::{
    Discogs, DiscogsClient, DiscogsError, DiscogsSearchParams, DiscogsValidationObserver,
};
use crate::failure::Failure;
use crate::musicbrainz::{DiscogsPage, MusicBrainz, ReleaseSearchParams};
use crate::payloads::{DiscIdRelease, ReadDepth, ReadServers, ReleasePayloads};
use crate::person_sources::FetchedSource;
use crate::rate_limiter::{CallClass, CallWork};
use crate::records::LookupRef;
use crate::remote_image::RemoteCover;
use crate::search::MetadataResult;
use crate::servers::{AskedServers, BuildServers, CatalogServer};
use crate::wikidata::Wikidata;
use crate::CatalogError;
use bae_diagnostics::Diagnostics;
use bae_util::http::Http;
use tracing::{debug, warn};

mod asking;

/// A part of bae that names work a person awaits, each its own set.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Awaiting {
    /// The identification of the candidate the person looks at.
    Identification,
    /// The download of the data of the people on a release the person looks
    /// at.
    PersonDownloads,
    /// The albums and works of the people whose pages are open.
    ArtistLists,
}

#[derive(Clone)]
pub struct Providers {
    /// The transport every provider sends on, and what the Cover Art Archive
    /// galleries are fetched with — the archive has no rate to keep or answers
    /// worth holding, so it needs nothing of its own.
    http: Http,
    /// The catalogs at each server this build has.
    catalogs: BTreeMap<CatalogServer, Catalogs>,
    wikidata: Arc<Wikidata>,
    /// The number the next piece of work these providers' limiters tell apart
    /// is known by.
    next_work: Arc<AtomicU64>,
    /// The work each part of bae says a person awaits.
    awaited: Arc<Mutex<BTreeMap<Awaiting, BTreeSet<CallWork>>>>,
    /// Hears of a gallery request that fails on a fault in bae's own code;
    /// each provider reports its own requests.
    diagnostics: Diagnostics,
}

/// The catalogs at one server.
#[derive(Clone)]
struct Catalogs {
    musicbrainz: Arc<MusicBrainz>,
    discogs: Arc<Discogs>,
}

impl Providers {
    /// The official services, as a build with no mirrors asks them.
    pub fn new(http: Http, diagnostics: Diagnostics) -> Self {
        Self {
            catalogs: BTreeMap::from([(
                CatalogServer::Official,
                Catalogs {
                    musicbrainz: Arc::new(MusicBrainz::new(http.clone(), diagnostics.clone())),
                    discogs: Arc::new(Discogs::new(http.clone(), diagnostics.clone())),
                },
            )]),
            wikidata: Arc::new(Wikidata::new(http.clone(), diagnostics.clone())),
            http,
            next_work: Arc::default(),
            awaited: Arc::default(),
            diagnostics,
        }
    }

    /// These providers with our mirrors at `address` too, which makes them a
    /// build's that has both.
    pub fn with_mirrors(mut self, address: &str) -> Self {
        let musicbrainz = MusicBrainz::mirror(self.http.clone(), address, self.diagnostics.clone());
        let discogs = Discogs::mirror(self.http.clone(), address, self.diagnostics.clone());
        let mirrors = Catalogs { musicbrainz: Arc::new(musicbrainz), discogs: Arc::new(discogs) };
        self.catalogs.insert(CatalogServer::Mirror, mirrors);
        self
    }

    /// The servers this build has.
    pub fn build_servers(&self) -> BuildServers {
        if self.catalogs.contains_key(&CatalogServer::Mirror) {
            BuildServers::MirrorsAndOfficial
        } else {
            BuildServers::Official
        }
    }

    /// `gallery`, once a request of it that could not be made is reported as a
    /// bug.
    fn reporting_gallery(
        &self,
        gallery: Result<Vec<RemoteCover>, CatalogError>,
    ) -> Result<Vec<RemoteCover>, CatalogError> {
        if let Err(CatalogError::RemoteImage(error)) = &gallery {
            error.report_own_fault("Cover Art Archive gallery", &self.diagnostics);
        }
        gallery
    }

    /// Providers asking the services a test built and keeps: fakes it seeds
    /// with the answers it wants given, or clients whose requests it watches.
    /// `http` is the transport the Cover Art Archive galleries are fetched
    /// with.
    #[cfg(any(test, feature = "test-utils"))]
    pub fn for_test(
        http: Http,
        musicbrainz: Arc<MusicBrainz>,
        discogs: Arc<Discogs>,
        wikidata: Arc<Wikidata>,
    ) -> Self {
        let diagnostics = Diagnostics::noop();
        Self {
            http,
            catalogs: BTreeMap::from([(
                CatalogServer::Official,
                Catalogs { musicbrainz, discogs },
            )]),
            wikidata,
            next_work: Arc::default(),
            awaited: Arc::default(),
            diagnostics,
        }
    }

    /// These providers with the mirrors a test built and keeps.
    #[cfg(any(test, feature = "test-utils"))]
    pub fn with_test_mirrors(
        mut self,
        musicbrainz: Arc<MusicBrainz>,
        discogs: Arc<Discogs>,
    ) -> Self {
        self.catalogs.insert(CatalogServer::Mirror, Catalogs { musicbrainz, discogs });
        self
    }

    /// The person whose Wikidata item is `item`.
    pub(crate) async fn fetch_wikidata_person(
        &self,
        item: &str,
        class: CallClass,
    ) -> Result<crate::wikidata::PersonEntity, crate::wikidata::WikidataError> {
        self.wikidata.fetch_person(item, class).await
    }

    /// The Wikidata item `item`, as its raw JSON.
    pub(crate) async fn fetch_wikidata_entity(
        &self,
        item: &str,
        class: CallClass,
    ) -> Result<String, crate::wikidata::WikidataError> {
        self.wikidata.fetch_entity(item, class).await
    }

    /// The summary of a Wikipedia page, if the page has one.
    pub(crate) async fn fetch_wikipedia_summary(
        &self,
        language: &str,
        title: &str,
        class: CallClass,
    ) -> Result<Option<crate::wikidata::WikipediaSummary>, crate::wikidata::WikidataError> {
        self.wikidata.fetch_wikipedia_summary(language, title, class).await
    }

    /// A piece of work no other call of these providers is part of, whose
    /// calls a person can come to await.
    pub fn new_work(&self) -> CallWork {
        CallWork(self.next_work.fetch_add(1, Ordering::Relaxed))
    }

    /// Make `works` the work a person awaits now as far as `by` knows: every
    /// provider admits the calls of the work each part says is awaited, those
    /// already waiting included, ahead of all others, and any other work's
    /// calls at their own class again.
    pub fn await_work(&self, by: Awaiting, works: &BTreeSet<CallWork>) {
        // Held while the providers take the union, so that two parts that
        // change their sets at once leave each provider with both.
        let mut awaited = self.awaited.lock().expect("awaited work lock poisoned");
        awaited.insert(by, works.clone());
        let all: BTreeSet<CallWork> = awaited.values().flatten().copied().collect();
        self.wikidata.await_work(&all);
        for catalogs in self.catalogs.values() {
            catalogs.musicbrainz.await_work(&all);
            catalogs.discogs.await_work(&all);
        }
    }

    /// Return once MusicBrainz keeps a call of `work` waiting by turning
    /// everyone away, with `waiting`, or once it no longer does, without.
    pub async fn musicbrainz_held_up(&self, work: CallWork, waiting: bool) {
        self.catalogs[&CatalogServer::Official].musicbrainz.held_up(work, waiting).await;
    }

    /// Run `asking`, whose calls are part of `work`, and `say` each time
    /// MusicBrainz begins or stops keeping one of them waiting by turning
    /// everyone away. Answers what `asking` answered, and whether the last
    /// thing said was that a call waits, which the caller's write of the
    /// answer ends. Gives `asking` up at the first `say` that fails.
    pub async fn saying_musicbrainz_waits<T, E, Said>(
        &self,
        work: CallWork,
        asking: impl Future<Output = T>,
        mut say: impl FnMut(bool) -> Said,
    ) -> Result<(T, bool), E>
    where
        Said: Future<Output = Result<(), E>>,
    {
        tokio::pin!(asking);
        let mut waiting = false;
        loop {
            tokio::select! {
                biased;
                answered = &mut asking => return Ok((answered, waiting)),
                () = self.musicbrainz_held_up(work, !waiting) => {
                    waiting = !waiting;
                    say(waiting).await?;
                }
            }
        }
    }

    /// A client asking Discogs with `api_key`, over this app's Discogs
    /// transport. `observer` hears what each call proves about the key.
    pub fn discogs_client(
        &self,
        api_key: String,
        observer: Option<DiscogsValidationObserver>,
    ) -> DiscogsClient {
        let discogs = self.catalogs[&CatalogServer::Official].discogs.clone();
        match observer {
            Some(observer) => DiscogsClient::with_observer(discogs, api_key, observer),
            None => DiscogsClient::new(discogs, api_key),
        }
    }
}

/// Why Discogs can't be asked: discogs.com wants a key, or the person switched
/// Discogs off.
pub(crate) fn no_discogs_server(discogs_wants_key: bool) -> CatalogError {
    if discogs_wants_key {
        CatalogError::DiscogsNotConfigured
    } else {
        CatalogError::SwitchedOff { catalog: Catalog::Discogs }
    }
}

/// One operation's view of the catalogs: the client for the library's stored
/// Discogs key, when there is one discogs.com may be asked with, the server
/// picked for each catalog, and the other providers a release fetch follows
/// links into.
#[derive(Clone)]
pub struct CatalogSession {
    client: Option<Arc<DiscogsClient>>,
    /// The servers picked that this session can ask. A read follows links into
    /// these catalogs, and always into its release's own.
    asked: AskedServers,
    /// Whether discogs.com is the server picked and this session has no key to
    /// ask it with.
    discogs_wants_key: bool,
    /// MusicBrainz at [`Self::people_server`].
    people_musicbrainz: Arc<MusicBrainz>,
    /// Discogs at [`Self::people_server`]: none where discogs.com is picked
    /// without a key.
    people_discogs: Option<DiscogsClient>,
    providers: crate::providers::Providers,
}

/// The server a session that asks `asked` asks `catalog` at for people.
fn people_server(asked: &AskedServers, catalog: LookupCatalog) -> CatalogServer {
    asked.of(catalog).unwrap_or(CatalogServer::Official)
}

impl CatalogSession {
    /// A session asking the official service of each of `asked` it can:
    /// Discogs only with `client`.
    pub fn new(
        client: Option<Arc<DiscogsClient>>,
        asked: Vec<LookupCatalog>,
        providers: Providers,
    ) -> Self {
        Self::with_servers(client, AskedServers::official(&asked), providers)
    }

    /// A session asking the servers of `asked` it can: discogs.com only with
    /// `client`, and a mirror only in a build that has mirrors.
    pub fn with_servers(
        client: Option<Arc<DiscogsClient>>,
        asked: AskedServers,
        providers: Providers,
    ) -> Self {
        let can_ask = |catalog, server| match (server, catalog) {
            (CatalogServer::Mirror, _) => providers.catalogs.contains_key(&CatalogServer::Mirror),
            (CatalogServer::Official, LookupCatalog::Discogs) => client.is_some(),
            (CatalogServer::Official, LookupCatalog::MusicBrainz) => true,
        };
        let discogs_wants_key =
            client.is_none() && asked.of(LookupCatalog::Discogs) == Some(CatalogServer::Official);
        let kept = |catalog| asked.of(catalog).filter(|server| can_ask(catalog, *server));
        let asked =
            AskedServers::new(kept(LookupCatalog::MusicBrainz), kept(LookupCatalog::Discogs));
        let musicbrainz_server = people_server(&asked, LookupCatalog::MusicBrainz);
        let people_musicbrainz = providers.catalogs[&musicbrainz_server].musicbrainz.clone();
        let discogs_server = people_server(&asked, LookupCatalog::Discogs);
        let people_discogs =
            providers.discogs_of(discogs_server, client.as_deref()).map(Cow::into_owned);
        Self { client, asked, discogs_wants_key, people_musicbrainz, people_discogs, providers }
    }

    /// The catalogs this session asks.
    pub fn asked(&self) -> Vec<LookupCatalog> {
        self.asked.catalogs()
    }

    /// The server a lookup of this session asks MusicBrainz at.
    fn musicbrainz_server(&self) -> Result<CatalogServer, CatalogError> {
        self.asked
            .of(LookupCatalog::MusicBrainz)
            .ok_or(CatalogError::SwitchedOff { catalog: Catalog::MusicBrainz })
    }

    /// Where a read of a release on `own` asks: its own catalog always, as
    /// whoever reads a release names its catalog — the official service when
    /// that catalog is switched off, which for Discogs takes a key — and
    /// another only when this session asks it.
    fn read_servers(&self, own: LookupCatalog) -> ReadServers {
        let server = |catalog: LookupCatalog| {
            let has_official = match catalog {
                LookupCatalog::MusicBrainz => true,
                LookupCatalog::Discogs => self.client.is_some(),
            };
            self.asked
                .of(catalog)
                .or((catalog == own && has_official).then_some(CatalogServer::Official))
        };
        ReadServers {
            musicbrainz: server(LookupCatalog::MusicBrainz),
            discogs: server(LookupCatalog::Discogs),
            discogs_wants_key: self.discogs_wants_key,
        }
    }

    /// The sources whose pictures a person browses on a person's *Pictures*,
    /// in the order the screen lists them. A build with mirrors lists Discogs'
    /// only with discogs.com the server picked, with a key or without one. A
    /// build without mirrors, which has no server to pick, always lists them.
    pub fn browsed_picture_sources(&self) -> &'static [FetchedSource] {
        let discogs = match self.providers.build_servers() {
            BuildServers::Official => true,
            BuildServers::MirrorsAndOfficial => {
                self.discogs_wants_key
                    || self.asked.of(LookupCatalog::Discogs) == Some(CatalogServer::Official)
            }
        };
        if discogs {
            &[FetchedSource::Commons, FetchedSource::Discogs]
        } else {
            &[FetchedSource::Commons]
        }
    }

    /// The server `catalog` is asked at for what is beyond finding and
    /// reading releases: people, their lists, and the albums and works on
    /// them. The server picked. baeium's switches decide none of this, so
    /// there a catalog switched off is asked at its own service.
    pub fn people_server(&self, catalog: LookupCatalog) -> CatalogServer {
        people_server(&self.asked, catalog)
    }

    /// Ask the sources the records of `request` lead to, discogs.com among
    /// them only when this session holds a key, publishing each one's state on
    /// `states`, which starts as [`SourcesSnapshot::asking`]. Returns once
    /// every source has answered. Each call is admitted as `class`.
    ///
    /// [`SourcesSnapshot::asking`]: crate::person_sources::SourcesSnapshot::asking
    pub async fn ask_person_sources(
        &self,
        request: crate::person_sources::PersonSourcesRequest,
        states: &tokio::sync::watch::Sender<crate::person_sources::SourcesSnapshot>,
        class: CallClass,
    ) {
        crate::person_sources::ask_sources(
            &self.providers,
            &self.people_musicbrainz,
            self.people_discogs.as_ref(),
            request,
            states,
            class,
        )
        .await;
    }

    /// Search each catalog this session can ask for `name`, typed into an
    /// artist picker, publishing on `states`, which starts searching, whether
    /// a busy MusicBrainz keeps the search waiting and then the people the
    /// catalogs found.
    pub async fn ask_people_search(
        &self,
        name: &str,
        states: &tokio::sync::watch::Sender<crate::artist_search::CatalogPeopleState>,
    ) {
        crate::artist_search::ask_catalog_people(
            &self.providers,
            &self.people_musicbrainz,
            self.people_discogs.as_ref(),
            &self.asked(),
            name,
            states,
        )
        .await;
    }

    /// Search `catalog` for `name`, publishing on `states`, which starts
    /// searching, whether a busy MusicBrainz keeps the search waiting and then
    /// what it found.
    pub async fn ask_artist_search(
        &self,
        catalog: LookupCatalog,
        name: &str,
        states: &tokio::sync::watch::Sender<crate::artist_search::CatalogSearchState>,
    ) {
        crate::artist_search::ask_catalog_artists(
            &self.providers,
            &self.people_musicbrainz,
            self.people_discogs.as_ref(),
            catalog,
            name,
            states,
        )
        .await;
    }

    /// The release that the page of the listed album `key` shows its tracks and credits from,
    /// with every document its reading follows. discogs.com answers only a session that
    /// holds a key.
    pub async fn read_listed_album(
        &self,
        key: &crate::listed_albums::ListedAlbumKey,
        class: CallClass,
    ) -> Result<crate::source_release::SourceRelease, CatalogError> {
        let release = self.release_of_listed_album(key, class).await?;
        // The listed album's own catalog is asked whatever is switched on, so
        // only the missing key keeps discogs.com from being asked.
        if release.catalog() == LookupCatalog::Discogs && self.people_discogs.is_none() {
            return Err(CatalogError::DiscogsNotConfigured);
        }
        let read = self.fetch_payloads(&release, ReadDepth::Complete, class).await?.extract()?;
        // The page keeps what it reads for good, so a track with no title fails the read.
        let mut tracks = read.mediums.iter().flat_map(|medium| medium.tracks());
        if tracks.any(|track| track.title.is_none()) {
            return Err(CatalogError::SourceData {
                catalog: key.catalog().catalog(),
                detail: format!("a track of the release of {key:?} has no title"),
            });
        }
        Ok(read)
    }

    /// The work that the page of the lacked work `work_key` shows, as MusicBrainz states
    /// it.
    pub async fn read_listed_work(
        &self,
        work_key: &str,
        class: CallClass,
    ) -> Result<crate::source_release::SourceWork, CatalogError> {
        let work = self.people_musicbrainz.listed_work(work_key, class).await?;
        Ok(crate::musicbrainz_mapper::source_work_alone(&work))
    }

    /// The release that [`Self::read_listed_album`] reads of `key`.
    pub(crate) async fn release_of_listed_album(
        &self,
        key: &crate::listed_albums::ListedAlbumKey,
        class: CallClass,
    ) -> Result<LookupRef, CatalogError> {
        crate::listed_albums::release_of(
            &self.people_musicbrainz,
            self.people_discogs.as_ref(),
            key,
            class,
        )
        .await
    }

    /// One call of the list `list` of the catalog artist `artist_key`, from
    /// the position `from` that the call before it gave, 0 to start.
    /// discogs.com answers only a session that holds a key. An artist that a
    /// mirror lacks fails the list's first call as absent.
    pub async fn read_artist_list(
        &self,
        list: crate::artist_lists::ArtistList,
        artist_key: &str,
        from: u32,
        class: CallClass,
    ) -> Result<crate::artist_lists::ListRead, CatalogError> {
        crate::artist_lists::read_list(
            &self.people_musicbrainz,
            self.people_discogs.as_ref(),
            list,
            artist_key,
            from,
            class,
        )
        .await
    }

    /// The albums the releases or recordings of `targets` are on, with the
    /// roles held on them ([`crate::artist_lists`]).
    pub async fn resolve_roles(
        &self,
        kind: crate::artist_lists::RoleTargetKind,
        targets: &BTreeMap<String, Vec<bae_types::credit_role::CreditRole>>,
        class: CallClass,
    ) -> Result<Vec<crate::artist_lists::ListedItem>, CatalogError> {
        crate::artist_lists::resolve_roles(&self.people_musicbrainz, kind, targets, class).await
    }

    /// Ask MusicBrainz for releases matching `params`.
    pub async fn search_musicbrainz(
        &self,
        params: ReleaseSearchParams,
        class: CallClass,
    ) -> Result<Vec<MetadataResult>, CatalogError> {
        let server = self.musicbrainz_server()?;
        crate::search::search_mb(&self.providers, server, params, class).await
    }

    /// The releases MusicBrainz lists under the disc ID `discid`, each with
    /// its document as the answer states it.
    pub async fn lookup_musicbrainz_discid(
        &self,
        discid: &str,
        class: CallClass,
    ) -> Result<Vec<(MetadataResult, DiscIdRelease)>, Failure> {
        let server = self.musicbrainz_server().map_err(asked_nothing)?;
        crate::search::lookup_by_discid(&self.providers, server, discid, class).await
    }

    /// The releases MusicBrainz lists the recordings `isrcs` on.
    pub async fn lookup_musicbrainz_isrcs(
        &self,
        isrcs: &[String],
        class: CallClass,
    ) -> Result<Vec<MetadataResult>, Failure> {
        let server = self.musicbrainz_server().map_err(asked_nothing)?;
        crate::search::lookup_by_isrcs(&self.providers, server, isrcs, class).await
    }

    pub(crate) async fn search_discogs(
        &self,
        params: DiscogsSearchParams,
        class: CallClass,
    ) -> Result<Vec<crate::search::MetadataResult>, CatalogError> {
        let server = self
            .asked
            .of(LookupCatalog::Discogs)
            .ok_or_else(|| no_discogs_server(self.discogs_wants_key))?;
        let client = self.client.as_deref();
        Ok(crate::search::search_discogs(&self.providers, client, server, params, class).await?)
    }

    /// The selected release and the documents it links to, as far as `depth`
    /// follows them.
    pub async fn fetch_payloads(
        &self,
        release: &LookupRef,
        depth: ReadDepth,
        class: CallClass,
    ) -> Result<ReleasePayloads, CatalogError> {
        crate::payloads::fetch_documents(
            &self.providers,
            self.client.as_deref(),
            self.read_servers(release.catalog()),
            release,
            depth,
            class,
        )
        .await
    }

    /// A release a Disc ID lookup returned, read for an identify run from
    /// that answer, and the documents it links to as far as such a read
    /// follows them.
    pub async fn read_disc_id_release(
        &self,
        answered: &DiscIdRelease,
        class: CallClass,
    ) -> Result<ReleasePayloads, CatalogError> {
        let servers = self.read_servers(answered.release().catalog());
        let client = self.client.as_deref();
        crate::payloads::read_disc_id_release(&self.providers, client, servers, answered, class)
            .await
    }

    /// Whether the covers of releases are asked of discogs.com, which they are
    /// where it is the server picked. [`CatalogError::DiscogsNotConfigured`]
    /// where discogs.com wants a key and there is none to ask it with.
    fn asks_discogs_com_for_pictures(&self) -> Result<bool, CatalogError> {
        if self.asked.of(LookupCatalog::Discogs) == Some(CatalogServer::Official) {
            Ok(true)
        } else if self.discogs_wants_key {
            Err(CatalogError::DiscogsNotConfigured)
        } else {
            Ok(false)
        }
    }

    /// The pictures discogs.com lists for the release or master `page`: what
    /// is asked of it where a document was read from our mirror, which has
    /// none. A page discogs.com has deleted or merged since the mirror read it
    /// lists none, and so does every page while discogs.com is not the server
    /// picked. [`CatalogError::DiscogsNotConfigured`] without a key to ask it
    /// with.
    pub async fn discogs_pictures(
        &self,
        page: &DiscogsPage,
        class: CallClass,
    ) -> Result<Vec<RemoteCover>, CatalogError> {
        if !self.asks_discogs_com_for_pictures()? {
            debug!("discogs.com is not the server picked, so no picture of page {page:?} is asked");
            return Ok(Vec::new());
        }
        let client =
            self.client.as_ref().expect("a session asks discogs.com only where it has a key");
        let listed = match page {
            DiscogsPage::Release(id) => {
                client.get_release(id, class).await.map(|(release, _)| release.covers)
            }
            DiscogsPage::Master(id) => {
                client.get_master(id, class).await.map(|(master, _)| master.covers)
            }
        };
        match listed.map_err(CatalogError::from) {
            Err(error) if error.is_absent() => {
                debug!("discogs.com has no page {page:?}, so it lists no picture");
                Ok(Vec::new())
            }
            listed => listed,
        }
    }

    /// The pictures discogs.com lists for the release `release_id`, then for
    /// its master, where discogs.com is the server picked. A release
    /// discogs.com no longer has names no master, so the master asked for is
    /// then `stored_master`, the one the library's record of the release
    /// names.
    pub async fn release_covers(
        &self,
        release_id: &str,
        stored_master: Option<&str>,
        class: CallClass,
    ) -> Result<Vec<RemoteCover>, CatalogError> {
        if !self.asks_discogs_com_for_pictures()? {
            debug!("discogs.com is not the server picked, so no picture of release {release_id} is asked");
            return Ok(Vec::new());
        }
        let client =
            self.client.as_ref().expect("a session asks discogs.com only where it has a key");
        let release = client.get_release(release_id, class).await.map_err(CatalogError::from);
        let (mut covers, master_id) = match release {
            Ok((release, _)) => (release.covers, release.master_id),
            Err(error) if error.is_absent() => {
                debug!("discogs.com has no release {release_id}, so it lists no picture");
                (Vec::new(), stored_master.map(str::to_string))
            }
            Err(error) => return Err(error),
        };
        if let Some(master_id) = master_id {
            for cover in self.discogs_pictures(&DiscogsPage::Master(master_id), class).await? {
                crate::remote_image::push_unique_cover(&mut covers, cover);
            }
        }
        Ok(covers)
    }

    /// The archive's images of a MusicBrainz release, then of its group.
    pub async fn musicbrainz_gallery(
        &self,
        release_id: &str,
        group_id: Option<&str>,
    ) -> Result<Vec<RemoteCover>, CatalogError> {
        let gallery =
            crate::remote_image::musicbrainz_gallery(&self.providers.http, release_id, group_id)
                .await;
        self.providers.reporting_gallery(gallery)
    }

    pub async fn musicbrainz_group_gallery(
        &self,
        group_id: &str,
    ) -> Result<Vec<RemoteCover>, CatalogError> {
        let gallery =
            crate::remote_image::musicbrainz_group_gallery(&self.providers.http, group_id).await;
        self.providers.reporting_gallery(gallery)
    }

    /// Every image one pick's releases offer, the primary's first.
    pub async fn pick_gallery_covers(
        &self,
        primary: &crate::source_release::SourceRelease,
        partners: &[crate::source_release::SourceRelease],
    ) -> Result<Vec<RemoteCover>, CatalogError> {
        let gallery =
            crate::source_release::pick_gallery_covers(&self.providers.http, primary, partners)
                .await;
        self.providers.reporting_gallery(gallery)
    }

    /// What Discogs says of the stored key, or `None` without one to ask
    /// with.
    pub async fn validate(&self) -> Option<Result<DiscogsCheck, DiscogsError>> {
        let client = self.client.as_ref()?;
        Some(DiscogsCheck::of(client.validate_token(CallClass::REQUESTED).await))
    }
}

/// A lookup of a catalog the session asks no server of, which the callers
/// that hold the servers rule out.
fn asked_nothing(error: CatalogError) -> Failure {
    crate::search::lookup_or_internal(
        crate::search::provider_failure(&error),
        "looking up a catalog with no server to ask",
        &error,
    )
}

/// What a token-validation request proves about a key: Discogs accepted it,
/// rejected it, or could not be reached, which says nothing about the key.
#[derive(Debug)]
pub enum DiscogsCheck {
    Valid,
    Rejected,
    /// The request never reached Discogs, so the key is neither confirmed nor
    /// turned down; kept so the cause can be logged.
    Offline(DiscogsError),
}

impl DiscogsCheck {
    /// Read a token-validation request's outcome. A request that never
    /// reached Discogs is [`Self::Offline`]. Discogs answering with anything
    /// else that is no verdict on the key (an error status, a missing
    /// release, an unreadable body) is not the person being offline, so it
    /// comes back as the error, warned with its cause.
    pub fn of(result: Result<(), DiscogsError>) -> Result<Self, DiscogsError> {
        match result {
            Ok(()) => Ok(Self::Valid),
            Err(DiscogsError::InvalidApiKey) => Ok(Self::Rejected),
            Err(error @ DiscogsError::Transport(_)) => {
                warn!("Discogs couldn't be reached to check the key: {error}");
                Ok(Self::Offline(error))
            }
            Err(
                error @ (DiscogsError::Provider { .. }
                | DiscogsError::NotFound
                | DiscogsError::Serialization(_)),
            ) => {
                warn!("Discogs gave no verdict on the key: {error}");
                Err(error)
            }
        }
    }
}

#[cfg(test)]
#[path = "providers_tests.rs"]
mod tests;
