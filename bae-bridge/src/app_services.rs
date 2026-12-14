/// Why switching a metadata source on or off failed: the preference was
/// refused or could not be written, or the searches asking the source could
/// not be closed after it was.
#[derive(Debug, thiserror::Error)]
pub enum MetadataSourceSwitchError {
    #[error(transparent)]
    Preference(#[from] bae_preferences::PreferencesError),
    #[error(transparent)]
    Searches(#[from] bae_app_base::LibraryError),
}

/// The apps' library service: the calls the apps make on the open library.
#[derive(Clone)]
pub struct AppServices {
    library: bae_app_base::OpenLibrary,
}

impl std::fmt::Debug for AppServices {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("AppServices").field("library", &self.library).finish()
    }
}

impl AppServices {
    pub fn new(library: bae_app_base::OpenLibrary) -> Self {
        AppServices { library }
    }

    /// Close the library these calls go to, as the composition root closes
    /// it, for a test that holds only this service.
    #[cfg(any(test, feature = "test-utils"))]
    pub async fn close_for_test(&self) -> Result<(), bae_app_base::LibraryError> {
        self.library.close().await
    }

    /// The part of the preferences `part` takes: the first value at once,
    /// then one after each write that changes it.
    pub fn follow_preferences<T: Clone + PartialEq + Send + 'static>(
        &self,
        part: impl Fn(bae_preferences::Preferences) -> T + Send + Sync + 'static,
    ) -> bae_store::live_query::LiveValues<T> {
        self.library.manager().follow_preferences(part)
    }

    delegate_async!(manager, preferences => preferences() -> Result<bae_preferences::Preferences, bae_store::DbError>);

    delegate_sync!(manager, library_path => library_path() -> std::path::PathBuf);

    delegate_sync!(store, store_id => store_id() -> coven::StoreId);
    /// Register the platform's artwork analyzer, which extraction reads
    /// barcodes and text off a candidate's images with.
    #[cfg(desktop)]
    pub fn extraction_register_analyzer(
        &self,
        analyzer: std::sync::Arc<dyn bae_import::extraction::ArtworkAnalyzer>,
    ) {
        self.library.import().register_artwork_analyzer(analyzer);
    }

    delegate_lib!(store, release_memory => release_memory() -> ());
    /// A library image's bytes, a cover's copy picked by `pixels`, the
    /// longer edge of the slot that draws it.
    pub async fn read_image_bytes(
        &self,
        image: &bae_records::ImageRef,
        pixels: Option<u32>,
    ) -> Result<Option<Vec<u8>>, bae_records::ImageReadError> {
        self.library.records().read_image_bytes(image, pixels, self.library.files()).await
    }

    delegate_async!(manager, read_gallery_bytes => read_gallery_bytes(release_id: &str, source: &bae_records::GallerySource, pixels: u32) -> Result<Vec<u8>, bae_app_base::LibraryError>);

    delegate_async!(manager, clear_cache => clear_cache() -> Result<(), bae_app_base::LibraryError>);

    delegate_async!(manager, set_cache_limit => set_cache_limit(limit: bae_records::CacheLimit) -> Result<(), bae_app_base::LibraryError>);

    delegate_async!(manager, delete_data_from_before_reset => delete_data_from_before_reset() -> Result<(), bae_app_base::LibraryError>);

    delegate_values_of!(manager, subscribe_device_storage => subscribe_device_storage() -> bae_app_base::DeviceStorage);
    delegate_async!(#[cfg(desktop)] release_editor, apply_release_metadata_user_edit => apply_release_metadata_user_edit(release_id: &str, edit: &bae_import::ReleaseMetadataEdit) -> Result<(), bae_import::ReleaseEditError>);

    delegate_async!(#[cfg(desktop)] release_editor, change_release_pressing_fact => change_release_pressing_fact(release_id: &str, edit: bae_import::PressingFactEdit) -> Result<(), bae_import::ReleaseEditError>);

    delegate_sync!(manager, watch_activity_bars => watch_activity_bars() -> bae_app_base::ActivityBarsWatch);

    delegate_sync!(transfers, watch_pin_file_transfers => watch_pin_file_transfers() -> bae_transfers::FileTransfersWatch);
}

mod list_reads;
mod picture_tiles;
pub(crate) use picture_tiles::tiled_picture;
#[cfg(desktop)]
pub use picture_tiles::OutsidePicture;
pub use picture_tiles::TiledPicture;
mod history_reads;
mod track_lists;
pub(crate) use track_lists::track_choice;
pub use track_lists::TrackChoice;
#[cfg(test)]
#[path = "app_services_tests.rs"]
mod tests;

mod removal;
