//! What each source says of a person: MusicBrainz, Discogs, Wikipedia and
//! Wikimedia Commons, each asked for the person's linked records. A person's
//! editor asks them when it opens and stores only what the person picks, and
//! bae asks them when it downloads a person's data, and stores what
//! `person_fill` takes from their answers.
//!
//! MusicBrainz and Discogs are asked at the server picked for each. The ask
//! publishes every source's state as it stands: still asking, answered with
//! the values its fields can take (an answer with none is a source with
//! nothing to give), needing a key, unreachable, or behind a record that the
//! mirror picked doesn't have. It also says while a busy MusicBrainz keeps the
//! ask waiting. The caller runs the ask on
//! a task of its own and reads the states it publishes.

use std::collections::BTreeMap;
use std::convert::Infallible;

use tokio::sync::watch;
use tracing::warn;

use crate::catalog::{parse_catalog_url, Catalog, CatalogPage};
use crate::discogs::client::{DiscogsClient, DiscogsError};
use crate::musicbrainz::MusicBrainz;
use crate::providers::Providers;
use crate::rate_limiter::CallClass;
use crate::servers::CatalogServer;
use crate::wikidata::WikidataError;
use crate::CatalogError;

/// A source a person's fields can take a value from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FetchedSource {
    MusicBrainz,
    Discogs,
    Wikipedia,
    /// Wikimedia Commons, which gives pictures only.
    Commons,
}

impl FetchedSource {
    /// The source's own name, in English.
    pub fn name(self) -> &'static str {
        match self {
            Self::MusicBrainz => Catalog::MusicBrainz.display_name(),
            Self::Discogs => Catalog::Discogs.display_name(),
            Self::Wikipedia => "Wikipedia",
            Self::Commons => "Wikimedia Commons",
        }
    }
}

impl std::fmt::Display for FetchedSource {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.name())
    }
}

/// An address a source gives for a person, in one language or in all.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceLink {
    /// The language the link is for; `None` for a link in every language.
    pub language: Option<String>,
    pub url: String,
}

/// One artist a catalog names at the other end of a person's band
/// membership, a member of the band or a band of the member, by the catalog's
/// id for it, with what the member plays there.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CatalogMembership {
    /// The catalog that names the other artist.
    pub catalog: crate::catalog::LookupCatalog,
    /// The catalog's id for the other artist, which finds it in the library
    /// as a credit's id does.
    pub id: String,
    pub name: String,
    /// What the member plays in the band, in the catalog's words; none when
    /// the catalog names none.
    pub instruments: Vec<String>,
}

/// What a source says of a person, by field.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SourceValues {
    pub name: Option<String>,
    /// The bio in each language the source has one in.
    pub bios: BTreeMap<String, String>,
    pub links: Vec<SourceLink>,
    pub other_names: Vec<String>,
    /// The addresses of the source's pictures of the person.
    pub pictures: Vec<String>,
    /// The members the source names of the person, a band.
    pub members: Vec<CatalogMembership>,
    /// The bands the source names the person a member of.
    pub bands: Vec<CatalogMembership>,
    /// What MusicBrainz says of the person in its short fields; none from
    /// every other source.
    pub says: Option<crate::musicbrainz::MbArtistSays>,
}

/// Where one source's answer stands.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SourceState {
    Asking,
    Answered(SourceValues),
    /// The person links a record of the source, which cannot be asked
    /// without a stored key.
    NeedsKey,
    /// The source could not be reached, or answered with an error.
    Unreachable(SourceFailure),
    /// The mirror picked lacks the source's record, or, for Wikipedia and
    /// Commons, a record that would name their page. Its data is up to a month
    /// old, so it may have the record when asked later.
    NotInMirror,
}

/// Why a source could not be asked.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SourceFailure {
    /// Asking again may get an answer: the network, or a busy service.
    MayPass,
    /// Asking again meets the same answer: one bae cannot read, or a request
    /// the source refuses.
    Lasting,
    /// The source refused the stored key.
    KeyRefused,
}

