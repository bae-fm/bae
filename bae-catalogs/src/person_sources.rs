//! What each source says of a person, asked when a person's editor opens and
//! stored nowhere: MusicBrainz, Discogs, Wikipedia and Wikimedia Commons, each
//! asked for the person's linked records.
//!
//! The ask publishes every source's state as it stands: still asking,
//! answered with the values its fields can take (an answer with none is a
//! source with nothing to give), needing a key, or unreachable. The caller
//! runs the ask on a task of its own and reads the states it publishes.

use std::collections::BTreeMap;
use std::sync::Arc;

use tokio::sync::watch;
use tracing::warn;

use crate::catalog::{parse_catalog_url, Catalog, CatalogPage};
use crate::discogs::client::{DiscogsClient, DiscogsError};
use crate::musicbrainz::MusicBrainzError;
use crate::providers::Providers;
use crate::rate_limiter::CallClass;
use crate::wikidata::WikidataError;

/// A source a person's fields can take a value from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FetchedSource {
    MusicBrainz,
    Discogs,
    Wikipedia,
    /// Wikimedia Commons, which gives pictures only.
    Commons,
}

/// An address a source gives for a person, in one language or in all.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceLink {
    /// The language the link is for; `None` for a link in every language.
    pub language: Option<String>,
    pub url: String,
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
    Unreachable,
}

/// The records a person links, and the languages to ask the bio of.
#[derive(Debug, Clone, Default)]
pub struct PersonSourcesRequest {
    pub musicbrainz: Option<String>,
    pub discogs: Option<String>,
    /// Language tags, canonical, the library's and the device's.
    pub languages: Vec<String>,
    /// The name the person has now.
    pub current_name: String,
    /// The links the person has now in each language, in order.
    pub current_links: BTreeMap<String, Vec<String>>,
}

/// Every source asked, each with its state, in the order sources show.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourcesSnapshot {
    pub sources: Vec<(FetchedSource, SourceState)>,
    /// The name and links the person has now, which the sources' values are
    /// held against.
    current_name: String,
    current_links: BTreeMap<String, Vec<String>>,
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
            current_name: request.current_name.clone(),
            current_links: request.current_links.clone(),
        }
    }

    /// The first source that answered with the name the person has now,
    /// which is the source the name came from; none when no answer has it.
    pub fn name_source(&self) -> Option<FetchedSource> {
        self.answers().find_map(|(source, values)| {
            (values.name.as_deref() == Some(self.current_name.as_str())).then_some(source)
        })
    }

    /// The first source that answered with the links the person has now in
    /// `language`, in the order they have them, which is the source the
    /// links came from; none when the person has no link there or no answer
    /// has them. A link a source gives for no language is in every language.
    pub fn links_source(&self, language: &str) -> Option<FetchedSource> {
        let current = self.current_links.get(language).filter(|links| !links.is_empty())?;
        self.answers().find_map(|(source, values)| {
            let given = values
                .links
                .iter()
                .filter(|link| link.language.as_deref().is_none_or(|own| own == language))
                .map(|link| link.url.as_str());
            given.eq(current.iter().map(String::as_str)).then_some(source)
        })
    }

    /// The languages the person has links in.
    pub fn link_languages(&self) -> impl Iterator<Item = &str> {
        self.current_links
            .iter()
            .filter(|(_, links)| !links.is_empty())
            .map(|(language, _)| language.as_str())
    }

    fn answers(&self) -> impl Iterator<Item = (FetchedSource, &SourceValues)> {
        self.sources.iter().filter_map(|(source, state)| match state {
            SourceState::Answered(values) => Some((*source, values)),
            _ => None,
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

/// Whether a failure is the source having nothing, not the source being out
/// of reach.
trait Absent {
    fn is_absent(&self) -> bool;
}

impl Absent for MusicBrainzError {
    fn is_absent(&self) -> bool {
        matches!(self, Self::NotFound(_))
    }
}

impl Absent for DiscogsError {
    fn is_absent(&self) -> bool {
        matches!(self, Self::NotFound)
    }
}

impl Absent for WikidataError {
    fn is_absent(&self) -> bool {
        matches!(self, Self::NotFound(_))
    }
}

/// `answer` as a state: a source without the record has nothing to give; any
/// other failure leaves it out of reach.
fn state_of<T: Absent + std::fmt::Display>(
    source: &str,
    answer: Result<SourceValues, T>,
) -> SourceState {
    match answer {
        Ok(values) => SourceState::Answered(values),
        Err(error) if error.is_absent() => SourceState::Answered(SourceValues::default()),
        Err(error) => {
            warn!("{source} could not be asked about a person: {error}");
            SourceState::Unreachable
        }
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
/// answers. Returns once every source has.
pub(crate) async fn ask_sources(
    providers: &Providers,
    discogs: Option<&Arc<DiscogsClient>>,
    request: PersonSourcesRequest,
    states: &watch::Sender<SourcesSnapshot>,
) {
    if states.borrow().sources.is_empty() {
        return;
    }
    let publish = |source, state: SourceState| {
        states.send_modify(|snapshot| snapshot.publish(source, state.clone()));
        state
    };
    let ask_musicbrainz = async {
        let id = request.musicbrainz.as_deref()?;
        let answer =
            providers.lookup_musicbrainz_artist(id, CallClass::REQUESTED).await.map(|artist| {
                let mut bios = BTreeMap::new();
                if let Some(annotation) = artist.annotation {
                    bios.insert(ENGLISH.to_string(), annotation);
                }
                SourceValues {
                    name: Some(artist.name),
                    bios,
                    links: artist
                        .links
                        .into_iter()
                        .map(|url| SourceLink { language: None, url })
                        .collect(),
                    other_names: artist.aliases,
                    pictures: Vec::new(),
                }
            });
        Some(publish(FetchedSource::MusicBrainz, state_of("MusicBrainz", answer)))
    };
    let ask_discogs = async {
        let id = request.discogs.as_deref()?;
        let state = match discogs {
            None => SourceState::NeedsKey,
            Some(client) => {
                let answer = client.get_artist(id, CallClass::REQUESTED).await.map(|artist| {
                    let mut bios = BTreeMap::new();
                    if let Some(profile) = artist.profile {
                        bios.insert(ENGLISH.to_string(), profile);
                    }
                    SourceValues {
                        name: Some(artist.name),
                        bios,
                        links: artist
                            .links
                            .into_iter()
                            .map(|url| SourceLink { language: None, url })
                            .collect(),
                        other_names: artist.name_variations,
                        pictures: artist.pictures,
                    }
                });
                state_of("Discogs", answer)
            }
        };
        Some(publish(FetchedSource::Discogs, state))
    };
    let (musicbrainz, discogs_state) = tokio::join!(ask_musicbrainz, ask_discogs);

    let links: Vec<&str> = [musicbrainz.as_ref(), discogs_state.as_ref()]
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
            // not be asked leaves the question open.
            let unreachable = [musicbrainz.as_ref(), discogs_state.as_ref()]
                .into_iter()
                .flatten()
                .any(|state| matches!(state, SourceState::Unreachable | SourceState::NeedsKey));
            let state = if unreachable {
                SourceState::Unreachable
            } else {
                SourceState::Answered(SourceValues::default())
            };
            (state.clone(), state)
        }
        Some(item) => ask_wikimedia(providers, &item, &request.languages).await,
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
) -> (SourceState, SourceState) {
    let person = match providers.fetch_wikidata_person(item, CallClass::REQUESTED).await {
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
        match providers.fetch_wikipedia_summary(language, title, CallClass::REQUESTED).await {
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
