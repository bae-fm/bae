//! This device's preferences for the library, read and written through its
//! `preferences` row, for [`LibraryManager`].
//!
//! Reads and writes preferences only. Library-lifecycle operations that
//! mutate the on-disk library presence (rename, lock, forget) live in
//! `lifecycle.rs`.

use super::*;

impl LibraryManager {
    /// How this device saves, as stored now.
    #[cfg(any(test, feature = "test-utils"))]
    pub async fn save_settings(&self) -> Result<bae_preferences::SaveSettings, bae_store::DbError> {
        bae_preferences::save_settings(&self.store).await
    }

    /// This device's preferences for the library, as stored now.
    pub async fn preferences(&self) -> Result<bae_preferences::Preferences, bae_store::DbError> {
        bae_preferences::preferences(&self.store).await
    }

    /// bae's own directory for this library, apart from coven's store: the
    /// remote image cache and the like.
    pub fn library_path(&self) -> PathBuf {
        self.app_dir.registered_library(&self.store.store_id().to_string())
    }

    /// The part of the preferences `part` takes, followed: the first value at
    /// once, then one after each write that changes that part, until the
    /// library closes.
    pub fn follow_preferences<T: Clone + PartialEq + Send + 'static>(
        &self,
        part: impl Fn(bae_preferences::Preferences) -> T + Send + Sync + 'static,
    ) -> bae_store::live_query::LiveValues<T> {
        self.values_until_closed(
            bae_preferences::subscribe_preferences(&self.store)
                .process(move |prefs| Ok(part(prefs))),
        )
    }

    /// Which metadata sources this library asks, one entry per
    /// [`Catalog`](bae_catalogs::catalog::Catalog). See
    /// [`Preferences::metadata_sources`](bae_preferences::Preferences::metadata_sources)
    /// — the answer is a fact about the stored preferences, read here off the
    /// current ones.
    #[cfg(any(test, feature = "test-utils"))]
    pub async fn metadata_sources(
        &self,
    ) -> Result<Vec<bae_preferences::CatalogAvailability>, bae_store::DbError> {
        Ok(self.preferences().await?.metadata_sources())
    }

    #[cfg(any(test, feature = "test-utils"))]
    pub async fn save_presets(
        &self,
    ) -> Result<Vec<bae_preferences::SavePreset>, bae_store::DbError> {
        Ok(self.save_settings().await?.presets)
    }
}

#[cfg(test)]
#[path = "config_tests.rs"]
mod tests;
