//! This device's preferences for the library: the settings screens' reads of
//! them and the calls that change them.

use bae_bridge_shared::BridgeError;

use crate::types::BridgeStoreKeyState;
use crate::BridgeSettings;

#[uniffi::export]
impl BridgeSettings {
    /// This device's preferences for the library, as the settings screens
    /// show them: the first value at once, then one after each write that
    /// changes them.
    pub fn subscribe_config(&self) -> std::sync::Arc<crate::ConfigSubscription> {
        crate::screens::config(self.services.subscribe_config(), self.runtime.clone())
    }

    /// How this device saves, as the Saving settings and the save panel show
    /// it: the first value at once, then one after each write that changes
    /// it.
    pub fn subscribe_saving(&self) -> std::sync::Arc<crate::SavingSubscription> {
        crate::screens::saving(self.services.subscribe_saving(), self.runtime.clone())
    }

    /// The storage the library records, as the Storage and Sync settings and
    /// the invitations show it: the first value at once, then one after each
    /// write that changes it.
    pub fn subscribe_recorded_storage(&self) -> std::sync::Arc<crate::RecordedStorageSubscription> {
        crate::screens::recorded_storage(
            self.services.subscribe_recorded_storage(),
            self.runtime.clone(),
        )
    }

    /// The save preset `id`, as the format editor shows it: the first value
    /// at once, then one after each write that changes it; none once no
    /// preset has the id.
    pub fn subscribe_save_preset(
        &self,
        id: String,
    ) -> std::sync::Arc<crate::SavePresetSubscription> {
        crate::screens::save_preset(self.services.subscribe_save_preset(id), self.runtime.clone())
    }

    /// The save formats in the order a save panel's menu lists them, with the
    /// one its pop-up shows chosen when the person has selected the format
    /// `selected`: that format while a row holds it, else the format the last
    /// save used. The selection moves in place through `select`.
    pub fn subscribe_save_choice(
        &self,
        selected: String,
    ) -> std::sync::Arc<crate::SaveChoiceSubscription> {
        crate::screens::save_choice(
            self.services.subscribe_save_choice(selected),
            self.runtime.clone(),
        )
    }

    /// What this device keeps for the open library, in bytes: the first
    /// value at once, then one after each change.
    pub fn subscribe_device_storage(&self) -> std::sync::Arc<crate::DeviceStorageSubscription> {
        crate::screens::device_storage(
            self.services.subscribe_device_storage(),
            self.runtime.clone(),
        )
    }
}

