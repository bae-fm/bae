//! The catalogs' keys for releases and albums, and the documents a lookup
//! returned.

use crate::catalog::{Catalog, LookupCatalog};
use serde::{Deserialize, Serialize};
use url::Url;

/// A key whose catalog pages are not valid addresses, so bae can't link to
/// them. Only a Bandcamp key can be one: every other catalog's address fixes
/// its host, and the key only fills in the path, while a Bandcamp key names
/// the artist's host. Every key from a catalog's answer, a pasted address, a
/// stored row or an app passes this check before bae keeps it.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("{catalog} key {key:?} does not make a valid page address: {reason}")]
pub struct InvalidCatalogKey {
    pub catalog: Catalog,
    pub key: String,
    pub reason: url::ParseError,
}

/// Refuses `key` when either page `catalog` publishes under it, the
/// release's or the album's, is not a valid address.
fn check_key(catalog: Catalog, key: &str) -> Result<(), InvalidCatalogKey> {
    for address in [catalog.release_address(key), catalog.album_address(key)] {
        Url::parse(&address).map_err(|reason| InvalidCatalogKey {
            catalog,
            key: key.to_string(),
            reason,
        })?;
    }
    Ok(())
}

/// The page at `address`, built from a key that [`check_key`] accepted, read
/// back from a store that holds only such keys, or on a lookup catalog, whose
/// addresses fix an https host, so that any key appended parses.
fn page(address: String) -> Url {
    Url::parse(&address).expect("a checked key, or a key on a fixed host, makes a valid address")
}

/// The `catalog` and `key` a serialized reference holds, read back through
/// the same check as [`MetadataRef::new`].
#[derive(Deserialize)]
struct RefFields {
    catalog: Catalog,
    key: String,
}

/// One catalog's key for one entity. Whether this points at a release vs. a
/// release-group/master is determined by the field this value lives in —
/// there's no structural difference, both are `(catalog, key)`. The key's
/// pages are valid addresses: [`MetadataRef::new`] refuses a key whose pages
/// would not be.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(try_from = "RefFields")]
pub struct MetadataRef {
    catalog: Catalog,
    key: String,
}

impl MetadataRef {
    pub fn new(catalog: Catalog, key: impl Into<String>) -> Result<Self, InvalidCatalogKey> {
        let key = key.into();
        check_key(catalog, &key)?;
        Ok(Self { catalog, key })
    }

    /// A key bae read back from its own store. Every key passed
    /// [`MetadataRef::new`] before any device stored it, so a stored key is
    /// not checked again.
    pub fn stored(catalog: Catalog, key: impl Into<String>) -> Self {
        Self { catalog, key: key.into() }
    }

    /// A key on a catalog that answers lookups. Any key makes valid pages
    /// there, so nothing refuses one.
    pub fn of_lookup(catalog: LookupCatalog, key: impl Into<String>) -> Self {
        LookupRef::new(catalog, key).into()
    }

    pub fn catalog(&self) -> Catalog {
        self.catalog
    }

    pub fn key(&self) -> &str {
        &self.key
    }

    /// The same catalog's reference for another key, such as the album a
    /// pressing belongs to.
    pub fn sibling(&self, key: impl Into<String>) -> Result<Self, InvalidCatalogKey> {
        Self::new(self.catalog, key)
    }

    /// The page the catalog publishes for the release this key names.
    pub fn release_page(&self) -> Url {
        page(self.catalog.release_address(&self.key))
    }

    /// The page for the album this key names, independent of any particular
    /// pressing.
    pub fn album_page(&self) -> Url {
        page(self.catalog.album_address(&self.key))
    }

    /// The page for the group this key names — a release group on
    /// MusicBrainz, a master on Discogs. `None` for the catalogs that file
    /// releases without grouping them.
    pub fn group_page(&self) -> Option<Url> {
        self.catalog.groups_releases().then(|| self.album_page())
    }

