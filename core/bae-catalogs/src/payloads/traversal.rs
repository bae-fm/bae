use super::*;
use crate::discogs::client::DiscogsClient;
use crate::providers::{Providers, SourceOrder};
use crate::source_release::UnfetchedReason;
use crate::sources::CatalogService;
use crate::LookupFailure;
use bae_diagnostics::UiErrorCategory;
use std::collections::{HashMap, HashSet, VecDeque};

pub(super) type DocumentKey = (PayloadSource, String);

/// The related entities named by one document — the edges a fetch follows. It
/// never enumerates an album's pressings. A lookup by Discogs address is no
/// document's edge: the walk of a Discogs release starts with its own (see
/// [`own_addresses`]).
pub(super) fn related_documents(
    source: PayloadSource,
    json: &str,
) -> Result<Vec<DocumentKey>, CatalogError> {
    let mut next = Vec::new();
    let (urls, album) = match source {
        PayloadSource::MusicBrainz | PayloadSource::MusicBrainzDiscogsXref => {
            let release: MbReleaseResponse = serde_json::from_str(json).map_err(mb_data)?;
            if source == PayloadSource::MusicBrainzDiscogsXref {
                next.push((PayloadSource::MusicBrainz, release.id.clone()));
            }
            if let Some(group) = &release.release_group {
                next.push((PayloadSource::MusicBrainzReleaseGroup, group.id.clone()));
            }
            if let Some(relations) =
                release.release_group.as_ref().and_then(|group| group.relations.as_ref())
            {
                for page in
                    crate::musicbrainz::relation_urls(relations).filter_map(parse_catalog_url)
                {
                    if let Some(request) = page_document(&page, true) {
                        next.push(request);
                    }
                }
            }
            (
                crate::musicbrainz::relation_urls(&release.relations)
                    .map(str::to_owned)
                    .collect::<Vec<_>>(),
                false,
            )
        }
        PayloadSource::MusicBrainzReleaseGroup | PayloadSource::MusicBrainzDiscogsMasterXref => {
            let group = crate::musicbrainz::parse_release_group(json).map_err(mb_data)?;
            if source == PayloadSource::MusicBrainzDiscogsMasterXref {
                next.push((PayloadSource::MusicBrainzReleaseGroup, group.id.clone()));
            }
            (crate::musicbrainz::relation_urls(&group.relations).map(str::to_owned).collect(), true)
        }
        PayloadSource::Discogs => {
            let release = crate::discogs::documents::parse_discogs_release_json(json)?;
            if let Some(master) = release.master_id {
                next.push((PayloadSource::DiscogsMaster, master));
            }
            (Vec::new(), false)
        }
        PayloadSource::DiscogsMaster => {
            crate::discogs::documents::parse_discogs_master_json(json)?;
            (Vec::new(), true)
        }
        PayloadSource::Wikidata => {
            let item = crate::wikidata::parse_entity(json).map_err(|error| {
                CatalogError::SourceData { catalog: Catalog::Wikidata, detail: error.to_string() }
            })?;
            for page in item.catalog_pages() {
                if let Some(request) = page_document(&page, true) {
                    next.push(request);
                }
            }
            (Vec::new(), true)
        }
    };
    for page in urls.iter().filter_map(|url| parse_catalog_url(url)) {
        if let Some(request) = page_document(&page, album) {
            next.push(request);
        }
    }
    let mut seen = HashSet::new();
    next.retain(|key| seen.insert(key.clone()));
    next.sort_by(|left, right| (left.0.as_str(), &left.1).cmp(&(right.0.as_str(), &right.1)));
    Ok(next)
}

/// Optional documents have one admission policy: a parser failure discards
/// that document. The required anchor still uses `related_documents`
/// directly.
pub(super) fn supporting_document_edges(
    source: PayloadSource,
    key: &str,
    json: &str,
) -> Option<Vec<DocumentKey>> {
    match related_documents(source, json) {
        Ok(edges) => Some(edges),
        Err(error) => {
            warn!(?source, entity = key, %error, "Skipping malformed supporting metadata document");
            None
        }
    }
}

