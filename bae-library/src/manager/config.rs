//! This device's preferences for the library, read and written through its
//! `preferences` row, for [`LibraryManager`].
//!
//! Reads and writes preferences only. Library-lifecycle operations that
//! mutate the on-disk library presence (rename, lock, forget) live in
//! `lifecycle.rs`.

use super::*;

/// The formats a save panel's menu lists, read live, with the one its pop-up
/// shows chosen: the format the person selected while a row holds it, else
/// the format the last save used. The selection changes in place through [`bae_store::live_query::LiveRead::set`].
pub type LiveSaveChoice =
    bae_store::live_query::LiveRead<String, Vec<bae_preferences::SaveChoiceRow>>;

impl LibraryManager {
    /// How this device saves, as stored now.
    pub async fn save_settings(&self) -> Result<bae_preferences::SaveSettings, bae_store::DbError> {
        bae_preferences::save_settings(&self.store).await
    }

    /// The storage the library records for this device and person, as stored
    /// now.
    pub async fn storage(&self) -> Result<bae_preferences::Storage, bae_store::DbError> {
        bae_preferences::storage(&self.store).await
    }

    /// How this device saves: the first value at once, then one after each
    /// write that changes it, until the surface cancels or the library
    /// closes.
    pub fn subscribe_save_settings(
        &self,
    ) -> bae_store::live_query::LiveValues<bae_preferences::SaveSettings> {
        self.values_until_closed(bae_preferences::subscribe_save_settings(&self.store))
    }

    /// The recorded storage: the first value at once, then one after each
    /// write that changes it, until the surface cancels or the library
    /// closes.
    pub fn subscribe_storage(&self) -> bae_store::live_query::LiveValues<bae_preferences::Storage> {
        self.values_until_closed(bae_preferences::subscribe_storage(&self.store))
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

    /// The library's preferences as stored now, with the library and its
    /// directory, as the settings screens read them.
    pub async fn config(&self) -> Result<bae_preferences::Config, bae_store::DbError> {
        bae_preferences::config(&self.store, self.library_path()).await
    }

    /// The library's preferences as the settings screens read them, with the
    /// library and its directory: the first value at once, then one after
    /// each write that changes them, until the surface cancels or the library
    /// closes.
    pub fn subscribe_config(&self) -> bae_store::live_query::LiveValues<bae_preferences::Config> {
        self.values_until_closed(bae_preferences::subscribe_config(
            &self.store,
            self.library_path(),
        ))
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

    /// The limits the open store runs under — what a change through the
    /// setters above has taken effect as.
    #[cfg(any(test, feature = "test-utils"))]
    pub fn transfer_limits(&self) -> coven::TransferLimits {
        self.store.transfer_limits()
    }

    /// Returns the save preset with this id each time it changes, for the
    /// format editor. The value is none once no preset has the id, and the
    /// stream ends when the library closes.
    pub fn subscribe_save_preset(
        &self,
        id: String,
    ) -> bae_store::live_query::LiveValues<Option<bae_preferences::SavePreset>> {
        self.values_until_closed(bae_preferences::subscribe_save_preset(&self.store, id))
    }

    /// Returns the save formats in menu order each time they or the choice
    /// change, with the one a save panel's pop-up shows for the format
    /// `selected` chosen: that format while a row holds it, else the format
    /// the last save used. To select another format, set it
    /// on the same read.
    pub fn subscribe_save_choice(&self, selected: String) -> LiveSaveChoice {
        LiveSaveChoice::new(
            self.until_closed(bae_preferences::subscribe_save_choice(&self.store, selected)),
            |_read, choice| Some(choice),
        )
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
