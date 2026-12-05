//! What bae stores of a person when the person joins the library or links a
//! catalog record (§2.3, "A person's data"): the bio and links of each library
//! language and the person's band memberships, taken from what the person's
//! linked sources say (`person_sources`).

use bae_types::person_link::PersonLink;
use tracing::warn;

use crate::person_sources::{
    CatalogMembership, FetchedSource, SourceState, SourceValues, SourcesSnapshot,
};

/// The source a filled bio comes from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BioSource {
    Wikipedia,
    Discogs,
}

/// A bio the sources give in one language, with its source.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FilledBio {
    pub text: String,
    pub source: BioSource,
}

/// What the sources give a person in one library language.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FilledText {
    /// A library language's canonical tag.
    pub language: String,
    pub bio: Option<FilledBio>,
    /// The sources' web addresses for the language, each once, MusicBrainz'
    /// first, then Discogs', then Wikipedia's.
    pub links: Vec<String>,
}

/// What the sources give a person: the text of each library language they
/// give anything in, and each end of the person's band memberships that a
/// catalog names anyone at.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PersonFill {
    pub texts: Vec<FilledText>,
    /// The person's members, as one catalog names them; none when no catalog
    /// that answered names any.
    pub members: Option<Vec<CatalogMembership>>,
    /// The bands the person is in, as one catalog names them; none when no
    /// catalog that answered names any.
    pub bands: Option<Vec<CatalogMembership>>,
}

impl PersonFill {
    /// What `snapshot`, every source's final answer, gives a person in the
    /// library languages `languages`. A source that did not answer gives
    /// nothing.
    ///
    /// In each language the bio is Wikipedia's in that language, else
    /// Discogs' in that language, and the links are every answering source's
    /// links for that language or for every language. The members and the
    /// bands are each MusicBrainz' where it names any, else Discogs'.
    pub fn of(snapshot: &SourcesSnapshot, languages: &[String]) -> Self {
        let answered = |source: FetchedSource| {
            snapshot.sources.iter().find_map(|(known, state)| match state {
                SourceState::Answered(values) if *known == source => Some(values),
                _ => None,
            })
        };
        let musicbrainz = answered(FetchedSource::MusicBrainz);
        let discogs = answered(FetchedSource::Discogs);
        let wikipedia = answered(FetchedSource::Wikipedia);

        let texts = languages
            .iter()
            .map(|language| {
                let bio_of = |values: Option<&SourceValues>, source| {
                    let text = values?.bios.get(language)?.trim();
                    (!text.is_empty()).then(|| FilledBio { text: text.to_string(), source })
                };
                let bio = bio_of(wikipedia, BioSource::Wikipedia)
                    .or_else(|| bio_of(discogs, BioSource::Discogs));
                let mut links: Vec<String> = Vec::new();
                for values in [musicbrainz, discogs, wikipedia].into_iter().flatten() {
                    for link in &values.links {
                        if link.language.as_deref().is_some_and(|own| own != language) {
                            continue;
                        }
                        let link = match PersonLink::parse(&link.url) {
                            Ok(link) => link,
                            Err(error) => {
                                warn!(
                                    "a source gives a person a link that is kept nowhere: {error}"
                                );
                                continue;
                            }
                        };
                        if !links.contains(&link.url) {
                            links.push(link.url);
                        }
                    }
                }
                FilledText { language: language.clone(), bio, links }
            })
            .filter(|text| text.bio.is_some() || !text.links.is_empty())
            .collect();

        let named = |side: fn(&SourceValues) -> &Vec<CatalogMembership>| {
            [musicbrainz, discogs]
                .into_iter()
                .flatten()
                .map(side)
                .find(|named| !named.is_empty())
                .cloned()
        };
        Self {
            texts,
            members: named(|values| &values.members),
            bands: named(|values| &values.bands),
        }
    }
}

#[cfg(test)]
#[path = "person_fill_tests.rs"]
mod tests;
