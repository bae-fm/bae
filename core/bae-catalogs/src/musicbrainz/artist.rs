//! MusicBrainz's artists, as a person's page asks about them: one artist's
//! document for the values its fields can take and the bands it is in or the
//! members it has, and a search of the name for the artist to link.

use super::*;
use crate::catalog::LookupCatalog;
use crate::person_sources::CatalogMembership;
use bae_types::credit_role::QualifierKind;
use serde::Deserialize;

/// The relation MusicBrainz states between a member and its band.
const MEMBER_OF_BAND: &str = "member of band";

/// The attribute of a band membership that says the member founded the band,
/// which is no instrument. Every other attribute it can carry names an
/// instrument or a voice, or is a modifier bae names.
const FOUNDING_MEMBER: &str = "original";

/// One MusicBrainz artist as a person's fields read it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MbArtist {
    pub id: String,
    pub name: String,
    /// The artist's annotation, MusicBrainz's free text about it.
    pub annotation: Option<String>,
    /// The artist's other names.
    pub aliases: Vec<String>,
    /// The addresses the artist links.
    pub links: Vec<String>,
    /// The members of the artist, when it is a band, in MusicBrainz's order.
    pub members: Vec<CatalogMembership>,
    /// The bands the artist is a member of, in MusicBrainz's order.
    pub bands: Vec<CatalogMembership>,
    /// What MusicBrainz says of the artist in its short fields.
    pub says: MbArtistSays,
}

/// What MusicBrainz says of an artist in its short fields, which tell two
/// artists of one name apart: its disambiguation, type, country and life
/// span.
#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct MbArtistSays {
    pub disambiguation: Option<String>,
    pub kind: Option<MbArtistKind>,
    pub country: Option<String>,
    /// When the artist began or was born, as MusicBrainz writes the date.
    pub begin: Option<String>,
    pub end: Option<String>,
}

impl MbArtistSays {
    /// Whether MusicBrainz says nothing in these fields.
    pub fn is_empty(&self) -> bool {
        *self == Self::default()
    }
}

/// What kind of artist MusicBrainz says one is: its own fixed list.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum MbArtistKind {
    Person,
    Group,
    Orchestra,
    Character,
    Choir,
    /// MusicBrainz's own "Other", and any type it adds to its list later.
    Other,
}

impl MbArtistKind {
    /// The kind MusicBrainz's word names; a word it adds later is Other.
    pub fn of(word: &str) -> Self {
        match word {
            "Person" => Self::Person,
            "Group" => Self::Group,
            "Orchestra" => Self::Orchestra,
            "Character" => Self::Character,
            "Choir" => Self::Choir,
            _ => Self::Other,
        }
    }

    /// MusicBrainz's word for the kind; Other for any word bae does not know.
    pub fn word(self) -> &'static str {
        match self {
            Self::Person => "Person",
            Self::Group => "Group",
            Self::Orchestra => "Orchestra",
            Self::Character => "Character",
            Self::Choir => "Choir",
            Self::Other => "Other",
        }
    }
}

/// One artist a search found, with what MusicBrainz says of it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MbArtistMatch {
    pub id: String,
    pub name: String,
    pub says: MbArtistSays,
}

#[derive(Deserialize)]
struct ArtistDocument {
    id: String,
    name: String,
    #[serde(default, deserialize_with = "crate::serde_helpers::empty_string_as_none")]
    annotation: Option<String>,
    #[serde(default)]
    aliases: Vec<AliasDocument>,
    #[serde(default)]
    relations: Vec<MbRelation>,
    #[serde(flatten)]
    says: SaysDocument,
}

/// The short fields an artist's document and a search's match both carry.
#[derive(Deserialize)]
struct SaysDocument {
    #[serde(default, deserialize_with = "crate::serde_helpers::empty_string_as_none")]
    disambiguation: Option<String>,
    #[serde(
        default,
        rename = "type",
        deserialize_with = "crate::serde_helpers::empty_string_as_none"
    )]
    kind: Option<String>,
    #[serde(default, deserialize_with = "crate::serde_helpers::empty_string_as_none")]
    country: Option<String>,
    #[serde(default, rename = "life-span")]
    life_span: Option<LifeSpanDocument>,
}

impl SaysDocument {
    fn into_says(self) -> MbArtistSays {
        let (begin, end) = self.life_span.map_or((None, None), |span| (span.begin, span.end));
        MbArtistSays {
            disambiguation: self.disambiguation,
            kind: self.kind.as_deref().map(MbArtistKind::of),
            country: self.country,
            begin,
            end,
        }
    }
}

#[derive(Deserialize)]
struct AliasDocument {
    name: String,
    #[serde(rename = "type")]
    kind: Option<String>,
}

/// The alias type that lists misspellings of the artist's name, which are no
/// names of theirs.
const SEARCH_HINT: &str = "Search hint";

/// Which end of a band membership the artist looked up is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum MembershipEnd {
    /// The other artist is a member of the artist looked up.
    Band,
    /// The artist looked up is a member of the other artist.
    Member,
}

