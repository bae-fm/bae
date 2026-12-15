//! Candidates the tests of this crate and of the crates above it store: the
//! folders a finished scan stores, tagged candidates stored the way a scan
//! stores them, and the library's rows the tests read back. It offers
//! bae-import-base's fixtures beside them.

pub mod library_rows;
pub mod scanned;
mod stored;

pub use bae_import_base::test_fixtures::*;

/// A candidate whose audio files state tags and embed pictures, and the same
/// candidate stored the way a scan stores it.
pub mod tagged {
    pub use super::stored::*;
    pub use bae_import_base::test_fixtures::tagged::*;
}
