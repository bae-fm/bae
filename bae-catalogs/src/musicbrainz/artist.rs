//! MusicBrainz's artists, as a person's page asks about them: one artist's
//! document for the values its fields can take, and a search of the name for
//! the artist to link.

use super::*;
use serde::Deserialize;

/// Where an artist's own document is fetched from, with what a person's
/// fields read of it: its links, other names and annotation.
fn artist_url(artist_id: &str) -> String {
    ws2(&format!("artist/{artist_id}?inc=url-rels+aliases+annotation&fmt=json"))
}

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
}

/// What kind of artist MusicBrainz says one is: its own fixed list.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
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
    fn of(word: &str) -> Self {
        match word {
            "Person" => Self::Person,
            "Group" => Self::Group,
            "Orchestra" => Self::Orchestra,
            "Character" => Self::Character,
            "Choir" => Self::Choir,
            _ => Self::Other,
        }
    }
}

/// One artist a search found, with what MusicBrainz says of it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MbArtistMatch {
    pub id: String,
    pub name: String,
    pub disambiguation: Option<String>,
    pub kind: Option<MbArtistKind>,
    pub country: Option<String>,
    /// When the artist began or was born, as MusicBrainz writes the date.
    pub begin: Option<String>,
    pub end: Option<String>,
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
    relations: Vec<RelationDocument>,
}

#[derive(Deserialize)]
struct AliasDocument {
    name: String,
}

#[derive(Deserialize)]
struct RelationDocument {
    #[serde(default)]
    url: Option<UrlDocument>,
}

#[derive(Deserialize)]
struct UrlDocument {
    resource: String,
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

#[derive(Deserialize)]
struct LifeSpanDocument {
    #[serde(default, deserialize_with = "crate::serde_helpers::empty_string_as_none")]
    begin: Option<String>,
    #[serde(default, deserialize_with = "crate::serde_helpers::empty_string_as_none")]
    end: Option<String>,
}

impl MusicBrainz {
    /// The artist `artist_id`: its name, annotation, other names and links.
    pub async fn lookup_artist(
        &self,
        artist_id: &str,
        class: CallClass,
    ) -> Result<MbArtist, MusicBrainzError> {
        self.retried("MusicBrainz artist fetch", || async {
            let body = match self.get(&artist_url(artist_id), class).await {
                Ok(body) => body,
                Err(MusicBrainzError::Provider { status: Some(404), .. }) => {
                    return Err(MusicBrainzError::NotFound(artist_id.to_string()));
                }
                Err(error) => return Err(error),
            };
            let document: ArtistDocument = serde_json::from_str(&body).map_err(|error| {
                MusicBrainzError::Other(format!("Failed to parse artist JSON: {error}"))
            })?;
            Ok(MbArtist {
                id: document.id,
                name: document.name,
                annotation: document.annotation,
                aliases: document.aliases.into_iter().map(|alias| alias.name).collect(),
                links: document
                    .relations
                    .into_iter()
                    .filter_map(|relation| relation.url.map(|url| url.resource))
                    .collect(),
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
        self.retried("MusicBrainz artist search", || async {
            let request = self.http.get(&ws2("artist")).query(&[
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
                .map(|found| {
                    let (begin, end) =
                        found.life_span.map_or((None, None), |span| (span.begin, span.end));
                    MbArtistMatch {
                        id: found.id,
                        name: found.name,
                        disambiguation: found.disambiguation,
                        kind: found.kind.as_deref().map(MbArtistKind::of),
                        country: found.country,
                        begin,
                        end,
                    }
                })
                .collect())
        })
        .await
    }
}

#[cfg(test)]
#[path = "artist_tests.rs"]
mod tests;
