//! A link on a person's page: the web address and the site it goes to, which
//! decides whether the page opens it at once or asks first.

/// The site a link goes to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LinkSite {
    Wikipedia,
    Wikidata,
    Discogs,
    MusicBrainz,
    /// Any other site, by its lowercase host.
    Other(String),
}

impl LinkSite {
    /// Whether the page opens a link to this site without asking. A link to
    /// any other site asks first.
    pub fn opens_at_once(&self) -> bool {
        !matches!(self, Self::Other(_))
    }

    fn of_host(host: &str) -> Self {
        let is = |domain: &str| {
            host == domain || host.strip_suffix(domain).is_some_and(|rest| rest.ends_with('.'))
        };
        if is("wikipedia.org") {
            Self::Wikipedia
        } else if is("wikidata.org") {
            Self::Wikidata
        } else if is("discogs.com") {
            Self::Discogs
        } else if is("musicbrainz.org") {
            Self::MusicBrainz
        } else {
            Self::Other(host.to_string())
        }
    }
}

/// A link's address was not a web address with a host.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("{0:?} is not a web address")]
pub struct InvalidLink(pub String);

/// A person's link: its address, trimmed, and its site.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PersonLink {
    pub url: String,
    pub site: LinkSite,
}

impl PersonLink {
    /// The link at `address`: an http or https address with a host.
    pub fn parse(address: &str) -> Result<Self, InvalidLink> {
        let url = address.trim();
        let invalid = || InvalidLink(address.to_string());
        let rest = ["https://", "http://"]
            .iter()
            .find_map(|scheme| {
                url.get(..scheme.len())
                    .filter(|head| head.eq_ignore_ascii_case(scheme))
                    .map(|_| &url[scheme.len()..])
            })
            .ok_or_else(invalid)?;
        if url.chars().any(char::is_whitespace) {
            return Err(invalid());
        }
        let authority = rest.split(['/', '?', '#']).next().unwrap_or_default();
        let authority = authority.rsplit('@').next().unwrap_or_default();
        let host = authority.split(':').next().unwrap_or_default().to_lowercase();
        if host.is_empty() {
            return Err(invalid());
        }
        Ok(Self { url: url.to_string(), site: LinkSite::of_host(&host) })
    }
}

#[cfg(test)]
#[path = "person_link_tests.rs"]
mod tests;
