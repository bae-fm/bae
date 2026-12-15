//! A link on a person's page: the web address and the site it goes to, which
//! decides whether the page opens it at once or asks first.

/// The site a link goes to, told by its host.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LinkSite {
    Wikipedia,
    Wikidata,
    Discogs,
    MusicBrainz,
    AllMusic,
    Bandcamp,
    YouTube,
    Instagram,
    SoundCloud,
    Facebook,
    /// Any other address.
    Website,
}

impl LinkSite {
    /// Whether the page opens a link to this site without asking. A link to
    /// any other site asks first.
    pub fn opens_at_once(&self) -> bool {
        matches!(self, Self::Wikipedia | Self::Wikidata | Self::Discogs | Self::MusicBrainz)
    }

    fn of_host(host: &str) -> Self {
        let is = |domain: &str| {
            host == domain || host.strip_suffix(domain).is_some_and(|rest| rest.ends_with('.'))
        };
        let sites = [
            ("wikipedia.org", Self::Wikipedia),
            ("wikidata.org", Self::Wikidata),
            ("discogs.com", Self::Discogs),
            ("musicbrainz.org", Self::MusicBrainz),
            ("allmusic.com", Self::AllMusic),
            ("bandcamp.com", Self::Bandcamp),
            ("youtube.com", Self::YouTube),
            ("youtu.be", Self::YouTube),
            ("instagram.com", Self::Instagram),
            ("soundcloud.com", Self::SoundCloud),
            ("facebook.com", Self::Facebook),
        ];
        sites
            .into_iter()
            .find_map(|(domain, site)| is(domain).then_some(site))
            .unwrap_or(Self::Website)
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
        let invalid = || InvalidLink(address.to_string());
        let parsed = url::Url::parse(address.trim()).map_err(|_unparsed| invalid())?;
        if !matches!(parsed.scheme(), "http" | "https") {
            return Err(invalid());
        }
        let host = parsed.host_str().ok_or_else(invalid)?.to_lowercase();
        Ok(Self { url: address.trim().to_string(), site: LinkSite::of_host(&host) })
    }
}

#[cfg(test)]
#[path = "person_link_tests.rs"]
mod tests;