/// The lookups by Discogs address a read of a Discogs release asks: which
/// MusicBrainz release links its page, and which release group its master's.
/// Its own page states its master, so the walk holds both at once and asks
/// them together. A read of a MusicBrainz release asks by no address: its own
/// document states its links, and a Discogs release or master it names takes
/// nothing from what else MusicBrainz links there.
fn own_addresses(release: &LookupRef, master: Option<&DocumentKey>) -> Vec<DocumentKey> {
    match release.catalog() {
        LookupCatalog::MusicBrainz => Vec::new(),
        LookupCatalog::Discogs => master
            .map(|(_, master)| (PayloadSource::MusicBrainzDiscogsMasterXref, master.clone()))
            .into_iter()
            .chain([(PayloadSource::MusicBrainzDiscogsXref, release.key().to_string())])
            .collect(),
    }
}

fn mb_data(error: serde_json::Error) -> CatalogError {
    CatalogError::SourceData { catalog: Catalog::MusicBrainz, detail: error.to_string() }
}

fn page_document(page: &CatalogPage, album_context: bool) -> Option<DocumentKey> {
    let (source, reference) = match page {
        CatalogPage::Release(release) if !album_context => match release.catalog() {
            Catalog::Discogs => (PayloadSource::Discogs, release),
            Catalog::MusicBrainz => (PayloadSource::MusicBrainz, release),
            Catalog::Wikidata => (PayloadSource::Wikidata, release),
            _ => return None,
        },
        CatalogPage::Release(release) => match release.catalog() {
            Catalog::Wikidata => (PayloadSource::Wikidata, release),
            _ => return None,
        },
        CatalogPage::Group(album) => match album.catalog() {
            Catalog::Discogs => (PayloadSource::DiscogsMaster, album),
            Catalog::MusicBrainz => (PayloadSource::MusicBrainzReleaseGroup, album),
            Catalog::Wikidata => (PayloadSource::Wikidata, album),
            _ => return None,
        },
    };
    Some((source, reference.key().to_string()))
}

/// Own the graph walk independently of how each document is retrieved.
struct DocumentTraversal {
    payloads: ReleasePayloads,
    depth: ReadDepth,
    /// The release's own album page: its MusicBrainz release group or its
    /// Discogs master, as its own document names it.
    album: Option<DocumentKey>,
    queue: VecDeque<DocumentKey>,
    seen: HashSet<DocumentKey>,
    /// Documents named by one this walk read that its depth does not follow.
    stopped: Vec<DocumentKey>,
}

impl DocumentTraversal {
    fn new(release: &LookupRef, anchor: String, depth: ReadDepth) -> Result<Self, CatalogError> {
        let source = PayloadSource::release_of(release.catalog());
        let mut edges = related_documents(source, &anchor)?;
        let payloads = ReleasePayloads {
            release: release.clone(),
            anchor,
            supporting: Vec::new(),
            unfetched: Vec::new(),
            pictures_not_listed: Vec::new(),
        };
        // The release's own album page is on its own catalog.
        let album_page = match release.catalog() {
            LookupCatalog::MusicBrainz => PayloadSource::MusicBrainzReleaseGroup,
            LookupCatalog::Discogs => PayloadSource::DiscogsMaster,
        };
        let album = payloads.anchor_parent()?.map(|album| (album_page, album.key().to_string()));
        edges.extend(own_addresses(release, album.as_ref()));
        let mut traversal = Self {
            payloads,
            depth,
            album,
            queue: VecDeque::new(),
            seen: HashSet::from([(source, release.key().to_string())]),
            stopped: Vec::new(),
        };
        traversal.admit(None, edges);
        Ok(traversal)
    }

