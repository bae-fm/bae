//! The catalogs bae asks about releases — MusicBrainz, Discogs, Wikidata —
//! and what their answers are made of: the catalogs bae knows and the pages
//! they publish, the covers they offer and the cache those images are read
//! through, and the rate every request to them is admitted at. Then what the
//! catalogs say about releases, in bae's terms, and the asking of them:
//! searches and lookups, the documents a release is read from and what they
//! state, the mapping of each catalog's release onto bae's values, and why a
//! lookup failed.
//!
//! The clients serve the import pipeline, so a mobile build compiles only
//! what a library on any device names: the catalogs, the covers and their
//! cache, the admission a call is made with, the records a library stores of
//! a catalog's release, and why a lookup failed.

pub mod catalog;
pub mod credits;
mod error;
pub mod failure;
pub mod rate_limiter;
pub mod records;
pub mod remote_image;
pub mod track_lengths;
pub mod works;

include!(concat!(env!("OUT_DIR"), "/schema.rs"));

/// The schema this crate's tests open their stores on: the catalogs' part.
#[cfg(test)]
const TEST_SCHEMA: bae_store::Schema = bae_store::Schema::new(&[SCHEMA_PARTS]);

pub mod album_links;
pub mod artist_search;
pub mod discogs;
pub mod discogs_mapper;
pub(crate) mod discogs_mediums;
pub(crate) mod discogs_track_scope;
#[cfg(any(test, feature = "test-utils"))]
pub mod fake_catalogs;
pub mod isrc;
pub mod medium_coverage;
pub mod musicbrainz;
pub mod musicbrainz_mapper;
pub mod payloads;
pub mod person_fill;
pub mod person_sources;
pub mod providers;
pub mod reading;
pub mod release_metadata;
pub mod release_values;
pub mod rip;
pub mod search;
mod serde_helpers;
pub mod source_release;
#[cfg(any(test, feature = "test-utils"))]
pub mod test_documents;
#[cfg(test)]
mod test_fixtures;
#[cfg(any(test, feature = "test-utils"))]
pub mod test_image_host;
#[cfg(any(test, feature = "test-utils"))]
pub mod test_releases;
pub mod wikidata;

pub use error::CatalogError;
pub use failure::{Failure, InternalFailure, LookupFailure};
pub use rip::{AudioOrigin, AudioSource, CdProof, DownloadProof, StoreMarker};
pub use search::{SearchQuery, SourceFailure, SourceLookup};

/// The four-digit year at the head of a metadata date string (`"1998"`,
/// `"1998-05-01"`), or `None` when the value is absent or has no leading year.
pub(crate) fn parse_year(date: Option<&str>) -> Option<i32> {
    date?.split('-').next()?.parse().ok()
}