    /// This key, when its catalog answers lookups and so is one bae fetches
    /// from.
    pub fn lookup(&self) -> Option<LookupRef> {
        Some(LookupRef { catalog: self.catalog.lookup()?, key: self.key.clone() })
    }
}

impl TryFrom<RefFields> for MetadataRef {
    type Error = InvalidCatalogKey;

    fn try_from(fields: RefFields) -> Result<Self, Self::Error> {
        Self::new(fields.catalog, fields.key)
    }
}

/// A release on a catalog that answers lookups: one bae can fetch, read and
/// pick. A record naming any other catalog is a [`MetadataRef`]. Any key
/// makes valid pages on a lookup catalog, so every key is one.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct LookupRef {
    catalog: LookupCatalog,
    key: String,
}

impl LookupRef {
    pub fn new(catalog: LookupCatalog, key: impl Into<String>) -> Self {
        Self { catalog, key: key.into() }
    }

    pub fn catalog(&self) -> LookupCatalog {
        self.catalog
    }

    pub fn key(&self) -> &str {
        &self.key
    }

    /// The same key as a reference any catalog's record can hold.
    pub fn metadata_ref(&self) -> MetadataRef {
        self.clone().into()
    }
}

impl From<LookupRef> for MetadataRef {
    fn from(release: LookupRef) -> Self {
        Self { catalog: release.catalog.catalog(), key: release.key }
    }
}

/// A known pressing or album in one catalog. Album links do not claim that
/// any particular pressing was selected. At most one record per catalog is
/// kept, and a release's list of them names the applied record — the one its
/// draft was read from, or the linked pressing — first.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ReleaseRecord {
    /// A pressing, with the album it belongs to on the same catalog when the
    /// catalog groups it under one.
    Pressing {
        release: MetadataRef,
        album: Option<MetadataRef>,
    },
    Album {
        album: MetadataRef,
    },
}

impl ReleaseRecord {
    /// A pressing, and the key of its album on the same catalog.
    pub fn new(
        release: &MetadataRef,
        album_key: Option<String>,
    ) -> Result<Self, InvalidCatalogKey> {
        let album = album_key.map(|key| release.sibling(key)).transpose()?;
        Ok(Self::Pressing { release: release.clone(), album })
    }

    /// A pressing on a catalog that answers lookups, and the key of its
    /// album there. Any key makes valid pages on such a catalog, so nothing
    /// refuses one.
    pub fn of_lookup(release: &LookupRef, album_key: Option<String>) -> Self {
        let album = album_key.map(|key| MetadataRef::of_lookup(release.catalog(), key));
        Self::Pressing { release: release.metadata_ref(), album }
    }

    /// A pressing bae read back from its own store, and the key of its album
    /// on the same catalog, which bae checked before it stored either.
    pub fn stored(release: &MetadataRef, album_key: Option<String>) -> Self {
        let album = album_key.map(|key| MetadataRef::stored(release.catalog(), key));
        Self::Pressing { release: release.clone(), album }
    }

    pub fn album(album: &MetadataRef) -> Self {
        Self::Album { album: album.clone() }
    }

    pub fn catalog(&self) -> Catalog {
        match self {
            Self::Pressing { release, .. } => release.catalog,
            Self::Album { album } => album.catalog,
        }
    }

    pub fn key(&self) -> &str {
        match self {
            Self::Pressing { release, .. } => &release.key,
            Self::Album { album } => &album.key,
        }
    }

    /// The page the record names: the pressing's, or the album's.
    pub fn page(&self) -> Url {
        match self {
            Self::Pressing { release, .. } => release.release_page(),
            Self::Album { album } => album.album_page(),
        }
    }

    pub fn release_ref(&self) -> Option<&MetadataRef> {
        match self {
            Self::Pressing { release, .. } => Some(release),
            Self::Album { .. } => None,
        }
    }

    pub fn album_ref(&self) -> Option<&MetadataRef> {
        match self {
            Self::Pressing { album, .. } => album.as_ref(),
            Self::Album { album } => Some(album),
        }
    }
}

