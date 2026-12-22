use crate::{BridgeCatalog, BridgeLinkSite};

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub enum SiteMarkKind {
    Wikipedia,
    Wikidata,
    Discogs,
    AllMusic,
    AppleMusic,
    Bandcamp,
    Deezer,
    Facebook,
    Genius,
    Instagram,
    MusikSammler,
    RateYourMusic,
    SoundCloud,
    Spotify,
    YouTube,
    Website,
}

impl From<BridgeCatalog> for SiteMarkKind {
    fn from(catalog: BridgeCatalog) -> Self {
        match catalog {
            BridgeCatalog::MusicBrainz => Self::Website,
            BridgeCatalog::Discogs => Self::Discogs,
            BridgeCatalog::AllMusic => Self::AllMusic,
            BridgeCatalog::AppleMusic => Self::AppleMusic,
            BridgeCatalog::Bandcamp => Self::Bandcamp,
            BridgeCatalog::Deezer => Self::Deezer,
            BridgeCatalog::Genius => Self::Genius,
            BridgeCatalog::MusikSammler => Self::MusikSammler,
            BridgeCatalog::RateYourMusic => Self::RateYourMusic,
            BridgeCatalog::Spotify => Self::Spotify,
            BridgeCatalog::Wikidata => Self::Wikidata,
        }
    }
}

impl From<BridgeLinkSite> for SiteMarkKind {
    fn from(site: BridgeLinkSite) -> Self {
        match site {
            BridgeLinkSite::Wikipedia => Self::Wikipedia,
            BridgeLinkSite::Wikidata => Self::Wikidata,
            BridgeLinkSite::Discogs => Self::Discogs,
            BridgeLinkSite::MusicBrainz | BridgeLinkSite::Website => Self::Website,
            BridgeLinkSite::AllMusic => Self::AllMusic,
            BridgeLinkSite::Bandcamp => Self::Bandcamp,
            BridgeLinkSite::YouTube => Self::YouTube,
            BridgeLinkSite::Instagram => Self::Instagram,
            BridgeLinkSite::SoundCloud => Self::SoundCloud,
            BridgeLinkSite::Facebook => Self::Facebook,
        }
    }
}
