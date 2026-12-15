//! Release-record operations for [`LibraryManager`].

use super::*;

impl LibraryManager {
    /// Test-only: seed records directly. Production writes them only through
    /// `finalize_import_atomic` or `set_records`.
    #[cfg(test)]
    pub async fn insert_release_records(
        &self,
        release_id: &str,
        records: &[bae_catalogs::records::ReleaseRecord],
    ) -> Result<(), LibraryError> {
        Ok(self.records.insert_release_records(release_id, records).await?)
    }
}

#[cfg(test)]
#[path = "records_tests.rs"]
mod tests;
