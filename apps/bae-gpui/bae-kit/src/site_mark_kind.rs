use crate::{BridgeCatalog, BridgeLinkSite};

/// The sites that have a mark of their own, and `Website`, the globe, which
/// a site at any other address draws. MusicBrainz draws the globe too: its
/// logo is a music note, and bae draws none. So does each site whose owner's
/// terms do not allow its logo as bae draws marks (apps/BaeKit/SiteMarks.md).
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub enum SiteMarkKind {
    Bandcamp,
    Deezer,
    Instagram,
    MusikSammler,
    RateYourMusic,
    Website,
}

impl From<BridgeCatalog> for SiteMarkKind {
    fn from(catalog: BridgeCatalog) -> Self {
        match catalog {
            BridgeCatalog::Bandcamp => Self::Bandcamp,
            BridgeCatalog::Deezer => Self::Deezer,
            BridgeCatalog::MusikSammler => Self::MusikSammler,
            BridgeCatalog::RateYourMusic => Self::RateYourMusic,
            BridgeCatalog::MusicBrainz
            | BridgeCatalog::Discogs
            | BridgeCatalog::AllMusic
            | BridgeCatalog::AppleMusic
            | BridgeCatalog::Genius
            | BridgeCatalog::Spotify
            | BridgeCatalog::Wikidata => Self::Website,
        }
    }
}

impl From<BridgeLinkSite> for SiteMarkKind {
    fn from(site: BridgeLinkSite) -> Self {
        match site {
            BridgeLinkSite::Bandcamp => Self::Bandcamp,
            BridgeLinkSite::Instagram => Self::Instagram,
            BridgeLinkSite::Wikipedia
            | BridgeLinkSite::Wikidata
            | BridgeLinkSite::Discogs
            | BridgeLinkSite::MusicBrainz
            | BridgeLinkSite::AllMusic
            | BridgeLinkSite::YouTube
            | BridgeLinkSite::SoundCloud
            | BridgeLinkSite::Facebook
            | BridgeLinkSite::Website => Self::Website,
        }
    }
}