    /// Whether this walk follows the link `from` names to `to`; `from` is
    /// `None` for the release's own page. The one rule a read's depth
    /// decides.
    ///
    /// An identification read follows what the release's document and its
    /// album statements read: the release's own album page, and
    /// for a MusicBrainz release the Wikidata items and Discogs releases its
    /// own page and its release group's page link. A Discogs release's album
    /// statements are none, so nothing it links on MusicBrainz is followed.
    fn follows(&self, from: Option<&DocumentKey>, to: &DocumentKey) -> bool {
        match self.depth {
            ReadDepth::Complete => true,
            ReadDepth::Identification => {
                let musicbrainz = self.payloads.release.catalog() == LookupCatalog::MusicBrainz;
                match from {
                    None => {
                        self.album.as_ref() == Some(to)
                            || (musicbrainz
                                && matches!(to.0, PayloadSource::Wikidata | PayloadSource::Discogs))
                    }
                    Some(from) => {
                        musicbrainz
                            && self.album.as_ref() == Some(from)
                            && to.0 == PayloadSource::Wikidata
                    }
                }
            }
        }
    }

    /// Queue what `from` links that this walk follows, and set the rest aside.
    fn admit(&mut self, from: Option<&DocumentKey>, edges: Vec<DocumentKey>) {
        for edge in edges {
            if self.follows(from, &edge) {
                self.queue.push_back(edge);
            } else {
                self.stopped.push(edge);
            }
        }
    }

    /// What to ask for next. A lookup by Discogs address takes every other
    /// one the walk holds with it, so MusicBrainz is asked about them all in
    /// one request.
    fn next(&mut self) -> Option<Step> {
        while let Some(key) = self.queue.pop_front() {
            if !self.seen.insert(key.clone()) {
                continue;
            }
            let Some(page) = discogs_page(&key) else {
                return Some(Step::Document(key));
            };
            let (links, rest): (VecDeque<_>, VecDeque<_>) = std::mem::take(&mut self.queue)
                .into_iter()
                .partition(|queued| discogs_page(queued).is_some());
            self.queue = rest;
            let mut pages = vec![page];
            for link in links {
                if self.seen.insert(link.clone()) {
                    pages.extend(discogs_page(&link));
                }
            }
            return Some(Step::DiscogsPages(pages));
        }
        None
    }

    /// Take what asking for one document came to. A failure of bae's own
    /// fails the read.
    fn record(
        &mut self,
        source: PayloadSource,
        key: String,
        fetched: Result<Fetched, CatalogError>,
    ) -> Result<(), CatalogError> {
        match fetched {
            Ok(Fetched::Document(document)) => {
                if !document.lists_pictures {
                    self.payloads.pictures_not_listed(source, &key);
                }
                self.accept(SourcePayload::new(source, key, document.json))
            }
            Ok(Fetched::Absent) => {
                tracing::debug!(
                    ?source,
                    entity = key,
                    "Supporting metadata document does not exist"
                );
            }
            Ok(Fetched::NotAsked) => {
                tracing::debug!(
                    ?source,
                    entity = key,
                    "Supporting document is on a catalog this read does not ask"
                );
                self.missing(source, key, UnfetchedReason::NotAsked);
            }
            Ok(Fetched::FailedEarlier(failure)) => {
                tracing::debug!(
                    ?source,
                    entity = key,
                    "Supporting metadata document failed under another key"
                );
                self.missing(source, key, UnfetchedReason::Failed(failure));
            }
            Err(error) => {
                let Some(failure) = page_failure(&error) else {
                    return Err(error);
                };
                warn!(?source, entity = key, %error, "Supporting metadata could not be fetched");
                self.missing(source, key, UnfetchedReason::Failed(failure));
            }
        }
        Ok(())
    }

    fn accept(&mut self, document: SourcePayload) {
        if let Some(edges) =
            supporting_document_edges(document.source, &document.source_release_id, &document.json)
        {
            let from = (document.source, document.source_release_id.clone());
            self.admit(Some(&from), edges);
            self.payloads.supporting.push(document);
        }
    }

    fn missing(&mut self, source: PayloadSource, key: String, reason: UnfetchedReason) {
        self.payloads.unfetched.push(UnfetchedDocument { document: source, key, reason });
    }

