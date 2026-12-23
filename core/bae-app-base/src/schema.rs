//! The library's schema, which a library's store is created, opened and
//! restored on.

// `PARTS`: each crate's parts of the schema, in crate order, as `schema.toml`
// lists them.
include!(concat!(env!("OUT_DIR"), "/schema.rs"));

/// The library's schema, one for the process.
pub static SCHEMA: &bae_store::Schema = {
    static SCHEMA: bae_store::Schema = bae_store::Schema::new(PARTS);
    &SCHEMA
};

#[cfg(test)]
#[path = "schema_tests.rs"]
mod tests;