/// The records a person links, and the languages to ask the bio of.
#[derive(Debug, Clone, Default)]
pub struct PersonSourcesRequest {
    pub musicbrainz: Option<String>,
    pub discogs: Option<String>,
    /// Language tags, canonical, the library's and the device's.
    pub languages: Vec<String>,
}

/// Every source asked, each with its state, in the order sources show.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourcesSnapshot {
    pub sources: Vec<(FetchedSource, SourceState)>,
    /// Whether MusicBrainz turns everyone away and keeps the ask waiting.
    pub musicbrainz_busy: bool,
}

/// The language a source's English text is kept under.
const ENGLISH: &str = "en";

impl SourcesSnapshot {
    /// The sources the records of `request` can be asked at, each still
    /// asking: each linked catalog, and Wikipedia and Commons through the
    /// links either gives. None when the person links no record.
    pub fn asking(request: &PersonSourcesRequest) -> Self {
        let mut asked = Vec::new();
        if request.musicbrainz.is_some() {
            asked.push(FetchedSource::MusicBrainz);
        }
        if request.discogs.is_some() {
            asked.push(FetchedSource::Discogs);
        }
        if !asked.is_empty() {
            asked.push(FetchedSource::Wikipedia);
            asked.push(FetchedSource::Commons);
        }
        Self {
            sources: asked.into_iter().map(|source| (source, SourceState::Asking)).collect(),
            musicbrainz_busy: false,
        }
    }

    /// What `source` answered; none where it has not.
    pub(crate) fn answered(&self, source: FetchedSource) -> Option<&SourceValues> {
        self.sources.iter().find_map(|(known, state)| match state {
            SourceState::Answered(values) if *known == source => Some(values),
            _ => None,
        })
    }

    /// Whether `source` was asked, could not be, and may answer when asked
    /// again.
    pub(crate) fn may_answer_later(&self, source: FetchedSource) -> bool {
        self.sources.iter().any(|(known, state)| {
            *known == source && *state == SourceState::Unreachable(SourceFailure::MayPass)
        })
    }

    /// Whether what `source` says waits on a record that the mirror picked
    /// lacks.
    pub(crate) fn not_in_mirror(&self, source: FetchedSource) -> bool {
        self.sources
            .iter()
            .any(|(known, state)| *known == source && *state == SourceState::NotInMirror)
    }

    /// Whether a source asked for a key: none is stored, or it refused the
    /// stored one.
    pub(crate) fn needs_key(&self) -> bool {
        self.sources.iter().any(|(_, state)| {
            matches!(
                state,
                SourceState::NeedsKey | SourceState::Unreachable(SourceFailure::KeyRefused)
            )
        })
    }

    fn publish(&mut self, source: FetchedSource, state: SourceState) {
        let entry = self
            .sources
            .iter_mut()
            .find(|(known, _)| *known == source)
            .expect("a source is published only if it was listed when the ask began");
        entry.1 = state;
    }
}

/// Whether the source refused the request, so that asking again meets the same answer.
pub(crate) fn refused(failure: &crate::LookupFailure) -> bool {
    matches!(
        failure,
        crate::LookupFailure::Provider { status: Some(status) }
            if (400..500).contains(status) && *status != 408 && *status != 429
    )
}

/// Whether asking again may get what failed this way: the source did not answer, or was
/// busy. A failure with no status is an answer bae cannot read, or a redirect loop.
pub(crate) fn may_answer_later(failure: &crate::LookupFailure) -> bool {
    !refused(failure) && *failure != crate::LookupFailure::Provider { status: None }
}

/// Why a source could not be asked: a Discogs that refuses the key, or else
/// whether asking again can get past `error`. A source that refuses the
/// request itself answers the same way each time, unless it timed the request
/// out or asks bae to slow down.
pub fn failure_of(error: CatalogError) -> SourceFailure {
    if matches!(error, CatalogError::Discogs(DiscogsError::InvalidApiKey)) {
        return SourceFailure::KeyRefused;
    }
    let refused = crate::search::provider_failure(&error).as_ref().is_some_and(refused);
    if !refused && error.category().retry_can_help() {
        SourceFailure::MayPass
    } else {
        SourceFailure::Lasting
    }
}