// Every setter writes the preferences row, so each is an async call the host
// awaits off its own thread.
forward! { BridgeSettings: save this => {
    /// Order this device's names (album titles, artists, composers, search
    /// results) as readers of the language `tag` expect, a language tag such
    /// as the app's first preferred language ("sv", "en-US"). Every stored
    /// name key is written again in it, in one write, and the lists show the
    /// new order; a device already in `tag` writes nothing, so the app calls
    /// this at launch and whenever its language changes. A `tag` that is not
    /// a language tag is a `Config` failure and changes nothing.
    fn set_sort_language(tag: String) -> () {
        this.library.records().set_sort_language(&tag).await?;
        Ok(())
    }

    fn rename_library(name: String) -> () {
        let name = bae_bridge_shared::from_app::name(&name)?;
        this.library.membership().rename_store(name.as_str())
            .await
            .map_err(bae_app_base::LibraryError::from)?;
        Ok(())
    }

    fn set_pause_between_sides(enabled: bool) -> () {
        Ok(this.services.set_pause_between_sides(enabled).await?)
    }

    /// Set how this device's playback evens out loudness. The track playing
    /// and the one staged after it change gain at once.
    fn set_loudness(loudness: crate::types::BridgeLoudness) -> () {
        Ok(this.services.set_replay_gain_mode(loudness.into_core()).await?)
    }

    fn set_side_pause_countdown(countdown: bae_bridge_shared::BridgeSidePauseCountdown) -> () {
        Ok(this.library
            .preferences()
            .set_side_pause_countdown(countdown.into_core())
            .await?)
    }

    fn set_max_concurrent_uploads(n: u32) -> () {
        Ok(this.library.preferences().set_max_concurrent_uploads(n).await?)
    }

    fn set_max_concurrent_downloads(n: u32) -> () {
        Ok(this.library.preferences().set_max_concurrent_downloads(n).await?)
    }

    fn set_identify_automatically(enabled: bool) -> () {
        Ok(this.library.preferences().set_identify_automatically(enabled).await?)
    }

    /// Import what an identification run settles on as needing nothing, or
    /// stop — any run, started on its own or by a person. On, only runs that
    /// settle from now on import; off, an import already started runs to its
    /// end.
    fn set_import_when_identified(enabled: bool) -> () {
        Ok(this.library.preferences().set_import_when_identified(enabled).await?)
    }

    /// Where an import goes: this device or the cloud. One choice, shared by
    /// every place that offers it.
    fn set_import_destination(destination: bae_bridge_shared::BridgeImportDestination) -> () {
        Ok(this.library.preferences().set_import_destination(destination.into_core()).await?)
    }

    /// Switch one source of a catalog on or off. Refused when it would leave
    /// nothing to ask — the error carries the sentence to show.
    fn set_metadata_source_enabled(
        source: bae_bridge_shared::BridgeLookupCatalog,
        service: crate::types::BridgeCatalogService,
        enabled: bool
    ) -> () {
        Ok(this
            .services
            .set_metadata_source_enabled(source.into_core(), service.into_core(), enabled)
            .await?)
    }

    /// Ask `service` first of a catalog's sources. What starts after this
    /// follows the new order.
    fn set_metadata_source_first(
        source: bae_bridge_shared::BridgeLookupCatalog,
        service: crate::types::BridgeCatalogService
    ) -> () {
        Ok(this
            .library
            .preferences()
            .set_metadata_source_first(source.into_core(), service.into_core())
            .await?)
    }

    fn set_show_remaining_time(enabled: bool) -> () {
        Ok(this.library.preferences().set_show_remaining_time(enabled).await?)
    }

    fn set_library_full_width(enabled: bool) -> () {
        Ok(this.library.preferences().set_library_full_width(enabled).await?)
    }

    /// How much the Mac's album page shows of a release under its artist and
    /// year: the Detail setting.
    fn set_album_head_detail(detail: crate::types::BridgeAlbumHeadDetail) -> () {
        Ok(this.library.preferences().set_album_head_detail(detail.into_core()).await?)
    }

    /// Remove everything this device caches for the library; pinned releases
    /// stay.
    fn clear_cache() -> () {
        Ok(this.library.manager().clear_cache().await?)
    }

    /// Keep up to `choice` of audio cached on this device, removing the least
    /// recently played down to it.
    fn set_cache_limit(choice: crate::types::BridgeCacheLimitChoice) -> () {
        Ok(this.library.manager().set_cache_limit(choice.into_core()).await?)
    }

    /// Delete the data resets kept on this device.
    fn delete_data_from_before_reset() -> () {
        Ok(this.library.manager().delete_data_from_before_reset().await?)
    }

    /// Whether Unpin asks before removing a release's files from this device.
    fn set_ask_before_unpinning(enabled: bool) -> () {
        Ok(this.library.preferences().set_ask_before_unpinning(enabled).await?)
    }

    /// Add a new format after the other save presets and answer its id: FLAC
    /// with the cover embedded, named from the stored presets in the same write
    /// with the next free number, written in the digits of the viewer's
    /// language (`zero_digit` is the text that language writes 0 as; one that
    /// starts no run of ten decimal digits is an error).
    fn add_new_save_preset(zero_digit: String) -> String {
        let numerals = bae_preferences::Numerals::from_zero_digit(&zero_digit)?;
        let ids = this.library.ids().clone();
        Ok(this.library.preferences().add_new_save_preset(ids, numerals).await?)
    }

    /// Rename the save preset `id`. When another preset has the name, the
    /// call returns taken and changes nothing.
    fn rename_save_preset(id: String, name: String) -> crate::types::BridgeSavePresetWrite {
        crate::types::BridgeSavePresetWrite::of(
            this.library.preferences().rename_save_preset(id, name).await,
        )
    }

    /// Set the bit depth or the bitrate of the save preset `id`, which must be
    /// one that its codec has.
    fn change_save_preset_quality(id: String, quality: crate::types::BridgeSaveQuality) -> () {
        Ok(this.library.preferences().change_save_preset_quality(id, quality.into_core()).await?)
    }

    /// Switch the save preset `id` to `format`. Its codec keeps the setting
    /// that still applies, and a name still as it was made follows the
    /// format, free among the stored presets' names, any number in it written
    /// in the digits of the viewer's language (`zero_digit` is the text that
    /// language writes 0 as; one that starts no run of ten decimal digits is
    /// an error).
    fn change_save_preset_format(id: String, format: crate::types::BridgeSaveFormat, zero_digit: String) -> () {
        let numerals = bae_preferences::Numerals::from_zero_digit(&zero_digit)?;
        Ok(this
            .library
            .preferences()
            .change_save_preset_format(id, format.into_core(), numerals)
            .await?)
    }

    /// Delete the save preset `id`; deleting the last-used one makes the
    /// first one left the last used. The call deletes nothing when only one
    /// preset is left.
    fn delete_save_preset(id: String) -> () {
        Ok(this.library.preferences().delete_save_preset(id).await?)
    }

    fn set_save_embed_cover(on: bool) -> () {
        Ok(this.library.preferences().set_save_embed_cover(on).await?)
    }

    fn set_save_cover_file(on: bool) -> () {
        Ok(this.library.preferences().set_save_cover_file(on).await?)
    }

    fn set_save_loudness_tags(on: bool) -> () {
        Ok(this.library.preferences().set_save_loudness_tags(on).await?)
    }

    fn set_folder_pieces(pieces: Vec<crate::types::BridgeSaveFolderPiece>) -> () {
        Ok(this.library
            .preferences()
            .set_save_folder_pattern(bae_preferences::NamePattern::new(
                pieces.into_iter().map(crate::types::BridgeSaveFolderPiece::into_core).collect(),
            ))
            .await?)
    }

    fn set_filename_pieces(pieces: Vec<crate::types::BridgeSaveFilenamePiece>) -> () {
        Ok(this.library
            .preferences()
            .set_save_filename_pattern(bae_preferences::NamePattern::new(
                pieces
                    .into_iter()
                    .map(crate::types::BridgeSaveFilenamePiece::into_core)
                    .collect(),
            ))
            .await?)
    }
} }

forward! { BridgeSettings: read this => {
    /// This device's preferences for the library as stored now, as the
    /// settings screens show them.
    fn get_config() -> crate::types::BridgeConfig {
        Ok(this.services.config().await?)
    }

    /// How this device saves as stored now.
    fn get_saving() -> crate::types::BridgeSaving {
        Ok(this.services.saving().await?)
    }

    /// The storage the library records, as stored now.
    fn get_recorded_storage() -> crate::types::BridgeRecordedStorage {
        Ok(this.services.recorded_storage().await?)
    }
} }

forward! { BridgeSettings: sync this => {
    fn store_key_state() -> Result<BridgeStoreKeyState, BridgeError> {
        Ok(this.library.store().store_key_state().map_err(bae_app_base::LibraryError::from)?.into())
    }
} }

forward! { BridgeSettings: save this => {
    fn unlock_store_key() -> () {
        this.library
            .store()
            .unlock_store_key()
            .await.map_err(bae_app_base::LibraryError::from)?;
        Ok(())
    }
} }