/// Which lookup produced a fetched document, and therefore which entity's id it
/// is keyed by.
///
/// Wider than [`Catalog`]: fetching one release fetches supporting documents
/// that belong to other entities — its release group, a Discogs master — and
/// each is keyed by the entity it describes.
#[cfg(desktop)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PayloadSource {
    /// A MusicBrainz release, by release id.
    MusicBrainz,
    /// A MusicBrainz release group, by group id.
    MusicBrainzReleaseGroup,
    /// A Discogs release, by release id. Also where a MusicBrainz-seeded
    /// release's cross-reference lands: the id comes out of the MusicBrainz
    /// document's url-rels.
    Discogs,
    /// A Discogs master, by master id — read out of the Discogs release
    /// document that names it.
    DiscogsMaster,
    /// The MusicBrainz release cross-linked to a *Discogs* release, keyed by the
    /// Discogs release id. Its own key is not derivable the way the reverse
    /// direction's is: MusicBrainz's URL lookup endpoint found it, and nothing
    /// in the Discogs document names it back.
    MusicBrainzDiscogsXref,
    /// A uniquely cross-linked MusicBrainz group, keyed by Discogs master id.
    MusicBrainzDiscogsMasterXref,
    /// A Wikidata item, by item id — read out of the url-rels of the
    /// MusicBrainz release or release group that names it.
    Wikidata,
}

#[cfg(desktop)]
impl PayloadSource {
    /// The stored `document` column value of a document a fetch missed.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::MusicBrainz => "musicbrainz",
            Self::MusicBrainzReleaseGroup => "musicbrainz_release_group",
            Self::Discogs => "discogs",
            Self::DiscogsMaster => "discogs_master",
            Self::MusicBrainzDiscogsXref => "musicbrainz_discogs_xref",
            Self::MusicBrainzDiscogsMasterXref => "musicbrainz_discogs_master_xref",
            Self::Wikidata => "wikidata",
        }
    }

    /// The catalog asked for this document: a lookup by a Discogs address is
    /// asked of MusicBrainz. A Wikidata item is no lookup catalog's.
    pub fn asked_catalog(self) -> Option<LookupCatalog> {
        match self {
            Self::MusicBrainz
            | Self::MusicBrainzReleaseGroup
            | Self::MusicBrainzDiscogsXref
            | Self::MusicBrainzDiscogsMasterXref => Some(LookupCatalog::MusicBrainz),
            Self::Discogs | Self::DiscogsMaster => Some(LookupCatalog::Discogs),
            Self::Wikidata => None,
        }
    }

    /// The payload holding a release's own editorial metadata on `source` — the
    /// anchor of everything else identification fetched alongside it.
    pub fn release_of(catalog: LookupCatalog) -> Self {
        match catalog {
            LookupCatalog::MusicBrainz => Self::MusicBrainz,
            LookupCatalog::Discogs => Self::Discogs,
        }
    }
}

#[cfg(desktop)]
impl std::str::FromStr for PayloadSource {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "musicbrainz" => Ok(Self::MusicBrainz),
            "musicbrainz_release_group" => Ok(Self::MusicBrainzReleaseGroup),
            "discogs" => Ok(Self::Discogs),
            "discogs_master" => Ok(Self::DiscogsMaster),
            "musicbrainz_discogs_xref" => Ok(Self::MusicBrainzDiscogsXref),
            "musicbrainz_discogs_master_xref" => Ok(Self::MusicBrainzDiscogsMasterXref),
            "wikidata" => Ok(Self::Wikidata),
            _ => Err(format!("unknown payload source: {s}")),
        }
    }
}

/// One document a metadata lookup returned, carrying the entity it describes so
/// the walk can key it without re-reading it.
#[cfg(desktop)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourcePayload {
    pub source: PayloadSource,
    pub source_release_id: String,
    pub json: String,
}

#[cfg(desktop)]
impl SourcePayload {
    pub fn new(source: PayloadSource, source_release_id: impl Into<String>, json: String) -> Self {
        Self { source, source_release_id: source_release_id.into(), json }
    }
}