/// The band membership `relation` states, with the end of it the artist
/// looked up is; none for any other relation, or one that names the other
/// artist by no id or no name or goes in no direction MusicBrainz states.
fn membership(relation: &MbRelation) -> Option<(MembershipEnd, CatalogMembership)> {
    if relation.relation_type.as_deref() != Some(MEMBER_OF_BAND) {
        return None;
    }
    let other = relation.artist.as_ref()?;
    let (Some(id), Some(name)) = (other.id.clone(), other.name.clone()) else {
        warn!(artist = ?other, "MusicBrainz names a band membership's artist by no id or no name");
        return None;
    };
    // MusicBrainz states the relation from the member to the band, so a
    // forward one leads from the artist looked up to its band.
    let end = match relation.direction.as_deref() {
        Some("forward") => MembershipEnd::Member,
        Some("backward") => MembershipEnd::Band,
        direction => {
            warn!(?direction, artist = %id, "MusicBrainz states a band membership in no direction it uses");
            return None;
        }
    };
    let instruments = relation
        .attributes
        .iter()
        .filter(|name| *name != FOUNDING_MEMBER && QualifierKind::from_key(name).is_none())
        .map(|name| relation.attribute_credits.get(name).unwrap_or(name).clone())
        .collect();
    Some((end, CatalogMembership { catalog: LookupCatalog::MusicBrainz, id, name, instruments }))
}

#[derive(Deserialize)]
struct ArtistSearchDocument {
    #[serde(default)]
    artists: Vec<MatchDocument>,
}

#[derive(Deserialize)]
struct MatchDocument {
    id: String,
    name: String,
    #[serde(flatten)]
    says: SaysDocument,
}

#[derive(Deserialize)]
struct LifeSpanDocument {
    #[serde(default, deserialize_with = "crate::serde_helpers::empty_string_as_none")]
    begin: Option<String>,
    #[serde(default, deserialize_with = "crate::serde_helpers::empty_string_as_none")]
    end: Option<String>,
}

impl MusicBrainz {
    /// Where an artist's own document is fetched from, with what a person's
    /// fields read of it: its links, its relations to other artists, other names
    /// and annotation.
    pub(super) fn artist_url(&self, artist_id: &str) -> String {
        self.ws2(&format!(
            "artist/{artist_id}?inc=url-rels+artist-rels+aliases+annotation&fmt=json"
        ))
    }

    /// The artist `artist_id`: its name, annotation, other names, links, and
    /// its members or the bands it is in.
    pub async fn lookup_artist(
        &self,
        artist_id: &str,
        class: CallClass,
    ) -> Result<MbArtist, MusicBrainzError> {
        self.retried("MusicBrainz artist fetch", class, || async {
            let body = match self.get(&self.artist_url(artist_id), class).await {
                Ok(body) => body,
                Err(MusicBrainzError::Provider { status: Some(404), .. }) => {
                    return Err(MusicBrainzError::NotFound(artist_id.to_string()));
                }
                Err(error) => return Err(error),
            };
            let document: ArtistDocument = serde_json::from_str(&body).map_err(|error| {
                MusicBrainzError::Other(format!("Failed to parse artist JSON: {error}"))
            })?;
            let mut members = Vec::new();
            let mut bands = Vec::new();
            for (end, membership) in document.relations.iter().filter_map(membership) {
                match end {
                    MembershipEnd::Band => members.push(membership),
                    MembershipEnd::Member => bands.push(membership),
                }
            }
            Ok(MbArtist {
                id: document.id,
                name: document.name,
                annotation: document.annotation,
                aliases: document
                    .aliases
                    .into_iter()
                    .filter(|alias| alias.kind.as_deref() != Some(SEARCH_HINT))
                    .map(|alias| alias.name)
                    .collect(),
                links: document
                    .relations
                    .into_iter()
                    .filter_map(|relation| relation.url.and_then(|url| url.resource))
                    .collect(),
                members,
                bands,
                says: document.says.into_says(),
            })
        })
        .await
    }

    /// The artists MusicBrainz lists under `name`, best match first. A blank
    /// name asks nothing.
    pub async fn search_artists(
        &self,
        name: &str,
        class: CallClass,
    ) -> Result<Vec<MbArtistMatch>, MusicBrainzError> {
        let name = name.trim();
        // Outside the retry: no request is made, so repeating cannot help.
        if name.is_empty() {
            return Ok(Vec::new());
        }
        let query = format!("artist:{}", quoted(name));
        self.retried("MusicBrainz artist search", class, || async {
            let request = self.http.get(&self.ws2("artist")).query(&[
                ("query", query.as_str()),
                ("limit", "25"),
                ("fmt", "json"),
            ]);
            let body = match self.get_request(request, class).await {
                Ok(body) => body,
                Err(error) => return Err(error),
            };
            let document: ArtistSearchDocument = serde_json::from_str(&body).map_err(|error| {
                MusicBrainzError::Other(format!("Failed to parse artist search JSON: {error}"))
            })?;
            Ok(document
                .artists
                .into_iter()
                .map(|found| MbArtistMatch {
                    id: found.id,
                    name: found.name,
                    says: found.says.into_says(),
                })
                .collect())
        })
        .await
    }
}

#[cfg(test)]
#[path = "artist_tests.rs"]
mod tests;
