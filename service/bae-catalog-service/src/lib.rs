//! The catalog service: it answers the requests bae sends to MusicBrainz and
//! Discogs about releases and people, in their formats, from their public
//! data.
//!
//! The data is read-only files that bae-catalog-job builds from each catalog's
//! dump ([`format`]). A catalog has one current version, named by one object
//! that the job writes to switch versions, and a request reads one version from
//! its start to its end ([`serve`]).
//!
//! The crate does no input or output of its own: [`serve::Host`] reads the
//! stored objects and counts requests against the limit. bae-catalog-worker is
//! the host that runs on Cloudflare.

pub mod format;
pub mod serve;
pub mod text;

mod catalog;
mod discogs;
mod musicbrainz;
mod musicbrainz_people;
mod people;
mod search;

/// One of the two catalogs the service answers for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CatalogName {
    MusicBrainz,
    Discogs,
}

impl CatalogName {
    pub const ALL: [CatalogName; 2] = [CatalogName::MusicBrainz, CatalogName::Discogs];

    /// The name in the stored objects' keys and on the job's command line.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::MusicBrainz => "musicbrainz",
            Self::Discogs => "discogs",
        }
    }

    pub fn parse(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|catalog| catalog.as_str() == name)
    }
}
