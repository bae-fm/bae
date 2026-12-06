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

/// A preference the UI writes and nothing else reacts to: the write *is* the
/// whole operation, and the row's live queries re-render whoever reads it.
/// Setters that also validate, or that hand the new value to something already
/// running, are written out below instead.
macro_rules! pref_setter {
    ($(#[$doc:meta])* $name:ident, $field:ident: $ty:ty) => {
        $(#[$doc])*
        pub async fn $name(&self, value: $ty) -> Result<(), bae_preferences::PreferencesError> {
            self
                .update_preferences(move |prefs| {
                    prefs.$field = value;
                    Ok(())
                })
                .await
        }
    };
}

impl LibraryManager {
    /// Edit the preferences in one write of their row. `edit` sees what is
    /// stored and may refuse the change, which then writes nothing.
    pub(super) async fn update_preferences(
        &self,
        edit: impl FnOnce(
                &mut bae_preferences::Preferences,
            ) -> Result<(), bae_preferences::PreferencesError>
            + Send
            + 'static,
    ) -> Result<(), bae_preferences::PreferencesError> {
        self.preferences.edit(edit).await
    }

    /// Edit how this device saves in one write, as [`Self::update_preferences`]
    /// edits the preferences.
    pub(super) async fn update_save_settings(
        &self,
        edit: impl FnOnce(
                &mut bae_preferences::SaveSettings,
            ) -> Result<(), bae_preferences::PreferencesError>
            + Send
            + 'static,
    ) -> Result<(), bae_preferences::PreferencesError> {
        self.preferences.edit_save_settings(edit).await
    }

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

    pref_setter!(
        /// How playback evens out loudness on this device. Playback follows it
        /// through `AppServices::set_replay_gain_mode`.
        set_replay_gain_mode,
        replay_gain_mode: bae_preferences::ReplayGainMode
    );

    pref_setter!(set_pause_between_sides, pause_between_sides: bool);

    pref_setter!(
        /// Whether a side or disc pause ends on its own after a countdown, and
        /// how long. Read when playback pauses at a boundary, so a change applies
        /// from the next pause on.
        set_side_pause_countdown,
        side_pause_countdown: bae_preferences::SidePauseCountdown
    );

    pref_setter!(
        /// Whether the seek bar's leading label counts down the time remaining
        /// instead of showing the time elapsed.
        set_show_remaining_time,
        show_remaining_time: bool
    );

    pref_setter!(
        /// Whether the library page spans the window's full width instead of
        /// centering its content in a width-capped column.
        set_library_full_width,
        library_full_width: bool
    );

    pref_setter!(
        /// How much the Mac's album page shows of a release under its artist
        /// and year: the Detail setting.
        set_album_head_detail,
        album_head_detail: bae_preferences::AlbumHeadDetail
    );

    pref_setter!(
        /// Whether Unpin asks before removing a release's files from this
        /// device.
        set_ask_before_unpinning,
        ask_before_unpinning: bool
    );

    /// Whether releases found from now on are identified on its own. It
    /// affects no candidate already found or queued.
    pub async fn set_identify_automatically(
        &self,
        enabled: bool,
    ) -> Result<(), bae_preferences::PreferencesError> {
        self.update_preferences(move |prefs| {
            prefs.identification.automatic = enabled;
            Ok(())
        })
        .await
    }

    /// Whether what an identification run settles on as needing nothing is
    /// imported straight away, whether the run started on its own or a person
    /// asked for it. Read as each run settles: turning it on imports nothing
    /// identified before, and turning it off leaves an import already started
    /// to run to its end.
    pub async fn set_import_when_identified(
        &self,
        enabled: bool,
    ) -> Result<(), bae_preferences::PreferencesError> {
        self.update_preferences(move |prefs| {
            prefs.identification.import_when_identified = enabled;
            Ok(())
        })
        .await
    }

    /// Where an import goes: this device or the cloud.
    pub async fn set_import_destination(
        &self,
        destination: bae_preferences::ImportDestination,
    ) -> Result<(), bae_preferences::PreferencesError> {
        self.update_preferences(move |prefs| {
            prefs.import_destination = destination;
            Ok(())
        })
        .await
    }

    /// Which metadata sources this library asks, one entry per
    /// [`Catalog`](bae_catalogs::catalog::Catalog). See
    /// [`Preferences::metadata_sources`](bae_preferences::Preferences::metadata_sources)
    /// — the answer is a fact about the stored preferences, read here off the
    /// current ones.
    pub async fn metadata_sources(
        &self,
    ) -> Result<Vec<bae_preferences::CatalogAvailability>, bae_store::DbError> {
        Ok(self.preferences().await?.metadata_sources())
    }

    /// Ask, or stop asking, one metadata source. The switch behind every place
    /// the sources are asked together.
    ///
    /// Refused when switching `source` off would leave nothing to ask: a
    /// library that asks no source cannot look anything up, and the run that
    /// would report so has nothing to report about. The surface disables the
    /// last remaining source's switch, so this is the backstop for two writes
    /// racing, not the path a person takes.
    ///
    /// Writes the preference only. Re-laying live runs and searches over the
    /// new list is the app's `AppServices::set_metadata_source_enabled`'s
    /// job — this layer owns config and knows nothing about what is running.
    pub async fn set_metadata_source_enabled(
        &self,
        source: bae_catalogs::catalog::LookupCatalog,
        enabled: bool,
    ) -> Result<(), bae_preferences::PreferencesError> {
        self.update_preferences(move |prefs| {
            if !enabled
                && bae_preferences::is_the_only_asked_source(&prefs.metadata_sources(), source)
            {
                return Err(bae_preferences::PreferencesError::Invalid(format!(
                    "{} is the only source left to search",
                    source.display_name()
                )));
            }
            prefs.identification.catalogs.set(source, enabled);
            Ok(())
        })
        .await
    }

    pref_setter!(
        /// Whether casting to a network receiver is available. Turning it off
        /// is what ends an active session: the desktop cast controller follows
        /// this field, stops browsing, and disconnects.
        set_cast_enabled,
        cast_enabled: bool
    );

    pref_setter!(
        /// What a track a Cast or UPnP device can't be served as stored is
        /// converted to. Read as each track is loaded onto the device, so a
        /// change applies from the next track.
        set_cast_transcode_format,
        cast_transcode_format: bae_preferences::CastTranscodeFormat
    );

    /// How many file uploads coven's upload drain runs at once. Rejected outside
    /// 1..=[`MAX_CONCURRENT_TRANSFERS`](bae_preferences::MAX_CONCURRENT_TRANSFERS):
    /// zero would leave the drain admitting nothing. Durable in the config and
    /// applied to the open store at once: the next drain pass runs under it.
    pub async fn set_max_concurrent_uploads(
        &self,
        n: u32,
    ) -> Result<(), bae_preferences::PreferencesError> {
        let n = bae_preferences::validate_concurrency(n)?;
        self.update_preferences(move |prefs| {
            prefs.max_concurrent_uploads = n;
            Ok(())
        })
        .await?;
        self.apply_transfer_limits().await
    }

    /// How many file downloads a pin fetches at once. Same bounds and
    /// application as [`Self::set_max_concurrent_uploads`].
    pub async fn set_max_concurrent_downloads(
        &self,
        n: u32,
    ) -> Result<(), bae_preferences::PreferencesError> {
        let n = bae_preferences::validate_concurrency(n)?;
        self.update_preferences(move |prefs| {
            prefs.max_concurrent_downloads = n;
            Ok(())
        })
        .await?;
        self.apply_transfer_limits().await
    }

    /// Hand the stored transfer limits to the open store, as opening it
    /// does; this is what a change after open does.
    async fn apply_transfer_limits(&self) -> Result<(), bae_preferences::PreferencesError> {
        self.store.set_transfer_limits(self.preferences().await?.transfer_limits());
        Ok(())
    }

    /// The limits the open store runs under — what a change through the
    /// setters above has taken effect as.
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

    pub async fn save_presets(
        &self,
    ) -> Result<Vec<bae_preferences::SavePreset>, bae_store::DbError> {
        Ok(self.save_settings().await?.presets)
    }

    /// Add `preset` after the other save presets, as
    /// [`bae_preferences::SaveSettings::add_save_preset`] allows.
    pub async fn add_save_preset(
        &self,
        preset: bae_preferences::SavePreset,
    ) -> Result<(), bae_preferences::PreferencesError> {
        self.update_save_settings(move |saving| saving.add_save_preset(preset)).await
    }

    /// Replace the save preset with `preset`'s id by `preset`, as
    /// [`bae_preferences::SaveSettings::replace_save_preset`] allows.
    pub async fn replace_save_preset(
        &self,
        preset: bae_preferences::SavePreset,
    ) -> Result<(), bae_preferences::PreferencesError> {
        self.update_save_settings(move |saving| saving.replace_save_preset(preset)).await
    }

    /// Delete the save preset `id`, as
    /// [`bae_preferences::SaveSettings::delete_save_preset`] allows.
    pub async fn delete_save_preset(
        &self,
        id: String,
    ) -> Result<(), bae_preferences::PreferencesError> {
        self.update_save_settings(move |saving| saving.delete_save_preset(&id)).await
    }

    /// Set the one file name pattern every save names its files by, whatever
    /// the format. A pattern that can't make a name is stored as typed (a save
    /// is refused until it is fixed); a piece of typed text
    /// with nothing in it is refused.
    pub async fn set_save_filename_pattern(
        &self,
        pattern: bae_preferences::SaveFilenamePattern,
    ) -> Result<(), bae_preferences::PreferencesError> {
        Self::refuse_empty_text(&pattern)?;
        self.update_save_settings(move |saving| {
            saving.filename_pattern = pattern;
            Ok(())
        })
        .await
    }

    /// Set the folder name pattern a release save names its folder by, stored
    /// as typed like the file name pattern.
    pub async fn set_save_folder_pattern(
        &self,
        pattern: bae_preferences::SaveFolderPattern,
    ) -> Result<(), bae_preferences::PreferencesError> {
        Self::refuse_empty_text(&pattern)?;
        self.update_save_settings(move |saving| {
            saving.folder_pattern = pattern;
            Ok(())
        })
        .await
    }

    fn refuse_empty_text<Value>(
        pattern: &bae_preferences::NamePattern<Value>,
    ) -> Result<(), bae_preferences::PreferencesError> {
        if pattern.has_empty_text() {
            return Err(bae_preferences::PreferencesError::Invalid(
                "a name pattern holds typed text of nothing".to_string(),
            ));
        }
        Ok(())
    }

    /// Set whether each saved file embeds the release's cover.
    pub async fn set_save_embed_cover(
        &self,
        on: bool,
    ) -> Result<(), bae_preferences::PreferencesError> {
        self.update_preferences(move |prefs| {
            prefs.save_extras.embed_cover = on;
            Ok(())
        })
        .await
    }

    /// Set whether a release save writes the cover as `cover.jpg` in its folder.
    pub async fn set_save_cover_file(
        &self,
        on: bool,
    ) -> Result<(), bae_preferences::PreferencesError> {
        self.update_preferences(move |prefs| {
            prefs.save_extras.cover_file = on;
            Ok(())
        })
        .await
    }

    /// Set whether each saved file carries ReplayGain tags.
    pub async fn set_save_loudness_tags(
        &self,
        on: bool,
    ) -> Result<(), bae_preferences::PreferencesError> {
        self.update_preferences(move |prefs| {
            prefs.save_extras.loudness_tags = on;
            Ok(())
        })
        .await
    }

    /// Record `preset`, one of the stored presets, as the format the last
    /// save used, which the next save starts with. The schema refuses a
    /// preset no stored preset has the id of, so the last-used format is
    /// never dangling.
    #[cfg(desktop)]
    pub(crate) async fn set_last_save_preset(
        &self,
        preset: bae_preferences::SavePreset,
    ) -> Result<(), bae_preferences::PreferencesError> {
        self.update_save_settings(move |saving| {
            saving.last_save_preset = preset;
            Ok(())
        })
        .await
    }

    /// Set the local MCP server config. Port 0 means "ask the OS for any port",
    /// which would make the configured endpoint false, so reject it before
    /// persisting.
    pub async fn set_mcp_config(
        &self,
        config: bae_preferences::McpConfig,
    ) -> Result<(), bae_preferences::PreferencesError> {
        config.validate()?;
        self.update_preferences(move |prefs| {
            prefs.mcp = config;
            Ok(())
        })
        .await
    }

    /// The MCP bearer token, read from the keychain on a blocking thread.
    pub async fn get_mcp_token(&self) -> Result<Option<String>, LibraryError> {
        self.host_secret(crate::keys::MCP_BEARER_TOKEN).await
    }

    /// The MCP bearer token, generated and stored the first time it is asked
    /// for.
    pub async fn ensure_mcp_token(&self) -> Result<String, LibraryError> {
        match self.get_mcp_token().await? {
            Some(token) => Ok(token),
            None => {
                let token = super::generate_mcp_token();
                self.set_mcp_token(token.clone()).await?;
                Ok(token)
            }
        }
    }

    pub async fn set_mcp_token(&self, token: String) -> Result<(), LibraryError> {
        self.set_host_secret(crate::keys::MCP_BEARER_TOKEN, token).await
    }

    /// Switch the Subsonic server on or off: what the person wants. It stays
    /// as set whether or not the server can run, which the server reports.
    pub async fn set_subsonic_enabled(
        &self,
        enabled: bool,
    ) -> Result<(), bae_preferences::PreferencesError> {
        self.update_preferences(move |prefs| {
            prefs.subsonic.enabled = enabled;
            Ok(())
        })
        .await
    }

    /// Set the port the Subsonic server listens on, as typed.
    pub async fn set_subsonic_port(
        &self,
        port: u32,
    ) -> Result<(), bae_preferences::PreferencesError> {
        self.update_preferences(move |prefs| {
            prefs.subsonic.port = port;
            Ok(())
        })
        .await
    }

    /// Set the username Subsonic apps sign in with.
    pub async fn set_subsonic_username(
        &self,
        username: String,
    ) -> Result<(), bae_preferences::PreferencesError> {
        self.update_preferences(move |prefs| {
            prefs.subsonic.username = username;
            Ok(())
        })
        .await
    }

    /// Set where the Subsonic server listens.
    pub async fn set_subsonic_network(
        &self,
        network: bae_preferences::SubsonicNetwork,
    ) -> Result<(), bae_preferences::PreferencesError> {
        self.update_preferences(move |prefs| {
            prefs.subsonic.network = network;
            Ok(())
        })
        .await
    }

    pub async fn get_subsonic_password(&self) -> Result<Option<String>, LibraryError> {
        self.host_secret(crate::keys::SUBSONIC_PASSWORD).await
    }

    pub async fn set_subsonic_password(&self, password: String) -> Result<(), LibraryError> {
        self.set_host_secret(crate::keys::SUBSONIC_PASSWORD, password).await
    }

    /// A host secret, read from the keychain on a blocking thread: a keychain
    /// call can wait on the system, and on a prompt.
    pub(super) async fn host_secret(
        &self,
        name: &'static str,
    ) -> Result<Option<String>, LibraryError> {
        let store = self.store.clone();
        let secret = self
            .diagnostics
            .blocking("read a host secret", move || store.host_secret(name))
            .await?;
        Ok(secret?)
    }

    /// Store a host secret in the keychain on a blocking thread.
    async fn set_host_secret(&self, name: &'static str, value: String) -> Result<(), LibraryError> {
        let store = self.store.clone();
        let stored = self
            .diagnostics
            .blocking("store a host secret", move || store.set_host_secret(name, &value))
            .await?;
        Ok(stored?)
    }
}

#[cfg(test)]
#[path = "config_tests.rs"]
mod tests;