    /// The documents the walk read, naming each one it set aside and never
    /// reached through another link as one it stopped short of.
    fn finish(mut self) -> ReleasePayloads {
        for (source, key) in std::mem::take(&mut self.stopped) {
            if self.seen.insert((source, key.clone())) {
                self.missing(source, key, UnfetchedReason::StoppedShort);
            }
        }
        self.payloads
    }
}

/// What the walk asks for in one go.
enum Step {
    Document(DocumentKey),
    /// The Discogs pages whose MusicBrainz counterparts the walk looks up by
    /// address, asked of MusicBrainz in one request.
    DiscogsPages(Vec<DiscogsPage>),
}

/// The Discogs page a lookup by Discogs address asks MusicBrainz about;
/// `None` for every other document.
fn discogs_page((source, key): &DocumentKey) -> Option<DiscogsPage> {
    match source {
        PayloadSource::MusicBrainzDiscogsXref => Some(DiscogsPage::Release(key.clone())),
        PayloadSource::MusicBrainzDiscogsMasterXref => Some(DiscogsPage::Master(key.clone())),
        _ => None,
    }
}

/// The document a lookup about `page` stands for: the MusicBrainz release or
/// release group its address is linked from.
fn page_key(page: DiscogsPage) -> DocumentKey {
    match page {
        DiscogsPage::Release(key) => (PayloadSource::MusicBrainzDiscogsXref, key),
        DiscogsPage::Master(key) => (PayloadSource::MusicBrainzDiscogsMasterXref, key),
    }
}

/// What asking for one document came to.
#[derive(Clone)]
enum Fetched {
    Document(Document),
    /// The catalog answered that there is none to give.
    Absent,
    /// The document is on a catalog this walk does not ask.
    NotAsked,
    /// The same entity was asked for under another key in this walk and its
    /// source failed, this way.
    FailedEarlier(LookupFailure),
}

/// How a document's source failed to give it, or `None` for a failure of
/// bae's own, such as a request it could not build. A document bae could not
/// read is its catalog's error: the walk goes on without it, and a later read
/// asks again.
fn page_failure(error: &CatalogError) -> Option<LookupFailure> {
    match error.category() {
        UiErrorCategory::CatalogLookupFailed { failure, .. } => Some(failure),
        UiErrorCategory::CatalogAnswerUnreadable { .. } => {
            Some(LookupFailure::Provider { status: None })
        }
        _ => None,
    }
}

/// The order a walk asks each catalog's sources in, and none for a catalog it
/// does not ask.
pub(crate) struct ReadOrders {
    /// Where a page is read by its id.
    pub(crate) musicbrainz: Option<SourceOrder>,
    /// Where MusicBrainz is asked what links a Discogs page. A source that
    /// links nothing has answered, so a run's second pass asks the next one
    /// here.
    pub(crate) links: Option<SourceOrder>,
    pub(crate) discogs: Option<SourceOrder>,
    /// Whether discogs.com is switched on with no key to ask it with, which is
    /// why a read with no source of Discogs has none.
    pub(crate) discogs_wants_key: bool,
}

struct FetchDocuments<'a> {
    providers: &'a Providers,
    /// The client asking discogs.com with the library's key, when there is
    /// one.
    discogs: Option<&'a DiscogsClient>,
    orders: ReadOrders,
    class: CallClass,
    /// What another key for a page already asked for comes to. A lookup by
    /// Discogs address leads to a MusicBrainz page the walk may reach by its
    /// own id too.
    answers: HashMap<DocumentKey, Fetched>,
}

/// A document a source gave, and, for a Discogs one, whether that source
/// lists its pictures.
#[derive(Clone)]
struct Document {
    json: String,
    lists_pictures: bool,
}

impl Document {
    fn of(json: String) -> Self {
        Self { json, lists_pictures: true }
    }

    fn discogs(json: String, answered: CatalogService) -> Self {
        Self { json, lists_pictures: answered == CatalogService::Official }
    }
}

