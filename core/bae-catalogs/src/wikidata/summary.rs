//! A Wikipedia page's summary, which a person's bio can take: Wikimedia's
//! APIs share this client's rate limit and answers.

use super::*;
use serde::Deserialize;

/// What a Wikipedia says of a page: the lead's text, and where the page is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WikipediaSummary {
    pub extract: String,
    pub url: String,
}

#[derive(Deserialize)]
struct SummaryDocument {
    #[serde(default)]
    extract: String,
    content_urls: ContentUrls,
}

#[derive(Deserialize)]
struct ContentUrls {
    desktop: DesktopUrls,
}

#[derive(Deserialize)]
struct DesktopUrls {
    page: String,
}

/// Where the summary of the page `title` on the Wikipedia of `language` is
/// fetched from.
fn summary_url(language: &str, title: &str) -> String {
    let mut url = reqwest::Url::parse(&format!("https://{language}.wikipedia.org"))
        .expect("a language tag makes a host name");
    url.path_segments_mut().expect("a Wikipedia address has a path").extend([
        "api",
        "rest_v1",
        "page",
        "summary",
        &title.replace(' ', "_"),
    ]);
    url.to_string()
}

impl Wikidata {
    /// The summary of the page `title` on the Wikipedia of `language`, `None`
    /// for a page the Wikipedia lacks or one whose lead is empty.
    pub async fn fetch_wikipedia_summary(
        &self,
        language: &str,
        title: &str,
        class: CallClass,
    ) -> Result<Option<WikipediaSummary>, WikidataError> {
        let url = summary_url(language, title);
        self.retried("Wikipedia summary fetch", || async {
            let body = match self.get(&url, class).await {
                Ok(body) => body,
                Err(WikidataError::Provider { status: Some(404), .. }) => return Ok(None),
                Err(error) => return Err(error),
            };
            let document: SummaryDocument = serde_json::from_str(&body)
                .map_err(|error| WikidataError::Other(format!("Failed to parse JSON: {error}")))?;
            let extract = document.extract.trim();
            Ok((!extract.is_empty()).then(|| WikipediaSummary {
                extract: extract.to_string(),
                url: document.content_urls.desktop.page,
            }))
        })
        .await
    }
}

#[cfg(test)]
#[path = "summary_tests.rs"]
mod tests;
