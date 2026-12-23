//! The local cache: the tiles of the pictures a viewer zoomed ([`tiles`]) and
//! the catalog images found while importing ([`images`]), which this device
//! makes or downloads and never syncs, in one table (`cache.sql`) with one
//! budget for each of the two kinds.

pub mod cached_bytes;
mod entries;
pub mod images;
pub mod tiles;

include!(concat!(env!("OUT_DIR"), "/schema.rs"));

#[cfg(test)]
static TEST_SCHEMA: &bae_store::Schema = {
    static SCHEMA: bae_store::Schema = bae_store::Schema::new(&[SCHEMA_PARTS]);
    &SCHEMA
};