impl<'a> FetchDocuments<'a> {
    fn new(
        providers: &'a Providers,
        discogs: Option<&'a DiscogsClient>,
        orders: ReadOrders,
        class: CallClass,
    ) -> Self {
        Self { providers, discogs, orders, class, answers: HashMap::new() }
    }

    /// The page of `source` under `id` as its catalog answers it, or `None`
    /// on a catalog this walk does not ask.
    async fn ask(&self, source: PayloadSource, id: &str) -> Result<Option<Document>, CatalogError> {
        let document = match source {
            PayloadSource::MusicBrainz => {
                let Some(order) = &self.orders.musicbrainz else {
                    return Ok(None);
                };
                Document::of(self.providers.musicbrainz_release(order, id, self.class).await?.1)
            }
            PayloadSource::MusicBrainzReleaseGroup => {
                let Some(order) = &self.orders.musicbrainz else {
                    return Ok(None);
                };
                let json =
                    self.providers.musicbrainz_release_group_json(order, id, self.class).await?;
                Document::of(json)
            }
            PayloadSource::Discogs => {
                let Some(order) = &self.orders.discogs else {
                    return Ok(None);
                };
                let ((_, json), answered) =
                    self.providers.discogs_release(self.discogs, order, id, self.class).await?;
                Document::discogs(json, answered)
            }
            PayloadSource::DiscogsMaster => {
                let Some(order) = &self.orders.discogs else {
                    return Ok(None);
                };
                let ((_, json), answered) =
                    self.providers.discogs_master(self.discogs, order, id, self.class).await?;
                Document::discogs(json, answered)
            }
            PayloadSource::MusicBrainzDiscogsXref | PayloadSource::MusicBrainzDiscogsMasterXref => {
                unreachable!("a lookup by Discogs address is asked with the walk's others")
            }
            PayloadSource::Wikidata => {
                Document::of(self.providers.fetch_wikidata_entity(id, self.class).await?)
            }
        };
        Ok(Some(document))
    }

    /// What the walk's one ask of this page comes to: a catalog answering
    /// that it has no such page has not failed. Another key for the page gets
    /// the same, without asking.
    async fn document(&mut self, source: PayloadSource, id: &str) -> Result<Fetched, CatalogError> {
        let key = (source, id.to_owned());
        if let Some(answer) = self.answers.get(&key) {
            return Ok(answer.clone());
        }
        let fetched = match self.ask(source, id).await {
            Ok(Some(document)) => Ok(Fetched::Document(document)),
            Ok(None) => Ok(Fetched::NotAsked),
            Err(error) if error.is_absent() => Ok(Fetched::Absent),
            Err(error) => Err(error),
        };
        let again = match &fetched {
            Ok(fetched) => Some(fetched.clone()),
            Err(error) => page_failure(error).map(Fetched::FailedEarlier),
        };
        if let Some(again) = again {
            self.answers.insert(key, again);
        }
        fetched
    }

    /// The MusicBrainz document each of `pages` is linked from, the lookups
    /// asked of MusicBrainz in one request. Its failure fails every page it
    /// carried; a page MusicBrainz has no document for, or whose address
    /// several of its entities link, has none. Without MusicBrainz to ask,
    /// every page is one not asked about.
    async fn discogs_pages(
        &mut self,
        pages: &[DiscogsPage],
    ) -> Result<Vec<(DiscogsPage, Result<Fetched, CatalogError>)>, CatalogError> {
        let Some(links) = &self.orders.links else {
            return Ok(pages.iter().map(|page| (page.clone(), Ok(Fetched::NotAsked))).collect());
        };
        let mut linked = self.providers.musicbrainz_discogs_pages(links, pages, self.class).await?;
        let mut answers = Vec::with_capacity(pages.len());
        for page in pages {
            let fetched = match linked.remove(page).as_deref() {
                None => Ok(Fetched::Absent),
                Some([id]) => {
                    let source = match page {
                        DiscogsPage::Release(_) => PayloadSource::MusicBrainz,
                        DiscogsPage::Master(_) => PayloadSource::MusicBrainzReleaseGroup,
                    };
                    self.document(source, id).await
                }
                Some([]) => Ok(Fetched::Absent),
                Some(ids) => {
                    warn!(
                        ?page,
                        count = ids.len(),
                        "MusicBrainz URL has ambiguous counterparts; no identity claimed"
                    );
                    Ok(Fetched::Absent)
                }
            };
            answers.push((page.clone(), fetched));
        }
        Ok(answers)
    }
}