/// `answer` as a state: a source without the record has nothing to give; any
/// other failure leaves it out of reach.
fn state_of<T: Into<CatalogError>>(source: &str, answer: Result<SourceValues, T>) -> SourceState {
    match answer.map_err(Into::into) {
        Ok(values) => SourceState::Answered(values),
        Err(error) if error.is_absent() => SourceState::Answered(SourceValues::default()),
        Err(error) => {
            warn!("{source} could not be asked about a person: {error}");
            SourceState::Unreachable(failure_of(error))
        }
    }
}

/// `answer` of a catalog's record at `server` as a state: a mirror without the
/// record says nothing of whether the catalog has it.
fn record_state<T: Into<CatalogError>>(
    source: &str,
    server: CatalogServer,
    answer: Result<SourceValues, T>,
) -> SourceState {
    match answer.map_err(Into::into) {
        Err(error) if server == CatalogServer::Mirror && error.is_absent() => {
            SourceState::NotInMirror
        }
        answer => state_of(source, answer),
    }
}

/// The Wikidata item a list of addresses names.
fn wikidata_item<'a>(links: impl IntoIterator<Item = &'a str>) -> Option<String> {
    links.into_iter().find_map(|link| match parse_catalog_url(link)? {
        CatalogPage::Group(page) if page.catalog() == Catalog::Wikidata => {
            Some(page.key().to_string())
        }
        _ => None,
    })
}

/// The address of a Commons file's page-less original, which a browser or
/// the picture cache fetches.
fn commons_file_address(file: &str) -> String {
    let mut url = url::Url::parse("https://commons.wikimedia.org/wiki/Special:FilePath")
        .expect("the Commons address parses");
    url.path_segments_mut().expect("a Commons address has a path").push(&file.replace(' ', "_"));
    url.to_string()
}

/// Ask the sources the records of `request` lead to, publishing each one's
/// state on `states` (which starts as [`SourcesSnapshot::asking`]) as it
/// answers, and whether a busy MusicBrainz keeps the ask waiting, each call
/// admitted as `class`. Returns once every source has.
pub(crate) async fn ask_sources(
    providers: &Providers,
    musicbrainz: &MusicBrainz,
    discogs: Option<&DiscogsClient>,
    request: PersonSourcesRequest,
    states: &watch::Sender<SourcesSnapshot>,
    class: CallClass,
) {
    if states.borrow().sources.is_empty() {
        return;
    }
    // The ask's calls are one piece of work, so that its states can say
    // while MusicBrainz keeps one of them waiting.
    let (class, work) = class.in_work(|| providers.new_work());
    let say = |busy| {
        states.send_modify(|snapshot| snapshot.musicbrainz_busy = busy);
        std::future::ready(Ok::<(), Infallible>(()))
    };
    let asking = answer_sources(providers, musicbrainz, discogs, request, states, class);
    let Ok(((), waiting)) = providers.saying_musicbrainz_waits(work, asking, say).await;
    if waiting {
        states.send_modify(|snapshot| snapshot.musicbrainz_busy = false);
    }
}

