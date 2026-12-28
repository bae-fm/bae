//! The catalogs that describe releases, and the pages they publish.
//!
//! Two of them answer questions — a search, a disc ID, a barcode — and the
//! rest are reached only by following a link one of those two states. Both
//! kinds publish metadata, but an album page does not name a particular
//! pressing. [`LookupCatalog`] names the catalogs the application can query.

use crate::person_sources::FetchedSource;
use crate::records::MetadataRef;
use bae_types::person_link::LinkSite;
use serde::{Deserialize, Serialize};

/// A service that publishes descriptions of releases.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Catalog {
    MusicBrainz,
    Discogs,
    AllMusic,
    AppleMusic,
    Bandcamp,
    Deezer,
    Genius,
    MusikSammler,
    RateYourMusic,
    Spotify,
    Wikidata,
}

impl Catalog {
    /// Every catalog, in the order surfaces list them: the two that answer
    /// questions first, then the rest by name.
    pub const ALL: [Catalog; 11] = [
        Self::MusicBrainz,
        Self::Discogs,
        Self::AllMusic,
        Self::AppleMusic,
        Self::Bandcamp,
        Self::Deezer,
        Self::Genius,
        Self::MusikSammler,
        Self::RateYourMusic,
        Self::Spotify,
        Self::Wikidata,
    ];

    /// The catalog this is, when it answers questions.
    pub fn lookup(self) -> Option<LookupCatalog> {
        LookupCatalog::ALL.into_iter().find(|lookup| lookup.catalog() == self)
    }

    /// The catalog's place in [`Self::ALL`], the order surfaces list
    /// catalogs in.
    pub fn rank(self) -> usize {
        Self::ALL.iter().position(|known| *known == self).expect("every catalog is in Catalog::ALL")
    }

    /// The stored `catalog` column value.
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::MusicBrainz => "musicbrainz",
            Self::Discogs => "discogs",
            Self::AllMusic => "allmusic",
            Self::AppleMusic => "apple_music",
            Self::Bandcamp => "bandcamp",
            Self::Deezer => "deezer",
            Self::Genius => "genius",
            Self::MusikSammler => "musik_sammler",
            Self::RateYourMusic => "rateyourmusic",
            Self::Spotify => "spotify",
            Self::Wikidata => "wikidata",
        }
    }

    /// The catalog's own name. A proper noun, so it is the same in every
    /// language and needs no catalog entry.
    pub fn display_name(&self) -> &'static str {
        match self {
            Self::MusicBrainz => "MusicBrainz",
            Self::Discogs => "Discogs",
            Self::AllMusic => "AllMusic",
            Self::AppleMusic => "Apple Music",
            Self::Bandcamp => "Bandcamp",
            Self::Deezer => "Deezer",
            Self::Genius => "Genius",
            Self::MusikSammler => "Musik-Sammler",
            Self::RateYourMusic => "Rate Your Music",
            Self::Spotify => "Spotify",
            Self::Wikidata => "Wikidata",
        }
    }

    /// The name of the service a cover image from this catalog came from.
    /// MusicBrainz covers are served by its sister project, the Cover Art
    /// Archive, so the name differs from [`Self::display_name`]. A proper
    /// noun, the same in every language.
    pub fn cover_source_name(&self) -> &'static str {
        match self {
            Self::MusicBrainz => "Cover Art Archive",
            other => other.display_name(),
        }
    }

    /// The address of the page this catalog publishes for one release, as
    /// text built from the key. [`crate::records::MetadataRef`] parses it and
    /// refuses a key whose address does not parse.
    pub(crate) fn release_address(&self, key: &str) -> String {
        format!("{}{key}", self.release_url_prefix())
    }

    /// Whether this catalog files releases under a group — a release group
    /// on MusicBrainz, a master on Discogs — with a page of its own.
    pub(crate) fn groups_releases(&self) -> bool {
        self.group_url_prefix().is_some()
    }

    /// The address of the page for an album, independent of any particular
    /// pressing, as text built from the key: the group's page where the
    /// catalog groups releases, else the release's.
    pub(crate) fn album_address(&self, key: &str) -> String {
        let prefix = match self.group_url_prefix() {
            Some(prefix) => prefix,
            None => self.release_url_prefix(),
        };
        format!("{prefix}{key}")
    }

    /// What a release key is appended to. A key is exactly the part of the
    /// page's address this prefix does not fix: an id where the catalog has
    /// one, the rest of the path where it does not.
    fn release_url_prefix(&self) -> &'static str {
        match self {
            Self::MusicBrainz => "https://musicbrainz.org/release/",
            Self::Discogs => "https://www.discogs.com/release/",
            Self::AllMusic => "https://www.allmusic.com/album/",
            Self::AppleMusic => "https://music.apple.com/album/",
            // Every Bandcamp page sits on its artist's own subdomain, so the
            // host is part of what names the release.
            Self::Bandcamp => "https://",
            Self::Deezer => "https://www.deezer.com/album/",
            Self::Genius => "https://genius.com/albums/",
            Self::MusikSammler => "https://www.musik-sammler.de/album/",
            Self::RateYourMusic => "https://rateyourmusic.com/release/",
            Self::Spotify => "https://open.spotify.com/album/",
            Self::Wikidata => "https://www.wikidata.org/wiki/",
        }
    }

    fn group_url_prefix(&self) -> Option<&'static str> {
        match self {
            Self::MusicBrainz => Some("https://musicbrainz.org/release-group/"),
            Self::Discogs => Some("https://www.discogs.com/master/"),
            _ => None,
        }
    }
}

