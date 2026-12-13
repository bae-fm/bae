//! The bridge's web address type: core hands the apps a parsed URL, and each
//! app reads it as its platform's own URL type (`uniffi.toml`), so no app
//! parses an address's text.

// uniffi names a custom type by a single identifier, and drops one given as a
// path without an error.
use url::Url;

uniffi::custom_type!(Url, String, {
    remote,
    try_lift: |text| Ok(Url::parse(&text)?),
    lower: |address| address.into(),
});

/// The site a link goes to.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeLinkSite {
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

impl BridgeLinkSite {
    pub fn from_core(site: bae_types::person_link::LinkSite) -> Self {
        use bae_types::person_link::LinkSite as S;
        match site {
            S::Wikipedia => Self::Wikipedia,
            S::Wikidata => Self::Wikidata,
            S::Discogs => Self::Discogs,
            S::MusicBrainz => Self::MusicBrainz,
            S::AllMusic => Self::AllMusic,
            S::Bandcamp => Self::Bandcamp,
            S::YouTube => Self::YouTube,
            S::Instagram => Self::Instagram,
            S::SoundCloud => Self::SoundCloud,
            S::Facebook => Self::Facebook,
            S::Website => Self::Website,
        }
    }
}