/// Publish each source's state on `states` as it answers.
async fn answer_sources(
    providers: &Providers,
    musicbrainz: &MusicBrainz,
    discogs: Option<&DiscogsClient>,
    request: PersonSourcesRequest,
    states: &watch::Sender<SourcesSnapshot>,
    class: CallClass,
) {
    let publish = |source, state: SourceState| {
        states.send_modify(|snapshot| snapshot.publish(source, state.clone()));
        state
    };
    let ask_musicbrainz = async {
        let id = request.musicbrainz.as_deref()?;
        let answer = musicbrainz.lookup_artist(id, class).await.map(|artist| SourceValues {
            name: Some(artist.name).filter(|name| !name.trim().is_empty()),
            bios: BTreeMap::new(),
            links: artist.links.into_iter().map(|url| SourceLink { language: None, url }).collect(),
            other_names: artist.aliases,
            pictures: Vec::new(),
            members: artist.members,
            bands: artist.bands,
            says: Some(artist.says).filter(|says| !says.is_empty()),
        });
        let state = record_state("MusicBrainz", musicbrainz.server(), answer);
        Some(publish(FetchedSource::MusicBrainz, state))
    };
    let ask_discogs = async {
        let id = request.discogs.as_deref()?;
        let state = match discogs {
            None => SourceState::NeedsKey,
            Some(client) => {
                let answer = client.get_artist(id, class).await.map(|artist| {
                    let mut bios = BTreeMap::new();
                    if let Some(profile) = artist.profile {
                        bios.insert(ENGLISH.to_string(), profile);
                    }
                    SourceValues {
                        name: Some(artist.name).filter(|name| !name.trim().is_empty()),
                        bios,
                        links: artist
                            .links
                            .into_iter()
                            .map(|url| SourceLink { language: None, url })
                            .collect(),
                        other_names: artist.name_variations,
                        pictures: artist.pictures,
                        members: artist.members,
                        bands: artist.bands,
                        says: None,
                    }
                });
                record_state("Discogs", client.server(), answer)
            }
        };
        Some(publish(FetchedSource::Discogs, state))
    };
    let (musicbrainz_state, discogs_state) = tokio::join!(ask_musicbrainz, ask_discogs);
    let catalog_states = [musicbrainz_state.as_ref(), discogs_state.as_ref()];

    let links: Vec<&str> = catalog_states
        .into_iter()
        .flatten()
        .filter_map(|state| match state {
            SourceState::Answered(values) => Some(values),
            _ => None,
        })
        .flat_map(|values| values.links.iter().map(|link| link.url.as_str()))
        .collect();
    let (wikipedia, commons) = match wikidata_item(links) {
        None => {
            // The catalogs asked name no Wikidata item; a catalog that could
            // not be reached, or whose record the mirror lacks, leaves the
            // question open. A catalog that needs a key is one bae does not
            // ask, so the catalogs bae asks name no page.
            let any = |asked: SourceState| {
                catalog_states.into_iter().flatten().any(|state| *state == asked)
            };
            let state = if any(SourceState::Unreachable(SourceFailure::MayPass)) {
                SourceState::Unreachable(SourceFailure::MayPass)
            } else if any(SourceState::NotInMirror) {
                SourceState::NotInMirror
            } else {
                SourceState::Answered(SourceValues::default())
            };
            (state.clone(), state)
        }
        Some(item) => ask_wikimedia(providers, &item, &request.languages, class).await,
    };
    publish(FetchedSource::Wikipedia, wikipedia);
    publish(FetchedSource::Commons, commons);
}

/// The Wikipedia pages and the Commons picture of the person whose Wikidata
/// item is `item`.
async fn ask_wikimedia(
    providers: &Providers,
    item: &str,
    languages: &[String],
    class: CallClass,
) -> (SourceState, SourceState) {
    let person = match providers.fetch_wikidata_person(item, class).await {
        Ok(person) => person,
        Err(error) => {
            let state = state_of::<WikidataError>("Wikidata", Err(error));
            return (state.clone(), state);
        }
    };
    let commons = SourceState::Answered(SourceValues {
        pictures: person.image.iter().map(|file| commons_file_address(file)).collect(),
        ..SourceValues::default()
    });
    let mut values = SourceValues::default();
    for language in languages {
        let Some(title) = person.wikipedia_pages.get(language) else {
            continue;
        };
        match providers.fetch_wikipedia_summary(language, title, class).await {
            Ok(Some(summary)) => {
                values.bios.insert(language.clone(), summary.extract);
                values
                    .links
                    .push(SourceLink { language: Some(language.clone()), url: summary.url });
            }
            Ok(None) => {}
            Err(error) => {
                return (state_of::<WikidataError>("Wikipedia", Err(error)), commons);
            }
        }
    }
    (SourceState::Answered(values), commons)
}

#[cfg(test)]
#[path = "person_sources_tests.rs"]
mod tests;