impl std::str::FromStr for Catalog {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::ALL
            .into_iter()
            .find(|catalog| catalog.as_str() == s)
            .ok_or_else(|| format!("unknown catalog: {s}"))
    }
}

impl std::fmt::Display for Catalog {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

/// The name of the site a person's link goes to, the same in every language, or
/// none for any other website, which has no name of its own.
pub fn link_site_name(site: &LinkSite) -> Option<&'static str> {
    let catalog = match site {
        LinkSite::MusicBrainz => Catalog::MusicBrainz,
        LinkSite::Discogs => Catalog::Discogs,
        LinkSite::AllMusic => Catalog::AllMusic,
        LinkSite::Bandcamp => Catalog::Bandcamp,
        LinkSite::Wikidata => Catalog::Wikidata,
        LinkSite::Wikipedia => return Some(FetchedSource::Wikipedia.name()),
        LinkSite::YouTube => return Some("YouTube"),
        LinkSite::Instagram => return Some("Instagram"),
        LinkSite::SoundCloud => return Some("SoundCloud"),
        LinkSite::Facebook => return Some("Facebook"),
        LinkSite::Website => return None,
    };
    Some(catalog.display_name())
}

/// A catalog that answers questions: a search, a disc ID, a barcode. The
/// others hold pages a record links out to; nothing asks them anything, so
/// none of them can be named as something to ask.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum LookupCatalog {
    MusicBrainz,
    Discogs,
}

impl LookupCatalog {
    /// Every catalog that answers questions, in the order surfaces list them
    /// and runs ask them. The one list behind "an entry per source": a
    /// preference, an availability, a typed search's per-source part, a
    /// ledger column. Neither is the main one.
    pub const ALL: [LookupCatalog; 2] = [Self::MusicBrainz, Self::Discogs];

    /// The one catalog that answers a disc ID. Disc IDs are a MusicBrainz
    /// identifier, so no other catalog has an endpoint to ask; with this one
    /// not asked, a disc ID read off a LOG or CUE stands with nothing looked
    /// up against it.
    pub const DISC_ID: LookupCatalog = Self::MusicBrainz;

    /// The one catalog bae asks about ISRCs: MusicBrainz lists the codes each
    /// recording is registered under, and Discogs has no way to ask by one.
    pub const ISRC: LookupCatalog = Self::MusicBrainz;

    pub fn catalog(self) -> Catalog {
        match self {
            Self::MusicBrainz => Catalog::MusicBrainz,
            Self::Discogs => Catalog::Discogs,
        }
    }

    /// The address of the page this catalog publishes for one artist.
    pub fn artist_address(self, id: &str) -> String {
        let prefix = match self {
            Self::MusicBrainz => "https://musicbrainz.org/artist/",
            Self::Discogs => "https://www.discogs.com/artist/",
        };
        format!("{prefix}{id}")
    }

    /// The address of the page that has together the artists this catalog's
    /// search lists under `name`, for Discogs' data notice; none for
    /// MusicBrainz, whose data takes no notice.
    pub fn discogs_search_page(self, name: &str) -> Option<url::Url> {
        match self {
            Self::MusicBrainz => None,
            Self::Discogs => {
                let mut page = url::Url::parse("https://www.discogs.com/search/")
                    .expect("a constant address parses");
                page.query_pairs_mut().append_pair("q", name).append_pair("type", "artist");
                Some(page)
            }
        }
    }

    /// The stored `catalog` column value.
    pub fn as_str(self) -> &'static str {
        self.catalog().as_str()
    }

    /// The catalog's own name.
    pub fn display_name(self) -> &'static str {
        self.catalog().display_name()
    }
}

impl From<LookupCatalog> for Catalog {
    fn from(lookup: LookupCatalog) -> Self {
        lookup.catalog()
    }
}

impl std::str::FromStr for LookupCatalog {
    type Err = String;

