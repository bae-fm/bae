//! A person's Wikidata item, read for what a person's page offers from it:
//! the title of the person's page on each Wikipedia, and the Commons file of
//! their image.

use super::*;

/// The Wikimedia projects that are not a Wikipedia, which the sitelinks name
/// the same way (`<tag>wiki`).
const OTHER_PROJECTS: [&str; 6] = ["commons", "wikidata", "species", "meta", "media", "foundation"];

/// One person's Wikidata item, reduced to what their page reads from it.
#[derive(Debug, PartialEq, Eq)]
pub struct PersonEntity {
    /// The Commons file of the item's image, when it states one.
    pub image: Option<String>,
    /// The title of the person's page on each Wikipedia, by the language's
    /// tag, in tag order.
    pub wikipedia_pages: BTreeMap<String, String>,
}

#[derive(Deserialize)]
struct PersonDocument {
    entities: BTreeMap<String, PersonDocumentEntity>,
}

#[derive(Deserialize)]
struct PersonDocumentEntity {
    #[serde(default)]
    claims: BTreeMap<String, Vec<Statement>>,
    #[serde(default)]
    sitelinks: BTreeMap<String, Sitelink>,
}

#[derive(Deserialize)]
struct Sitelink {
    title: String,
}

/// The language tag a Wikipedia sitelink key names (`dewiki`, `zh_yuewiki`),
/// `None` for the key of another project (`enwikiquote`, `commonswiki`).
fn wikipedia_language(key: &str) -> Option<String> {
    let tag = key.strip_suffix("wiki")?;
    if tag.is_empty() || OTHER_PROJECTS.contains(&tag) {
        return None;
    }
    tag.bytes().all(|byte| byte.is_ascii_lowercase() || byte == b'_').then(|| tag.replace('_', "-"))
}

/// One person's entity document, read.
pub fn parse_person_entity(json: &str) -> Result<PersonEntity, serde_json::Error> {
    use serde::de::Error as _;

    let document: PersonDocument = serde_json::from_str(json)?;
    let (_, entity) = document
        .entities
        .into_iter()
        .next()
        .ok_or_else(|| serde_json::Error::custom("entity document names no item"))?;
    let image = entity
        .claims
        .get("P18")
        .into_iter()
        .flatten()
        .filter_map(|statement| statement.mainsnak.datavalue.as_ref())
        .find_map(|datavalue| datavalue.value.as_str().map(str::to_string));
    let wikipedia_pages = entity
        .sitelinks
        .into_iter()
        .filter_map(|(key, link)| wikipedia_language(&key).map(|language| (language, link.title)))
        .collect();
    Ok(PersonEntity { image, wikipedia_pages })
}

impl Wikidata {
    /// The person whose item is `item`: their image and the titles of their
    /// pages on each Wikipedia.
    pub async fn fetch_person(
        &self,
        item: &str,
        class: CallClass,
    ) -> Result<PersonEntity, WikidataError> {
        self.retried("Wikidata person fetch", || self.fetch_person_once(item, class)).await
    }

    /// A person's item is asked for on its own, with its sitelinks, which the
    /// request for albums' items leaves out.
    async fn fetch_person_once(
        &self,
        item: &str,
        class: CallClass,
    ) -> Result<PersonEntity, WikidataError> {
        let url = entity_url(item);
        debug!("Wikidata API request: {}", url);
        let json = match self.get(&url, class).await {
            Ok(body) => body,
            Err(WikidataError::Provider { status: Some(404), .. }) => {
                return Err(WikidataError::NotFound(item.to_string()));
            }
            Err(error) => return Err(error),
        };
        parse_person_entity(&json)
            .map_err(|error| WikidataError::Other(format!("Failed to parse JSON: {error}")))
    }
}

#[cfg(test)]
#[path = "person_tests.rs"]
mod tests;