/// The documents `release` links to, as far as `depth` follows them, asked of
/// `providers` in `orders`, with `discogs` for discogs.com.
pub(crate) async fn fetch_documents(
    providers: &Providers,
    discogs: Option<&DiscogsClient>,
    orders: ReadOrders,
    release: &LookupRef,
    depth: ReadDepth,
    class: CallClass,
) -> Result<ReleasePayloads, CatalogError> {
    let mut fetcher = FetchDocuments::new(providers, discogs, orders, class);
    // The read fails where its release's own page does, a catalog that has no
    // such page included. The walk asks its release's own catalog, so only a
    // Discogs release with no source to ask leaves it unasked.
    let source = PayloadSource::release_of(release.catalog());
    let Some(anchor) = fetcher.ask(source, release.key()).await? else {
        return Err(crate::providers::no_discogs_source(fetcher.orders.discogs_wants_key));
    };
    let json = anchor.json.clone();
    let lists_pictures = anchor.lists_pictures;
    fetcher.answers.insert((source, release.key().to_string()), Fetched::Document(anchor));
    let mut traversal = DocumentTraversal::new(release, json, depth)?;
    if !lists_pictures {
        traversal.payloads.pictures_not_listed(source, release.key());
    }
    walk(fetcher, traversal).await
}

/// An identification read of a release a Disc ID lookup returned, starting
/// from the release's document in that answer: nothing asks for the release
/// again, and the documents its pages link are followed as any
/// identification read follows them. The answer is short of the release
/// lookup's document, so the release's own page is recorded among what the
/// read stopped short of, and a complete read asks for it.
pub(crate) async fn read_disc_id_release(
    providers: &Providers,
    discogs: Option<&DiscogsClient>,
    orders: ReadOrders,
    answered: &DiscIdRelease,
    class: CallClass,
) -> Result<ReleasePayloads, CatalogError> {
    let release = answered.release();
    let mut traversal =
        DocumentTraversal::new(release, answered.json().to_owned(), ReadDepth::Identification)?;
    traversal.missing(
        PayloadSource::release_of(release.catalog()),
        release.key().to_string(),
        UnfetchedReason::StoppedShort,
    );
    walk(FetchDocuments::new(providers, discogs, orders, class), traversal).await
}

/// Ask for every document `traversal` follows, and finish it.
async fn walk(
    mut fetcher: FetchDocuments<'_>,
    mut traversal: DocumentTraversal,
) -> Result<ReleasePayloads, CatalogError> {
    while let Some(step) = traversal.next() {
        match step {
            Step::Document((source, key)) => {
                let fetched = fetcher.document(source, &key).await;
                traversal.record(source, key, fetched)?;
            }
            Step::DiscogsPages(pages) => match fetcher.discogs_pages(&pages).await {
                Ok(answers) => {
                    for (page, fetched) in answers {
                        let (source, key) = page_key(page);
                        traversal.record(source, key, fetched)?;
                    }
                }
                Err(error) => {
                    let Some(failure) = page_failure(&error) else {
                        return Err(error);
                    };
                    warn!(?pages, %error, "MusicBrainz lookup by Discogs addresses failed");
                    for page in pages {
                        let (source, key) = page_key(page);
                        traversal.missing(source, key, UnfetchedReason::Failed(failure.clone()));
                    }
                }
            },
        }
    }
    Ok(traversal.finish())
}

#[cfg(test)]
#[path = "traversal_tests.rs"]
mod tests;
