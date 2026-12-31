//! The preferences' setters: each change a person or the app makes to the
//! `preferences` row, with the refusals and the application to the open store
//! that the change needs.

use crate::{
    validate_concurrency, AlbumHeadDetail, CastTranscodeFormat, ImportDestination, McpConfig,
    NamePattern, Numerals, PreferencesError, PreferencesRow, ReplayGainMode, SaveFilenamePattern,
    SaveFolderPattern, SaveFormat, SaveQuality, ServerChoice, SidePauseCountdown,
};
use bae_catalogs::catalog::LookupCatalog;
use bae_catalogs::servers::{BuildServers, CatalogServer};
use bae_networks::ChosenNetwork;

/// A preference the UI writes and nothing else reacts to: the write *is* the
/// whole operation, and the row's live queries re-render whoever reads it.
/// Setters that also validate, or that hand the new value to something already
/// running, are written out below instead.
macro_rules! pref_setter {
    ($(#[$doc:meta])* $name:ident, $field:ident: $ty:ty) => {
        $(#[$doc])*
        pub async fn $name(&self, value: $ty) -> Result<(), PreferencesError> {
            self.edit(move |prefs| {
                prefs.$field = value;
                Ok(())
            })
            .await
        }
    };
}

impl PreferencesRow {
    pref_setter!(
        /// How playback evens out loudness on this device. Playback follows it
        /// through `SettingsServices::set_replay_gain_mode`.
        set_replay_gain_mode,
        replay_gain_mode: ReplayGainMode
    );

    pref_setter!(set_pause_between_sides, pause_between_sides: bool);

    pref_setter!(
        /// Whether a side or disc pause ends on its own after a countdown, and
        /// how long. Read when playback pauses at a boundary, so a change applies
        /// from the next pause on.
        set_side_pause_countdown,
        side_pause_countdown: SidePauseCountdown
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
        album_head_detail: AlbumHeadDetail
    );

    pref_setter!(
        /// Whether Unpin asks before removing a release's files from this
        /// device.
        set_ask_before_unpinning,
        ask_before_unpinning: bool
    );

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
        cast_transcode_format: CastTranscodeFormat
    );

    pref_setter!(
        /// Where an import goes: this device or the cloud.
        set_import_destination,
        import_destination: ImportDestination
    );

    /// Whether releases found from now on are identified on its own. It
    /// affects no candidate already found or queued.
    pub async fn set_identify_automatically(&self, enabled: bool) -> Result<(), PreferencesError> {
        self.edit(move |prefs| {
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
    pub async fn set_import_when_identified(&self, enabled: bool) -> Result<(), PreferencesError> {
        self.edit(move |prefs| {
            prefs.identification.import_when_identified = enabled;
            Ok(())
        })
        .await
    }

    /// Ask `catalog` at `server`, in a build with `build`'s servers, which has
    /// mirrors. What starts after the write follows the pick. Whether that is
    /// another server than the one picked until now.
    pub async fn set_catalog_server(
        &self,
        build: BuildServers,
        catalog: LookupCatalog,
        server: CatalogServer,
    ) -> Result<bool, PreferencesError> {
        self.edit(move |prefs| {
            let catalogs = &mut prefs.identification.catalogs;
            let another = catalogs.server(build, catalog) != Some(server);
            *catalogs.of_mut(catalog) = Some(ServerChoice::of(server));
            Ok(another)
        })
        .await
    }

    /// Switch `catalog` on or off, in a build with `build`'s servers, which
    /// has no mirrors.
    ///
    /// Refused when switching the catalog off would leave nothing to ask: a
    /// library that asks no catalog cannot look anything up, and the run that
    /// would report so has nothing to report about. The surface disables the
    /// last remaining catalog's switch, so this is the backstop for two writes
    /// racing, not the path a person takes.
    ///
    /// Switching Discogs off clears the stored key's state in the same write.
    /// Writes the preference only: removing the key from the keyring, and
    /// starting live runs and searches again, are import's job.
    pub async fn set_catalog_enabled(
        &self,
        build: BuildServers,
        catalog: LookupCatalog,
        enabled: bool,
    ) -> Result<(), PreferencesError> {
        self.edit(move |prefs| {
            if !enabled
                && crate::is_the_only_asked_catalog(&prefs.catalog_availability(build), catalog)
            {
                return Err(PreferencesError::Invalid(format!(
                    "{} is the only source left to search",
                    catalog.display_name()
                )));
            }
            let choice = if enabled { ServerChoice::Official } else { ServerChoice::Off };
            *prefs.identification.catalogs.of_mut(catalog) = Some(choice);
            if !enabled && catalog == LookupCatalog::Discogs {
                prefs.discogs = None;
            }
            Ok(())
        })
        .await
    }

    /// How many file uploads coven's upload drain runs at once. Rejected outside
    /// 1..=[`MAX_CONCURRENT_TRANSFERS`](crate::MAX_CONCURRENT_TRANSFERS): zero
    /// would leave the drain admitting nothing. Durable in the config and
    /// applied to the open store at once: the next drain pass runs under it.
    pub async fn set_max_concurrent_uploads(&self, n: u32) -> Result<(), PreferencesError> {
        let n = validate_concurrency(n)?;
        self.edit(move |prefs| {
            prefs.max_concurrent_uploads = n;
            Ok(())
        })
        .await?;
        self.apply_transfer_limits().await
    }

    /// How many file downloads a pin fetches at once. Same bounds and
    /// application as [`Self::set_max_concurrent_uploads`].
    pub async fn set_max_concurrent_downloads(&self, n: u32) -> Result<(), PreferencesError> {
        let n = validate_concurrency(n)?;
        self.edit(move |prefs| {
            prefs.max_concurrent_downloads = n;
            Ok(())
        })
        .await?;
        self.apply_transfer_limits().await
    }

    /// Add a new save preset after the others and answer its id, naming it from the stored
    /// presets in the same write, as [`crate::SaveSettings::add_new_save_preset`] does.
    pub async fn add_new_save_preset(
        &self,
        ids: coven::IdSourceRef,
        numerals: Numerals,
    ) -> Result<String, PreferencesError> {
        self.edit_save_settings(
            move |saving| Ok(saving.add_new_save_preset(ids.as_ref(), numerals)),
        )
        .await
    }

    /// Rename the save preset `id`, as [`crate::SaveSettings::rename_save_preset`] allows.
    pub async fn rename_save_preset(
        &self,
        id: String,
        name: String,
    ) -> Result<(), PreferencesError> {
        self.edit_save_settings(move |saving| saving.rename_save_preset(&id, name)).await
    }

    /// Set the bit depth or the bitrate of the save preset `id`, as
    /// [`crate::SaveSettings::change_save_preset_quality`] allows.
    pub async fn change_save_preset_quality(
        &self,
        id: String,
        quality: SaveQuality,
    ) -> Result<(), PreferencesError> {
        self.edit_save_settings(move |saving| saving.change_save_preset_quality(&id, quality)).await
    }

    /// Switch the save preset `id` to `format`, renaming it from the stored
    /// presets in the same write, as
    /// [`crate::SaveSettings::change_save_preset_format`] does.
    pub async fn change_save_preset_format(
        &self,
        id: String,
        format: SaveFormat,
        numerals: Numerals,
    ) -> Result<(), PreferencesError> {
        self.edit_save_settings(move |saving| {
            saving.change_save_preset_format(&id, format, numerals)
        })
        .await
    }

    /// Delete the save preset `id`, as [`crate::SaveSettings::delete_save_preset`]
    /// allows.
    pub async fn delete_save_preset(&self, id: String) -> Result<(), PreferencesError> {
        self.edit_save_settings(move |saving| saving.delete_save_preset(&id)).await
    }

    /// Set the one file name pattern every save names its files by, whatever
    /// the format. A pattern that can't make a name is stored as typed (a save
    /// is refused until it is fixed); a piece of typed text
    /// with nothing in it is refused.
    pub async fn set_save_filename_pattern(
        &self,
        pattern: SaveFilenamePattern,
    ) -> Result<(), PreferencesError> {
        refuse_empty_text(&pattern)?;
        self.edit_save_settings(move |saving| {
            saving.filename_pattern = pattern;
            Ok(())
        })
        .await
    }

    /// Set the folder name pattern a release save names its folder by, stored
    /// as typed like the file name pattern.
    pub async fn set_save_folder_pattern(
        &self,
        pattern: SaveFolderPattern,
    ) -> Result<(), PreferencesError> {
        refuse_empty_text(&pattern)?;
        self.edit_save_settings(move |saving| {
            saving.folder_pattern = pattern;
            Ok(())
        })
        .await
    }

    /// Set whether each saved file embeds the release's cover.
    pub async fn set_save_embed_cover(&self, on: bool) -> Result<(), PreferencesError> {
        self.edit(move |prefs| {
            prefs.save_extras.embed_cover = on;
            Ok(())
        })
        .await
    }

    /// Set whether a release save writes the cover as `cover.jpg` in its folder.
    pub async fn set_save_cover_file(&self, on: bool) -> Result<(), PreferencesError> {
        self.edit(move |prefs| {
            prefs.save_extras.cover_file = on;
            Ok(())
        })
        .await
    }

    /// Set whether each saved file carries ReplayGain tags.
    pub async fn set_save_loudness_tags(&self, on: bool) -> Result<(), PreferencesError> {
        self.edit(move |prefs| {
            prefs.save_extras.loudness_tags = on;
            Ok(())
        })
        .await
    }

    /// Set the local MCP server config. Port 0 means "ask the OS for any port",
    /// which would make the configured endpoint false, so reject it before
    /// persisting.
    pub async fn set_mcp_config(&self, config: McpConfig) -> Result<(), PreferencesError> {
        config.validate()?;
        self.edit(move |prefs| {
            prefs.mcp = config;
            Ok(())
        })
        .await
    }

    /// Switch the Subsonic server on or off: what the person wants. It stays
    /// as set whether or not the server can run, which the server reports.
    pub async fn set_subsonic_enabled(&self, enabled: bool) -> Result<(), PreferencesError> {
        self.edit(move |prefs| {
            prefs.subsonic.enabled = enabled;
            Ok(())
        })
        .await
    }

    /// Set the port the Subsonic server listens on, as typed.
    pub async fn set_subsonic_port(&self, port: u32) -> Result<(), PreferencesError> {
        self.edit(move |prefs| {
            prefs.subsonic.port = port;
            Ok(())
        })
        .await
    }

    /// Set the username Subsonic apps sign in with.
    pub async fn set_subsonic_username(&self, username: String) -> Result<(), PreferencesError> {
        self.edit(move |prefs| {
            prefs.subsonic.username = username;
            Ok(())
        })
        .await
    }

    /// Set where the Subsonic server listens.
    pub async fn set_subsonic_network(
        &self,
        network: ChosenNetwork,
    ) -> Result<(), PreferencesError> {
        self.edit(move |prefs| {
            prefs.subsonic.network = network;
            Ok(())
        })
        .await
    }
}

fn refuse_empty_text<Value>(pattern: &NamePattern<Value>) -> Result<(), PreferencesError> {
    if pattern.has_empty_text() {
        return Err(PreferencesError::Invalid(
            "a name pattern holds typed text of nothing".to_string(),
        ));
    }
    Ok(())
}

#[cfg(test)]
#[path = "setters_tests.rs"]
mod tests;