    /// The lookup catalog a stored `catalog` value names; an error for a
    /// catalog that answers no questions as for one bae does not know.
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Catalog::from_str(s)?.lookup().ok_or_else(|| format!("{s} answers no lookups"))
    }
}

impl std::fmt::Display for LookupCatalog {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Which of a catalog's two kinds of page an address names.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CatalogPage {
    /// One release.
    Release(MetadataRef),
    /// An album, including a MusicBrainz release group or Discogs master.
    Group(MetadataRef),
}

/// The catalog page `url` names, or `None` when no catalog bae knows publishes
/// at that address, or when the key it names would not make a valid address.
///
/// This is the inverse of `Catalog::release_address` and
/// `Catalog::album_address`: the key it reads back is the one those two
/// rebuild the address from.
pub fn parse_catalog_url(url: &str) -> Option<CatalogPage> {
    let (kind, catalog, key) = catalog_page_parts(url)?;
    let reference = MetadataRef::new(catalog, key).ok()?;
    Some(match kind {
        PageKind::Release => CatalogPage::Release(reference),
        PageKind::Group => CatalogPage::Group(reference),
    })
}

enum PageKind {
    Release,
    Group,
}

/// The kind, catalog and key of the page `url` names, before the key is
/// checked.
fn catalog_page_parts(url: &str) -> Option<(PageKind, Catalog, String)> {
    use PageKind::{Group, Release};
    let rest = url.strip_prefix("https://").or_else(|| url.strip_prefix("http://"))?;
    // Neither the fragment nor the query names the page: Apple Music appends
    // `?i=` for a track within an album, and either can be a share tag.
    let rest = rest.split(['?', '#']).next().expect("split always yields a first part");
    let (host, path) = match rest.split_once('/') {
        Some((host, path)) => (host, path.trim_end_matches('/')),
        None => (rest, ""),
    };
    let host = host.trim_start_matches("www.").to_ascii_lowercase();
    let segments: Vec<&str> = path.split('/').filter(|s| !s.is_empty()).collect();

    // Bandcamp keys carry the artist's subdomain, so the host is matched by
    // suffix and kept.
    if host.ends_with(".bandcamp.com") {
        return match segments.as_slice() {
            ["album", slug] => Some((Group, Catalog::Bandcamp, format!("{host}/album/{slug}"))),
            _ => None,
        };
    }

    match (host.as_str(), segments.as_slice()) {
        ("musicbrainz.org", ["release", key]) => {
            Some((Release, Catalog::MusicBrainz, (*key).to_string()))
        }
        ("musicbrainz.org", ["release-group", key]) => {
            Some((Group, Catalog::MusicBrainz, (*key).to_string()))
        }
        // A Discogs address carries a slug after the id — `/release/42-Album-Title`.
        ("discogs.com", ["release", slug]) => {
            leading_digits(slug).map(|key| (Release, Catalog::Discogs, key))
        }
        ("discogs.com", ["master", slug]) => {
            leading_digits(slug).map(|key| (Group, Catalog::Discogs, key))
        }
        ("wikidata.org", ["wiki", key]) if key.starts_with('Q') => {
            Some((Group, Catalog::Wikidata, (*key).to_string()))
        }
        ("allmusic.com", ["album", key]) => Some((Group, Catalog::AllMusic, (*key).to_string())),
        ("musik-sammler.de", ["album", key]) => {
            Some((Group, Catalog::MusikSammler, (*key).to_string()))
        }
        ("open.spotify.com", ["album", key]) => Some((Group, Catalog::Spotify, (*key).to_string())),
        // Apple Music and Deezer both prefix the storefront country onto the
        // path, and both leave it off the canonical address. Apple also puts a
        // slug ahead of the id.
        ("music.apple.com", ["album", key]) | ("music.apple.com", [.., "album", _, key]) => {
            Some((Group, Catalog::AppleMusic, (*key).to_string()))
        }
        ("deezer.com", [.., "album", key]) => Some((Group, Catalog::Deezer, (*key).to_string())),
        // Neither of these names a release with an id; what identifies the page
        // is the rest of its path.
        ("rateyourmusic.com", ["release", rest @ ..]) if !rest.is_empty() => {
            Some((Group, Catalog::RateYourMusic, rest.join("/")))
        }
        ("genius.com", ["albums", rest @ ..]) if !rest.is_empty() => {
            Some((Group, Catalog::Genius, rest.join("/")))
        }
        _ => None,
    }
}

/// The digits a Discogs path segment starts with, which is its id.
fn leading_digits(segment: &str) -> Option<String> {
    let digits: String = segment.chars().take_while(char::is_ascii_digit).collect();
    (!digits.is_empty()).then_some(digits)
}

#[cfg(test)]
#[path = "catalog_tests.rs"]
mod tests;
