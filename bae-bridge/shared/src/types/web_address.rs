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

mirror_enum! {
    BridgeLinkSite = bae_types::person_link::LinkSite,
    from_core: pub fn,
    into_core: pub(crate) fn,
    variants: {
        Wikipedia, Wikidata, Discogs, MusicBrainz, AllMusic, Bandcamp, YouTube, Instagram,
        SoundCloud, Facebook, Website,
    },
}

/// The name of the site a link goes to, the same in every language, or none for
/// [`BridgeLinkSite::Website`], which the app names in the person's language.
#[uniffi::export]
pub fn bridge_link_site_name(site: BridgeLinkSite) -> Option<String> {
    bae_catalogs::catalog::link_site_name(&site.into_core()).map(str::to_string)
}
